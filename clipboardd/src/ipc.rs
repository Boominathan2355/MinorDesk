use anyhow::{Context, Result};
use tokio::net::{UnixListener, UnixStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use shared::{Request, Response};
use crate::storage::Storage;
use directories::ProjectDirs;

pub struct IpcServer {
    listener: UnixListener,
    storage: Storage,
}

impl IpcServer {
    pub fn new(storage: Storage) -> Result<Self> {
        let proj_dirs = ProjectDirs::from("com", "clip", "Clip")
            .context("Could not determine project directories")?;
        let runtime_dir = proj_dirs.runtime_dir()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::env::temp_dir());
        
        let socket_path = runtime_dir.join("clip.sock");
        println!("[Daemon] Binding to socket: {:?}", socket_path);
        
        // Ensure parent directory exists
        if let Some(parent) = socket_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        if socket_path.exists() {
            std::fs::remove_file(&socket_path)?;
        }

        let listener = UnixListener::bind(socket_path)?;
        Ok(Self { listener, storage })
    }

    pub async fn start(self) -> Result<()> {
        loop {
            let (stream, _) = self.listener.accept().await?;
            let storage = self.storage.clone();
            tokio::spawn(async move {
                if let Err(e) = handle_client(stream, storage).await {
                    eprintln!("Error handling client: {}", e);
                }
            });
        }
    }
}

async fn handle_client(mut stream: UnixStream, storage: Storage) -> Result<()> {
    let mut buffer = vec![0; 4096];
    let n = stream.read(&mut buffer).await?;
    if n == 0 { return Ok(()); }

    let request: Request = serde_json::from_slice(&buffer[..n])?;
    let response = match request {
        Request::GetHistory { limit, query } => {
            match storage.get_history(limit, query).await {
                Ok(history) => Response::History(history),
                Err(e) => Response::Error(e.to_string()),
            }
        }
        Request::GetItem { id: _ } => {
            Response::Error("Not implemented".to_string())
        }
        Request::DeleteItem { id } => {
            match storage.delete_item(id).await {
                Ok(_) => Response::Success,
                Err(e) => Response::Error(e.to_string()),
            }
        }
        Request::SetPinned { id, pinned } => {
            match storage.set_pinned(id, pinned).await {
                Ok(_) => Response::Success,
                Err(e) => Response::Error(e.to_string()),
            }
        }
        Request::ClearHistory => {
            match storage.clear_history().await {
                Ok(_) => Response::Success,
                Err(e) => Response::Error(e.to_string()),
            }
        }
    };

    let response_data = serde_json::to_vec(&response)?;
    stream.write_all(&response_data).await?;
    Ok(())
}
