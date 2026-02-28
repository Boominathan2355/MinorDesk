use anyhow::{Context, Result};
use tokio::sync::{mpsc, oneshot};
use directories::ProjectDirs;
use shared::ClipboardItem;
use std::path::PathBuf;
use std::fs;
use std::io::{Write};

enum StorageRequest {
    SaveItem(ClipboardItem, oneshot::Sender<Result<i64>>),
    GetHistory(usize, Option<String>, oneshot::Sender<Result<Vec<ClipboardItem>>>),
    DeleteItem(i64, oneshot::Sender<Result<()>>),
    SetPinned(i64, bool, oneshot::Sender<Result<()>>),
    ClearHistory(oneshot::Sender<Result<()>>),
}

#[derive(Clone)]
pub struct Storage {
    tx: mpsc::Sender<StorageRequest>,
}

impl Storage {
    pub fn new() -> Result<Self> {
        let (tx, mut rx) = mpsc::channel(100);
        
        std::thread::spawn(move || {
            let (mut items, path) = match init_storage() {
                Ok(data) => data,
                Err(e) => {
                    eprintln!("Failed to initialize storage: {}", e);
                    return;
                }
            };

            while let Some(request) = rx.blocking_recv() {
                match request {
                    StorageRequest::SaveItem(mut item, reply) => {
                        let id = items.iter().map(|i| i.id.unwrap_or(0)).max().unwrap_or(0) + 1;
                        item.id = Some(id);
                        items.insert(0, item);
                        
                        // Limit history to 1000 items (reasonable for JSON)
                        if items.len() > 1000 {
                            items.truncate(1000);
                        }

                        let res = save_to_file(&items, &path).map(|_| id);
                        let _ = reply.send(res);
                    }
                    StorageRequest::GetHistory(limit, query, reply) => {
                        let filtered: Vec<ClipboardItem> = items.iter()
                            .filter(|i| {
                                if let Some(ref q) = query {
                                    let q_lower = q.to_lowercase();
                                    i.content.as_ref().map(|c| c.to_lowercase().contains(&q_lower)).unwrap_or(false)
                                } else {
                                    true
                                }
                            })
                            .take(limit)
                            .cloned()
                            .collect();
                        let _ = reply.send(Ok(filtered));
                    }
                    StorageRequest::DeleteItem(id, reply) => {
                        items.retain(|i| i.id != Some(id));
                        let res = save_to_file(&items, &path);
                        let _ = reply.send(res);
                    }
                    StorageRequest::SetPinned(id, pinned, reply) => {
                        if let Some(item) = items.iter_mut().find(|i| i.id == Some(id)) {
                            item.is_pinned = pinned;
                        }
                        let res = save_to_file(&items, &path);
                        let _ = reply.send(res);
                    }
                    StorageRequest::ClearHistory(reply) => {
                        items.retain(|i| i.is_pinned);
                        let res = save_to_file(&items, &path);
                        let _ = reply.send(res);
                    }
                }
            }
        });

        Ok(Self { tx })
    }

    pub async fn save_item(&self, item: ClipboardItem) -> Result<i64> {
        let (tx, rx) = oneshot::channel();
        self.tx.send(StorageRequest::SaveItem(item, tx)).await?;
        rx.await?
    }

    pub async fn get_history(&self, limit: usize, query: Option<String>) -> Result<Vec<ClipboardItem>> {
        let (tx, rx) = oneshot::channel();
        self.tx.send(StorageRequest::GetHistory(limit, query, tx)).await?;
        rx.await?
    }

    pub async fn delete_item(&self, id: i64) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.tx.send(StorageRequest::DeleteItem(id, tx)).await?;
        rx.await?
    }

    pub async fn set_pinned(&self, id: i64, pinned: bool) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.tx.send(StorageRequest::SetPinned(id, pinned, tx)).await?;
        rx.await?
    }

    pub async fn clear_history(&self) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.tx.send(StorageRequest::ClearHistory(tx)).await?;
        rx.await?
    }
}

fn init_storage() -> Result<(Vec<ClipboardItem>, PathBuf)> {
    let proj_dirs = ProjectDirs::from("com", "clip", "Clip")
        .context("Could not determine project directories")?;
    let data_dir = proj_dirs.data_dir();
    fs::create_dir_all(data_dir)?;
    
    let path = data_dir.join("history.json");
    let items = if path.exists() {
        let content = fs::read_to_string(&path)?;
        serde_json::from_str(&content).unwrap_or_else(|_| Vec::new())
    } else {
        Vec::new()
    };
    
    Ok((items, path))
}

fn save_to_file(items: &Vec<ClipboardItem>, path: &PathBuf) -> Result<()> {
    let content = serde_json::to_string_pretty(items)?;
    let mut file = fs::File::create(path)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}
