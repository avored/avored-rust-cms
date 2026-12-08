use leptos::prelude::*;

use crate::interfaces::web::protected_routes::AuthContext;

use super::{
    api_key_permissions::{permission_fields, selected_permissions},
    api_key_types::ApiKeyPayload,
};

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::ApiKeyApiClient;

#[component]
pub fn ApiKeyCreatePage() -> impl IntoView {
    let auth = use_context::<AuthContext>().expect("AuthContext should be provided");
    let name = RwSignal::new(String::new());
    let permissions = RwSignal::new(Vec::<String>::new());
    let submitting = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let plain_secret = RwSignal::new(None::<String>);
    let creation_completed = RwSignal::new(false);
    let copied = RwSignal::new(false);
    let auth_token = auth.auth_token;

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(String::new());
        copied.set(false);

        if creation_completed.get_untracked() {
            error.set("This API key has already been created.".into());
            return;
        }

        let name_value = name.get_untracked().trim().to_string();
        if name_value.is_empty() {
            error.set("Name is required.".into());
            return;
        }

        let token = auth_token.get_untracked();
        if token.trim().is_empty() {
            error.set("Authentication is required to create an API key.".into());
            return;
        }

        let payload = ApiKeyPayload {
            name: name_value,
            permissions: selected_permissions(&permissions.get_untracked()),
        };

        #[cfg(target_arch = "wasm32")]
        {
            submitting.set(true);
            leptos::task::spawn_local(async move {
                match ApiKeyApiClient::create_key(&payload, &token).await {
                    Ok(response) => {
                        creation_completed.set(true);
                        match response.plain_secret {
                            Some(secret) => plain_secret.set(Some(secret)),
                            None => error.set(
                                "The API key was created, but its secret was not returned.".into(),
                            ),
                        }
                    }
                    Err(message) => error.set(message),
                }
                submitting.set(false);
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        let _ = (payload, token);
    };

    let on_copy = move |_| {
        let Some(secret) = plain_secret.get_untracked() else {
            return;
        };
        error.set(String::new());

        #[cfg(target_arch = "wasm32")]
        {
            leptos::task::spawn_local(async move {
                let result = if let Some(window) = web_sys::window() {
                    wasm_bindgen_futures::JsFuture::from(
                        window.navigator().clipboard().write_text(&secret),
                    )
                    .await
                    .map_err(|_| "Failed to copy the API key secret.".to_string())
                } else {
                    Err("Clipboard is unavailable.".to_string())
                };

                match result {
                    Ok(_) => copied.set(true),
                    Err(message) => error.set(message),
                }
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        let _ = secret;
    };

    view! {
        <div class="min-h-full bg-slate-50 px-4 py-6 sm:px-6 lg:px-8">
            <div class="mx-auto max-w-4xl">
                <div class="mb-8">
                    <a
                        href="/admin/api-keys"
                        class="mb-3 inline-flex items-center gap-1.5 text-sm font-medium text-slate-500 hover:text-slate-700"
                    >
                        <i data-feather="arrow-left" class="h-4 w-4"></i>
                        "Back to API Keys"
                    </a>
                    <h1 class="text-3xl font-semibold tracking-tight text-slate-900">"Create API Key"</h1>
                    <p class="mt-2 text-sm text-slate-500">"Generate a new API key with tailored permissions for external integrations."</p>
                </div>

                <Show when=move || !error.get().is_empty() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <i data-feather="alert-circle" class="mt-0.5 h-4 w-4 shrink-0"></i>
                        <span>{move || error.get()}</span>
                    </div>
                </Show>

                <Show
                    when=move || creation_completed.get()
                    fallback=move || view! {
                        <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                            <form on:submit=on_submit class="p-6 sm:p-8">
                                <div class="space-y-6">
                                    <div>
                                        <label for="api-key-name" class="block text-sm font-medium text-slate-900">
                                            "Key Name"
                                            <span class="text-red-500">"*"</span>
                                        </label>
                                        <p class="mt-1 text-xs text-slate-500">"A friendly descriptive name for identifying this key (e.g. 'Stripe Webhook Worker', 'Mobile App Client')."</p>
                                        <input
                                            id="api-key-name"
                                            type="text"
                                            prop:value=move || name.get()
                                            on:input=move |ev| name.set(event_target_value(&ev))
                                            required=true
                                            placeholder="e.g. Production Mobile App"
                                            class="mt-2 block w-full rounded-lg border border-slate-300 px-3.5 py-2 text-sm text-slate-900 shadow-sm transition placeholder:text-slate-400 focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/20"
                                        />
                                    </div>

                                    <div class="border-t border-slate-200 pt-6">
                                        <h3 class="text-sm font-semibold text-slate-900">"Permissions"</h3>
                                        <p class="mt-1 text-xs text-slate-500">"Select which v1 API endpoints and HTTP methods this key can access."</p>
                                        {permission_fields(permissions)}
                                    </div>
                                </div>

                                <div class="mt-8 flex items-center justify-end gap-3 border-t border-slate-200 pt-6">
                                    <a
                                        href="/admin/api-keys"
                                        class="rounded-lg border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 hover:bg-slate-50"
                                    >
                                        "Cancel"
                                    </a>
                                    <button
                                        type="submit"
                                        disabled=move || submitting.get()
                                        class="inline-flex items-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-500 disabled:cursor-not-allowed disabled:opacity-60"
                                    >
                                        {move || if submitting.get() { "Generating..." } else { "Generate API key" }}
                                    </button>
                                </div>
                            </form>
                        </div>
                    }
                >
                    <div class="mb-8 overflow-hidden rounded-xl border border-amber-300 bg-amber-50 p-6 shadow-sm">
                        <div class="flex items-start gap-3">
                            <div class="rounded-full bg-amber-200 p-2 text-amber-800">
                                <i data-feather="alert-triangle" class="h-5 w-5"></i>
                            </div>
                            <div class="flex-1">
                                <h2 class="text-base font-semibold text-amber-900">"Save your API key secret"</h2>
                                <p class="mt-1 text-sm text-amber-800">
                                    "Please copy and securely store this secret now. For security purposes, it will "
                                    <strong class="font-bold">"never be shown again."</strong>
                                </p>

                                <Show
                                    when=move || plain_secret.get().is_some()
                                    fallback=|| view! {
                                        <p class="mt-4 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700" role="alert">
                                            "The secret cannot be retrieved. Delete this key from the API-key list and create a replacement."
                                        </p>
                                    }
                                >
                                    <div class="mt-4 flex items-center gap-2">
                                        <input
                                            type="text"
                                            readonly=true
                                            prop:value=move || plain_secret.get().unwrap_or_default()
                                            class="w-full rounded-lg border border-amber-300 bg-white px-3.5 py-2.5 font-mono text-sm text-slate-900 shadow-sm focus:outline-none focus:ring-2 focus:ring-amber-500"
                                        />
                                        <button
                                            type="button"
                                            on:click=on_copy
                                            class="inline-flex shrink-0 items-center gap-2 rounded-lg bg-amber-800 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-amber-900"
                                        >
                                            <i data-feather="copy" class="h-4 w-4"></i>
                                            {move || if copied.get() { "Copied!" } else { "Copy" }}
                                        </button>
                                    </div>
                                </Show>

                                <div class="mt-4">
                                    <a
                                        href="/admin/api-keys"
                                        class="inline-flex items-center gap-1.5 text-sm font-semibold text-amber-900 hover:text-amber-950"
                                    >
                                        "Done, go back to API keys"
                                        <i data-feather="arrow-right" class="h-4 w-4"></i>
                                    </a>
                                </div>
                            </div>
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}
