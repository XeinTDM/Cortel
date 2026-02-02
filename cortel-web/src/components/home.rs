use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use leptos_meta::Title;
use wasm_bindgen_futures::spawn_local;
use crate::components::history::{add_to_history, RecentHistory};

use crate::components::toast::{ToastContext, ToastType};
use crate::api::{create_inbox, get_config, get_global_stats};

#[component]
pub fn Home() -> impl IntoView {
    let navigate = use_navigate();
    let toast = expect_context::<ToastContext>();
    let (custom_alias, set_custom_alias) = signal(String::new());
    let (selected_domain, set_selected_domain) = signal(String::new());
    let (show_domain_dropdown, set_show_domain_dropdown) = signal(false);
    let (site_name, set_site_name) = signal("Cortel".to_string());
    let (domains, set_domains) = signal(Vec::<String>::new());

    let config_res = Resource::new(|| (), |_| async { get_config().await });
    let stats_res = Resource::new(|| (), |_| async { get_global_stats().await });

    Effect::new(move |_| {
        if let Some(Ok(config)) = config_res.get() {
            set_site_name.set(config.site_name.clone());
            set_domains.set(config.domains.clone());
            if selected_domain.get().is_empty() && !config.domains.is_empty() {
                set_selected_domain.set(config.domains[0].clone());
            }
        }
    });

    let on_create_random = {
        let _navigate = navigate.clone();
        let _toast = toast.clone();
        move |_| {
            let domain = selected_domain.get();
            if domain.is_empty() { return; }
            
            #[cfg(feature = "hydrate")]
            {
                let navigate = _navigate.clone();
                let toast = _toast.clone();

                let first_names = ["james", "mary", "robert", "patricia", "john", "jennifer", "michael", "linda", "david", "elizabeth", "william", "barbara", "richard", "susan", "joseph", "jessica", "thomas", "sarah", "charles", "karen", "christopher", "nancy", "daniel", "lisa", "matthew", "betty", "anthony", "margaret", "mark", "sandra", "steven", "ashley", "paul", "dorothy", "andrew", "kimberly", "joshua", "emily", "kenneth", "donna", "kevin", "michelle", "brian", "carol", "george", "amanda", "edward", "melissa", "ronald", "deborah", "timothy", "stephanie", "jason", "rebecca", "jeffrey", "ryan", "laura", "jacob", "cynthia", "gary", "kathleen", "nicholas", "amy", "eric", "shirley", "jonathan", "angela", "stephen", "helen", "larry", "anna", "justin", "brenda", "scott", "amy", "brandon", "nicole", "frank", "pamela", "benjamin", "virginia", "gregory", "katherine", "samuel", "christine", "raymond", "debora", "patrick", "rachel", "alexander", "carolyn", "jack", "janet", "dennis", "maria", "jerry", "heather", "tyler", "helen"];
                let last_names = ["smith", "johnson", "williams", "brown", "jones", "garcia", "miller", "davis", "rodriguez", "martinez", "hernandez", "lopez", "gonzalez", "wilson", "anderson", "thomas", "taylor", "moore", "jackson", "martin", "lee", "perez", "thompson", "white", "harris", "sanchez", "clark", "ramirez", "lewis", "robinson", "walker", "young", "allen", "king", "wright", "scott", "torres", "nguyen", "hill", "flores", "green", "adams", "nelson", "baker", "hall", "rivera", "campbell", "mitchell", "carter", "roberts", "gomez", "phillips", "evans", "turner", "diaz", "parker", "cruz", "edwards", "collins", "reyes", "stewart", "morris", "morales", "murphy", "cook", "rogers", "gutierrez", "ortiz", "morgan", "cooper", "peterson", "bailey", "reed", "kelly", "howard", "ramos", "kim", "cox", "ward", "richardson", "watson", "brooks", "chavez", "wood", "james", "bennett", "gray", "mendoza", "ruiz", "hughes", "price", "alvarez", "castillo", "sanders", "patel", "myers", "long", "ross", "foster", "jimenez"];
                let adjectives = ["swift", "neon", "cool", "smart", "bold", "wild", "vivid", "epic", "grand", "blue", "dark", "gold", "silver", "crisp"];
                let nouns = ["panda", "tiger", "eagle", "fox", "wolf", "bear", "pixel", "wave", "cloud", "storm", "spark", "pulse", "echo", "star", "leaf", "river", "mountain", "forest", "ocean", "sky"];

                let mut bytes = [0u8; 8];
                let _ = web_sys::window().unwrap().crypto().unwrap().get_random_values_with_u8_array(&mut bytes);
                
                let weight = bytes[0] % 100;
                let first = first_names[bytes[1] as usize % first_names.len()];
                let last = last_names[bytes[2] as usize % last_names.len()];
                let num = bytes[3] % 100;
                let year = 1975 + (bytes[4] as u16 % 45);
                
                let local_part = match weight {
                    0..=19 => format!("{}.{}", first, last),               // firstname.lastname
                    20..=34 => format!("{}{}", &first[..1], last),          // firstinitiallastname
                    35..=49 => format!("{}{}", first, last),                // firstnamelastname
                    50..=54 => format!("{}", first),                        // firstname
                    55..=64 => format!("{}{}", first, num),                 // firstnameNN
                    65..=74 => format!("{}{}{:02}", first, last, num),      // firstnamelastnameNN
                    75..=79 => format!("{}.{}", last, first),               // lastname.firstname
                    80..=84 => format!("{}.{}", &first[..1], last),         // initial.lastname
                    85..=89 => format!("{}_{}", first, last),               // firstname_lastname
                    90..=94 => format!("{}-{}", first, last),               // firstname-lastname
                    95..=97 => format!("{}{}", first, year),                // firstnameYEAR
                    _ => {                                                  // adjective.noun
                        let adj = adjectives[bytes[5] as usize % adjectives.len()];
                        let noun = nouns[bytes[6] as usize % nouns.len()];
                        format!("{}.{}", adj, noun)
                    }
                };

                let full_address = format!("{}@{}", local_part, domain);
                
                spawn_local(async move {
                    match create_inbox(full_address.clone()).await {
                        Ok(inbox) => {
                            add_to_history(full_address.clone(), inbox.token.clone());
                            navigate(&format!("/inbox/{}", full_address), Default::default());
                        }
                        Err(e) => {
                            toast.add.run((format!("Failed to create inbox: {}", e), ToastType::Error));
                        }
                    }
                });
            }
        }
    };

    let on_create_custom = {
        let navigate = navigate.clone();
        let toast = toast.clone();
        let custom_alias = custom_alias.clone();
        let selected_domain = selected_domain.clone();
        move || {
            let alias = custom_alias.get();
            if !alias.trim().is_empty() {
                let navigate = navigate.clone();
                let toast = toast.clone();
                let domain = selected_domain.get();
                let address = format!("{}@{}", alias.trim(), domain);
                
                spawn_local(async move {
                    match create_inbox(address.clone()).await {
                        Ok(inbox) => {
                            add_to_history(address.clone(), inbox.token.clone());
                            navigate(&format!("/inbox/{}", address), Default::default());
                        }
                        Err(e) => {
                            toast.add.run((format!("Error: {}", e), ToastType::Error));
                        }
                    }
                });
            }
        }
    };

    view! {
        <Title text=move || format!("{} - Professional Disposable Email", site_name.get()) />

        <div 
            class="relative min-h-screen flex flex-col items-center justify-center bg-gradient-to-br from-blue-50 to-white dark:from-black dark:to-gray-950 px-4 transition-colors duration-300 py-20 pb-32"
            on:click=move |_| set_show_domain_dropdown.set(false)
        >
            <div class="max-w-2xl w-full space-y-12 text-center">
                <div class="space-y-4 animate-in fade-in slide-in-from-top-4 duration-700">
                    <div class="flex justify-center">
                        <div class="h-20 w-20 bg-brand rounded-2xl shadow-xl flex items-center justify-center rotate-3 hover:rotate-0 transition-transform duration-300">
                             <svg class="h-12 w-12 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 8l7.89 5.26a2 2 0 002.22 0L21 8M5 19h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
                            </svg>
                        </div>
                    </div>
                    <h1 class="text-6xl font-black text-gray-900 dark:text-white tracking-tight">
                        {move || site_name.get()}
                        <span class="text-brand">"."</span>
                    </h1>
                    <p class="text-xl text-gray-600 dark:text-gray-400 max-w-lg mx-auto leading-relaxed">
                        "The most reliable way to keep your inbox clean and your identity private. No registrations, just mail."
                    </p>
                </div>
                
                <div class="max-w-md mx-auto w-full space-y-6 bg-white dark:bg-gray-900 py-10 px-8 shadow-2xl rounded-3xl border border-gray-100 dark:border-gray-800 animate-in fade-in slide-in-from-bottom-8 duration-700 delay-200">
                    
                    <button 
                        class="group relative w-full flex justify-center py-4 px-4 border border-transparent rounded-xl shadow-sm text-lg font-bold text-white bg-brand hover:opacity-90 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-brand transition-all duration-200 cursor-pointer"
                        on:click=on_create_random
                    >
                        <span class="absolute left-0 inset-y-0 flex items-center pl-3">
                            <svg class="h-5 w-5 text-white/70 group-hover:text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 6v6m0 0v6m0-6h6m-6 0H6" />
                            </svg>
                        </span>
                        "Random Address"
                    </button>

                    <div class="relative py-2">
                        <div class="absolute inset-0 flex items-center">
                            <div class="w-full border-t border-gray-100 dark:border-gray-800"></div>
                        </div>
                        <div class="relative flex justify-center text-xs uppercase tracking-widest font-bold">
                            <span class="px-4 bg-white dark:bg-gray-900 text-gray-400">"Personalize"</span>
                        </div>
                    </div>

                    <div class="space-y-3">
                        <div class="flex rounded-xl shadow-inner bg-gray-50 dark:bg-gray-800 p-1 border border-gray-200 dark:border-gray-700 focus-within:border-brand focus-within:ring-1 focus-within:ring-brand transition-all">
                            <input
                                type="text"
                                class="flex-1 min-w-0 block w-full px-4 py-3 bg-transparent border-none focus:ring-0 focus:outline-none text-gray-900 dark:text-white placeholder-gray-400 font-medium"
                                placeholder="username"
                                prop:value=move || custom_alias.get()
                                on:input=move |ev| set_custom_alias.set(event_target_value(&ev))
                                on:keyup={
                                    let on_create_custom = on_create_custom.clone();
                                    move |ev| if ev.key() == "Enter" { on_create_custom(); }
                                }
                            />
                            <div class="relative flex items-center pr-1">
                                <button 
                                    class="h-full pl-4 pr-10 rounded-lg bg-white dark:bg-gray-900 shadow-sm text-gray-500 dark:text-gray-400 font-bold text-sm border border-gray-100 dark:border-gray-700 cursor-pointer hover:bg-gray-50 dark:hover:bg-gray-800 transition-colors flex items-center whitespace-nowrap"
                                    on:click=move |e| { e.stop_propagation(); set_show_domain_dropdown.update(|v| *v = !*v); }
                                >
                                    {move || format!("@{}", selected_domain.get())}
                                    <div class="absolute right-3 pointer-events-none text-gray-400">
                                        <svg class="h-4 w-4 transform transition-transform duration-200" class:rotate-180=move || show_domain_dropdown.get() fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
                                        </svg>
                                    </div>
                                </button>

                                <Show when=move || show_domain_dropdown.get()>
                                    <div 
                                        class="absolute right-0 bottom-full mb-2 w-52 bg-white dark:bg-gray-900 rounded-2xl shadow-2xl border border-gray-100 dark:border-gray-800 p-2 z-[70] animate-in fade-in zoom-in slide-in-from-bottom-2 duration-200"
                                        on:click=move |e| e.stop_propagation()
                                    >
                                        <div class="px-3 py-2 mb-1">
                                            <span class="text-[10px] font-black text-gray-400 uppercase tracking-widest px-1">"Select Domain"</span>
                                        </div>
                                        <div class="space-y-1">
                                            {move || domains.get().into_iter().map(|domain| {
                                                view! {
                                                    <button 
                                                        class="w-full text-left px-4 py-2.5 text-sm font-bold transition-all rounded-xl cursor-pointer hover:bg-brand/10"
                                                        class:text-brand={
                                                            let domain = domain.clone();
                                                            move || selected_domain.get() == domain
                                                        }
                                                        class:text-gray-600={
                                                            let domain = domain.clone();
                                                            move || selected_domain.get() != domain
                                                        }
                                                        class:dark:text-gray-300={
                                                            let domain = domain.clone();
                                                            move || selected_domain.get() != domain
                                                        }
                                                        on:click={
                                                            let domain = domain.clone();
                                                            move |_| {
                                                                set_selected_domain.set(domain.clone());
                                                                set_show_domain_dropdown.set(false);
                                                            }
                                                        }
                                                    >
                                                        {format!("@{}", domain)}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                </Show>
                            </div>
                        </div>
                        <button 
                            class="w-full flex justify-center py-3 px-4 rounded-xl text-sm font-bold text-brand bg-brand/10 hover:bg-brand/20 border border-brand/20 transition-colors cursor-pointer"
                            on:click=move |_| on_create_custom()
                        >
                            "Create Custom Inbox"
                        </button>
                    </div>
                </div>

                <Suspense fallback=|| ()>
                    {move || stats_res.get().and_then(|r| r.ok()).map(|stats| {
                        view! {
                            <div class="flex justify-center gap-12 animate-in fade-in slide-in-from-bottom-4 duration-1000 delay-500">
                                <div class="text-center">
                                    <p class="text-[10px] font-black uppercase tracking-[0.2em] text-gray-400 mb-1">"Total Mail"</p>
                                    <p class="text-2xl font-black text-gray-900 dark:text-white tabular-nums">
                                        {stats.total_messages_received}
                                    </p>
                                </div>
                                <div class="w-px h-10 bg-gray-100 dark:bg-gray-800"></div>
                                <div class="text-center">
                                    <p class="text-[10px] font-black uppercase tracking-[0.2em] text-gray-400 mb-1">"Active Inboxes"</p>
                                    <p class="text-2xl font-black text-gray-900 dark:text-white tabular-nums">
                                        {stats.total_inboxes}
                                    </p>
                                </div>
                            </div>
                        }
                    })}
                </Suspense>

                <RecentHistory />
            </div>

            <footer class="absolute bottom-10 right-10 flex gap-8 z-50">
                <a href="/privacy" class="text-[11px] font-black uppercase tracking-[0.2em] text-gray-400 hover:text-brand transition-all hover:translate-y-[-1px] active:translate-y-[0px] decoration-0">
                    "Privacy Policy"
                </a>
                <a href="/terms" class="text-[11px] font-black uppercase tracking-[0.2em] text-gray-400 hover:text-brand transition-all hover:translate-y-[-1px] active:translate-y-[0px] decoration-0">
                    "Terms of Service"
                </a>
            </footer>
        </div>
    }
}
