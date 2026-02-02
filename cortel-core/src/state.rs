use serde::{Deserialize, Serialize};
use std::sync::Arc;
use dashmap::DashMap;
use crate::{Inbox, Message};
use chrono::{Utc, DateTime};

use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone)]
pub struct AppState {
    pub inboxes: Arc<DashMap<String, Inbox>>,
    pub messages: Arc<DashMap<String, Vec<Message>>>,
    pub creation_log: Arc<DashMap<std::net::IpAddr, DateTime<Utc>>>,
    pub total_inboxes: Arc<AtomicUsize>,
    pub total_messages: Arc<AtomicUsize>,
    pub active_messages: Arc<AtomicUsize>,
    pub max_inboxes: usize,
    pub domains: Arc<Vec<String>>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Stats {
    pub total_inboxes: usize,
    pub total_messages_received: usize,
    pub active_messages: usize,
}

impl AppState {
    pub fn new(max_inboxes: usize, domains: Vec<String>) -> Self {
        Self {
            inboxes: Arc::new(DashMap::new()),
            messages: Arc::new(DashMap::new()),
            creation_log: Arc::new(DashMap::new()),
            total_inboxes: Arc::new(AtomicUsize::new(0)),
            total_messages: Arc::new(AtomicUsize::new(0)),
            active_messages: Arc::new(AtomicUsize::new(0)),
            max_inboxes,
            domains: Arc::new(domains),
        }
    }

    pub fn get_stats(&self) -> Stats {
        Stats {
            total_inboxes: self.total_inboxes.load(Ordering::Relaxed),
            total_messages_received: self.total_messages.load(Ordering::Relaxed),
            active_messages: self.active_messages.load(Ordering::Relaxed),
        }
    }

    pub fn create_inbox(&self, address: String, client_ip: Option<std::net::IpAddr>) -> Result<Inbox, crate::error::Error> {
        if let Some(ip) = client_ip {
            if let Some(last_creation) = self.creation_log.get(&ip) {
                if Utc::now() - *last_creation < chrono::Duration::seconds(10) {
                    return Err(crate::error::Error::InvalidInput("Rate limit exceeded. Please wait 10 seconds.".to_string()));
                }
            }
            self.creation_log.insert(ip, Utc::now());
        }
        self.get_or_init_inbox(address, true)
    }

    pub fn ensure_inbox(&self, address: String) -> Result<Inbox, crate::error::Error> {
        self.get_or_init_inbox(address, false)
    }

    fn get_or_init_inbox(&self, address: String, claim: bool) -> Result<Inbox, crate::error::Error> {
        let mut newly_created = false;
        
        let inbox = match self.inboxes.entry(address.clone()) {
            dashmap::Entry::Occupied(mut occ) => {
                let inbox = occ.get_mut();
                if claim {
                    if inbox.claimed {
                        return Err(crate::error::Error::InvalidInput("Inbox already exists and is claimed".to_string()));
                    }
                    inbox.claimed = true;
                    inbox.token = uuid::Uuid::new_v4().to_string();
                    inbox.expires_at = Utc::now() + chrono::Duration::hours(crate::get_inbox_ttl_hours());
                }
                inbox.clone()
            }
            dashmap::Entry::Vacant(vac) => {
                loop {
                    let current = self.total_inboxes.load(Ordering::Relaxed);
                    if current >= self.max_inboxes {
                        return Err(crate::error::Error::Internal("Server at maximum capacity".to_string()));
                    }
                    if self.total_inboxes.compare_exchange(current, current + 1, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
                        break;
                    }
                }
                
                let now = Utc::now();
                let ttl = if claim { chrono::Duration::hours(crate::get_inbox_ttl_hours()) } else { chrono::Duration::minutes(10) };
                let expires_at = now + ttl;
                let token = uuid::Uuid::new_v4().to_string();
                let inbox = Inbox {
                    address: address.clone(),
                    token,
                    claimed: claim,
                    created_at: now,
                    expires_at,
                };
                newly_created = true;
                vac.insert(inbox.clone());
                inbox
            }
        };

        if newly_created {
            self.messages.entry(address).or_insert_with(Vec::new);
        }
        
        Ok(inbox)
    }

    pub fn verify_token(&self, address: &str, token: &str) -> bool {
        self.inboxes.get(address).map(|i| i.token == token).unwrap_or(false)
    }

    pub fn is_valid_address(&self, address: &str) -> bool {
        let (_local, domain) = match address.split_once('@') {
            Some((l, d)) if !l.is_empty() && !d.is_empty() => (l, d),
            _ => return false,
        };
        
        if !domain.contains('.') {
            return false;
        }

        let domain_lower = domain.to_lowercase();
        self.domains.iter().any(|d| d.to_lowercase() == domain_lower)
    }

    pub fn add_message(&self, msg: Message) {
        if let Some(mut msgs) = self.messages.get_mut(&msg.inbox_address) {
            msgs.push(msg);
            self.total_messages.fetch_add(1, Ordering::Relaxed);
            self.active_messages.fetch_add(1, Ordering::Relaxed);
            
            let max_msgs = crate::get_max_messages_per_inbox();
            if msgs.len() > max_msgs {
                msgs.remove(0);
                self.active_messages.fetch_sub(1, Ordering::Relaxed);
            }
        }
    }

