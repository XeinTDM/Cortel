use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_navigate, use_query_map};
use leptos_meta::Title;
use chrono::Utc;
use crate::api::{get_messages, delete_message, delete_inbox, get_inbox_details, extend_inbox, get_config, clear_inbox};
use crate::components::toast::{ToastContext, ToastType};
use crate::components::qr::QrModal;
use crate::components::source::RawSourceModal;
use crate::components::history::get_history;
use cortel_core::Message;

#[component]
pub fn Inbox() -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();
    let navigate = use_navigate();
    let toast = expect_context::<ToastContext>();
    
    let address = move || params.get().get("address").unwrap_or_default();
    let token = move || query.get().get("token").or_else(|| crate::components::history::get_token_for_address(&address())).unwrap_or_default();
    
    let (show_qr, set_show_qr) = signal(false);
    let (show_switcher, set_show_switch) = signal(false);
    let (refresh_trigger, set_refresh_trigger) = signal(0);
    let (now, _set_now) = signal(Utc::now());

    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        use std::time::Duration;
        use leptos::leptos_dom::helpers::set_interval_with_handle;
        if let Ok(handle) = set_interval_with_handle(move || {
            _set_now.set(Utc::now());
        }, Duration::from_secs(1)) {
            on_cleanup(move || handle.clear());
        }
    });

    let config_res = Resource::new(|| (), |_| async { get_config().await });
    let messages = Resource::new(
        move || (address(), token(), refresh_trigger.get()),
        |(addr, tkn, _)| async move { get_messages(addr, tkn).await }
    );

    let inbox_details = Resource::new(
        move || (address(), token(), refresh_trigger.get()),
        |(addr, tkn, _)| async move { get_inbox_details(addr, tkn).await }
    );

    let delete_inbox_action = Action::new(move |(addr, tkn): &(String, String)| {
        let addr = addr.clone();
        let tkn = tkn.clone();
        let navigate = navigate.clone();
        let toast = toast.clone();
        async move {
            let _ = delete_inbox(addr, tkn).await;
            toast.add.run(("Inbox destroyed successfully.".to_string(), ToastType::Info));
            navigate("/", Default::default());
        }
    });

    let clear_action = Action::new(move |(addr, tkn): &(String, String)| {
        let addr = addr.clone();
        let tkn = tkn.clone();
        let toast = toast.clone();
        async move {
            let _ = clear_inbox(addr, tkn).await;
            toast.add.run(("Inbox cleared.".to_string(), ToastType::Info));
            set_refresh_trigger.update(|n| *n += 1);
        }
    });

    let extend_action = Action::new(move |(addr, tkn): &(String, String)| {
        let addr = addr.clone();
        let tkn = tkn.clone();
        let toast = toast.clone();
        async move {
            let _ = extend_inbox(addr, tkn).await;
            toast.add.run(("Expiration extended by 1 hour!".to_string(), ToastType::Success));
            set_refresh_trigger.update(|n| *n += 1);
        }
    });

    let copy_to_clipboard = move |_| {
        #[cfg(feature = "hydrate")]
        {
            use wasm_bindgen_futures::spawn_local;
            let addr = address();
            let toast = toast.clone();
            spawn_local(async move {
                if let Some(window) = web_sys::window() {
                    let navigator = window.navigator();
                    let clipboard = navigator.clipboard();
                    let _ = clipboard.write_text(&addr);
                    toast.add.run(("Email address copied to clipboard!".to_string(), ToastType::Success));
                }
            });
        }
    };

    let copy_link = move |_| {
        #[cfg(feature = "hydrate")]
        {
            use wasm_bindgen_futures::spawn_local;
            let toast = toast.clone();
            spawn_local(async move {
                if let Some(window) = web_sys::window() {
                    let location = window.location().href().unwrap_or_default();
                    let navigator = window.navigator();
                    let clipboard = navigator.clipboard();
                    let _ = clipboard.write_text(&location);
                    toast.add.run(("Recovery link copied!".to_string(), ToastType::Success));
                }
            });
        }
    };

    let time_left = move || {
        inbox_details.get().and_then(|r| r.ok()).flatten().map(|inbox| {
            let diff = inbox.expires_at - now.get();
            if diff.num_seconds() <= 0 { "Expired".to_string() }
            else if diff.num_minutes() > 0 { format!("{}m {}s", diff.num_minutes(), diff.num_seconds() % 60) }
            else { format!("{}s", diff.num_seconds()) }
        }).unwrap_or_else(|| "...".to_string())
    };

    let recovery_url = move || {
        #[cfg(feature = "hydrate")]
        {
            if let Some(window) = web_sys::window() {
                return window.location().href().unwrap_or_default();
            }
        }
        format!("/inbox/{}?token={}", address(), token())
    };

    view! {
        <Suspense fallback=move || view! { <Title text="Inbox" /> }>
            <Title text=move || {
                let base = messages.get().and_then(|r| r.ok()).map(|msgs| {
                    let count = msgs.len();
                    if count > 0 { format!("({}) Inbox", count) } else { "Inbox".to_string() }
                }).unwrap_or_else(|| "Inbox".to_string());
                
                config_res.get().and_then(|c| c.ok()).map(|c| format!("{} | {}", base, c.site_name)).unwrap_or(base)
            } />
        </Suspense>
        
        <QrModal 
            show=show_qr 
            on_close=Callback::new(move |_| set_show_qr.set(false))
            url=recovery_url()
        />

        <div class="min-h-screen flex flex-col bg-[#fdfdfd] dark:bg-black transition-colors duration-300">
            <nav class="bg-white/80 dark:bg-black/80 backdrop-blur-md shadow-sm border-b border-gray-100 dark:border-gray-800 sticky top-0 z-40">
                <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
                    <div class="flex justify-between items-center h-20">
                        <div class="flex items-center gap-4">
                             <a href="/" class="flex items-center gap-3 group decoration-0">
                                <div class="h-10 w-10 bg-brand rounded-xl flex items-center justify-center shadow-lg group-hover:scale-105 transition-transform">
                                    <svg class="h-6 w-6 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 8l7.89 5.26a2 2 0 002.22 0L21 8M5 19h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
                                    </svg>
                                </div>
                                <span class="text-2xl font-black text-gray-900 dark:text-white hidden sm:inline">
                                    {move || config_res.get().and_then(|c| c.ok()).map(|c| c.site_name).unwrap_or_else(|| "Cortel".to_string())}
                                </span>
                            </a>
                            
                            <div class="relative">
                                <button 
                                    class="flex items-center gap-2 px-3 py-1.5 rounded-xl bg-gray-50 dark:bg-gray-900 border border-gray-100 dark:border-gray-800 text-xs font-bold text-gray-500 hover:text-brand transition-all"
                                    on:click=move |_| set_show_switch.update(|v| *v = !*v)
                                >
                                    "Switch Inbox"
                                    <svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
                                    </svg>
                                </button>
                                
                                <Show when=move || show_switcher.get()>
                                    <div class="absolute left-0 mt-2 w-64 bg-white dark:bg-gray-900 rounded-2xl shadow-2xl border border-gray-100 dark:border-gray-800 py-2 animate-in fade-in zoom-in duration-200 z-50">
                                        <div class="px-4 py-2 border-b border-gray-50 dark:border-gray-800 mb-2">
                                            <span class="text-[10px] font-black text-gray-400 uppercase tracking-widest">"Active Sessions"</span>
                                        </div>
                                        {move || get_history().into_iter().map(|entry| {
                                            let addr = entry.address.clone();
                                            let addr_label = addr.clone();
                                            view! {
                                                <a 
                                                    href=format!("/inbox/{}", addr)
                                                    class="flex items-center px-4 py-2 hover:bg-gray-50 dark:hover:bg-gray-800 group decoration-0"
                                                    on:click=move |_| set_show_switch.set(false)
                                                >
                                                    <div class="flex flex-col overflow-hidden">
                                                        <span class="text-sm font-bold text-gray-700 dark:text-gray-300 truncate">{addr_label}</span>
                                                    </div>
                                                </a>
                                            }
                                        }).collect_view()}
                                        <div class="mt-2 pt-2 border-t border-gray-50 dark:border-gray-800">
                                            <a href="/" class="flex items-center px-4 py-2 text-brand text-xs font-bold hover:bg-brand/10 transition-all decoration-0">
                                                "+ New Inbox"
                                            </a>
                                        </div>
                                    </div>
                                </Show>
                            </div>
                        </div>

                        <div class="hidden md:flex items-center gap-4 bg-gray-50 dark:bg-gray-900 border border-gray-100 dark:border-gray-800 p-1.5 rounded-2xl shadow-inner">
                            <div class="flex flex-col px-3 py-1">
                                <span class="text-[10px] uppercase tracking-wider font-bold text-gray-400">"Your Address"</span>
                                <code class="text-sm font-bold text-gray-900 dark:text-gray-100 truncate max-w-[120px] sm:max-w-[200px]">{address}</code>
                            </div>
                            <div class="flex gap-1 pr-1">
                                <button class="p-2.5 rounded-xl text-brand bg-white dark:bg-gray-800 border border-gray-100 dark:border-gray-800 shadow-sm hover:shadow-md hover:bg-brand/10 transition-all" on:click=copy_to_clipboard title="Copy email address">
                                    <svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 5H6a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2v-1M8 5a2 2 0 002 2h2a2 2 0 002-2M8 5a2 2 0 002 2h2a2 2 0 002-2m-1 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" /></svg>
                                </button>
                                <button class="p-2.5 rounded-xl text-gray-600 dark:text-gray-400 bg-white dark:bg-gray-800 border border-gray-100 dark:border-gray-800 shadow-sm hover:bg-gray-50 dark:hover:bg-gray-700 transition-all" on:click=move |_| set_show_qr.set(true) title="Show QR Code">
                                    <svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v1m6 11h2m-6 0h-2v4h2v-4zM6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" /></svg>
                                </button>
                                <button class="p-2.5 rounded-xl text-gray-600 dark:text-gray-400 bg-white dark:bg-gray-800 border border-gray-100 dark:border-gray-800 shadow-sm hover:bg-gray-50 dark:hover:bg-gray-700 transition-all" on:click=copy_link title="Copy Recovery Link">
                                    <svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.828a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1" /></svg>
                                </button>
                            </div>
                        </div>

                        <div class="flex items-center gap-3">
                            <div class="hidden lg:flex flex-col items-end">
                                <span class="text-[10px] uppercase tracking-wider font-bold text-gray-400">"Expires In"</span>
                                <Suspense fallback=|| view! { <span class="text-sm font-bold text-orange-600">"..."</span> }>
                                    <span class="text-sm font-bold text-orange-600">{time_left}</span>
                                </Suspense>
                            </div>
                            <button 
                                class="flex items-center gap-2 px-4 py-2 rounded-xl bg-orange-50 dark:bg-orange-900/20 text-orange-600 border border-orange-100 dark:border-orange-900/50 text-xs font-bold hover:bg-orange-100 transition-all"
                                on:click=move |_| { extend_action.dispatch((address(), token())); }
                            >
                                <svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
                                </svg>
                                "Renew"
                            </button>
                            <button class="p-3 text-red-500 bg-red-50 dark:bg-red-900/20 hover:bg-red-100 dark:hover:bg-red-900/40 border border-red-100 dark:border-red-900/50 rounded-xl transition-colors shadow-sm" title="Destroy Inbox" on:click=move |_| { delete_inbox_action.dispatch((address(), token())); }>
                                <svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" /></svg>
                            </button>
                        </div>
                    </div>
                </div>
            </nav>

            <main class="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 lg:px-8 py-10">
                <Suspense fallback=|| view! { <div class="flex flex-col items-center justify-center h-96 bg-white dark:bg-gray-900 rounded-3xl border border-gray-100 dark:border-gray-800 animate-pulse"><div class="h-12 w-12 border-4 border-brand border-t-transparent rounded-full animate-spin mb-6"></div><p class="text-lg font-bold text-gray-400">"Connecting..."</p></div> }>
                    {move || {
                        messages.get().map(|data| {
                            match data {
                                Ok(msgs) => {
                                    let clear_action = clear_action.clone();
                                    let addr = address().clone();
                                    let tkn = token().clone();
                                    view! { <MessageList messages=msgs token=token() on_delete=move || { set_refresh_trigger.update(|n| *n += 1); } on_clear=move || { clear_action.dispatch((addr.clone(), tkn.clone())); } /> }.into_any()
                                },
                                Err(e) => {
                                    toast.add.run((format!("Connection error: {}", e), ToastType::Error));
                                    view! { <div class="bg-red-50 dark:bg-red-900/20 border border-red-100 dark:border-red-900/50 rounded-2xl p-8 text-center max-w-md mx-auto"><h3 class="text-lg font-bold text-red-900 dark:text-red-400 mb-2">"Sync Error"</h3><button class="px-6 py-2 bg-red-600 text-white rounded-xl font-bold" on:click=move |_| set_refresh_trigger.update(|n| *n += 1)>"Retry"</button></div> }.into_any()
                                },
                            }
                        })
                    }}
                </Suspense>
            </main>
        </div>
    }
}

