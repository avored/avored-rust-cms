use crate::interfaces::web::components::icon::{Icon, IconName};
use crate::interfaces::web::protected_routes::AuthContext;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use rust_i18n::t;
use std::collections::HashMap;

#[cfg(target_arch = "wasm32")]
use super::email_template_types::CreateEmailTemplatePayload;
#[cfg(target_arch = "wasm32")]
use super::email_template_utils::normalize_optional_text;
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::EmailTemplateApiClient;

#[component]
pub fn EmailTemplateCreatePage() -> impl IntoView {
    let auth_context = use_context::<AuthContext>().expect("AuthContext should be provided");
    let navigate = use_navigate();

    let name = RwSignal::new(String::new());
    let subject = RwSignal::new(String::new());
    let body_html = RwSignal::new("<h1>Hello {{ user.first_name }}</h1>".to_string());
    let body_plain = RwSignal::new("Hello {{ user.first_name }}".to_string());

    let submitting = RwSignal::new(false);
    let general_error = RwSignal::new(Option::<String>::None);
    let field_errors = RwSignal::new(HashMap::<String, String>::new());

    let on_submit_form = move |ev: SubmitEvent| {
        ev.prevent_default();

        #[cfg(target_arch = "wasm32")]
        {
            if submitting.get() {
                return;
            }

            let template_name = name.get().trim().to_string();
            let template_subject = subject.get().trim().to_string();
            let template_body_html = body_html.get();
            let template_body_plain = normalize_optional_text(&body_plain.get());

            general_error.set(None);
            field_errors.set(HashMap::new());

            let token = auth_context.auth_token.get();
            let nav = navigate.clone();

            submitting.set(true);

            leptos::task::spawn_local(async move {
                let payload = CreateEmailTemplatePayload {
                    name: template_name,
                    subject: template_subject,
                    body_html: Some(template_body_html),
                    body_plain: template_body_plain,
                };

                match EmailTemplateApiClient::create_email_template(&payload, &token).await {
                    Ok(()) => {
                        nav("/admin/email-templates", Default::default());
                    }
                    Err((err_msg, err_fields)) => {
                        if err_fields.is_empty() {
                            general_error.set(Some(err_msg));
                        }
                        field_errors.set(err_fields);
                    }
                }

                submitting.set(false);
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (
                &submitting,
                &general_error,
                &field_errors,
                &name,
                &subject,
                &body_html,
                &body_plain,
                &auth_context,
                &navigate,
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
                            {t!("create_email_template")}
                        </h1>
                        <p class="mt-2 max-w-2xl text-sm leading-6 text-slate-500">
                            {t!("create_email_template_description")}
                        </p>
                    </div>
                </div>

                <Show when=move || general_error.get().is_some() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">

                        <Icon name=IconName::AlertCircle class="mt-0.5 h-4 w-4 shrink-0" />
                        <span>{move || general_error.get().unwrap_or_default()}</span>
                    </div>
                </Show>

                <form on:submit=on_submit_form class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                    <div class="grid gap-6 px-5 py-6 sm:px-8">
                        <div>
                            <label for="template-name" class="mb-2 block text-sm font-medium text-slate-700">
                                {t!("name")}
                            </label>
                            <input
                                id="template-name"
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
                                placeholder="Welcome Campaign"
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
                            <label for="template-subject" class="mb-2 block text-sm font-medium text-slate-700">
                                {t!("subject")}
                            </label>
                            <input
                                id="template-subject"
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
                                placeholder="Welcome to our store"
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
                            <label for="template-body-html" class="mb-2 block text-sm font-medium text-slate-700">
                                {t!("html_body")}
                            </label>
                            <textarea
                                id="template-body-html"
                                name="body_html"
                                prop:value=move || body_html.get()
                                on:input=move |ev| body_html.set(event_target_value(&ev))
                                rows="8"
                                class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                placeholder="<h1>Hello {{ user.first_name }}</h1>"
                            ></textarea>
                        </div>

                        <div>
                            <label for="template-body-plain" class="mb-2 block text-sm font-medium text-slate-700">
                                {t!("plain_text_body")}
                            </label>
                            <textarea
                                id="template-body-plain"
                                name="body_plain"
                                prop:value=move || body_plain.get()
                                on:input=move |ev| body_plain.set(event_target_value(&ev))
                                rows="6"
                                class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                placeholder="Hello {{ user.first_name }}"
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
                            <Show when=move || !submitting.get() fallback=|| view! { <Icon name=IconName::Loader class="h-4 w-4 animate-spin" /> }>
                                <Icon name=IconName::Save class="h-4 w-4" />
                            </Show>
                            <Show when=move || !submitting.get() fallback=|| view! { <span>{t!("creating")}</span> }>
                                <span>{t!("create_template")}</span>
                            </Show>
                        </button>
                    </div>
                </form>
            </div>
        </div>
    }
}
