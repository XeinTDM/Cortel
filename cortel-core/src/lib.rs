pub mod models;
pub mod error;
pub mod state;

pub use error::Error;
pub use models::*;
pub use state::{AppState, Stats};

pub const DEFAULT_DOMAINS: &[&str] = &["cortel.io", "tempmail.lol"];

pub fn get_configured_domains() -> Vec<String> {
    std::env::var("CORTEL_DOMAINS")
        .map(|v| v.split(',').map(|s| s.trim().to_string()).collect())
        .unwrap_or_else(|_| DEFAULT_DOMAINS.iter().map(|s| s.to_string()).collect())
}

pub fn get_site_name() -> String {
    std::env::var("CORTEL_SITE_NAME").unwrap_or_else(|_| "Cortel".to_string())
}

pub fn get_brand_color() -> String {
    std::env::var("CORTEL_BRAND_COLOR").unwrap_or_else(|_| "#2563eb".to_string())
}

pub fn get_meta_description() -> String {
    std::env::var("CORTEL_META_DESCRIPTION")
        .unwrap_or_else(|_| format!("{} - Professional Disposable Email Service", get_site_name()))
}

pub fn get_max_messages_per_inbox() -> usize {
    std::env::var("CORTEL_MAX_MESSAGES_PER_INBOX")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(50)
}

pub fn get_inbox_ttl_hours() -> i64 {
    std::env::var("CORTEL_INBOX_TTL_HOURS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
}
