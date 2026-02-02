use leptos::prelude::*;
use uuid::Uuid;
#[cfg(feature = "hydrate")]
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastType {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    pub id: Uuid,
    pub message: String,
    pub toast_type: ToastType,
}

#[derive(Clone, Copy)]
pub struct ToastContext {
    pub add: Callback<(String, ToastType)>,
}

#[component]
pub fn ToastProvider(children: Children) -> impl IntoView {
    let (toasts, set_toasts) = signal::<Vec<Toast>>(vec![]);

    let add_toast = Callback::new(move |(msg, type_): (String, ToastType)| {
        let id = Uuid::new_v4();
        let toast = Toast {
            id,
            message: msg,
            toast_type: type_,
        };

        set_toasts.update(|t| t.push(toast));

        #[cfg(feature = "hydrate")]
        {
            use gloo_timers::future::sleep;
            use wasm_bindgen_futures::spawn_local;
            
            spawn_local(async move {
                sleep(Duration::from_secs(3)).await;
                set_toasts.update(|t| t.retain(|x| x.id != id));
            });
        }
    });

    provide_context(ToastContext { add: add_toast });

    view! {
        {children()}
        <ToastContainer toasts=toasts />
    }
}

#[component]
fn ToastContainer(toasts: ReadSignal<Vec<Toast>>) -> impl IntoView {
    view! {
        <div class="fixed bottom-4 right-4 z-[100] flex flex-col gap-2 pointer-events-none">
            <For
                each=move || toasts.get()
                key=|toast| toast.id
                children=move |toast| {
                    view! {
                        <div 
                            class="pointer-events-auto min-w-[300px] max-w-md rounded-lg shadow-lg p-4 transform transition-all duration-300 animate-in slide-in-from-right-full"
                            class:bg-white=move || true
                            class:border-l-4=move || true
                            class:border-brand=move || toast.toast_type == ToastType::Info
                            class:border-green-500=move || toast.toast_type == ToastType::Success
                            class:border-yellow-500=move || toast.toast_type == ToastType::Warning
                            class:border-red-500=move || toast.toast_type == ToastType::Error
                        >
                            <div class="flex items-start">
                                <div class="flex-shrink-0">
                                    {match toast.toast_type {
                                        ToastType::Success => view! {
                                            <svg class="h-5 w-5 text-green-400" viewBox="0 0 20 20" fill="currentColor">
                                                <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
                                            </svg>
                                        },
                                        ToastType::Error => view! {
                                            <svg class="h-5 w-5 text-red-400" viewBox="0 0 20 20" fill="currentColor">
                                                <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clip-rule="evenodd" />
                                            </svg>
                                        },
                                        ToastType::Warning => view! {
                                            <svg class="h-5 w-5 text-yellow-400" viewBox="0 0 20 20" fill="currentColor">
                                                <path fill-rule="evenodd" d="M8.257 3.099c.765-1.36 2.722-1.36 3.486 0l5.58 9.92c.75 1.334-.213 2.98-1.742 2.98H4.42c-1.53 0-2.493-1.646-1.743-2.98l5.58-9.92zM11 13a1 1 0 11-2 0 1 1 0 012 0zm-1-8a1 1 0 00-1 1v3a1 1 0 002 0V6a1 1 0 00-1-1z" clip-rule="evenodd" />
                                            </svg>
                                        },
                                        ToastType::Info => view! {
                                            <svg class="h-5 w-5 text-brand" viewBox="0 0 20 20" fill="currentColor">
                                                <path fill-rule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7-4a1 1 0 11-2 0 1 1 0 012 0zM9 9a1 1 0 000 2v3a1 1 0 001 1h1a1 1 0 100-2v-3a1 1 0 00-1-1H9z" clip-rule="evenodd" />
                                            </svg>
                                        },
                                    }}
                                </div>
                                <div class="ml-3 w-0 flex-1 pt-0.5">
                                    <p class="text-sm font-medium text-gray-900">{toast.message}</p>
                                </div>
                            </div>
                        </div>
                    }
                }
            />
        </div>
    }
}