#[component]
fn MessageList<F, C>(messages: Vec<Message>, token: String, on_delete: F, on_clear: C) -> impl IntoView 
where F: Fn() + Clone + Send + Sync + 'static,
      C: Fn() + Clone + Send + Sync + 'static
{
    if messages.is_empty() {
        return view! { 
            <div class="flex flex-col items-center justify-center h-[500px] bg-white dark:bg-gray-900 rounded-3xl border-2 border-dashed border-gray-100 dark:border-gray-800 p-12 text-center animate-in fade-in zoom-in duration-500">
                <div class="relative mb-8">
                    <div class="absolute -inset-4 bg-brand/10 rounded-full animate-ping opacity-25"></div>
                    <div class="relative h-20 w-20 bg-brand/20 rounded-3xl flex items-center justify-center text-brand">
                        <svg class="h-10 w-10" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4" /></svg>
                    </div>
                </div>
                <h3 class="text-2xl font-black text-gray-900 dark:text-white mb-3">"Awaiting Arrivals"</h3>
                <div class="mt-10 flex items-center gap-3 text-xs font-bold text-gray-400 dark:text-gray-500 uppercase tracking-widest bg-gray-50 dark:bg-gray-800 px-6 py-2 rounded-full border border-gray-100 dark:border-gray-700">
                    <span class="flex h-2 w-2 relative"><span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-brand/40 opacity-75"></span><span class="relative inline-flex rounded-full h-2 w-2 bg-brand"></span></span>"Live Active"
                </div>
            </div> 
        }.into_any();
    }

    view! {
        <div class="space-y-8 animate-in fade-in slide-in-from-bottom-4 duration-500">
            <div class="flex items-center justify-between px-2">
                <div class="flex items-center gap-3">
                    <h2 class="text-2xl font-black text-gray-900 dark:text-white">"Inbox"</h2>
                    <span class="h-6 w-px bg-gray-200 dark:bg-gray-800"></span>
                    <span class="text-sm font-bold text-gray-500 dark:text-gray-400">{format!("{} Total Messages", messages.len())}</span>
                </div>
                <button 
                    class="px-4 py-2 rounded-xl text-xs font-bold text-gray-500 hover:text-red-500 hover:bg-red-50 dark:hover:bg-red-900/20 transition-all border border-gray-100 dark:border-gray-800"
                    on:click=move |_| on_clear()
                >
                    "Clear All"
                </button>
            </div>
            <ul class="space-y-5">
                {messages.into_iter().rev().map(|msg| {
                    let token = token.clone();
                    view! { <MessageItem msg=msg token=token on_delete=on_delete.clone()/> }
                }).collect_view()}
            </ul>
        </div>
    }.into_any()
}

