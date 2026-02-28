use anyhow::{anyhow, Result};
use std::sync::Arc;
use tokio::sync::mpsc;
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{
    AtomEnum, ConnectionExt as _,
};
use x11rb::protocol::xfixes::{ConnectionExt as _, SelectionEventMask};
use x11rb::rust_connection::RustConnection;
use shared::{ClipboardItem, ContentType};
use chrono::Utc;

pub struct Listener {
    conn: Arc<RustConnection>,
    screen_num: usize,
    tx: mpsc::Sender<ClipboardItem>,
}

impl Listener {
    pub fn new(tx: mpsc::Sender<ClipboardItem>) -> Result<Self> {
        let (conn, screen_num) = x11rb::connect(None)
            .map_err(|e| anyhow!("Failed to connect to X11: {}", e))?;
        let conn = Arc::new(conn);
        
        // Initialize XFixes extension
        let version = conn.xfixes_query_version(5, 0)?.reply()?;
        if version.major_version < 4 {
            return Err(anyhow!("XFixes version 4.0 or higher required"));
        }

        Ok(Self { conn, screen_num, tx })
    }

    pub async fn start(self) -> Result<()> {
        let conn = self.conn;
        let setup = conn.setup();
        let screen = &setup.roots[self.screen_num];
        let root = screen.root;

        // Atoms for clipboard
        let clipboard = conn.intern_atom(false, b"CLIPBOARD")?.reply()?.atom;
        let utf8_string = conn.intern_atom(false, b"UTF8_STRING")?.reply()?.atom;
        let property = conn.intern_atom(false, b"CLIP_PROPERTY")?.reply()?.atom;

        // Request selection events
        conn.xfixes_select_selection_input(
            root,
            clipboard,
            SelectionEventMask::SET_SELECTION_OWNER
                | SelectionEventMask::SELECTION_WINDOW_DESTROY
                | SelectionEventMask::SELECTION_CLIENT_CLOSE,
        )?;
        conn.flush()?;

        loop {
            let event = conn.wait_for_event()?;
            match event {
                x11rb::protocol::Event::XfixesSelectionNotify(e) => {
                    if e.selection == clipboard {
                        // Request data
                        conn.convert_selection(root, clipboard, utf8_string, property, e.timestamp)?;
                        conn.flush()?;
                    }
                }
                x11rb::protocol::Event::SelectionNotify(e) => {
                    if e.selection == clipboard && e.property != u32::from(AtomEnum::NONE) {
                        let reply = conn.get_property(
                            true,
                            e.requestor,
                            e.property,
                            AtomEnum::ANY,
                            0,
                            1024 * 1024, // 1MB limit for now
                        )?.reply()?;

                        if let Some(data) = String::from_utf8(reply.value).ok() {
                            if !data.is_empty() {
                                let item = ClipboardItem {
                                    id: None,
                                    content_type: ContentType::Text,
                                    content: Some(data),
                                    file_path: None,
                                    is_pinned: false,
                                    created_at: Utc::now(),
                                };
                                let _ = self.tx.send(item).await;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
