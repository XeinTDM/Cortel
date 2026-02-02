use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn Privacy() -> impl IntoView {
    let config_res = Resource::new(|| (), |_| async { crate::api::get_config().await });

    view! {
        <Suspense fallback=|| view! { <Title text="Privacy Policy" /> }>
            <Title text=move || config_res.get().and_then(|c| c.ok()).map(|c| format!("Privacy Policy - {}", c.site_name)).unwrap_or_else(|| "Privacy Policy".to_string()) />
        </Suspense>

        <div class="min-h-screen bg-[#fdfdfd] dark:bg-black py-20 px-4 transition-colors duration-300">
            <div class="max-w-3xl mx-auto space-y-12">
                <div class="space-y-4">
                    <a href="/" class="inline-flex items-center gap-2 text-xs font-black uppercase tracking-widest text-brand hover:gap-3 transition-all">
                        <svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 19l-7-7m0 0l7-7m-7 7h18" /></svg>
                        "Back to Home"
                    </a>
                    <h1 class="text-5xl font-black text-gray-900 dark:text-white tracking-tight">"Privacy Policy"</h1>
                    <p class="text-sm font-bold text-gray-400 uppercase tracking-widest">"Minimal Data Retention Policy"</p>
                </div>

                <div class="prose prose-brand dark:prose-invert max-w-none space-y-8">
                    <section class="space-y-4">
                        <h2 class="text-2xl font-black text-gray-900 dark:text-white">"1. Data Collection"</h2>
                        <p class="text-gray-600 dark:text-gray-400 leading-relaxed font-medium">
                            {move || config_res.get().and_then(|c| c.ok()).map(|c| c.site_name).unwrap_or_else(|| "This service".to_string())}
                            " is designed with privacy as its primary objective. We do not require registration, personal details, or identifiers. Our system is built on the principle of minimal data retention."
                        </p>
                    </section>

                    <section class="space-y-4">
                        <h2 class="text-2xl font-black text-gray-900 dark:text-white">"2. Message Retention"</h2>
                        <p class="text-gray-600 dark:text-gray-400 leading-relaxed font-medium">
                            "Emails received are stored temporarily in memory. Inboxes and their contents are automatically deleted after "
                            {move || config_res.get().and_then(|c| c.ok()).map(|c| {
                                if c.inbox_ttl_hours == 1 { "60 minutes".to_string() }
                                else { format!("{} hours", c.inbox_ttl_hours) }
                            }).unwrap_or_else(|| "a short period".to_string())}
                            " of inactivity. Once an inbox expires, all associated data is purged and cannot be recovered."
                        </p>
                    </section>

                    <section class="space-y-4">
                        <h2 class="text-2xl font-black text-gray-900 dark:text-white">"3. Cookies and Tracking"</h2>
                        <p class="text-gray-600 dark:text-gray-400 leading-relaxed font-medium">
                            "We use local storage only to remember your active inbox sessions and theme preferences on your device. We do not use tracking cookies, analytics scripts, or third-party marketing pixels."
                        </p>
                    </section>

                    <section class="space-y-4">
                        <h2 class="text-2xl font-black text-gray-900 dark:text-white">"4. Security"</h2>
                        <p class="text-gray-600 dark:text-gray-400 leading-relaxed font-medium">
                            "Incoming messages are sanitized to prevent XSS attacks. While we provide a secure platform for temporary communication, we advise against using this service for sensitive personal data or permanent accounts."
                        </p>
                    </section>
                </div>
            </div>
        </div>
    }
}
