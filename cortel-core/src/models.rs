use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Inbox {
    pub address: String,
    pub token: String,
    pub claimed: bool,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Attachment {
    pub name: String,
    pub content_type: String,
    pub data: Arc<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Message {
    pub id: String,
    pub inbox_address: String,
    pub sender: String,
    pub subject: String,
    pub body: Arc<String>,
    pub body_html: Option<Arc<String>>,
    pub raw: Arc<String>,
    pub attachments: Vec<Attachment>,
    pub received_at: DateTime<Utc>,
}
