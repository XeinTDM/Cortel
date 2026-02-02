use leptos::prelude::*;

#[component]
pub fn RawSourceModal(
    show: ReadSignal<bool>,
    on_close: Callback<()>,
    raw: String
) -> impl IntoView {
    #[cfg(feature = "hydrate")]
    let raw_for_copy = StoredValue::new_local(raw.clone());
    let raw_for_view = raw.clone();
    
    let copy_source = move |_| {
        #[cfg(feature = "hydrate")]
        {
            let raw_for_copy = raw_for_copy.get_value();
            if let Some(window) = web_sys::window() {
                let navigator = window.navigator();
                let clipboard = navigator.clipboard();
                let _ = clipboard.write_text(&raw_for_copy);
            }
        }
    };

    view! {
        <Show when=move || show.get()>
            <div class="fixed inset-0 z-50 overflow-y-auto" aria-labelledby="modal-title" role="dialog" aria-modal="true">
                <div class="flex items-end justify-center min-h-screen pt-4 px-4 pb-20 text-center sm:block sm:p-0">
                    <div 
                        class="fixed inset-0 bg-gray-500/75 dark:bg-black/80 transition-opacity backdrop-blur-sm" 
                        aria-hidden="true"
                        on:click=move |_| on_close.run(())
                    ></div>

                    <span class="hidden sm:inline-block sm:align-middle sm:h-screen" aria-hidden="true">"&#8203;"</span>

                    <div class="inline-block align-bottom bg-white dark:bg-gray-900 rounded-3xl text-left overflow-hidden shadow-xl transform transition-all sm:my-8 sm:align-middle sm:max-w-4xl sm:w-full border border-gray-100 dark:border-gray-800">
                        <div class="px-6 py-4 border-b border-gray-50 dark:border-gray-800 flex justify-between items-center bg-gray-50/50 dark:bg-gray-800/50">
                            <h3 class="text-lg font-black text-gray-900 dark:text-white" id="modal-title">
                                "Raw Message Source"
                            </h3>
                            <div class="flex gap-2">
                                <button 
                                    class="p-2 rounded-xl text-gray-500 hover:bg-gray-100 dark:hover:bg-gray-700 transition-colors"
                                    on:click=copy_source
                                    title="Copy to clipboard"
                                >
                                    <svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 5H6a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2v-1M8 5a2 2 0 002 2h2a2 2 0 002-2M8 5a2 2 0 002 2h2a2 2 0 002-2m-1 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                                    </svg>
                                </button>
                                <button 
                                    class="p-2 rounded-xl text-gray-500 hover:bg-red-50 hover:text-red-500 dark:hover:bg-red-900/20 transition-colors"
                                    on:click=move |_| on_close.run(())
                                >
                                    <svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
                                    </svg>
                                </button>
                            </div>
                        </div>
                        <div class="p-6">
                            <div class="bg-gray-900 rounded-2xl p-6 overflow-auto max-h-[60vh] border border-gray-800 shadow-inner">
                                <pre class="text-xs font-mono text-gray-300 leading-relaxed break-all whitespace-pre-wrap">
                                    {raw_for_view.clone()}
                                </pre>
                            </div>
                            <div class="mt-6 flex justify-end">
                                <button 
                                    type="button" 
                                    class="px-6 py-2.5 bg-blue-600 text-white rounded-xl font-bold hover:bg-blue-700 transition-all shadow-lg shadow-blue-500/20"
                                    on:click=move |_| on_close.run(())
                                >
                                    "Close View"
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </Show>
    }
}
