mod storage;
mod listener;
mod ipc;

use anyhow::Result;
use tokio::sync::mpsc;
use crate::storage::Storage;
use crate::listener::Listener;
use crate::ipc::IpcServer;

#[tokio::main]
async fn main() -> Result<()> {
    println!("[Daemon] Starting...");

    println!("[Daemon] Initializing storage...");
    let storage = Storage::new()?;
    println!("[Daemon] Storage initialized.");
    
    // Channel for clipboard items from listener to daemon
    let (tx, mut rx) = mpsc::channel(100);
    
    println!("[Daemon] Connecting to X11...");
    let listener = match Listener::new(tx) {
        Ok(l) => {
            println!("[Daemon] Connected to X11.");
            l
        },
        Err(e) => {
            eprintln!("[Daemon] FAILED to connect to X11: {}", e);
            return Err(e);
        }
    };

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            if let Err(e) = listener.start().await {
                eprintln!("[Daemon] Listener error: {}", e);
            }
        });
    });

    println!("[Daemon] Starting IPC server...");
    let ipc_server = match IpcServer::new(storage.clone()) {
        Ok(s) => {
            println!("[Daemon] IPC server initialized.");
            s
        },
        Err(e) => {
            eprintln!("[Daemon] FAILED to initialize IPC server: {}", e);
            return Err(e);
        }
    };

    tokio::spawn(async move {
        if let Err(e) = ipc_server.start().await {
            eprintln!("[Daemon] IPC server runtime error: {}", e);
        }
    });

    println!("Clip daemon started and ready.");

    // Main loop: handle new clipboard items
    while let Some(item) = rx.recv().await {
        println!("[Daemon] New clipboard item received.");
        
        // Better deduplication: check last 5 items
        if let Ok(recent_items) = storage.get_history(5, None).await {
            if recent_items.iter().any(|i| i.content == item.content) {
                println!("[Daemon] Duplicate item found in recent history, skipping.");
                continue;
            }
        }
        
        let storage_clone = storage.clone();
        tokio::spawn(async move {
            if let Err(e) = storage_clone.save_item(item).await {
                eprintln!("[Daemon] Failed to save item: {}", e);
            } else {
                println!("[Daemon] Item saved.");
            }
        });
    }

    Ok(())
}
