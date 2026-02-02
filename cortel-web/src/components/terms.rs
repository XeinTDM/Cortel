use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn Terms() -> impl IntoView {
    let config_res = Resource::new(|| (), |_| async { crate::api::get_config().await });

    view! {
        <Suspense fallback=|| view! { <Title text="Terms of Service" /> }>
            <Title text=move || config_res.get().and_then(|c| c.ok()).map(|c| format!("Terms of Service - {}", c.site_name)).unwrap_or_else(|| "Terms of Service".to_string()) />
        </Suspense>

        <div class="min-h-screen bg-[#fdfdfd] dark:bg-black py-20 px-4 transition-colors duration-300">
            <div class="max-w-3xl mx-auto space-y-12">
                <div class="space-y-4">
                    <a href="/" class="inline-flex items-center gap-2 text-xs font-black uppercase tracking-widest text-brand hover:gap-3 transition-all">
                        <svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 19l-7-7m0 0l7-7m-7 7h18" /></svg>
                        "Back to Home"
                    </a>
                    <h1 class="text-5xl font-black text-gray-900 dark:text-white tracking-tight">"Terms of Service"</h1>
                    <p class="text-sm font-bold text-gray-400 uppercase tracking-widest">"Service Agreement"</p>
                </div>

                <div class="prose prose-brand dark:prose-invert max-w-none space-y-8">
                    <section class="space-y-4">
                        <h2 class="text-2xl font-black text-gray-900 dark:text-white">"1. Acceptable Use"</h2>
                        <p class="text-gray-600 dark:text-gray-400 leading-relaxed font-medium">
                            {move || config_res.get().and_then(|c| c.ok()).map(|c| c.site_name).unwrap_or_else(|| "This service".to_string())}
                            " provides temporary email services for testing and privacy purposes. You agree not to use this service for illegal activities, spamming, or any purpose that violates the laws of your jurisdiction."
                        </p>
                    </section>

                    <section class="space-y-4">
                        <h2 class="text-2xl font-black text-gray-900 dark:text-white">"2. Service Availability"</h2>
                        <p class="text-gray-600 dark:text-gray-400 leading-relaxed font-medium">
                            "This service is provided 'as is' without any warranties. We reserve the right to limit or terminate access to the service at any time to maintain system stability or prevent abuse."
                        </p>
                    </section>

                    <section class="space-y-4">
                        <h2 class="text-2xl font-black text-gray-900 dark:text-white">"3. Limitation of Liability"</h2>
                        <p class="text-gray-600 dark:text-gray-400 leading-relaxed font-medium">
                            {move || config_res.get().and_then(|c| c.ok()).map(|c| c.site_name).unwrap_or_else(|| "This service".to_string())}
                            " shall not be liable for any data loss, service interruptions, or damages arising from the use or inability to use the service. All data is temporary and subject to automatic deletion."
                        </p>
                    </section>

                    <section class="space-y-4">
                        <h2 class="text-2xl font-black text-gray-900 dark:text-white">"4. Modifications"</h2>
                        <p class="text-gray-600 dark:text-gray-400 leading-relaxed font-medium">
                            "We may update these terms periodically. Continued use of the service after such changes constitutes acceptance of the new terms."
                        </p>
                    </section>
                </div>
            </div>
        </div>
    }
}
