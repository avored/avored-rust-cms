use leptos::prelude::*;
#[cfg(target_arch = "wasm32")]
use leptos_router::hooks::use_navigate;
use leptos_router::hooks::use_params_map;

use crate::interfaces::web::protected_routes::AuthContext;

use super::{
    api_key_permissions::{permission_fields, selected_permissions},
    api_key_types::{ApiKeyPayload, ApiKeyPermission},
};

#[cfg(target_arch = "wasm32")]
use super::api_key_permissions::{permission_keys, preserved_permissions};
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::ApiKeyApiClient;

fn start_fetch_key(
    id: String,
    token: String,
    name: RwSignal<String>,
    key_prefix: RwSignal<String>,
    permissions: RwSignal<Vec<String>>,
    unlisted_permissions: RwSignal<Vec<ApiKeyPermission>>,
    loading: RwSignal<bool>,
    loaded: RwSignal<bool>,
    error: RwSignal<String>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.trim().is_empty() {
            loaded.set(false);
            error.set("Authentication is required to load this API key.".into());
            loading.set(false);
            return;
        }
        if id.is_empty() {
            loaded.set(false);
            error.set("API key ID is missing.".into());
            loading.set(false);
            return;
        }

        loading.set(true);
        loaded.set(false);
        error.set(String::new());
        leptos::task::spawn_local(async move {
            match ApiKeyApiClient::fetch_key(&id, &token).await {
                Ok(key) => {
                    name.set(key.name);
                    key_prefix.set(key.key_prefix);
                    permissions.set(permission_keys(&key.permissions));
                    unlisted_permissions.set(preserved_permissions(&key.permissions));
                    loaded.set(true);
                }
                Err(message) => error.set(message),
            }
            loading.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        id,
        token,
        name,
        key_prefix,
        permissions,
        unlisted_permissions,
        loading,
        loaded,
        error,
    );
}

#[component]
pub fn ApiKeyEditPage() -> impl IntoView {
    let auth = use_context::<AuthContext>().expect("AuthContext should be provided");
    let params = use_params_map();
    let name = RwSignal::new(String::new());
    let key_prefix = RwSignal::new(String::new());
    let permissions = RwSignal::new(Vec::<String>::new());
    let unlisted_permissions = RwSignal::new(Vec::<ApiKeyPermission>::new());
    let loaded = RwSignal::new(false);
    let loading = RwSignal::new(true);
    let submitting = RwSignal::new(false);
    let delete_modal_open = RwSignal::new(false);
    let deleting = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let success = RwSignal::new(String::new());
    let auth_token = auth.auth_token;
    #[cfg(target_arch = "wasm32")]
    let navigate = use_navigate();

    Effect::new(move |_| {
        let id = params.read().get("id").unwrap_or_default();
        start_fetch_key(
            id,
            auth_token.get(),
            name,
            key_prefix,
            permissions,
            unlisted_permissions,
            loading,
            loaded,
            error,
        );
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(String::new());
        success.set(String::new());

        let name_value = name.get_untracked().trim().to_string();
        if !loaded.get_untracked() {
            error.set("Load the API key before saving changes.".into());
            return;
        }
        if name_value.is_empty() {
            error.set("Name is required.".into());
            return;
        }

        let id = params.read_untracked().get("id").unwrap_or_default();
        if id.is_empty() {
            error.set("API key ID is missing.".into());
            return;
        }
        let token = auth_token.get_untracked();
        if token.trim().is_empty() {
            error.set("Authentication is required to update this API key.".into());
            return;
        }

        let payload = ApiKeyPayload {
            name: name_value,
            permissions: selected_permissions(&permissions.get_untracked())
                .into_iter()
                .chain(unlisted_permissions.get_untracked())
                .collect(),
        };

        #[cfg(target_arch = "wasm32")]
        {
            submitting.set(true);
            leptos::task::spawn_local(async move {
                match ApiKeyApiClient::update_key(&id, &payload, &token).await {
                    Ok(()) => success.set("API key updated successfully.".into()),
                    Err(message) => error.set(message),
                }
                submitting.set(false);
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        let _ = (id, payload, token);
    };

    let on_delete = Callback::new(move |_: leptos::ev::MouseEvent| {
        if !loaded.get_untracked() {
            error.set("Load the API key before deleting it.".into());
            return;
        }
        let id = params.read_untracked().get("id").unwrap_or_default();
        if id.is_empty() {
            error.set("API key ID is missing.".into());
            return;
        }
        let token = auth_token.get_untracked();
        if token.trim().is_empty() {
            error.set("Authentication is required to delete this API key.".into());
            return;
        }

        #[cfg(target_arch = "wasm32")]
        {
            deleting.set(true);
            error.set(String::new());
            let navigate = navigate.clone();
            leptos::task::spawn_local(async move {
                match ApiKeyApiClient::delete_key(&id, &token).await {
                    Ok(()) => navigate("/admin/api-keys", Default::default()),
                    Err(message) => {
                        error.set(message);
                        deleting.set(false);
                    }
                }
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        let _ = (id, token);
    });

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
                    <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                        <div>
                            <h1 class="text-3xl font-semibold tracking-tight text-slate-900">"Edit API Key"</h1>
                            <p class="mt-2 text-sm text-slate-500">
                                "Prefix: "
                                <span class="font-mono font-medium text-slate-700">{move || format!("{}...", key_prefix.get())}</span>
                            </p>
                        </div>
                        <button
                            type="button"
                            on:click=move |_| {
                                error.set(String::new());
                                delete_modal_open.set(true);
                            }
                            disabled=move || !loaded.get() || deleting.get()
                            class="inline-flex items-center gap-2 rounded-lg border border-red-200 bg-red-50 px-4 py-2 text-sm font-semibold text-red-700 shadow-sm transition hover:bg-red-100"
                        >
                            <i data-feather="trash-2" class="h-4 w-4"></i>
                            "Delete key"
                        </button>
                    </div>
                </div>

                <Show when=move || !error.get().is_empty() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <i data-feather="alert-circle" class="mt-0.5 h-4 w-4 shrink-0"></i>
                        <span>{move || error.get()}</span>
                    </div>
                </Show>

                <Show when=move || !success.get().is_empty() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800" role="status">
                        <i data-feather="check-circle" class="mt-0.5 h-4 w-4 shrink-0 text-emerald-600"></i>
                        <span>{move || success.get()}</span>
                    </div>
                </Show>

                <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                    <Show when=move || loading.get() fallback=move || view! {
                        <Show when=move || loaded.get() fallback=|| ()>
                            <form on:submit=on_submit class="p-6 sm:p-8">
                                <div class="space-y-6">
                                    <div>
                                        <label for="api-key-name" class="block text-sm font-medium text-slate-900">
                                            "Key Name"
                                            <span class="text-red-500">"*"</span>
                                        </label>
                                        <input
                                            id="api-key-name"
                                            type="text"
                                            prop:value=move || name.get()
                                            on:input=move |ev| name.set(event_target_value(&ev))
                                            required=true
                                            class="mt-2 block w-full rounded-lg border border-slate-300 px-3.5 py-2 text-sm text-slate-900 shadow-sm transition placeholder:text-slate-400 focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/20"
                                        />
                                    </div>

                                    <div class="border-t border-slate-200 pt-6">
                                        <h3 class="text-sm font-semibold text-slate-900">"Permissions"</h3>
                                        <p class="mt-1 text-xs text-slate-500">"Modify which endpoints and HTTP verbs this API key is permitted to invoke."</p>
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
                                        {move || if submitting.get() { "Saving..." } else { "Save changes" }}
                                    </button>
                                </div>
                            </form>
                        </Show>
                    }>
                        <div class="flex items-center justify-center p-12 text-sm text-slate-500">
                            <i data-feather="loader" class="mr-2 h-5 w-5 animate-spin"></i>
                            "Loading API key details..."
                        </div>
                    </Show>
                </div>
            </div>

            <Show when=move || delete_modal_open.get() fallback=|| ()>
                <div class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 px-4">
                    <div class="w-full max-w-md rounded-xl border border-slate-200 bg-white p-6 shadow-xl">
                        <div class="flex items-start gap-3">
                            <div class="rounded-full bg-red-100 p-2 text-red-600">
                                <i data-feather="alert-triangle" class="h-5 w-5"></i>
                            </div>
                            <div class="flex-1">
                                <h3 class="text-lg font-semibold text-slate-900">"Delete API key"</h3>
                                <p class="mt-2 text-sm text-slate-600">
                                    "Are you sure you want to delete this API key? This action is immediate and cannot be undone."
                                </p>
                            </div>
                        </div>
                        <Show when=move || !error.get().is_empty() fallback=|| ()>
                            <div class="mt-4 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700" role="alert">
                                {move || error.get()}
                            </div>
                        </Show>
                        <div class="mt-6 flex justify-end gap-3">
                            <button
                                type="button"
                                on:click=move |_| delete_modal_open.set(false)
                                disabled=move || deleting.get()
                                class="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
                            >
                                "Cancel"
                            </button>
                            <button
                                type="button"
                                on:click=move |ev| on_delete.run(ev)
                                disabled=move || deleting.get()
                                class="rounded-lg bg-red-600 px-4 py-2 text-sm font-semibold text-white hover:bg-red-500 disabled:cursor-not-allowed disabled:opacity-60"
                            >
                                {move || if deleting.get() { "Deleting..." } else { "Delete API key" }}
                            </button>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}
