use crate::interfaces::web::components::{Icon, IconName};
use crate::interfaces::web::protected_routes::AuthContext;
use leptos::prelude::*;
use rust_i18n::t;

use super::email_template_index_dto::EmailTemplateSummary;
use super::email_template_utils::format_date;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::EmailTemplateApiClient;

const PAGE_SIZE: u64 = 25;

// ---------------------------------------------------------------------------
// Spawn helpers (dual-target wrappers)
// ---------------------------------------------------------------------------

fn start_fetch_email_templates(
    page: u64,
    token: String,
    email_templates: RwSignal<Vec<EmailTemplateSummary>>,
    total: RwSignal<u64>,
    last_page: RwSignal<u64>,
    loading: RwSignal<bool>,
    general_error: RwSignal<Option<String>>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.is_empty() {
            general_error.set(Some(
                "Authentication is required to load email templates.".to_string(),
            ));
            loading.set(false);
            return;
        }

        loading.set(true);
        general_error.set(None);
        leptos::task::spawn_local(async move {
            match EmailTemplateApiClient::fetch_email_templates(page, PAGE_SIZE, &token).await {
                Ok(response) => {
                    email_templates.set(response.data);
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
        email_templates,
        total,
        last_page,
        loading,
        general_error,
    );
}

fn start_delete_email_template(
    id: String,
    token: String,
    page: RwSignal<u64>,
    email_templates: RwSignal<Vec<EmailTemplateSummary>>,
    total: RwSignal<u64>,
    delete_modal_open: RwSignal<bool>,
    email_template_to_delete: RwSignal<Option<EmailTemplateSummary>>,
    deleting: RwSignal<bool>,
    general_error: RwSignal<Option<String>>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.is_empty() {
            general_error.set(Some(
                "Authentication is required to delete email templates.".to_string(),
            ));
            return;
        }

        deleting.set(true);
        general_error.set(None);
        leptos::task::spawn_local(async move {
            match EmailTemplateApiClient::delete_email_template(&id, &token).await {
                Ok(()) => {
                    email_templates.update(|items| items.retain(|template| template.id != id));
                    total.update(|count| *count = count.saturating_sub(1));
                    delete_modal_open.set(false);
                    email_template_to_delete.set(None);

                    if email_templates.get_untracked().is_empty() && page.get_untracked() > 1 {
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
        email_templates,
        total,
        delete_modal_open,
        email_template_to_delete,
        deleting,
        general_error,
    );
}

// ---------------------------------------------------------------------------
// Component
// ---------------------------------------------------------------------------

#[component]
pub fn EmailTemplateIndexPage() -> impl IntoView {
    let auth_context = use_context::<AuthContext>().expect("AuthContext should be provided");
    let email_templates = RwSignal::new(Vec::<EmailTemplateSummary>::new());
    let total = RwSignal::new(0_u64);
    let page = RwSignal::new(1_u64);
    let last_page = RwSignal::new(1_u64);
    let loading = RwSignal::new(true);
    let general_error = RwSignal::new(Option::<String>::None);
    let delete_modal_open = RwSignal::new(false);
    let email_template_to_delete = RwSignal::new(None::<EmailTemplateSummary>);
    let deleting = RwSignal::new(false);
    let auth_token = auth_context.auth_token;

    Effect::new(move |_| {
        start_fetch_email_templates(
            page.get(),
            auth_token.get(),
            email_templates,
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
                        <h1 class="text-3xl font-semibold tracking-tight text-slate-900">
                            {t!("email_templates")}
                        </h1>
                    </div>
                    <a
                        href="/admin/email-templates/create"
                        class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                    >
                        <Icon name=IconName::Plus class="h-4 w-4" />
                        {t!("create_email_template")}
                    </a>
                </div>

                <Show
                    when=move || general_error.get().is_some()
                    fallback=|| ()
                >
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <Icon name=IconName::AlertCircle class="h-4 w-4" />
                        <span>{move || general_error.get().unwrap_or_default()}</span>
                    </div>
                </Show>

                <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                    <div class="flex items-center justify-between border-b border-slate-200 px-5 py-4 sm:px-6">
                        <div>
                            <h2 class="text-base font-semibold text-slate-900">
                                {t!("all_templates")}
                            </h2>
                            <p class="mt-1 text-sm text-slate-500">
                                <span>{move || total.get()}</span>
                                " "
                                {t!("total")}
                            </p>
                        </div>
                        <Show when=move || loading.get() fallback=|| ()>
                            <div class="flex items-center gap-2 text-sm text-slate-500">
                                <Icon name=IconName::Loader class="h-4 w-4 animate-spin" />
                                {t!("loading_templates")}
                            </div>
                        </Show>
                    </div>

                    <div class="overflow-x-auto">
                        <table class="min-w-full divide-y divide-slate-200">
                            <thead class="bg-slate-50">
                                <tr>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500 sm:px-6">{t!("name")}</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">{t!("subject")}</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">{t!("created")}</th>
                                    <th scope="col" class="px-5 py-3 text-left text-xs font-semibold uppercase tracking-wide text-slate-500">{t!("updated")}</th>
                                    <th scope="col" class="px-5 py-3 text-right text-xs font-semibold uppercase tracking-wide text-slate-500 sm:px-6">{t!("actions")}</th>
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
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-4 w-36 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-4 w-24 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4"><div class="h-4 w-24 rounded bg-slate-200"></div></td>
                                            <td class="whitespace-nowrap px-5 py-4 text-right sm:px-6"><div class="ml-auto h-9 w-20 rounded-lg bg-slate-200"></div></td>
                                        </tr>
                                    </For>
                                </Show>
                                <Show
                                    when=move || !loading.get() && !email_templates.get().is_empty()
                                    fallback=|| ()
                                >
                                    <For
                                        each=move || email_templates.get()
                                        key=|template| template.id.clone()
                                        let:template
                                    >
                                        {
                                            let id = template.id.clone();
                                            let name = template.name.clone();
                                            let subject = template.subject.clone();
                                            let created_at = format_date(&template.created_at);
                                            let updated_at = format_date(&template.updated_at);

                                            view! {
                                                <tr class="transition hover:bg-slate-50">
                                                    <td class="whitespace-nowrap px-5 py-4 sm:px-6">
                                                        <a
                                                            href=format!("/admin/email-templates/{id}/edit")
                                                            class="font-medium text-slate-900 hover:text-primary-600"
                                                        >
                                                            {name}
                                                        </a>
                                                    </td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm text-slate-600">
                                                        {subject}
                                                    </td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm text-slate-500">
                                                        {created_at}
                                                    </td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-sm text-slate-500">
                                                        {updated_at}
                                                    </td>
                                                    <td class="whitespace-nowrap px-5 py-4 text-right text-sm sm:px-6">
                                                        <div class="flex items-center justify-end gap-2">
                                                            <a
                                                                href=format!("/admin/email-templates/{id}/edit")
                                                                aria-label="Edit template"
                                                                title="Edit template"
                                                                class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white p-2 text-slate-700 transition hover:bg-slate-50 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                                                            >
                                                                <Icon name=IconName::Edit class="h-4 w-4" />
                                                                <span class="sr-only">
                                                                    {t!("edit")}
                                                                </span>
                                                            </a>
                                                            <button
                                                                type="button"
                                                                on:click=move |_| {
                                                                    email_template_to_delete.set(Some(template.clone()));
                                                                    delete_modal_open.set(true);
                                                                }
                                                                aria-label="Delete template"
                                                                title="Delete template"
                                                                class="inline-flex items-center justify-center rounded-lg border border-red-200 bg-red-50 p-2 text-red-700 transition hover:bg-red-100 focus:outline-none focus:ring-2 focus:ring-red-500 focus:ring-offset-2"
                                                            >
                                                                <Icon name=IconName::Trash class="h-4 w-4" />
                                                                <span class="sr-only">
                                                                    {t!("delete")}
                                                                </span>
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

                    <Show
                        when=move || !loading.get() && (total.get() > 0)
                        fallback=|| ()
                    >
                        <div class="flex flex-col gap-3 border-t border-slate-200 px-5 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-6">
                            <p class="text-sm text-slate-500">
                                {t!("showing")}
                                " "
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
                                " "
                                {t!("to")}
                                " "
                                <span class="font-medium text-slate-700">
                                    {move || (page.get() * PAGE_SIZE).min(total.get())}
                                </span>
                                " "
                                {t!("of")}
                                " "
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
                                    <Icon name=IconName::ArrowLeft class="h-4 w-4" />
                                    {t!("previous")}
                                </button>
                                <span class="px-2 text-sm text-slate-600">
                                    {t!("page")}
                                    " "
                                    <span class="font-semibold text-slate-800">{move || page.get()}</span>
                                    " "
                                    {t!("of")}
                                    " "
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
                                    {t!("next")}
                                    <Icon name=IconName::ArrowRight class="h-4 w-4" />
                                </button>
                            </div>
                        </div>
                    </Show>

                    <Show
                        when=move || !loading.get() && email_templates.get().is_empty()
                        fallback=|| ()
                    >
                        <div class="px-6 py-16 text-center">
                            <Icon name=IconName::Layers class="mx-auto h-8 w-8 text-slate-300" />
                            <h3 class="mt-3 text-sm font-semibold text-slate-900">
                                {t!("no_email_templates_yet")}
                            </h3>
                            <p class="mt-1 text-sm text-slate-500">
                                {t!("create_first_template")}
                            </p>
                        </div>
                    </Show>
                </div>

                // Delete confirmation modal
                <Show when=move || delete_modal_open.get() fallback=|| ()>
                    <div
                        class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 px-4"
                        on:click=move |_| {
                            delete_modal_open.set(false);
                            email_template_to_delete.set(None);
                        }
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Escape" {
                                delete_modal_open.set(false);
                                email_template_to_delete.set(None);
                            }
                        }
                    >
                        <div
                            class="w-full max-w-md rounded-xl bg-white p-6 shadow-xl"
                            on:click=|ev: leptos::ev::MouseEvent| ev.stop_propagation()
                            role="dialog"
                            aria-modal="true"
                            aria-labelledby="delete-email-template-title"
                        >
                            <h2 id="delete-email-template-title" class="text-lg font-semibold text-slate-900">
                                {t!("delete_email_template")}
                            </h2>
                            <p class="mt-2 text-sm leading-6 text-slate-500">
                                {t!("delete_email_template_description")}
                            </p>
                            <p class="mt-3 rounded-lg bg-slate-50 px-3 py-2 font-medium text-slate-700">
                                {move || email_template_to_delete.get().map(|template| template.name).unwrap_or_default()}
                            </p>
                            <div class="mt-6 flex justify-end gap-3">
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        delete_modal_open.set(false);
                                        email_template_to_delete.set(None);
                                    }
                                    class="rounded-lg border border-slate-300 px-4 py-2.5 text-sm font-medium text-slate-700 hover:bg-slate-50"
                                >
                                    {t!("cancel")}
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let Some(template) = email_template_to_delete.get_untracked() else {
                                            return;
                                        };
                                        start_delete_email_template(
                                            template.id,
                                            auth_token.get_untracked(),
                                            page,
                                            email_templates,
                                            total,
                                            delete_modal_open,
                                            email_template_to_delete,
                                            deleting,
                                            general_error,
                                        );
                                    }
                                    disabled=move || deleting.get()
                                    class="rounded-lg bg-red-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-red-700 disabled:cursor-not-allowed disabled:opacity-60"
                                >
                                    <Show when=move || !deleting.get() fallback=|| ()>
                                        <span>{t!("delete_template")}</span>
                                    </Show>
                                    <Show when=move || deleting.get() fallback=|| ()>
                                        <span>{t!("deleting")}</span>
                                    </Show>
                                </button>
                            </div>
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}