    pub fn get_inbox(&self, address: &str) -> Option<Inbox> {
        self.inboxes.get(address).map(|i| i.clone())
    }

    pub fn get_messages(&self, address: &str) -> Vec<Message> {
        self.messages.get(address).map(|m| m.clone()).unwrap_or_default()
    }

    pub fn delete_message(&self, address: &str, msg_id: &str) {
        if let Some(mut msgs) = self.messages.get_mut(address) {
            let old_len = msgs.len();
            msgs.retain(|m| m.id != msg_id);
            let new_len = msgs.len();
            if old_len > new_len {
                self.active_messages.fetch_sub(old_len - new_len, Ordering::SeqCst);
            }
        }
    }

    pub fn delete_inbox(&self, address: &str) {
        if self.inboxes.remove(address).is_some() {
            self.total_inboxes.fetch_sub(1, Ordering::SeqCst);

            if !self.inboxes.contains_key(address) {
                if let Some((_, msgs)) = self.messages.remove(address) {
                    self.active_messages.fetch_sub(msgs.len(), Ordering::SeqCst);
                }
            }
        }
    }

    pub fn clear_inbox(&self, address: &str) {
        if let Some(mut msgs) = self.messages.get_mut(address) {
            let count = msgs.len();
            msgs.clear();
            self.active_messages.fetch_sub(count, Ordering::SeqCst);
        }
    }

    pub fn extend_inbox(&self, address: &str) {
        if let Some(mut inbox) = self.inboxes.get_mut(address) {
            inbox.expires_at = Utc::now() + chrono::Duration::hours(crate::get_inbox_ttl_hours());
        }
    }

    pub fn cleanup(&self) {
        let now = Utc::now();
        
        let expired_addresses: Vec<String> = self.inboxes.iter()
            .filter(|r| r.value().expires_at < now)
            .map(|r| r.key().clone())
            .collect();

        for address in expired_addresses {
            if let Some((_, _inbox)) = self.inboxes.remove_if(&address, |_, i| i.expires_at < now) {
                self.total_inboxes.fetch_sub(1, Ordering::SeqCst);
                
                if !self.inboxes.contains_key(&address) {
                    if let Some((_, msgs)) = self.messages.remove(&address) {
                        self.active_messages.fetch_sub(msgs.len(), Ordering::SeqCst);
                    }
                }
            }
        }
    }
}

#[cfg(test)]

mod tests {

    use super::*;



    fn test_domains() -> Vec<String> {

        crate::DOMAINS.iter().map(|s| s.to_string()).collect()

    }



    #[test]

    fn test_create_inbox_bug() {

        let state = AppState::new(100, test_domains());

        let address = format!("test@{}", crate::DOMAINS[0]);

        

        state.create_inbox(address.clone(), None).unwrap();

        

        let msg = crate::Message {

            id: "1".to_string(),

            inbox_address: address.clone(),

            sender: "sender@example.com".to_string(),

            subject: "Hello".to_string(),
            body: Arc::new("World".to_string()),
            body_html: None,
            raw: Arc::new("Raw content".to_string()),
            attachments: Vec::new(),
            received_at: Utc::now(),

        };

        

        state.add_message(msg);

        assert_eq!(state.get_messages(&address).len(), 1);

        

        assert!(state.create_inbox(address.clone()).is_err(), "Should not be able to re-create a claimed inbox");

    }



    #[test]

    fn test_valid_address() {

        let domains = test_domains();

        let state = AppState::new(100, domains);

        let ok_domain = crate::DOMAINS[0];

        assert!(state.is_valid_address(&format!("test@{}", ok_domain)));

        assert!(state.is_valid_address(&format!("test@{}", ok_domain.to_uppercase())));

        assert!(!state.is_valid_address("test@invalid.com"));

        assert!(!state.is_valid_address("testexample.com"));

    }



    #[test]

    fn test_unclaimed_ttl() {

        let state = AppState::new(100, test_domains());

        let address = format!("ghost@{}", crate::DOMAINS[0]);

        

        let inbox = state.ensure_inbox(address).unwrap();

        let diff = inbox.expires_at - inbox.created_at;

        assert!(diff.num_minutes() <= 10);

        

        let address2 = format!("user@{}", crate::DOMAINS[0]);

        let inbox2 = state.create_inbox(address2).unwrap();

        let diff2 = inbox2.expires_at - inbox2.created_at;

        assert!(diff2.num_hours() >= 1);

    }



    #[test]

    fn test_message_limit() {

        let state = AppState::new(100, test_domains());

        let address = format!("test@{}", crate::DOMAINS[0]);

        state.create_inbox(address.clone(), None).unwrap();

        

        for i in 0..60 {

            let msg = crate::Message {

                id: i.to_string(),

                inbox_address: address.clone(),

                sender: "sender@example.com".to_string(),

                subject: "Hello".to_string(),
                body: Arc::new("World".to_string()),
                body_html: None,
                raw: Arc::new("Raw content".to_string()),
                attachments: Vec::new(),
                received_at: Utc::now(),

            };

            state.add_message(msg);

        }

        

        assert_eq!(state.get_messages(&address).len(), 50);

        assert_eq!(state.get_messages(&address).last().unwrap().id, "59");

        assert_eq!(state.get_messages(&address).first().unwrap().id, "10");

        assert_eq!(state.active_messages.load(Ordering::Relaxed), 50);

    }

}
