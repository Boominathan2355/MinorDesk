use anyhow::Result;
use global_hotkey::{GlobalHotKeyManager, hotkey::{HotKey, Modifiers, Code}, GlobalHotKeyEvent};
use tokio::sync::mpsc;
use std::time::Duration;

pub struct HotkeyHandler {
    manager: GlobalHotKeyManager,
    hotkey: HotKey,
}

impl HotkeyHandler {
    pub fn new() -> Result<Self> {
        let manager = GlobalHotKeyManager::new()?;
        let hotkey = HotKey::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyV);
        manager.register(hotkey)?;
        
        println!("Hotkey registered: Super + Shift + V");
        Ok(Self { manager, hotkey })
    }

    pub fn start(self, tx: mpsc::Sender<()>) {
        std::thread::spawn(move || {
            let receiver = GlobalHotKeyEvent::receiver();
            loop {
                // Blocking wait with timeout to keep thread alive but responsive
                if let Ok(event) = receiver.try_recv() {
                    println!("[Hotkey] Event received: id={:?}, state={:?}", event.id, event.state);
                    if event.id == self.hotkey.id() && event.state == global_hotkey::HotKeyState::Pressed {
                        println!("[Hotkey] Match! Sending show signal...");
                        let _ = tx.blocking_send(());
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });
    }
}
