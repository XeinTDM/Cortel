use leptos::prelude::*;
use serde::{Deserialize, Serialize};
#[cfg(feature = "hydrate")]
use wasm_bindgen_futures::spawn_local;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEntry {
    pub address: String,
    pub token: String,
    pub timestamp: i64,
}

pub fn get_history() -> Vec<HistoryEntry> {
    #[cfg(feature = "hydrate")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(val)) = storage.get_item("cortel_history") {
                    return serde_json::from_str(&val).unwrap_or_default();
                }
            }
        }
    }
    vec![]
}

pub fn get_token_for_address(address: &str) -> Option<String> {
    get_history().into_iter().find(|e| e.address == address).map(|e| e.token)
}

pub fn add_to_history(_address: String, _token: String) {
    #[cfg(feature = "hydrate")]
    {
        let mut history = get_history();
        history.retain(|e| e.address != _address);
        history.insert(0, HistoryEntry {
            address: _address,
            token: _token,
            timestamp: chrono::Utc::now().timestamp(),
        });
        history.truncate(5);

        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(val) = serde_json::to_string(&history) {
                    let _ = storage.set_item("cortel_history", &val);
                }
            }
        }
    }
}

#[component]
pub fn RecentHistory() -> impl IntoView {
    let (is_mounted, _set_mounted) = signal(false);
    
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        _set_mounted.set(true);
    });

    view! {
        <Show when=move || is_mounted.get()>
            <HistoryList />
        </Show>
    }
}

#[component]
fn HistoryList() -> impl IntoView {
    let (history, _set_history) = signal(get_history());

    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        use crate::api::validate_history;
        let current_history = history.get();
        if current_history.is_empty() { return; }

        let entries = current_history.iter()
            .map(|e| (e.address.clone(), e.token.clone()))
            .collect();

        spawn_local(async move {
            if let Ok(valid_addresses) = validate_history(entries).await {
                let mut updated = get_history();
                let old_len = updated.len();
                updated.retain(|e| valid_addresses.contains(&e.address));
                
                if updated.len() != old_len {
                    if let Some(window) = web_sys::window() {
                        if let Ok(Some(storage)) = window.local_storage() {
                            let _ = storage.set_item("cortel_history", &serde_json::to_string(&updated).unwrap());
                        }
                    }
                    _set_history.set(updated);
                }
            }
        });
    });

    view! {
        <Show when=move || !history.get().is_empty()>
            <div class="mt-12 w-full max-w-md mx-auto animate-in fade-in slide-in-from-bottom-4 duration-1000 delay-500">
                <h3 class="text-xs font-black text-gray-400 uppercase tracking-widest mb-4 text-center">"Recently Used"</h3>
                <div class="space-y-2">
                    {move || history.get().into_iter().map(|entry| {
                        let addr = entry.address.clone();
                        let addr_label = addr.clone();
                        view! {
                            <a 
                                href=format!("/inbox/{}", addr)
                                class="flex items-center justify-between p-3 bg-white dark:bg-gray-900 border border-gray-100 dark:border-gray-800 rounded-xl hover:border-brand transition-all group decoration-0"
                            >
                                <div class="flex items-center gap-3">
                                    <div class="h-8 w-8 bg-gray-50 dark:bg-gray-800 rounded-lg flex items-center justify-center text-gray-400 group-hover:text-brand transition-colors">
                                        <svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
                                        </svg>
                                    </div>
                                    <span class="text-sm font-bold text-gray-600 dark:text-gray-400 truncate max-w-[200px]">{addr_label}</span>
                                </div>
                                <svg class="h-4 w-4 text-gray-300 group-hover:text-brand transform group-hover:translate-x-1 transition-all" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" />
                                </svg>
                            </a>
                        }
                    }).collect_view()}
                </div>
            </div>
        </Show>
    }
}