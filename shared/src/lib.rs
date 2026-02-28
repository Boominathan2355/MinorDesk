use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ContentType {
    Text,
    Image,
    Html,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ClipboardItem {
    pub id: Option<i64>,
    pub content_type: ContentType,
    pub content: Option<String>,
    pub file_path: Option<String>,
    pub is_pinned: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Request {
    GetHistory { limit: usize, query: Option<String> },
    GetItem { id: i64 },
    DeleteItem { id: i64 },
    SetPinned { id: i64, pinned: bool },
    ClearHistory,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Response {
    History(Vec<ClipboardItem>),
    Item(Option<ClipboardItem>),
    Success,
    Error(String),
}
