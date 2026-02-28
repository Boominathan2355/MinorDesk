mod client;
mod hotkey;
mod ui;

use anyhow::Result;
use crate::hotkey::HotkeyHandler;
use crate::ui::ClipboardUi;
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

fn main() -> Result<()> {
    // libadwaita initialization
    libadwaita::init()?;

    let runtime = Arc::new(Runtime::new()?);
    let (tx, rx) = mpsc::channel(1);

    // Start hotkey handler
    let hotkey_handler = HotkeyHandler::new()?;
    hotkey_handler.start(tx.clone());

    let rt = runtime.clone();
    let ui = ClipboardUi::new(rt, tx.clone());
    ui.run(rx);

    Ok(())
}
