use crate::interfaces::web::components::icon::{Icon, IconName};
use crate::interfaces::web::protected_routes::AuthContext;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use rust_i18n::t;
use std::collections::HashMap;

#[cfg(target_arch = "wasm32")]
use super::email_template_types::UpdateEmailTemplatePayload;
#[cfg(target_arch = "wasm32")]
use super::email_template_utils::normalize_optional_text;
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::EmailTemplateApiClient;
#[cfg(target_arch = "wasm32")]
use leptos_router::hooks::use_navigate;

#[component]
pub fn EmailTemplateEditPage() -> impl IntoView {
    let params = use_params_map();
    let template_id = move || params.read().get("id").unwrap_or_default();

    let name = RwSignal::new(String::new());
    let subject = RwSignal::new(String::new());
    let body_html = RwSignal::new(String::new());
    let body_plain = RwSignal::new(String::new());

    let loading = RwSignal::new(true);
    let submitting = RwSignal::new(false);
    let general_error = RwSignal::new(Option::<String>::None);
    let field_errors = RwSignal::new(HashMap::<String, String>::new());

    let auth_context = use_context::<AuthContext>();

    let auth_context_for_token = auth_context.clone();
    let auth_context_for_effect = auth_context.clone();

    let auth_token = Signal::derive(move || {
        auth_context_for_token
            .as_ref()
            .map(|ctx| ctx.auth_token.get())
            .unwrap_or_default()
    });

    // ---- initial data fetch ----
    Effect::new(move |_| {
        let id_val = template_id();
        if id_val.is_empty() {
            return;
        }

        let token = auth_context_for_effect
            .as_ref()
            .map(|ctx| ctx.auth_token.get())
            .unwrap_or_default();

        #[cfg(target_arch = "wasm32")]
        {
            loading.set(true);
            general_error.set(None);
            field_errors.set(HashMap::new());

            leptos::task::spawn_local(async move {
                match EmailTemplateApiClient::fetch_email_template(&id_val, &token).await {
                    Ok(template) => {
                        name.set(template.name);
                        subject.set(template.subject);
                        body_html.set(template.body_html);
                        body_plain.set(template.body_plain.unwrap_or_default());
                        loading.set(false);
                    }
                    Err((err_msg, err_fields)) => {
                        general_error.set(Some(err_msg));
                        field_errors.set(err_fields);
                        loading.set(false);
                    }
                }
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&id_val, &token);
        }
    });

    // ---- main form submit ----
    let on_main_submit = move |ev: SubmitEvent| {
        ev.prevent_default();

        let name_val = name.get().trim().to_string();
        let subject_val = subject.get().trim().to_string();

        let mut errors = HashMap::new();
        if name_val.is_empty() {
            errors.insert(
                "name".to_string(),
                t!("required").replace(":attribute", &t!("name")),
            );
        }
        if subject_val.is_empty() {
            errors.insert(
                "subject".to_string(),
                t!("required").replace(":attribute", &t!("subject")),
            );
        }

        if !errors.is_empty() {
            field_errors.set(errors);
            return;
        }

        field_errors.set(HashMap::new());
        general_error.set(None);
        submitting.set(true);

        let id_val = template_id();
        let token = auth_token.get();

        #[cfg(target_arch = "wasm32")]
        {
            let payload = UpdateEmailTemplatePayload {
                name: name_val,
                subject: subject_val,
                body_html: Some(body_html.get()),
                body_plain: normalize_optional_text(&body_plain.get()),
            };

            let navigate = use_navigate();
            leptos::task::spawn_local(async move {
                match EmailTemplateApiClient::update_email_template(&id_val, &payload, &token).await
                {
                    Ok(_) => {
                        navigate("/admin/email-templates", Default::default());
                    }
                    Err((err_msg, err_fields)) => {
                        if err_fields.is_empty() {
                            general_error.set(Some(err_msg));
                        }
                        field_errors.set(err_fields);
                        submitting.set(false);
                    }
                }
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (
                id_val,
                token,
                &name_val,
                &subject_val,
                &body_html,
                &body_plain,
            );
        }
    };

    view! {
        <div class="min-h-full bg-slate-50 px-4 py-6 sm:px-6 lg:px-8">
            <div class="mx-auto max-w-4xl">
                <div class="mb-8 flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                    <div>
                        <a
                            href="/admin/email-templates"
                            class="mb-3 inline-flex items-center gap-2 text-sm font-medium text-slate-500 transition hover:text-primary-600"
                        >
                            <Icon name=IconName::ArrowLeft class="h-4 w-4" />
                            {t!("back_to_templates")}
                        </a>
                        <h1 class="text-3xl font-semibold tracking-tight text-slate-900">
                            {t!("edit_email_template")}
                        </h1>
                        <p class="mt-2 max-w-2xl text-sm leading-6 text-slate-500">
                            {t!("edit_email_template_description")}
                        </p>
                    </div>
                </div>

                <Show when=move || general_error.get().is_some() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <Icon name=IconName::AlertCircle class="mt-0.5 h-4 w-4 shrink-0" />
                        <span>{move || general_error.get().unwrap_or_default()}</span>
                    </div>
                </Show>

                <Show
                    when=move || !loading.get()
                    fallback=move || {
                        view! {
                            <div class="rounded-xl border border-slate-200 bg-white px-6 py-16 text-center text-sm text-slate-500">
                                {t!("loading_template")}
                            </div>
                        }
                    }
                >
                    <form on:submit=on_main_submit class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                        <div class="grid gap-6 px-5 py-6 sm:px-8">
                            <div>
                                <label for="template-edit-name" class="mb-2 block text-sm font-medium text-slate-700">
                                    {t!("name")}
                                </label>
                                <input
                                    id="template-edit-name"
                                    name="name"
                                    type="text"
                                    prop:value=move || name.get()
                                    on:input=move |ev| name.set(event_target_value(&ev))
                                    class=move || {
                                        if field_errors.get().contains_key("name") {
                                            "w-full rounded-lg border border-red-400 ring-2 ring-red-100 focus:border-red-500 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400"
                                        } else {
                                            "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                        }
                                    }
                                    aria-invalid=move || if field_errors.get().contains_key("name") { "true" } else { "false" }
                                    autocomplete="off"
                                />
                                {move || {
                                    field_errors.get().get("name").cloned().map(|msg| {
                                        view! {
                                            <p class="mt-2 text-xs font-medium text-red-600">{msg}</p>
                                        }
                                    })
                                }}
                            </div>

                            <div>
                                <label for="template-edit-subject" class="mb-2 block text-sm font-medium text-slate-700">
                                    {t!("subject")}
                                </label>
                                <input
                                    id="template-edit-subject"
                                    name="subject"
                                    type="text"
                                    prop:value=move || subject.get()
                                    on:input=move |ev| subject.set(event_target_value(&ev))
                                    class=move || {
                                        if field_errors.get().contains_key("subject") {
                                            "w-full rounded-lg border border-red-400 ring-2 ring-red-100 focus:border-red-500 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400"
                                        } else {
                                            "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                        }
                                    }
                                    aria-invalid=move || if field_errors.get().contains_key("subject") { "true" } else { "false" }
                                    autocomplete="off"
                                />
                                {move || {
                                    field_errors.get().get("subject").cloned().map(|msg| {
                                        view! {
                                            <p class="mt-2 text-xs font-medium text-red-600">{msg}</p>
                                        }
                                    })
                                }}
                            </div>

                            <div>
                                <label for="template-edit-body-html" class="mb-2 block text-sm font-medium text-slate-700">
                                    {t!("html_body")}
                                </label>
                                <textarea
                                    id="template-edit-body-html"
                                    name="body_html"
                                    prop:value=move || body_html.get()
                                    on:input=move |ev| body_html.set(event_target_value(&ev))
                                    rows="8"
                                    class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                ></textarea>
                            </div>

                            <div>
                                <label for="template-edit-body-plain" class="mb-2 block text-sm font-medium text-slate-700">
                                    {t!("plain_text_body")}
                                </label>
                                <textarea
                                    id="template-edit-body-plain"
                                    name="body_plain"
                                    prop:value=move || body_plain.get()
                                    on:input=move |ev| body_plain.set(event_target_value(&ev))
                                    rows="6"
                                    class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                ></textarea>
                            </div>
                        </div>

                        <div class="flex flex-col-reverse gap-3 border-t border-slate-200 bg-slate-50 px-5 py-4 sm:flex-row sm:justify-end sm:px-8">
                            <a
                                href="/admin/email-templates"
                                class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                            >
                                {t!("cancel")}
                            </a>
                            <button
                                type="submit"
                                disabled=move || submitting.get()
                                class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60"
                            >
                                <Show
                                    when=move || submitting.get()
                                    fallback=move || {
                                        view! {
                                            <Icon name=IconName::Save class="h-4 w-4" />
                                            <span>{t!("save_changes")}</span>
                                        }
                                    }
                                >
                                    <i data-feather="loader" class="h-4 w-4 animate-spin"></i>
                                    <span>{t!("saving")}</span>
                                </Show>
                            </button>
                        </div>
                    </form>
                </Show>
            </div>
        </div>
    }
}
