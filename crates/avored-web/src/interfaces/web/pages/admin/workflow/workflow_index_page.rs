use chrono::DateTime;
use leptos::prelude::*;

use crate::interfaces::web::protected_routes::AuthContext;

use super::workflow_types::WorkflowSummary;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::WorkflowApiClient;

const PAGE_SIZE: u64 = 25;

fn format_date(value: &str) -> String {
    if value.is_empty() {
        return "-".to_string();
    }

    DateTime::parse_from_rfc3339(value)
        .map(|date| date.format("%b %-d, %Y").to_string())
        .unwrap_or_else(|_| value.to_string())
}

fn start_fetch_workflows(
    page: u64,
    token: String,
    workflows: RwSignal<Vec<WorkflowSummary>>,
    total: RwSignal<u64>,
    last_page: RwSignal<u64>,
    loading: RwSignal<bool>,
    general_error: RwSignal<Option<String>>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.is_empty() {
            general_error.set(Some(
                "Authentication is required to load workflows.".to_string(),
            ));
            loading.set(false);
            return;
        }

        loading.set(true);
        general_error.set(None);
        leptos::task::spawn_local(async move {
            match WorkflowApiClient::fetch_workflows(page, PAGE_SIZE, &token).await {
                Ok(response) => {
                    workflows.set(response.data);
                    total.set(response.pagination.total);
                    last_page.set(response.pagination.last_page);
                }
                Err(error) => general_error.set(Some(error)),
            }
            loading.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        page,
        token,
        workflows,
        total,
        last_page,
        loading,
        general_error,
    );
}

fn start_delete_workflow(
    id: String,
    token: String,
    page: RwSignal<u64>,
    workflows: RwSignal<Vec<WorkflowSummary>>,
    total: RwSignal<u64>,
    delete_modal_open: RwSignal<bool>,
    workflow_to_delete: RwSignal<Option<WorkflowSummary>>,
    deleting: RwSignal<bool>,
    general_error: RwSignal<Option<String>>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.is_empty() {
            general_error.set(Some(
                "Authentication is required to delete workflows.".to_string(),
            ));
            return;
        }

        deleting.set(true);
        general_error.set(None);
        leptos::task::spawn_local(async move {
            match WorkflowApiClient::delete_workflow(&id, &token).await {
                Ok(()) => {
                    workflows.update(|items| items.retain(|wf| wf.id != id));
                    total.update(|count| *count = count.saturating_sub(1));
                    delete_modal_open.set(false);
                    workflow_to_delete.set(None);

                    if workflows.get_untracked().is_empty() && page.get_untracked() > 1 {
                        page.update(|current_page| *current_page -= 1);
                    }
                }
                Err(error) => general_error.set(Some(error)),
            }
            deleting.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        id,
        token,
        page,
        workflows,
        total,
        delete_modal_open,
        workflow_to_delete,
        deleting,
        general_error,
    );
}

fn start_toggle_workflow(
    id: String,
    next_state: bool,
    token: String,
    workflows: RwSignal<Vec<WorkflowSummary>>,
    general_error: RwSignal<Option<String>>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.is_empty() {
            general_error.set(Some(
                "Authentication is required to update workflows.".to_string(),
            ));
            return;
        }

        general_error.set(None);
        leptos::task::spawn_local(async move {
            match WorkflowApiClient::toggle_active(&id, next_state, &token).await {
                Ok(updated) => {
                    workflows.update(|list| {
                        if let Some(item) = list.iter_mut().find(|w| w.id == id) {
                            item.is_active = updated.is_active;
                        }
                    });
                }
                Err(error) => general_error.set(Some(error)),
            }
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, next_state, token, workflows, general_error);
}

#[component]
pub fn WorkflowIndexPage() -> impl IntoView {
    let auth_context = use_context::<AuthContext>().expect("AuthContext should be provided");
    let workflows = RwSignal::new(Vec::<WorkflowSummary>::new());
    let total = RwSignal::new(0_u64);
    let page = RwSignal::new(1_u64);
    let last_page = RwSignal::new(1_u64);
    let loading = RwSignal::new(true);
    let general_error = RwSignal::new(Option::<String>::None);
    let delete_modal_open = RwSignal::new(false);
    let workflow_to_delete = RwSignal::new(None::<WorkflowSummary>);
    let deleting = RwSignal::new(false);
    let auth_token = auth_context.auth_token;

    Effect::new(move |_| {
        start_fetch_workflows(
            page.get(),
            auth_token.get(),
            workflows,
            total,
            last_page,
            loading,
            general_error,
        );
    });

    view! {
        <div class="min-h-full bg-slate-50 px-4 py-6 sm:px-6 lg:px-8">
            <div class="mx-auto max-w-7xl">
                <div class="mb-8 flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                    <div>
                        <h1 class="text-3xl font-semibold tracking-tight text-slate-900">"Workflows"</h1>
                        <p class="mt-2 text-sm text-slate-500">"Manage triggered automation rules across entities."</p>
                    </div>
                    <a
                        href="/admin/workflows/create"
                        class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                    >
                        <i data-feather="plus" class="h-4 w-4"></i>
                        "Create workflow"
                    </a>
                </div>

                <Show when=move || general_error.get().is_some() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <i data-feather="alert-circle" class="mt-0.5 h-4 w-4 shrink-0"></i>
                        <span>{move || general_error.get().unwrap_or_default()}</span>
                    </div>
                </Show>

                <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                    <div class="flex items-center justify-between border-b border-slate-200 px-5 py-4 sm:px-6">
                        <div>
                            <h2 class="text-base font-semibold text-slate-900">"All workflows"</h2>
                            <p class="mt-1 text-sm text-slate-500">
                                <span>{move || total.get()}</span> " total"
                            </p>
                        </div>
                        <Show when=move || loading.get() fallback=|| ()>
                            <div class="flex items-center gap-2 text-sm text-slate-500">
                                <i data-feather="loader" class="h-4 w-4 animate-spin"></i>
                                "Loading workflows..."
                            </div>
                        </Show>
                    </div>

                    <div class="overflow-x-auto">
                        <table class="min-w-full divide-y divide-slate-200">
                            <thead class="bg-slate-50">
                                <tr>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500 sm:px-6">"Name"</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">"Trigger"</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">"Status"</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">"Actions"</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">"Updated"</th>
                                    <th scope="col" class="px-5 py-3 text-right text-xs font-semibold uppercase tracking-wide text-slate-500 sm:px-6">"Actions"</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-slate-100 bg-white">
                                <Show when=move || loading.get() fallback=|| ()>
                                    <For
                                        each=|| vec![0_u8, 1, 2]
                                        key=|index| *index
                                        let:_index
                                    >
                                        <tr class="animate-pulse">
                                            <td class="whitespace-nowrap px-5 py-4 sm:px-6"><div class="h-4 w-28 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-4 w-28 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-6 w-20 rounded-full bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-4 w-12 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-4 w-24 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4 text-right sm:px-6"><div class="ml-auto h-9 w-20 rounded-lg bg-slate-200"></div></td>
                                        </tr>
                                    </For>
                                </Show>

                                <Show when=move || !loading.get() && !workflows.get().is_empty() fallback=|| ()>
                                    <For
                                        each=move || workflows.get()
                                        key=|wf| wf.id.clone()
                                        let:workflow
                                    >
                                        {
                                            let id = workflow.id.clone();
                                            let name = workflow.name.clone();
                                            let entity_type = workflow.trigger.entity_type.clone();
                                            let event_name = workflow.trigger.event.to_string();
                                            let actions_count = workflow.actions.len();
                                            let updated_at = format_date(&workflow.updated_at);
                                            let is_active_val = workflow.is_active;

                                            let wf_for_delete = workflow.clone();
                                            let id_for_toggle = id.clone();

                                            view! {
                                                <tr class="transition hover:bg-slate-50">
                                                    <td class="whitespace-nowrap px-5 py-4 sm:px-6">
                                                        <a href=format!("/admin/workflows/{id}/edit") class="font-medium text-slate-900 hover:text-primary-600">
                                                            {name}
                                                        </a>
                                                    </td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm text-slate-600">
                                                        <div class="flex flex-col">
                                                            <span class="font-medium text-slate-800">{entity_type}</span>
                                                            <span class="text-xs capitalize text-slate-500">{event_name}</span>
                                                        </div>
                                                    </td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm">
                                                        <button
                                                            type="button"
                                                            on:click=move |_| {
                                                                start_toggle_workflow(
                                                                    id_for_toggle.clone(),
                                                                    !is_active_val,
                                                                    auth_token.get_untracked(),
                                                                    workflows,
                                                                    general_error,
                                                                );
                                                            }
                                                            class=if is_active_val {
                                                                "inline-flex items-center gap-2 rounded-full px-2.5 py-1 text-xs font-medium bg-emerald-100 text-emerald-800"
                                                            } else {
                                                                "inline-flex items-center gap-2 rounded-full px-2.5 py-1 text-xs font-medium bg-slate-100 text-slate-700"
                                                            }
                                                        >
                                                            <span class=if is_active_val {
                                                                "h-2 w-2 rounded-full bg-emerald-500"
                                                            } else {
                                                                "h-2 w-2 rounded-full bg-slate-400"
                                                            }></span>
                                                            <span>{if is_active_val { "Active" } else { "Inactive" }}</span>
                                                        </button>
                                                    </td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm text-slate-600">{actions_count}</td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm text-slate-500">{updated_at}</td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-right sm:px-6">
                                                        <div class="flex items-center justify-end gap-2">
                                                            <a
                                                                href=format!("/admin/workflows/{id}/edit")
                                                                aria-label="Edit workflow"
                                                                title="Edit workflow"
                                                                class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white p-2 text-slate-700 transition hover:bg-slate-50 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                                                            >
                                                                <i data-feather="edit-3" class="h-4 w-4"></i>
                                                                <span class="sr-only">"Edit"</span>
                                                            </a>
                                                            <button
                                                                type="button"
                                                                on:click=move |_| {
                                                                    workflow_to_delete.set(Some(wf_for_delete.clone()));
                                                                    delete_modal_open.set(true);
                                                                }
                                                                aria-label="Delete workflow"
                                                                title="Delete workflow"
                                                                class="inline-flex items-center justify-center rounded-lg border border-red-200 bg-red-50 p-2 text-red-700 transition hover:bg-red-100 focus:outline-none focus:ring-2 focus:ring-red-500 focus:ring-offset-2"
                                                            >
                                                                <i data-feather="trash-2" class="h-4 w-4"></i>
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
                    </div>

                    <Show when=move || !loading.get() && workflows.get().is_empty() fallback=|| ()>
                        <div class="px-5 py-12 text-center sm:px-6">
                            <i data-feather="inbox" class="mx-auto h-10 w-10 text-slate-300"></i>
                            <h3 class="mt-3 text-base font-medium text-slate-900">"No workflows yet"</h3>
                            <p class="mt-1 text-sm text-slate-500">"Create an automation to react to entity changes."</p>
                        </div>
                    </Show>

                    <Show when=move || !loading.get() && (total.get() > 0) fallback=|| ()>
                        <div class="flex flex-col gap-3 border-t border-slate-200 px-5 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-6">
                            <p class="text-sm text-slate-500">
                                "Showing "
                                <span class="font-medium text-slate-700">
                                    {move || {
                                        let count = total.get();
                                        if count == 0 {
                                            0
                                        } else {
                                            (page.get() - 1) * PAGE_SIZE + 1
                                        }
                                    }}
                                </span>
                                " to "
                                <span class="font-medium text-slate-700">
                                    {move || (page.get() * PAGE_SIZE).min(total.get())}
                                </span>
                                " of "
                                <span class="font-medium text-slate-700">{move || total.get()}</span>
                            </p>
                            <div class="flex items-center gap-2">
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        if page.get() > 1 && !loading.get() {
                                            page.update(|current_page| *current_page -= 1);
                                        }
                                    }
                                    disabled={move || page.get() <= 1 || loading.get()}
                                    class="inline-flex items-center gap-2 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-100 disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-400"
                                >
                                    <i data-feather="chevron-left" class="h-4 w-4"></i>
                                    "Previous"
                                </button>
                                <span class="px-2 text-sm text-slate-600">
                                    "Page "
                                    <span class="font-semibold text-slate-800">{move || page.get()}</span>
                                    " of "
                                    <span class="font-semibold text-slate-800">{move || last_page.get()}</span>
                                </span>
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-2 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-100 disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-400"
                                    on:click=move |_| {
                                        if page.get() < last_page.get() && !loading.get() {
                                            page.update(|current_page| *current_page += 1);
                                        }
                                    }
                                    disabled={move || page.get() >= last_page.get() || loading.get()}
                                >
                                    "Next"
                                    <i data-feather="chevron-right" class="h-4 w-4"></i>
                                </button>
                            </div>
                        </div>
                    </Show>
                </div>
            </div>

            <Show when=move || delete_modal_open.get() && workflow_to_delete.get().is_some() fallback=|| ()>
                <div class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 px-4">
                    <div class="w-full max-w-md rounded-xl border border-slate-200 bg-white p-6 shadow-xl">
                        <div class="flex items-start gap-3">
                            <div class="rounded-full bg-red-100 p-2 text-red-600">
                                <i data-feather="alert-triangle" class="h-5 w-5"></i>
                            </div>
                            <div class="flex-1">
                                <h3 class="text-lg font-semibold text-slate-900">"Delete workflow"</h3>
                                <p class="mt-2 text-sm text-slate-600">
                                    "Are you sure you want to delete "
                                    <span class="font-medium text-slate-900">
                                        {move || workflow_to_delete.get().map(|w| w.name).unwrap_or_default()}
                                    </span>
                                    "? This action cannot be undone."
                                </p>
                            </div>
                        </div>
                        <div class="mt-6 flex justify-end gap-3">
                            <button
                                type="button"
                                on:click=move |_| {
                                    delete_modal_open.set(false);
                                    workflow_to_delete.set(None);
                                }
                                class="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
                            >
                                "Cancel"
                            </button>
                            <button
                                type="button"
                                on:click=move |_| {
                                    if let Some(wf) = workflow_to_delete.get_untracked() {
                                        start_delete_workflow(
                                            wf.id,
                                            auth_token.get_untracked(),
                                            page,
                                            workflows,
                                            total,
                                            delete_modal_open,
                                            workflow_to_delete,
                                            deleting,
                                            general_error,
                                        );
                                    }
                                }
                                disabled=move || deleting.get()
                                class="rounded-lg bg-red-600 px-4 py-2 text-sm font-semibold text-white hover:bg-red-500 disabled:cursor-not-allowed disabled:opacity-60"
                            >
                                <Show when=move || !deleting.get() fallback=|| ()>
                                    <span>"Delete workflow"</span>
                                </Show>
                                <Show when=move || deleting.get() fallback=|| ()>
                                    <span>"Deleting..."</span>
                                </Show>
                            </button>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}
