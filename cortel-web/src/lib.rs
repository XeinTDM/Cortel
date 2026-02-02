#![recursion_limit = "512"]
mod api;
mod components;

use components::{toast::*, home::*, inbox::*, privacy::*, terms::*};
use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, path};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let (is_dark, set_is_dark) = signal(false);

    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        if let Some(window) = web_sys::window() {
            let initial_dark = if let Some(storage) = window.local_storage().ok().flatten() {
                if let Some(val) = storage.get_item("cortel_theme").ok().flatten() {
                    val == "dark"
                } else {
                    window.match_media("(prefers-color-scheme: dark)").ok().flatten().map(|m| m.matches()).unwrap_or(false)
                }
            } else {
                false
            };
            set_is_dark.set(initial_dark);
        }
    });

    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                if let Some(html) = document.document_element() {
                    if is_dark.get() { let _ = html.class_list().add_1("dark"); }
                    else { let _ = html.class_list().remove_1("dark"); }
                }
            }
        }
    });

    let toggle_dark = move |_| {
        let new_val = !is_dark.get();
        set_is_dark.set(new_val);
        #[cfg(feature = "hydrate")]
        {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage.set_item("cortel_theme", if new_val { "dark" } else { "light" });
                }
            }
        }
    };

    view! {
        <ToastProvider>
            <div class="fixed top-4 right-4 z-[60] flex gap-2">
                 <button 
                    class="p-2 rounded-xl bg-white dark:bg-gray-900 border border-gray-100 dark:border-gray-800 shadow-lg text-gray-500 hover:text-brand transition-all"
                    on:click=toggle_dark
                    title="Toggle Dark Mode"
                >
                    {move || if is_dark.get() {
                        view! { <svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 3v1m0 16v1m9-9h-1M4 12H3m15.364-6.364l-.707.707M6.343 17.657l-.707.707M16.071 16.071l.707.707M7.929 7.929l.707.707M12 8a4 4 0 100 8 4 4 0 000-8z" /></svg> }.into_any()
                    } else {
                        view! { <svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20.354 15.354A9 9 0 018.646 3.646 9.003 9.003 0 0012 21a9.003 9.003 0 008.354-5.646z" /></svg> }.into_any()
                    }}
                </button>
            </div>

            <Router>
                <main class="min-h-full">
                    <Routes fallback=|| "Page not found.">
                        <Route path=path!("/") view=Home/>
                        <Route path=path!("/inbox/:address") view=Inbox/>
                        <Route path=path!("/privacy") view=Privacy/>
                        <Route path=path!("/terms") view=Terms/>
                    </Routes>
                </main>
            </Router>
        </ToastProvider>
    }
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}
