use leptos::prelude::*;

use crate::interfaces::web::protected_routes::AuthContext;
use crate::interfaces::web::components::icon::{Icon, IconName};
use super::api_key_types::ApiKeySummary;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::ApiKeyApiClient;

const PAGE_SIZE: u64 = 25;

fn start_fetch_keys(
    page: u64,
    token: String,
    keys: RwSignal<Vec<ApiKeySummary>>,
    total: RwSignal<u64>,
    last_page: RwSignal<u64>,
    loading: RwSignal<bool>,
    error: RwSignal<Option<String>>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.trim().is_empty() {
            keys.set(Vec::new());
            total.set(0);
            last_page.set(1);
            error.set(Some(
                "Authentication is required to load API keys.".to_string(),
            ));
            loading.set(false);
            return;
        }

        loading.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            match ApiKeyApiClient::fetch_keys(page, PAGE_SIZE, &token).await {
                Ok(response) => {
                    keys.set(response.data);
                    total.set(response.pagination.total);
                    last_page.set(response.pagination.last_page.max(1));
                }
                Err(message) => {
                    keys.set(Vec::new());
                    total.set(0);
                    last_page.set(1);
                    error.set(Some(message));
                }
            }
            loading.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (page, token, keys, total, last_page, loading, error);
}

fn start_delete_key(
    id: String,
    token: String,
    page: RwSignal<u64>,
    keys: RwSignal<Vec<ApiKeySummary>>,
    total: RwSignal<u64>,
    last_page: RwSignal<u64>,
    loading: RwSignal<bool>,
    error: RwSignal<Option<String>>,
    delete_modal_open: RwSignal<bool>,
    key_to_delete: RwSignal<Option<ApiKeySummary>>,
    deleting: RwSignal<bool>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.trim().is_empty() {
            error.set(Some(
                "Authentication is required to delete API keys.".to_string(),
            ));
            return;
        }

        deleting.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            match ApiKeyApiClient::delete_key(&id, &token).await {
                Ok(()) => {
                    delete_modal_open.set(false);
                    key_to_delete.set(None);
                    let updated_total = total.get_untracked().saturating_sub(1);
                    total.set(updated_total);
                    let updated_last_page = updated_total.div_ceil(PAGE_SIZE).max(1);
                    last_page.set(updated_last_page);

                    let current_page = page.get_untracked();
                    let target_page = current_page.min(updated_last_page);
                    if target_page != current_page {
                        page.set(target_page);
                    } else {
                        start_fetch_keys(
                            target_page,
                            token,
                            keys,
                            total,
                            last_page,
                            loading,
                            error,
                        );
                    }
                }
                Err(message) => error.set(Some(message)),
            }
            deleting.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        id,
        token,
        page,
        keys,
        total,
        last_page,
        loading,
        error,
        delete_modal_open,
        key_to_delete,
        deleting,
    );
}