#[component]
fn MessageItem<F>(msg: Message, token: String, on_delete: F) -> impl IntoView 
where F: Fn() + Clone + Send + Sync + 'static
{
    let (is_expanded, set_expanded) = signal(false);
    let (show_source, set_show_source) = signal(false);
    let (view_mode, set_view_mode) = signal("html");
    let toast = expect_context::<ToastContext>();

    let toggle = move |_| set_expanded.update(|n| *n = !*n);
    let has_html = msg.body_html.is_some();
    if !has_html { set_view_mode.set("text"); }

    let delete_action = Action::new(move |(addr, tkn, id): &(String, String, String)| {
        let addr = addr.clone();
        let tkn = tkn.clone();
        let id = id.clone();
        let on_delete = on_delete.clone();
        let toast = toast.clone();
        async move {
            let _ = delete_message(addr, tkn, id).await;
            toast.add.run(("Message deleted.".to_string(), ToastType::Info));
            on_delete();
        }
    });

    let _msg_clone = msg.clone();
    let download_eml = move |ev: leptos::ev::MouseEvent| {
        ev.stop_propagation();
        #[cfg(feature = "hydrate")]
        {
            use web_sys::{Blob, Url, HtmlAnchorElement};
            use wasm_bindgen::JsCast;
            let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(&*_msg_clone.raw));
            let properties = web_sys::BlobPropertyBag::new();
            let _ = properties.set_type("message/rfc822");
            let blob = Blob::new_with_str_sequence_and_options(&parts, &properties).unwrap();
            let url = Url::create_object_url_with_blob(&blob).unwrap();
            if let Some(window) = web_sys::window() {
                if let Some(document) = window.document() {
                    if let Ok(Some(link_el)) = document.create_element("a").map(|e| e.dyn_into::<HtmlAnchorElement>().ok()) {
                        let _ = link_el.set_attribute("href", &url);
                        let _ = link_el.set_attribute("download", &format!("{}.eml", _msg_clone.subject.replace(" ", "_")));
                        link_el.click();
                        Url::revoke_object_url(&url).unwrap();
                    }
                }
            }
        }
    };

    let token_for_html = token.clone();
    let token_for_delete = token;

    view! {
        <li class="bg-white dark:bg-gray-900 border border-gray-100 dark:border-gray-800 shadow-sm overflow-hidden rounded-3xl hover:shadow-xl hover:border-brand/50 transition-all duration-300 group" class:ring-2=move || is_expanded.get() class:ring-brand=move || is_expanded.get() class:ring-opacity-20=move || is_expanded.get()>
            <div class="px-8 py-6 cursor-pointer" on:click=toggle>
                <div class="flex items-center justify-between mb-4">
                    <div class="flex items-center">
                        <div class="h-12 w-12 rounded-2xl bg-brand flex items-center justify-center text-white font-black text-lg shadow-lg group-hover:rotate-6 transition-transform">
                            {msg.sender.chars().next().unwrap_or('?').to_uppercase().collect::<String>()}
                        </div>
                        <div class="ml-5">
                            <p class="text-sm font-black text-gray-900 dark:text-gray-100 group-hover:text-brand transition-colors uppercase tracking-tight">{msg.sender}</p>
                            <p class="text-xs font-bold text-gray-400 dark:text-gray-500 mt-0.5">{move || if is_expanded.get() { "Direct Delivery" } else { "Click to reveal contents" }}</p>
                        </div>
                    </div>
                    <div class="flex flex-col items-end">
                        <span class="text-xs font-black text-brand bg-brand/10 px-3 py-1.5 rounded-full border border-brand/20 shadow-sm">{msg.received_at.format("%H:%M").to_string()}</span>
                        <div class="mt-3 text-gray-300 dark:text-gray-700 group-hover:text-brand transition-colors">
                            <svg class="h-6 w-6 transform transition-transform duration-300" class:rotate-180=move || is_expanded.get() fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" /></svg>
                        </div>
                    </div>
                </div>
                <div class="border-t border-gray-50 dark:border-gray-800 pt-4"><h4 class="text-lg font-bold text-gray-900 dark:text-white leading-tight">{msg.subject}</h4></div>
            </div>
            <div class="px-8 pb-8 transition-all duration-500 ease-in-out" class:hidden=move || !is_expanded.get() class:animate-in=move || is_expanded.get() class:slide-in-from-top-4=move || is_expanded.get() class:fade-in=move || is_expanded.get()>
                <div class="flex flex-wrap justify-between items-center gap-4 mb-6 pt-4 border-t border-gray-50 dark:border-gray-800">
                    <div class="flex space-x-1 p-1 bg-gray-50 dark:bg-gray-800 rounded-xl border border-gray-100 dark:border-gray-700">
                        {move || if has_html { {
                            let _ = token_for_html.clone();
                            view! {
                            <button class="px-4 py-1.5 rounded-lg text-xs font-bold transition-all" class:bg-white=move || view_mode.get() == "html" class:dark:bg-gray-700=move || view_mode.get() == "html" class:text-brand=move || view_mode.get() == "html" class:text-gray-400=move || view_mode.get() != "html" on:click=move |e| { e.stop_propagation(); set_view_mode.set("html"); }>"Rich View"</button>
                            <button class="px-4 py-1.5 rounded-lg text-xs font-bold transition-all" class:bg-white=move || view_mode.get() == "text" class:dark:bg-gray-700=move || view_mode.get() == "text" class:text-brand=move || view_mode.get() == "text" class:text-gray-400=move || view_mode.get() != "text" on:click=move |e| { e.stop_propagation(); set_view_mode.set("text"); }>"Plain Text"</button>
                        }.into_any() } } else { view! { <div class="px-4 py-1.5 text-xs font-bold text-gray-400">"Text Only"</div> }.into_any() }}
                    </div>
                    <div class="flex items-center gap-2">
                         <button class="flex items-center gap-2 px-4 py-2 rounded-xl border border-gray-200 dark:border-gray-700 text-xs font-bold text-gray-600 dark:text-gray-400 hover:bg-gray-50 dark:hover:bg-gray-800 transition-colors shadow-sm" on:click=move |e| { e.stop_propagation(); set_show_source.set(true); }><svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 20l4-16m4 4l4 4-4 4M6 16l-4-4 4-4" /></svg><span>"View Source"</span></button>
                         <button class="flex items-center gap-2 px-4 py-2 rounded-xl border border-gray-200 dark:border-gray-700 text-xs font-bold text-gray-600 dark:text-gray-400 hover:bg-gray-50 dark:hover:bg-gray-800 transition-colors shadow-sm" on:click=download_eml><svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" /></svg><span>"Download"</span></button>
                         <button class="flex items-center gap-2 px-4 py-2 rounded-xl bg-red-50 dark:bg-red-900/20 border border-red-100 dark:border-red-900/50 text-xs font-bold text-red-600 dark:text-red-400 hover:bg-red-100 dark:hover:bg-red-900/40 transition-colors shadow-sm" on:click=move |e| { e.stop_propagation(); delete_action.dispatch((msg.inbox_address.clone(), token_for_delete.clone(), msg.id.clone())); }><svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" /></svg><span>"Delete"</span></button>
                    </div>
                </div>
                <RawSourceModal show=show_source on_close=Callback::new(move |_| set_show_source.set(false)) raw=(*msg.raw).clone() />
                <div class="rounded-2xl border border-gray-100 dark:border-gray-800 overflow-hidden shadow-inner bg-gray-50 dark:black">
                    {move || if view_mode.get() == "html" && has_html { view! { <iframe srcdoc=(*msg.body_html.clone().unwrap()).clone() sandbox="" class="w-full h-[500px] border-none bg-white"></iframe> }.into_any() }
                    else { view! { <div class="p-8 text-sm text-gray-700 dark:text-gray-300 whitespace-pre-wrap font-medium leading-relaxed bg-white dark:bg-gray-900 h-[500px] overflow-auto"><LinkifiedText text=(*msg.body).clone() /></div> }.into_any() }}
                </div>
                <AttachmentList attachments=msg.attachments.clone() />
            </div>
        </li>
    }
}

