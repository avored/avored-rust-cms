use crate::interfaces::web::components::icon::{Icon, IconName};
use crate::interfaces::web::protected_routes::AuthContext;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use rust_i18n::t;
use std::collections::HashMap;

use super::components::{AttributeCard, AttributeModal};
use super::entity_types::AttributeDraft;
use super::entity_utils::to_identifier;

#[cfg(target_arch = "wasm32")]
use super::entity_types::CreateEntityPayload;
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::EntityApiClient;

#[component]
pub fn EntityCreatePage() -> impl IntoView {
    let auth_context = use_context::<AuthContext>().expect("AuthContext should be provided");
    let navigate = use_navigate();

    let name = RwSignal::new(String::new());
    let identifier = RwSignal::new(String::new());
    let identifier_touched = RwSignal::new(false);
    let attributes = RwSignal::new(Vec::<AttributeDraft>::new());
    let next_client_id = RwSignal::new(0_usize);

    let submitting = RwSignal::new(false);
    let general_error = RwSignal::new(Option::<String>::None);
    let field_errors = RwSignal::new(HashMap::<String, String>::new());

    // Attribute modal state
    let modal_open = RwSignal::new(false);
    let editing_attribute_id = RwSignal::new(Option::<String>::None);
    let modal_draft = RwSignal::new(AttributeDraft::default());
    let modal_error = RwSignal::new(Option::<String>::None);

    let handle_name_input = move |ev: leptos::ev::Event| {
        let val = event_target_value(&ev);
        name.set(val.clone());
        if !identifier_touched.get() {
            identifier.set(to_identifier(&val));
        }
    };

    let handle_identifier_input = move |ev: leptos::ev::Event| {
        identifier_touched.set(true);
        identifier.set(event_target_value(&ev));
    };

    let open_create_attribute_modal = move |_| {
        modal_draft.set(AttributeDraft::default());
        editing_attribute_id.set(None);
        modal_error.set(None);
        modal_open.set(true);
    };

    let open_edit_attribute_modal = move |attr: AttributeDraft| {
        editing_attribute_id.set(Some(attr.id.clone()));
        modal_draft.set(attr);
        modal_error.set(None);
        modal_open.set(true);
    };

    let close_modal = move || {
        modal_open.set(false);
        editing_attribute_id.set(None);
        modal_draft.set(AttributeDraft::default());
        modal_error.set(None);
    };

    let on_modal_save = move |draft: AttributeDraft| {
        let edit_id = editing_attribute_id.get();
        if let Some(id) = edit_id {
            attributes.update(|list| {
                if let Some(item) = list.iter_mut().find(|a| a.id == id) {
                    item.name = draft.name;
                    item.identifier = draft.identifier;
                    item.data_type = draft.data_type;
                    item.field_type = draft.field_type;
                    item.is_required = draft.is_required;
                    item.config = draft.config;
                }
            });
        } else {
            let n = next_client_id.get() + 1;
            next_client_id.set(n);
            let mut new_attr = draft;
            new_attr.id = format!("attr_new_{n}");
            new_attr.is_new = true;

            attributes.update(|list| {
                list.push(new_attr);
            });
        }

        modal_open.set(false);
        editing_attribute_id.set(None);
        modal_draft.set(AttributeDraft::default());
        modal_error.set(None);
    };

    let remove_attribute = move |attr_id: String| {
        attributes.update(|list| {
            list.retain(|a| a.id != attr_id);
        });
    };

    let on_submit_form = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();

        #[cfg(target_arch = "wasm32")]
        {
            if submitting.get() {
                return;
            }

            general_error.set(None);
            field_errors.set(HashMap::new());

            let entity_name = name.get().trim().to_string();
            let entity_identifier = identifier.get().trim().to_string();
            let attrs = attributes.get();
            let token = auth_context.auth_token.get();
            let nav = navigate.clone();

            submitting.set(true);

            leptos::task::spawn_local(async move {
                let payload = CreateEntityPayload {
                    name: entity_name,
                    identifier: entity_identifier,
                    attributes: attrs,
                };

                match EntityApiClient::create_entity(&payload, &token).await {
                    Ok(()) => {
                        nav("/admin/entity", Default::default());
                    }
                    Err((err_msg, err_fields)) => {
                        general_error.set(Some(err_msg));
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
                &identifier,
                &attributes,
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
                            href="/admin/entity"
                            class="mb-3 inline-flex items-center gap-2 text-sm font-medium text-slate-500 transition hover:text-primary-600"
                        >
                            <Icon name=IconName::ArrowLeft class="h-4 w-4" />
                            {t!("back_to_entities")}
                        </a>
                        <h1 class="text-3xl font-semibold tracking-tight text-slate-900">
                            {t!("create_entity")}
                        </h1>
                        <p class="mt-2 max-w-2xl text-sm leading-6 text-slate-500">
                            {t!("create_entity_description")}
                        </p>
                    </div>
                </div>

                <Show when=move || general_error.get().is_some() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <i data-feather="alert-circle" class="mt-0.5 h-4 w-4 shrink-0"></i>
                        <span>{move || general_error.get().unwrap_or_default()}</span>
                    </div>
                </Show>

                <form on:submit=on_submit_form class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                    <div class="border-b border-slate-200 px-5 py-5 sm:px-8">
                        <h2 class="text-base font-semibold text-slate-900">
                            {t!("entity_details")}
                        </h2>
                        <p class="mt-1 text-sm text-slate-500">
                            {t!("give_entity_clear_name")}
                        </p>
                    </div>

                    <div class="grid gap-6 px-5 py-6 sm:px-8 md:grid-cols-2">
                        <div class="md:col-span-2">
                            <label for="entity-name" class="mb-2 block text-sm font-medium text-slate-700">
                                {t!("name")}
                            </label>
                            <input
                                id="entity-name"
                                name="name"
                                type="text"
                                prop:value=move || name.get()
                                on:input=handle_name_input
                                class=move || {
                                    if field_errors.get().contains_key("name") {
                                        "w-full rounded-lg border border-red-400 ring-2 ring-red-100 focus:border-red-500 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400"
                                    } else {
                                        "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                    }
                                }
                                aria-invalid=move || if field_errors.get().contains_key("name") { "true" } else { "false" }
                                aria-describedby="entity-name-help entity-name-error"
                                autocomplete="off"
                                placeholder={t!("entity_name_placeholder")}
                            />
                            <p id="entity-name-help" class="mt-2 text-xs text-slate-500">{t!("entity_name_help")}</p>
                            {move || {
                                field_errors.get().get("name").cloned().map(|msg| {
                                    view! {
                                        <p id="entity-name-error" class="mt-2 text-xs font-medium text-red-600">{msg}</p>
                                    }
                                })
                            }}
                        </div>

                        <div>
                            <label for="entity-identifier" class="mb-2 block text-sm font-medium text-slate-700">
                                {t!("identifier")}
                            </label>
                            <input
                                id="entity-identifier"
                                name="identifier"
                                type="text"
                                prop:value=move || identifier.get()
                                on:input=handle_identifier_input
                                class=move || {
                                    if field_errors.get().contains_key("identifier") {
                                        "w-full rounded-lg border border-red-400 ring-2 ring-red-100 focus:border-red-500 px-3.5 py-2.5 font-mono text-sm text-slate-900 outline-none transition placeholder:font-sans placeholder:text-slate-400"
                                    } else {
                                        "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 font-mono text-sm text-slate-900 outline-none transition placeholder:font-sans placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                    }
                                }
                                aria-invalid=move || if field_errors.get().contains_key("identifier") { "true" } else { "false" }
                                aria-describedby="entity-identifier-help entity-identifier-error"
                                autocomplete="off"
                                placeholder={t!("entity_identifier_placeholder")}
                            />
                            {move || {
                                field_errors.get().get("identifier").cloned().map(|msg| {
                                    view! {
                                        <p id="entity-identifier-error" class="mt-2 text-xs font-medium text-red-600">{msg}</p>
                                    }
                                })
                            }}
                        </div>
                    </div>

                    <div class="border-t border-slate-200 bg-slate-50 px-5 py-6 sm:px-8">
                        <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                            <div>
                                <h2 class="text-base font-semibold text-slate-900">{t!("attributes")}</h2>
                                <p class="mt-1 text-sm text-slate-500">{t!("attributes_description")}</p>
                            </div>
                            <button
                                type="button"
                                on:click=open_create_attribute_modal
                                class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                            >
                                <i data-feather="plus" class="h-4 w-4"></i>
                                {t!("add_attribute")}
                            </button>
                        </div>

                        <div class="mt-6 space-y-3">
                            <Show
                                when=move || attributes.get().is_empty()
                                fallback=move || {
                                    attributes.get().into_iter().map(|attribute| {
                                        view! {
                                            <AttributeCard
                                                attribute=attribute
                                                on_edit=open_edit_attribute_modal
                                                on_remove=remove_attribute
                                            />
                                        }
                                    }).collect_view()
                                }
                            >
                                <div class="rounded-xl border border-dashed border-slate-300 bg-white px-4 py-8 text-center">
                                    <i data-feather="layers" class="mx-auto h-8 w-8 text-slate-300"></i>
                                    <h3 class="mt-3 text-sm font-semibold text-slate-900">{t!("no_attributes_yet")}</h3>
                                    <p class="mt-1 text-sm text-slate-500">{t!("no_attributes_description")}</p>
                                    <button
                                        type="button"
                                        on:click=open_create_attribute_modal
                                        class="mt-4 inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                                    >
                                        {t!("add_first_attribute")}
                                    </button>
                                </div>
                            </Show>
                        </div>
                    </div>

                    <div class="flex flex-col-reverse gap-3 border-t border-slate-200 bg-slate-50 px-5 py-4 sm:flex-row sm:justify-end sm:px-8">
                        <a
                            href="/admin/entity"
                            class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                        >
                            {t!("cancel")}
                        </a>
                        <button
                            type="submit"
                            disabled=move || submitting.get()
                            class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60"
                        >
                            <Show when=move || !submitting.get() fallback=|| view! { <i data-feather="loader" class="h-4 w-4 animate-spin"></i> }>
                                <i data-feather="save" class="h-4 w-4"></i>
                            </Show>
                            <Show when=move || !submitting.get() fallback=|| view! { <span>{t!("creating")}</span> }>
                                <span>{t!("create_entity")}</span>
                            </Show>
                        </button>
                    </div>
                </form>

                <AttributeModal
                    is_open=modal_open.into()
                    draft=modal_draft
                    is_new=Signal::derive(move || editing_attribute_id.get().is_none())
                    error_message=modal_error
                    on_close=close_modal
                    on_save=on_modal_save
                />
            </div>
        </div>
    }
}
