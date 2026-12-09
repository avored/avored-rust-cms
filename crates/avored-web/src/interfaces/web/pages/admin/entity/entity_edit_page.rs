use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use rust_i18n::t;
use std::collections::HashMap;

use crate::interfaces::web::protected_routes::AuthContext;

#[cfg(target_arch = "wasm32")]
use leptos_router::hooks::use_navigate;

use super::components::{AttributeCard, AttributeModal};
use super::entity_types::AttributeDraft;

#[cfg(target_arch = "wasm32")]
use super::entity_types::{UpdateEntityAttributeItem, UpdateEntityPayload};
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::EntityApiClient;

#[component]
pub fn EntityEditPage() -> impl IntoView {
    let params = use_params_map();
    let entity_id = move || params.read().get("id").unwrap_or_default();

    let name = RwSignal::new(String::new());
    let identifier = RwSignal::new(String::new());
    let original_identifier = RwSignal::new(String::new());
    let identifier_enabled = RwSignal::new(false);
    let identifier_submitting = RwSignal::new(false);

    let loading = RwSignal::new(true);
    let submitting = RwSignal::new(false);
    let general_error = RwSignal::new(Option::<String>::None);
    let field_errors = RwSignal::new(HashMap::<String, String>::new());

    let attributes = RwSignal::new(Vec::<AttributeDraft>::new());

    // Modal state
    let modal_open = RwSignal::new(false);
    let editing_attribute_id = RwSignal::new(Option::<String>::None);
    let editing_attribute_is_new = RwSignal::new(false);
    let modal_draft = RwSignal::new(AttributeDraft::default());
    let modal_error = RwSignal::new(Option::<String>::None);

    let next_client_id = RwSignal::new(1_usize);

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
        let id_val = entity_id();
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
                match EntityApiClient::fetch_entity(&id_val, &token).await {
                    Ok(entity) => {
                        name.set(entity.name);
                        identifier.set(entity.identifier.clone());
                        original_identifier.set(entity.identifier);
                        identifier_enabled.set(false);

                        let mapped_attrs = entity
                            .attributes
                            .into_iter()
                            .map(|a| AttributeDraft {
                                id: a.id,
                                name: a.name,
                                identifier: a.identifier,
                                data_type: a.data_type,
                                field_type: a.field_type,
                                is_required: a.is_required,
                                config: a.config,
                                is_new: false,
                            })
                            .collect();
                        attributes.set(mapped_attrs);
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

    // ---- modal helpers ----

    let open_add_modal = move |_| {
        editing_attribute_id.set(None);
        editing_attribute_is_new.set(true);
        modal_error.set(None);
        modal_draft.set(AttributeDraft::default());
        modal_open.set(true);
    };

    let open_edit_modal = move |attr: AttributeDraft| {
        editing_attribute_id.set(Some(attr.id.clone()));
        editing_attribute_is_new.set(attr.is_new);
        modal_error.set(None);
        modal_draft.set(attr);
        modal_open.set(true);
    };

    let close_modal = move || {
        modal_open.set(false);
        editing_attribute_id.set(None);
        editing_attribute_is_new.set(false);
        modal_error.set(None);
        modal_draft.set(AttributeDraft::default());
    };

    let on_modal_save = move |draft: AttributeDraft| {
        if let Some(target_id) = editing_attribute_id.get() {
            attributes.update(|list| {
                if let Some(item) = list.iter_mut().find(|a| a.id == target_id) {
                    item.name = draft.name;
                    item.identifier = draft.identifier;
                    item.data_type = draft.data_type;
                    item.field_type = draft.field_type;
                    item.is_required = draft.is_required;
                    item.config = draft.config;
                }
            });
        } else {
            let id = format!("attr_new_{}", next_client_id.get());
            next_client_id.update(|n| *n += 1);

            let mut new_attr = draft;
            new_attr.id = id;
            new_attr.is_new = true;

            attributes.update(|list| {
                list.push(new_attr);
            });
        }

        close_modal();
    };

    let remove_attribute = move |attr_id: String| {
        attributes.update(|list| {
            list.retain(|a| a.id != attr_id);
        });
    };

    // ---- main form submit ----

    let on_main_submit = move |ev: SubmitEvent| {
        ev.prevent_default();

        let name_val = name.get().trim().to_string();

        let mut errors = HashMap::new();
        if name_val.is_empty() {
            errors.insert(
                "name".to_string(),
                t!("required").replace(":attribute", &t!("name")),
            );
        }

        if !errors.is_empty() {
            field_errors.set(errors);
            return;
        }

        field_errors.set(HashMap::new());
        general_error.set(None);
        submitting.set(true);

        let id_val = entity_id();
        let token = auth_token.get();

        #[cfg(target_arch = "wasm32")]
        {
            let payload_attributes: Vec<UpdateEntityAttributeItem> = attributes
                .get()
                .into_iter()
                .map(|a| UpdateEntityAttributeItem {
                    id: if a.is_new { None } else { Some(a.id) },
                    name: a.name,
                    identifier: a.identifier,
                    data_type: a.data_type,
                    field_type: a.field_type,
                    is_required: a.is_required,
                    config: a.config,
                    is_new: a.is_new,
                })
                .collect();

            let payload = UpdateEntityPayload {
                name: name_val,
                attributes: payload_attributes,
            };

            let navigate = use_navigate();
            leptos::task::spawn_local(async move {
                match EntityApiClient::update_entity(&id_val, &payload, &token).await {
                    Ok(_) => {
                        navigate("/admin/entity", Default::default());
                    }
                    Err((err_msg, err_fields)) => {
                        general_error.set(Some(err_msg));
                        field_errors.set(err_fields);
                        submitting.set(false);
                    }
                }
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (id_val, token, &name_val, &attributes);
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
                            <i data-feather="arrow-left" class="h-4 w-4"></i>
                            {t!("back_to_entities")}
                        </a>
                        <h1 class="text-3xl font-semibold tracking-tight text-slate-900">
                            {t!("edit_entity")}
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

                <Show
                    when=move || !loading.get()
                    fallback=move || {
                        view! {
                            <div class="rounded-xl border border-slate-200 bg-white px-6 py-16 text-center text-sm text-slate-500">
                                {t!("loading_entity")}
                            </div>
                        }
                    }
                >
                    <form on:submit=on_main_submit class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                        <div class="border-b border-slate-200 px-5 py-5 sm:px-8">
                            <h2 class="text-base font-semibold text-slate-900">
                                {t!("entity_details")}
                            </h2>
                            <p class="mt-1 text-sm text-slate-500">
                                {t!("entity_name_help")}
                            </p>
                        </div>

                        <div class="grid gap-6 px-5 py-6 sm:px-8 md:grid-cols-2">
                            <div class="md:col-span-2">
                                <label for="edit-entity-name" class="mb-2 block text-sm font-medium text-slate-700">
                                    {t!("name")}
                                </label>
                                <input
                                    id="edit-entity-name"
                                    name="name"
                                    type="text"
                                    prop:value=move || name.get()
                                    on:input=move |ev| name.set(event_target_value(&ev))
                                    aria-invalid=move || if field_errors.get().contains_key("name") { "true" } else { "false" }
                                    class=move || {
                                        if field_errors.get().contains_key("name") {
                                            "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-red-500 ring-2 ring-red-100"
                                        } else {
                                            "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                        }
                                    }
                                    autocomplete="off"
                                />
                                {move || field_errors.get().get("name").cloned().map(|err| {
                                    view! {
                                        <p class="mt-2 text-xs font-medium text-red-600">{err}</p>
                                    }
                                })}
                            </div>

                            <div>
                                <div class="mb-2 flex items-center justify-between gap-3">
                                    <label for="edit-entity-identifier" class="block text-sm font-medium text-slate-700">
                                        {t!("identifier")}
                                    </label>
                                    <Show
                                        when=move || identifier_enabled.get()
                                        fallback=move || {
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| identifier_enabled.set(true)
                                                    class="rounded border border-slate-300 bg-white px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50"
                                                >
                                                    {t!("edit")}
                                                </button>
                                            }
                                        }
                                    >
                                        <div class="flex items-center gap-2">
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    let current_identifier = identifier.get().trim().to_string();
                                                    if current_identifier.is_empty() {
                                                        field_errors.update(|map| {
                                                            map.insert(
                                                                "identifier".to_string(),
                                                                t!("required").replace(":attribute", &t!("identifier")),
                                                            );
                                                        });
                                                        return;
                                                    }

                                                    let id_val = entity_id();
                                                    let token = auth_token.get();

                                                    #[cfg(target_arch = "wasm32")]
                                                    {
                                                        identifier_submitting.set(true);
                                                        general_error.set(None);
                                                        field_errors.update(|map| {
                                                            map.remove("identifier");
                                                        });

                                                        leptos::task::spawn_local(async move {
                                                            match EntityApiClient::save_identifier(&id_val, &current_identifier, &token).await {
                                                                Ok(_) => {
                                                                    original_identifier.set(current_identifier.clone());
                                                                    identifier.set(current_identifier);
                                                                    identifier_enabled.set(false);
                                                                    identifier_submitting.set(false);
                                                                }
                                                                Err((err_msg, err_fields)) => {
                                                                    general_error.set(Some(err_msg));
                                                                    field_errors.set(err_fields);
                                                                    identifier_submitting.set(false);
                                                                }
                                                            }
                                                        });
                                                    }

                                                    #[cfg(not(target_arch = "wasm32"))]
                                                    {
                                                        let _ = (&id_val, &current_identifier, &token);
                                                    }
                                                }
                                                disabled=move || identifier_submitting.get()
                                                class="rounded bg-primary-600 px-2 py-1 text-xs font-medium text-white hover:bg-primary-700 disabled:cursor-not-allowed disabled:opacity-60"
                                            >
                                                {t!("save_changes")}
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    identifier.set(original_identifier.get());
                                                    identifier_enabled.set(false);
                                                    field_errors.update(|map| {
                                                        map.remove("identifier");
                                                    });
                                                }
                                                disabled=move || identifier_submitting.get()
                                                class="rounded border border-slate-300 bg-white px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
                                            >
                                                {t!("cancel")}
                                            </button>
                                        </div>
                                    </Show>
                                </div>
                                <input
                                    id="edit-entity-identifier"
                                    name="identifier"
                                    type="text"
                                    prop:value=move || identifier.get()
                                    on:input=move |ev| identifier.set(event_target_value(&ev))
                                    disabled=move || !identifier_enabled.get()
                                    aria-invalid=move || if field_errors.get().contains_key("identifier") { "true" } else { "false" }
                                    class=move || {
                                        let base = "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 font-mono text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100 disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-500";
                                        if field_errors.get().contains_key("identifier") {
                                            format!("{base} border-red-400 ring-2 ring-red-100 focus:border-red-500")
                                        } else {
                                            base.to_string()
                                        }
                                    }
                                    autocomplete="off"
                                />
                                {move || field_errors.get().get("identifier").cloned().map(|err| {
                                    view! {
                                        <p class="mt-2 text-xs font-medium text-red-600">{err}</p>
                                    }
                                })}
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
                                    on:click=open_add_modal
                                    class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                                >
                                    <i data-feather="plus" class="h-4 w-4"></i>
                                    {t!("add_attribute")}
                                </button>
                            </div>

                            <div class="mt-6 space-y-3">
                                <Show
                                    when=move || !attributes.get().is_empty()
                                    fallback=move || {
                                        view! {
                                            <div class="rounded-xl border border-dashed border-slate-300 bg-white px-4 py-8 text-center">
                                                <i data-feather="layers" class="mx-auto h-8 w-8 text-slate-300"></i>
                                                <h3 class="mt-3 text-sm font-semibold text-slate-900">{t!("no_attributes_yet")}</h3>
                                                <p class="mt-1 text-sm text-slate-500">{t!("no_attributes_description")}</p>
                                                <button
                                                    type="button"
                                                    on:click=open_add_modal
                                                    class="mt-4 inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                                                >
                                                    {t!("add_first_attribute")}
                                                </button>
                                            </div>
                                        }
                                    }
                                >
                                    <div class="space-y-3">
                                        {move || {
                                            attributes.get().into_iter().map(|attribute| {
                                                view! {
                                                    <AttributeCard
                                                        attribute=attribute
                                                        on_edit=open_edit_modal
                                                        on_remove=remove_attribute
                                                    />
                                                }
                                            }).collect_view()
                                        }}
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
                                <Show
                                    when=move || submitting.get()
                                    fallback=move || {
                                        view! {
                                            <i data-feather="save" class="h-4 w-4"></i>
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

                <AttributeModal
                    is_open=modal_open.into()
                    draft=modal_draft
                    is_new=editing_attribute_is_new.into()
                    error_message=modal_error
                    on_close=close_modal
                    on_save=on_modal_save
                />
            </div>
        </div>
    }
}