#[component]
pub fn ApiKeysPage() -> impl IntoView {
    let auth = use_context::<AuthContext>().expect("AuthContext should be provided");
    let keys = RwSignal::new(Vec::<ApiKeySummary>::new());
    let total = RwSignal::new(0_u64);
    let page = RwSignal::new(1_u64);
    let last_page = RwSignal::new(1_u64);
    let loading = RwSignal::new(true);
    let error = RwSignal::new(Option::<String>::None);
    let delete_modal_open = RwSignal::new(false);
    let key_to_delete = RwSignal::new(None::<ApiKeySummary>);
    let deleting = RwSignal::new(false);
    let auth_token = auth.auth_token;

    Effect::new(move |_| {
        start_fetch_keys(
            page.get(),
            auth_token.get(),
            keys,
            total,
            last_page,
            loading,
            error,
        );
    });

    let on_confirm_delete = move |key: ApiKeySummary| {
        error.set(None);
        key_to_delete.set(Some(key));
        delete_modal_open.set(true);
    };

    let on_cancel_delete = move |_| {
        delete_modal_open.set(false);
        key_to_delete.set(None);
    };

    let on_delete = move |_| {
        let Some(key) = key_to_delete.get_untracked() else {
            return;
        };
        start_delete_key(
            key.id,
            auth_token.get_untracked(),
            page,
            keys,
            total,
            last_page,
            loading,
            error,
            delete_modal_open,
            key_to_delete,
            deleting,
        );
    };

    view! {
        <div class="min-h-full bg-slate-50 px-4 py-6 sm:px-6 lg:px-8">
            <div class="mx-auto max-w-7xl">
                <div class="mb-8 flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                    <div>
                        <h1 class="text-3xl font-semibold tracking-tight text-slate-900">"API Keys"</h1>
                        <p class="mt-2 text-sm text-slate-500">"Manage API keys used to access public v1 endpoints."</p>
                    </div>
                    <a
                        href="/admin/api-keys/create"
                        class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                    >
                        <Icon name=IconName::Plus class="h-4 w-4" />
                        "Create API key"
                    </a>
                </div>

                <Show when=move || error.get().is_some() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <Icon name=IconName::AlertCircle class="mt-0.5 h-4 w-4 shrink-0" />
                        <span>{move || error.get().unwrap_or_default()}</span>
                    </div>
                </Show>

                <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                    <div class="flex items-center justify-between border-b border-slate-200 px-5 py-4 sm:px-6">
                        <div>
                            <h2 class="text-base font-semibold text-slate-900">"All API keys"</h2>
                            <p class="mt-1 text-sm text-slate-500">
                                <span>{move || total.get()}</span>
                                " total"
                            </p>
                        </div>
                        <Show when=move || loading.get() fallback=|| ()>
                            <div class="flex items-center gap-2 text-sm text-slate-500">
                                <Icon name=IconName::Loader class="h-4 w-4 animate-spin" />
                                "Loading API keys..."
                            </div>
                        </Show>
                    </div>

                    <div class="overflow-x-auto">
                        <table class="min-w-full divide-y divide-slate-200">
                            <thead class="bg-slate-50">
                                <tr>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500 sm:px-6">"Name"</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">"Prefix"</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">"Permissions"</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">"Created"</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">"Updated"</th>
                                    <th scope="col" class="px-5 py-3 text-right text-xs font-semibold uppercase tracking-wide text-slate-500 sm:px-6">"Actions"</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-slate-100 bg-white">
                                <Show when=move || loading.get() fallback=|| ()>
                                    <For each=|| vec![0_u8, 1, 2] key=|index| *index let:_index>
                                        <tr class="animate-pulse">
                                            <td class="whitespace-nowrap px-5 py-4 sm:px-6"><div class="h-4 w-28 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-4 w-20 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-6 w-20 rounded-md bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-4 w-24 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-4 w-24 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4 text-right sm:px-6"><div class="ml-auto h-9 w-20 rounded-lg bg-slate-200"></div></td>
                                        </tr>
                                    </For>
                                </Show>

                                <Show when=move || !loading.get() && !keys.get().is_empty() fallback=|| ()>
                                    <For each=move || keys.get() key=|key| key.id.clone() let:key>
                                        {
                                            let id = key.id.clone();
                                            let name = key.name.clone();
                                            let prefix = format!("{}...", key.key_prefix);
                                            let permission_count = key.permissions.len();
                                            let created_at = key.created_at.clone();
                                            let updated_at = key.updated_at.clone();
                                            let delete_key = key.clone();
                                            view! {
                                                <tr class="transition hover:bg-slate-50">
                                                    <td class="whitespace-nowrap px-5 py-4 sm:px-6">
                                                        <a href=format!("/admin/api-keys/{id}/edit") class="font-medium text-slate-900 hover:text-primary-600">{name}</a>
                                                    </td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm font-mono text-slate-600">{prefix}</td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm text-slate-600">
                                                        <span class="inline-flex items-center rounded-md bg-slate-100 px-2 py-1 text-xs font-medium text-slate-700">{permission_count}" endpoint(s)"</span>
                                                    </td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm text-slate-500">{created_at}</td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm text-slate-500">{updated_at}</td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-right text-sm sm:px-6">
                                                        <div class="flex items-center justify-end gap-2">
                                                            <a
                                                                href=format!("/admin/api-keys/{id}/edit")
                                                                aria-label="Edit API key"
                                                                title="Edit API key"
                                                                class="inline-flex items-center justify-center rounded-md border border-slate-300 bg-white p-2 text-slate-700 shadow-sm transition hover:bg-slate-50"
                                                            >
                                                                <Icon name=IconName::Edit class="h-4 w-4" />
                                                                <span class="sr-only">"Edit"</span>
                                                            </a>
                                                            <button
                                                                type="button"
                                                                on:click=move |_| on_confirm_delete(delete_key.clone())
                                                                aria-label="Delete API key"
                                                                title="Delete API key"
                                                                class="inline-flex items-center justify-center rounded-md border border-red-200 bg-red-50 p-2 text-red-700 shadow-sm transition hover:bg-red-100"
                                                            >
                                                                <Icon name=IconName::Trash class="h-4 w-4" />
                                                                <span class="sr-only">"Delete"</span>
                                                            </button>
                                                        </div>
                                                    </td>
                                                </tr>
                                            }
                                        }
                                    </For>
                                </Show>
                            </tbody>
                        </table>

                        <Show when=move || !loading.get() && keys.get().is_empty() fallback=|| ()>
                            <div class="py-12 text-center text-slate-500">
                                <i data-feather="key" class="mx-auto h-8 w-8 text-slate-300"></i>
                                <p class="mt-2 text-sm font-medium text-slate-900">"No API keys found"</p>
                                <p class="mt-1 text-xs text-slate-500">"Get started by creating your first API key."</p>
                            </div>
                        </Show>
                    </div>

                    <Show when=move || { total.get() > 0 } fallback=|| ()>
                        <div class="flex items-center justify-between border-t border-slate-200 px-5 py-3 sm:px-6">
                            <div class="text-xs text-slate-500">
                                "Showing "
                                <span class="font-medium text-slate-700">{move || if total.get() == 0 { 0 } else { (page.get() - 1) * PAGE_SIZE + 1 }}</span>
                                " to "
                                <span class="font-medium text-slate-700">{move || (page.get() * PAGE_SIZE).min(total.get())}</span>
                                " of "
                                <span class="font-medium text-slate-700">{move || total.get()}</span>
                                " keys"
                            </div>
                            <div class="flex items-center gap-2">
                                <button
                                    type="button"
                                    on:click=move |_| page.update(|current| *current = current.saturating_sub(1).max(1))
                                    disabled=move || page.get() <= 1 || loading.get()
                                    class="inline-flex items-center gap-1 rounded-md border border-slate-300 bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 shadow-sm hover:bg-slate-100 disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-400"
                                >
                                    <Icon name=IconName::ArrowLeft class="h-4 w-4" />
                                    "Previous"
                                </button>
                                <span class="px-2 text-xs text-slate-600">
                                    "Page "
                                    <span class="font-semibold text-slate-800">{move || page.get()}</span>
                                    " of "
                                    <span class="font-semibold text-slate-800">{move || last_page.get()}</span>
                                </span>
                                <button
                                    type="button"
                                    on:click=move |_| page.update(|current| *current = (*current + 1).min(last_page.get()))
                                    disabled=move || page.get() >= last_page.get() || loading.get()
                                    class="inline-flex items-center gap-1 rounded-md border border-slate-300 bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 shadow-sm hover:bg-slate-100 disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-400"
                                >
                                    "Next"
                                    <i data-feather="chevron-right" class="h-4 w-4"></i>
                                </button>
                            </div>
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
                                    "Are you sure you want to delete "
                                    <span class="font-medium text-slate-900">{move || key_to_delete.get().map(|key| key.name).unwrap_or_default()}</span>
                                    "? Any applications using this key will immediately lose access."
                                </p>
                            </div>
                        </div>
                        <Show when=move || error.get().is_some() fallback=|| ()>
                            <div class="mt-4 rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700" role="alert">
                                {move || error.get().unwrap_or_default()}
                            </div>
                        </Show>
                        <div class="mt-6 flex justify-end gap-3">
                            <button
                                type="button"
                                on:click=on_cancel_delete
                                disabled=move || deleting.get()
                                class="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
                            >
                                "Cancel"
                            </button>
                            <button
                                type="button"
                                on:click=on_delete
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
