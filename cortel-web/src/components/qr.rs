use leptos::prelude::*;
use qrcode::QrCode;
use qrcode::render::svg;

#[component]
pub fn QrModal(
    show: ReadSignal<bool>,
    on_close: Callback<()>,
    url: String
) -> impl IntoView {
    let qr_svg = move || {
        let code = QrCode::new(url.as_bytes()).unwrap();
        code.render::<svg::Color>()
            .min_dimensions(200, 200)
            .dark_color(svg::Color("#000000"))
            .light_color(svg::Color("#ffffff"))
            .build()
    };

    view! {
        <Show when=move || show.get()>
            <div class="fixed inset-0 z-50 overflow-y-auto" aria-labelledby="modal-title" role="dialog" aria-modal="true">
                <div class="flex items-end justify-center min-h-screen pt-4 px-4 pb-20 text-center sm:block sm:p-0">
                    <div 
                        class="fixed inset-0 bg-gray-500 bg-opacity-75 transition-opacity" 
                        aria-hidden="true"
                        on:click=move |_| on_close.run(())
                    ></div>

                    <span class="hidden sm:inline-block sm:align-middle sm:h-screen" aria-hidden="true">"&#8203;"</span>

                    <div class="inline-block align-bottom bg-white rounded-lg px-4 pt-5 pb-4 text-left overflow-hidden shadow-xl transform transition-all sm:my-8 sm:align-middle sm:max-w-sm sm:w-full sm:p-6">
                        <div>
                            <div class="mx-auto flex items-center justify-center h-12 w-12 rounded-full bg-blue-100">
                                <svg class="h-6 w-6 text-blue-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v1m6 11h2m-6 0h-2v4h2v-4zM6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
                                </svg>
                            </div>
                            <div class="mt-3 text-center sm:mt-5">
                                <h3 class="text-lg leading-6 font-medium text-gray-900" id="modal-title">
                                    "Scan QR Code"
                                </h3>
                                <div class="mt-2">
                                    <p class="text-sm text-gray-500 mb-4">
                                        "Scan this code to open this inbox on another device."
                                    </p>
                                    <div class="flex justify-center bg-white p-4 rounded-lg border border-gray-200" inner_html=qr_svg()>
                                    </div>
                                </div>
                            </div>
                        </div>
                        <div class="mt-5 sm:mt-6">
                            <button 
                                type="button" 
                                class="inline-flex justify-center w-full rounded-md border border-transparent shadow-sm px-4 py-2 bg-blue-600 text-base font-medium text-white hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500 sm:text-sm"
                                on:click=move |_| on_close.run(())
                            >
                                "Close"
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </Show>
    }
}
