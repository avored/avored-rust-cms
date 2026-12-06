use leptos::prelude::*;
use rust_i18n::t;
use std::collections::HashMap;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::{SetupApiClient, SetupPayload};
#[cfg(target_arch = "wasm32")]
use leptos_router::hooks::use_navigate;

const INPUT_CLASS: &str =
    "w-full rounded-md border border-slate-300 px-3 py-2 outline-none ring-0 transition focus:border-primary-500";
const INPUT_ERROR_CLASS: &str =
    "w-full rounded-md border border-red-400 px-3 py-2 outline-none ring-0 transition focus:border-red-500";

fn input_class(
    field_errors: RwSignal<HashMap<String, String>>,
    field: &'static str,
) -> impl Fn() -> &'static str {
    move || {
        if field_errors.get().contains_key(field) {
            INPUT_ERROR_CLASS
        } else {
            INPUT_CLASS
        }
    }
}

#[component]
pub fn SetupPage() -> impl IntoView {
    let name = RwSignal::new("Admin".to_string());
    let email = RwSignal::new("admin@avored.com".to_string());
    let password = RwSignal::new("password1234".to_string());
    let confirm_password = RwSignal::new("password1234".to_string());
    let submitting = RwSignal::new(false);
    let general_error = RwSignal::new(Option::<String>::None);
    let field_errors = RwSignal::new(HashMap::<String, String>::new());

    #[cfg(target_arch = "wasm32")]
    let navigate = use_navigate();

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }

        general_error.set(None);
        field_errors.set(HashMap::new());

        let name_value = name.get_untracked();
        let email_value = email.get_untracked();
        let password_value = password.get_untracked();
        let confirm_password_value = confirm_password.get_untracked();
        if password_value != confirm_password_value {
            general_error.set(Some("Passwords do not match".into()));
            return;
        }

        #[cfg(target_arch = "wasm32")]
        {
            let payload = SetupPayload {
                name: name_value,
                email: email_value,
                password: password_value,
            };
            submitting.set(true);
            let navigate = navigate.clone();

            leptos::task::spawn_local(async move {
                match SetupApiClient::submit(&payload).await {
                    Ok(()) => navigate("/auth/login", Default::default()),
                    Err(error) => {
                        general_error.set(error.message);
                        field_errors.set(error.field_errors);
                    }
                }
                submitting.set(false);
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        let _ = (name_value, email_value, password_value);
    };

    view! {
        <div class="flex min-h-screen items-center justify-center bg-slate-100 px-4">
            <div class="w-full max-w-md rounded-lg border border-slate-200 bg-white p-8 shadow-lg">
                <div class="mb-6 text-center">
                    <h1 class="text-3xl font-bold text-slate-800">
                        {t!("setup_avored")}
                    </h1>
                </div>

                <Show when=move || general_error.get().is_some() fallback=|| ()>
                    <div class="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <span>{move || general_error.get().unwrap_or_default()}</span>
                    </div>
                </Show>

                <form on:submit=on_submit class="space-y-4">
                    <div>
                        <label for="setup-name" class="mb-1 block text-sm font-medium text-slate-700">
                            {t!("name")}
                        </label>
                        <input
                            id="setup-name"
                            type="text"
                            prop:value=move || name.get()
                            on:input=move |ev| name.set(event_target_value(&ev))
                            class=input_class(field_errors, "name")
                            placeholder={t!("name")}
                        />
                        <Show when=move || field_errors.get().contains_key("name") fallback=|| ()>
                            <p class="mt-1 text-xs text-red-600">
                                {move || field_errors.get().get("name").cloned().unwrap_or_default()}
                            </p>
                        </Show>
                    </div>

                    <div>
                        <label for="setup-email" class="mb-1 block text-sm font-medium text-slate-700">
                            {t!("email")}
                        </label>
                        <input
                            id="setup-email"
                            type="email"
                            prop:value=move || email.get()
                            on:input=move |ev| email.set(event_target_value(&ev))
                            class=input_class(field_errors, "email")
                            placeholder={t!("email_address")}
                        />
                        <Show when=move || field_errors.get().contains_key("email") fallback=|| ()>
                            <p class="mt-1 text-xs text-red-600">
                                {move || field_errors.get().get("email").cloned().unwrap_or_default()}
                            </p>
                        </Show>
                    </div>

                    <div>
                        <label for="setup-password" class="mb-1 block text-sm font-medium text-slate-700">
                            {t!("password")}
                        </label>
                        <input
                            id="setup-password"
                            type="password"
                            prop:value=move || password.get()
                            on:input=move |ev| password.set(event_target_value(&ev))
                            class=input_class(field_errors, "password")
                            placeholder={t!("password")}
                        />
                        <Show when=move || field_errors.get().contains_key("password") fallback=|| ()>
                            <p class="mt-1 text-xs text-red-600">
                                {move || field_errors.get().get("password").cloned().unwrap_or_default()}
                            </p>
                        </Show>
                    </div>

                    <div>
                        <label for="setup-confirm-password" class="mb-1 block text-sm font-medium text-slate-700">
                            {t!("confirm_password")}
                        </label>
                        <input
                            id="setup-confirm-password"
                            type="password"
                            prop:value=move || confirm_password.get()
                            on:input=move |ev| confirm_password.set(event_target_value(&ev))
                            class=input_class(field_errors, "confirm_password")
                            placeholder={t!("confirm_password")}
                        />
                        <Show when=move || field_errors.get().contains_key("confirm_password") fallback=|| ()>
                            <p class="mt-1 text-xs text-red-600">
                                {move || field_errors.get().get("confirm_password").cloned().unwrap_or_default()}
                            </p>
                        </Show>
                    </div>

                    <button
                        type="submit"
                        class="btn btn-primary"
                        disabled=move || submitting.get()
                    >
                        {move || if submitting.get() { "Setting up...".to_string() } else { t!("setup").to_string() }}
                    </button>
                </form>
            </div>
        </div>
    }
}
