use leptos::ev::{KeyboardEvent, MouseEvent, SubmitEvent};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::interfaces::web::protected_routes::AuthContext;

#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;
#[cfg(target_arch = "wasm32")]
use leptos_router::hooks::use_navigate;

use super::entity_types::{AttributeDraft, EntityDetailResponse};
use super::entity_utils::to_identifier;

#[cfg(target_arch = "wasm32")]
use super::entity_types::{ApiErrorResponse, parse_api_error};

// ---------------------------------------------------------------------------
// API payload types (edit-specific)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
struct UpdateEntityAttributeItem {
    name: String,
    identifier: String,
    data_type: String,
    field_type: String,
    is_new: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct UpdateEntityPayload {
    name: String,
    attributes: Vec<UpdateEntityAttributeItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SaveIdentifierPayload {
    identifier: String,
}

// ---------------------------------------------------------------------------
// API requests
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
async fn fetch_entity_request(
    entity_id: &str,
    token: &str,
) -> Result<EntityDetailResponse, (String, HashMap<String, String>)> {
    let response = Request::get(&format!("/api/v1/admin/entities/{entity_id}"))
        .header("Accept", "application/json")
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| (format!("Network error loading entity: {e}"), HashMap::new()))?;

    if !response.ok() {
        let status = response.status();
        let body = response.json::<ApiErrorResponse>().await.ok();
        return Err(parse_api_error(body, status, "Loading entity"));
    }

    response.json::<EntityDetailResponse>().await.map_err(|e| {
        (
            format!("Failed to parse entity response: {e}"),
            HashMap::new(),
        )
    })
}

#[cfg(target_arch = "wasm32")]
async fn save_identifier_request(
    entity_id: &str,
    identifier: &str,
    token: &str,
) -> Result<(), (String, HashMap<String, String>)> {
    let payload = SaveIdentifierPayload {
        identifier: identifier.to_string(),
    };

    let response = Request::put(&format!("/api/v1/admin/entities/{entity_id}/identifier"))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .header("Authorization", &format!("Bearer {token}"))
        .json(&payload)
        .map_err(|e| (format!("Failed to serialize identifier payload: {e}"), HashMap::new()))?
        .send()
        .await
        .map_err(|e| (format!("Network error saving identifier: {e}"), HashMap::new()))?;

    if !response.ok() {
        let status = response.status();
        let body = response.json::<ApiErrorResponse>().await.ok();
        return Err(parse_api_error(body, status, "Saving identifier"));
    }

    Ok(())
}

#[cfg(target_arch = "wasm32")]
async fn update_entity_request(
    entity_id: &str,
    payload: UpdateEntityPayload,
    token: &str,
) -> Result<(), (String, HashMap<String, String>)> {
    let response = Request::put(&format!("/api/v1/admin/entities/{entity_id}"))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .header("Authorization", &format!("Bearer {token}"))
        .json(&payload)
        .map_err(|e| (format!("Failed to serialize update payload: {e}"), HashMap::new()))?
        .send()
        .await
        .map_err(|e| (format!("Network error saving entity: {e}"), HashMap::new()))?;

    if !response.ok() {
        let status = response.status();
        let body = response.json::<ApiErrorResponse>().await.ok();
        return Err(parse_api_error(body, status, "Updating entity"));
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Component
// ---------------------------------------------------------------------------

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
    let modal_identifier_touched = RwSignal::new(false);
    let modal_error = RwSignal::new(Option::<String>::None);

    let next_client_id = RwSignal::new(1_usize);

    let auth_context = use_context::<AuthContext>();

    // Clone before moving into the Signal::derive closure so we still have
    // auth_context available for the Effect below.
    let auth_context_for_token = auth_context.clone();
    let auth_context_for_effect = auth_context.clone();

    // Derive the auth token once so it can be captured in handlers without
    // calling use_context() inside event callbacks.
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
                match fetch_entity_request(&id_val, &token).await {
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
        modal_identifier_touched.set(false);
        modal_error.set(None);
        modal_draft.set(AttributeDraft::default());
        modal_open.set(true);
    };

    let open_edit_modal = move |attr_id: String| {
        if let Some(attr) = attributes.get().into_iter().find(|a| a.id == attr_id) {
            editing_attribute_id.set(Some(attr.id.clone()));
            editing_attribute_is_new.set(attr.is_new);
            modal_identifier_touched.set(true);
            modal_error.set(None);
            modal_draft.set(attr);
            modal_open.set(true);
        }
    };

    let close_modal = move || {
        modal_open.set(false);
        editing_attribute_id.set(None);
        editing_attribute_is_new.set(false);
        modal_identifier_touched.set(false);
        modal_error.set(None);
        modal_draft.set(AttributeDraft::default());
    };

    let remove_attribute = move |attr_id: String| {
        attributes.update(|list| {
            list.retain(|a| a.id != attr_id);
        });
    };

    // ---- modal submit ----

    let on_modal_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let draft = modal_draft.get();
        let trimmed_name = draft.name.trim().to_string();
        let trimmed_identifier = draft.identifier.trim().to_string();

        if trimmed_name.is_empty() || trimmed_identifier.is_empty() {
            modal_error.set(Some(
                "Attribute name and identifier are required.".to_string(),
            ));
            return;
        }

        if let Some(target_id) = editing_attribute_id.get() {
            attributes.update(|list| {
                if let Some(item) = list.iter_mut().find(|a| a.id == target_id) {
                    item.name = trimmed_name;
                    item.identifier = trimmed_identifier;
                    item.data_type = draft.data_type;
                    item.field_type = draft.field_type;
                }
            });
        } else {
            let id = format!("attr_new_{}", next_client_id.get());
            next_client_id.update(|n| *n += 1);

            let new_attr = AttributeDraft {
                id,
                name: trimmed_name,
                identifier: trimmed_identifier,
                data_type: draft.data_type,
                field_type: draft.field_type,
                is_new: true,
            };

            attributes.update(|list| {
                list.push(new_attr);
            });
        }

        close_modal();
    };

    // ---- main form submit ----

    let on_main_submit = move |ev: SubmitEvent| {
        ev.prevent_default();

        let name_val = name.get().trim().to_string();

        let mut errors = HashMap::new();
        if name_val.is_empty() {
            errors.insert("name".to_string(), "Name is required".to_string());
        }

        if !errors.is_empty() {
            field_errors.set(errors);
            return;
        }

        field_errors.set(HashMap::new());
        general_error.set(None);
        submitting.set(true);

        let id_val = entity_id();
        let payload_attributes: Vec<UpdateEntityAttributeItem> = attributes
            .get()
            .into_iter()
            .map(|a| UpdateEntityAttributeItem {
                name: a.name,
                identifier: a.identifier,
                data_type: a.data_type,
                field_type: a.field_type,
                is_new: a.is_new,
            })
            .collect();

        let payload = UpdateEntityPayload {
            name: name_val,
            attributes: payload_attributes,
        };

        let token = auth_token.get();

        #[cfg(target_arch = "wasm32")]
        {
            let navigate = use_navigate();
            leptos::task::spawn_local(async move {
                match update_entity_request(&id_val, payload, &token).await {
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
            let _ = (id_val, payload, token);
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
                            {t!("entity_name_help")}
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
                                                    "Edit"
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
                                                                "Identifier is required".to_string(),
                                                            );
                                                        });
                                                        return;
                                                    }

                                                    let id_val = entity_id();
                                                    // Use the pre-derived token signal — no use_context() here.
                                                    let token = auth_token.get();

                                                    #[cfg(target_arch = "wasm32")]
                                                    {
                                                        identifier_submitting.set(true);
                                                        general_error.set(None);
                                                        field_errors.update(|map| {
                                                            map.remove("identifier");
                                                        });

                                                        leptos::task::spawn_local(async move {
                                                            match save_identifier_request(&id_val, &current_identifier, &token).await {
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
                                                "Save"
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
                                                "Cancel"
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
                                    <h2 class="text-base font-semibold text-slate-900">"Attributes"</h2>
                                    <p class="mt-1 text-sm text-slate-500">"Add the fields needed to describe this entity."</p>
                                </div>
                                <button
                                    type="button"
                                    on:click=open_add_modal
                                    class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                                >
                                    <i data-feather="plus" class="h-4 w-4"></i>
                                    "Add attribute"
                                </button>
                            </div>

                            <div class="mt-6 space-y-3">
                                <Show
                                    when=move || !attributes.get().is_empty()
                                    fallback=move || {
                                        view! {
                                            <div class="rounded-xl border border-dashed border-slate-300 bg-white px-4 py-8 text-center">
                                                <i data-feather="layers" class="mx-auto h-8 w-8 text-slate-300"></i>
                                                <h3 class="mt-3 text-sm font-semibold text-slate-900">"No attributes yet"</h3>
                                                <p class="mt-1 text-sm text-slate-500">"Start with the first field for this entity."</p>
                                                <button
                                                    type="button"
                                                    on:click=open_add_modal
                                                    class="mt-4 inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                                                >
                                                    "Add your first attribute"
                                                </button>
                                            </div>
                                        }
                                    }
                                >
                                    <div class="space-y-3">
                                        {move || {
                                            attributes.get().into_iter().map(|attribute| {
                                                let attr_id_for_edit = attribute.id.clone();
                                                let attr_id_for_remove = attribute.id.clone();
                                                let edit_click = move |_| open_edit_modal(attr_id_for_edit.clone());
                                                let remove_click = move |_| remove_attribute(attr_id_for_remove.clone());

                                                view! {
                                                    <div class="flex flex-col gap-3 rounded-xl border border-slate-200 bg-white p-4 sm:flex-row sm:items-center sm:justify-between">
                                                        <div>
                                                            <div class="flex items-center gap-2">
                                                                <p class="font-medium text-slate-900">{attribute.name}</p>
                                                                <span class="rounded-full bg-primary-50 px-2 py-0.5 text-[11px] font-medium text-primary-700">{attribute.field_type}</span>
                                                            </div>
                                                            <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-slate-500">
                                                                <span class="rounded bg-slate-100 px-2 py-1 font-mono">{attribute.identifier}</span>
                                                                <span class="rounded bg-slate-100 px-2 py-1">{attribute.data_type}</span>
                                                            </div>
                                                        </div>
                                                        <div class="flex items-center gap-2">
                                                            <button
                                                                type="button"
                                                                on:click=edit_click
                                                                class="inline-flex items-center justify-center gap-2 rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                                                            >
                                                                <i data-feather="edit-3" class="h-4 w-4"></i>
                                                                "Edit"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                on:click=remove_click
                                                                class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                                                            >
                                                                "Remove"
                                                            </button>
                                                        </div>
                                                    </div>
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

                // Attribute modal
                <Show when=move || modal_open.get() fallback=|| ()>
                    {
                        let do_close_modal = close_modal;

                        view! {
                            <div
                                class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 px-4"
                                tabindex="-1"
                                on:keydown=move |ev: KeyboardEvent| {
                                    if ev.key() == "Escape" {
                                        do_close_modal();
                                    }
                                }
                            >
                                <div
                                    class="w-full max-w-2xl rounded-xl bg-white p-6 shadow-xl"
                                    role="dialog"
                                    aria-modal="true"
                                    aria-labelledby="attribute-modal-title"
                                    on:click=|ev: MouseEvent| ev.stop_propagation()
                                >
                                    <div class="flex items-start justify-between gap-4">
                                        <div>
                                            <h2 id="attribute-modal-title" class="text-lg font-semibold text-slate-900">
                                                {move || if editing_attribute_id.get().is_some() { "Edit attribute" } else { "Add attribute" }}
                                            </h2>
                                            <p class="mt-1 text-sm text-slate-500">"Define the field details for this entity."</p>
                                        </div>
                                        <button
                                            type="button"
                                            on:click=move |_| do_close_modal()
                                            class="rounded-lg border border-slate-300 bg-white p-2 text-slate-500 transition hover:bg-slate-50 hover:text-slate-700"
                                            aria-label="Close attribute modal"
                                        >
                                            <i data-feather="x" class="h-4 w-4"></i>
                                        </button>
                                    </div>

                                    <Show when=move || modal_error.get().is_some() fallback=|| ()>
                                        <div class="mt-4 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700">
                                            <i data-feather="alert-circle" class="mt-0.5 h-4 w-4 shrink-0"></i>
                                            <span>{move || modal_error.get().unwrap_or_default()}</span>
                                        </div>
                                    </Show>

                                    <form on:submit=on_modal_submit class="mt-6 space-y-5">
                                        <div class="grid gap-5 md:grid-cols-2">
                                            <div class="md:col-span-2">
                                                <label for="attribute-name" class="mb-2 block text-sm font-medium text-slate-700">"Name"</label>
                                                <input
                                                    id="attribute-name"
                                                    type="text"
                                                    prop:value=move || modal_draft.get().name
                                                    on:input=move |ev| {
                                                        let val = event_target_value(&ev);
                                                        modal_draft.update(|d| {
                                                            d.name = val.clone();
                                                            if !modal_identifier_touched.get() && editing_attribute_is_new.get() {
                                                                d.identifier = to_identifier(&val);
                                                            }
                                                        });
                                                    }
                                                    class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                                    placeholder="Attribute name"
                                                />
                                            </div>

                                            <div>
                                                <label for="attribute-identifier" class="mb-2 block text-sm font-medium text-slate-700">"Identifier"</label>
                                                <input
                                                    id="attribute-identifier"
                                                    type="text"
                                                    prop:value=move || modal_draft.get().identifier
                                                    on:input=move |ev| {
                                                        let val = event_target_value(&ev);
                                                        modal_identifier_touched.set(true);
                                                        modal_draft.update(|d| {
                                                            d.identifier = val;
                                                        });
                                                    }
                                                    disabled=move || !editing_attribute_is_new.get()
                                                    class=move || {
                                                        let base = "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 font-mono text-sm text-slate-900 outline-none transition placeholder:font-sans placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100 disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-500";
                                                        if !editing_attribute_is_new.get() {
                                                            format!("{base} cursor-not-allowed bg-slate-100 text-slate-500")
                                                        } else {
                                                            base.to_string()
                                                        }
                                                    }
                                                    placeholder="attribute_identifier"
                                                />
                                            </div>

                                            <div>
                                                <label for="attribute-data-type" class="mb-2 block text-sm font-medium text-slate-700">"Data type"</label>
                                                <select
                                                    id="attribute-data-type"
                                                    prop:value=move || modal_draft.get().data_type
                                                    on:change=move |ev| {
                                                        let val = event_target_value(&ev);
                                                        modal_draft.update(|d| {
                                                            d.data_type = val;
                                                        });
                                                    }
                                                    class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                                >
                                                    <option value="string">"string"</option>
                                                    <option value="integer">"integer"</option>
                                                    <option value="boolean">"boolean"</option>
                                                    <option value="date">"date"</option>
                                                    <option value="json">"json"</option>
                                                </select>
                                            </div>

                                            <div class="md:col-span-2">
                                                <label for="attribute-field-type" class="mb-2 block text-sm font-medium text-slate-700">"Field type"</label>
                                                <select
                                                    id="attribute-field-type"
                                                    prop:value=move || modal_draft.get().field_type
                                                    on:change=move |ev| {
                                                        let val = event_target_value(&ev);
                                                        modal_draft.update(|d| {
                                                            d.field_type = val;
                                                        });
                                                    }
                                                    class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                                >
                                                    <option value="text">"text"</option>
                                                    <option value="textarea">"textarea"</option>
                                                    <option value="number">"number"</option>
                                                    <option value="checkbox">"checkbox"</option>
                                                    <option value="select">"select"</option>
                                                    <option value="date">"date"</option>
                                                </select>
                                            </div>
                                        </div>

                                        <div class="flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
                                            <button
                                                type="button"
                                                on:click=move |_| do_close_modal()
                                                class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 transition hover:bg-slate-100"
                                            >
                                                {t!("cancel")}
                                            </button>
                                            <button
                                                type="submit"
                                                class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                                            >
                                                <Show
                                                    when=move || editing_attribute_id.get().is_some()
                                                    fallback=move || {
                                                        view! {
                                                            <i data-feather="plus" class="h-4 w-4"></i>
                                                            <span>"Add attribute"</span>
                                                        }
                                                    }
                                                >
                                                    <i data-feather="save" class="h-4 w-4"></i>
                                                    <span>"Save changes"</span>
                                                </Show>
                                            </button>
                                        </div>
                                    </form>
                                </div>
                            </div>
                        }
                    }
                </Show>

            </div>
        </div>
    }
}