#[component]
fn AttachmentList(attachments: Vec<cortel_core::Attachment>) -> impl IntoView {
    if attachments.is_empty() { return view! { }.into_any(); }

    view! {
        <div class="mt-6 pt-6 border-t border-gray-100 dark:border-gray-800">
            <p class="text-[10px] font-black text-gray-400 dark:text-gray-500 uppercase tracking-widest mb-4">"Attachments"</p>
            <div class="flex flex-wrap gap-3">
                {attachments.into_iter().map(|att| {
                    let att_name = att.name.clone();
                    let att_size = att.data.len();
                    let download = move |ev: leptos::ev::MouseEvent| {
                        ev.stop_propagation();
                        #[cfg(feature = "hydrate")]
                        {
                            let att_clone = att.clone();
                            use web_sys::{Blob, Url, HtmlAnchorElement};
                            use wasm_bindgen::JsCast;
                            
                            let uint8_array = unsafe { js_sys::Uint8Array::view(&att_clone.data) };
                            let parts = js_sys::Array::of1(&uint8_array);
                            
                            let properties = web_sys::BlobPropertyBag::new();
                            properties.set_type(&att_clone.content_type);
                            
                            let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &properties).unwrap();
                            let url = Url::create_object_url_with_blob(&blob).unwrap();
                            
                            if let Some(window) = web_sys::window() {
                                if let Some(document) = window.document() {
                                    if let Ok(Some(link_el)) = document.create_element("a").map(|e| e.dyn_into::<HtmlAnchorElement>().ok()) {
                                        let _ = link_el.set_attribute("href", &url);
                                        let _ = link_el.set_attribute("download", &att_clone.name);
                                        link_el.click();
                                        Url::revoke_object_url(&url).unwrap();
                                    }
                                }
                            }
                        }
                    };

                    view! {
                        <button 
                            class="flex items-center gap-3 px-4 py-2.5 rounded-2xl bg-gray-50 dark:bg-gray-800/50 border border-gray-100 dark:border-gray-700 text-xs font-bold text-gray-700 dark:text-gray-300 hover:bg-brand/10 hover:border-brand/40 transition-all shadow-sm group/att"
                            on:click=download
                        >
                            <div class="p-1.5 rounded-lg bg-white dark:bg-gray-700 text-brand group-hover/att:scale-110 transition-transform">
                                <svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13" />
                                </svg>
                            </div>
                            <div class="flex flex-col items-start">
                                <span class="truncate max-w-[150px]">{att_name}</span>
                                <span class="text-[10px] text-gray-400 font-medium">
                                    {format!("{:.1} KB", att_size as f32 / 1024.0)}
                                </span>
                            </div>
                        </button>
                    }
                }).collect_view()}
            </div>
        </div>
    }.into_any()
}

#[component]
fn LinkifiedText(text: String) -> impl IntoView {
    view! {
        {text.lines().map(|line| {
            view! {
                <div class="min-h-[1.5em]">
                    {line.split_whitespace().map(|word| {
                        let clean_word = word.trim_matches(|c: char| c.is_ascii_punctuation() && c != '/' && c != '?' && c != '=' && c != '&' && c != '#');
                        if clean_word.starts_with("http://") || clean_word.starts_with("https://") { 
                            let (prefix, rest) = word.split_at(word.find(clean_word).unwrap_or(0));
                            let (url, suffix) = rest.split_at(clean_word.len());
                            
                            view! { 
                                <span>{prefix.to_string()}</span>
                                <a href=url.to_string() target="_blank" rel="noopener noreferrer" class="text-brand font-bold hover:underline break-all" on:click=|e| e.stop_propagation()>{url.to_string()}</a>
                                <span>{suffix.to_string()} </span>
                            }.into_any() 
                        }
                        else { view! { <span>{word.to_string()} " "</span> }.into_any() }
                    }).collect_view()}
                </div>
            }
        }).collect_view()}
    }
}
