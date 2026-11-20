use std::collections::HashMap;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use rust_i18n::t;
use serde::{Deserialize, Serialize};

use crate::interfaces::web::protected_routes::AuthContext;

#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;

use super::entity_types::AttributeDraft;
use super::entity_utils::to_identifier;

#[cfg(target_arch = "wasm32")]
use super::entity_types::{ApiErrorResponse, parse_api_error};

// ---------------------------------------------------------------------------
// API payload types (create-specific)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CreateEntityPayload {
    name: String,
    identifier: String,
    attributes: Vec<AttributeDraft>,
}

// ---------------------------------------------------------------------------
// API request
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
async fn create_entity_request(
    payload: CreateEntityPayload,
    token: &str,
) -> Result<(), (String, HashMap<String, String>)> {
    let response = Request::post("/api/v1/admin/entities")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .header("Authorization", &format!("Bearer {token}"))
        .json(&payload)
        .map_err(|e| (format!("Failed to serialize entity request: {e}"), HashMap::new()))?
        .send()
        .await
        .map_err(|e| (format!("Network error creating entity: {e}"), HashMap::new()))?;

    if response.ok() {
        Ok(())
    } else {
        let status = response.status();
        let body = response.json::<ApiErrorResponse>().await.ok();
        Err(parse_api_error(body, status, "Creating entity"))
    }
}

// ---------------------------------------------------------------------------
// Component
// ---------------------------------------------------------------------------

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
    let modal_identifier_touched = RwSignal::new(false);
    let modal_error = RwSignal::new(Option::<String>::None);

    // ---- handlers ----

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

    let do_close_modal = move || {
        modal_open.set(false);
        editing_attribute_id.set(None);
        modal_draft.set(AttributeDraft::default());
        modal_identifier_touched.set(false);
        modal_error.set(None);
    };

    let open_create_attribute_modal = move |_| {
        modal_draft.set(AttributeDraft::default());
        editing_attribute_id.set(None);
        modal_identifier_touched.set(false);
        modal_error.set(None);
        modal_open.set(true);
    };

    let open_edit_attribute_modal = move |attr: AttributeDraft| {
        editing_attribute_id.set(Some(attr.id.clone()));
        modal_draft.set(attr);
        modal_identifier_touched.set(true);
        modal_error.set(None);
        modal_open.set(true);
    };

    let close_modal = move |_| {
        do_close_modal();
    };

    let handle_modal_name_input = move |ev: leptos::ev::Event| {
        let val = event_target_value(&ev);
        modal_draft.update(|d| {
            d.name = val.clone();
            if !modal_identifier_touched.get() {
                d.identifier = to_identifier(&val);
            }
        });
    };

    let handle_modal_identifier_input = move |ev: leptos::ev::Event| {
        modal_identifier_touched.set(true);
        let val = event_target_value(&ev);
        modal_draft.update(|d| d.identifier = val);
    };

    let handle_modal_data_type_change = move |ev: leptos::ev::Event| {
        let val = event_target_value(&ev);
        modal_draft.update(|d| d.data_type = val);
    };

    let handle_modal_field_type_change = move |ev: leptos::ev::Event| {
        let val = event_target_value(&ev);
        modal_draft.update(|d| d.field_type = val);
    };

    let save_modal_attribute = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let draft = modal_draft.get();
        let attr_name = draft.name.trim().to_string();
        let attr_identifier = draft.identifier.trim().to_string();

        if attr_name.is_empty() || attr_identifier.is_empty() {
            modal_error.set(Some("Attribute name and identifier are required.".to_string()));
            return;
        }

        let edit_id = editing_attribute_id.get();
        if let Some(id) = edit_id {
            attributes.update(|list| {
                for item in list.iter_mut() {
                    if item.id == id {
                        item.name = attr_name.clone();
                        item.identifier = attr_identifier.clone();
                        item.data_type = draft.data_type.clone();
                        item.field_type = draft.field_type.clone();
                        break;
                    }
                }
            });
        } else {
            let n = next_client_id.get() + 1;
            next_client_id.set(n);
            let new_id = format!("attr_new_{n}");

            attributes.update(|list| {
                list.push(AttributeDraft {
                    id: new_id,
                    name: attr_name,
                    identifier: attr_identifier,
                    data_type: draft.data_type,
                    field_type: draft.field_type,
                    is_new: true,
                });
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

                match create_entity_request(payload, &token).await {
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
            let _ = (&submitting, &general_error, &field_errors, &name, &identifier, &attributes, &auth_context, &navigate);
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
                            <p id="entity-name-help" class="mt-2 text-xs text-slate-500">"The display name shown throughout the admin."</p>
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
                                <h2 class="text-base font-semibold text-slate-900">"Attributes"</h2>
                                <p class="mt-1 text-sm text-slate-500">"Add the fields needed to describe this entity."</p>
                            </div>
                            <button
                                type="button"
                                on:click=open_create_attribute_modal
                                class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                            >
                                <i data-feather="plus" class="h-4 w-4"></i>
                                "Add attribute"
                            </button>
                        </div>

                        <div class="mt-6 space-y-3">
                            <Show
                                when=move || attributes.get().is_empty()
                                fallback=move || {
                                    attributes.get().into_iter().map(|attribute| {
                                        let attr_for_edit = attribute.clone();
                                        let attr_id_for_delete = attribute.id.clone();
                                        view! {
                                            <div class="flex flex-col gap-3 rounded-xl border border-slate-200 bg-white p-4 sm:flex-row sm:items-center sm:justify-between">
                                                <div>
                                                    <div class="flex items-center gap-2">
                                                        <p class="font-medium text-slate-900">{attribute.name.clone()}</p>
                                                        <span class="rounded-full bg-primary-50 px-2 py-0.5 text-[11px] font-medium text-primary-700">
                                                            {attribute.field_type.clone()}
                                                        </span>
                                                    </div>
                                                    <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-slate-500">
                                                        <span class="rounded bg-slate-100 px-2 py-1 font-mono">{attribute.identifier.clone()}</span>
                                                        <span class="rounded bg-slate-100 px-2 py-1">{attribute.data_type.clone()}</span>
                                                    </div>
                                                </div>
                                                <div class="flex items-center gap-2">
                                                    <button
                                                        type="button"
                                                        on:click=move |_| open_edit_attribute_modal(attr_for_edit.clone())
                                                        class="inline-flex items-center justify-center gap-2 rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                                                    >
                                                        <i data-feather="edit-3" class="h-4 w-4"></i>
                                                        "Edit"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| remove_attribute(attr_id_for_delete.clone())
                                                        class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                                                    >
                                                        "Remove"
                                                    </button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()
                                }
                            >
                                <div class="rounded-xl border border-dashed border-slate-300 bg-white px-4 py-8 text-center">
                                    <i data-feather="layers" class="mx-auto h-8 w-8 text-slate-300"></i>
                                    <h3 class="mt-3 text-sm font-semibold text-slate-900">"No attributes yet"</h3>
                                    <p class="mt-1 text-sm text-slate-500">"Start with the first field for this entity."</p>
                                    <button
                                        type="button"
                                        on:click=open_create_attribute_modal
                                        class="mt-4 inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                                    >
                                        "Add your first attribute"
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

                // Attribute modal
                <Show when=move || modal_open.get() fallback=|| ()>
                    <div
                        class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 px-4"
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Escape" {
                                do_close_modal();
                            }
                        }
                    >
                        <div
                            class="w-full max-w-2xl rounded-xl bg-white p-6 shadow-xl"
                            on:click=|ev: leptos::ev::MouseEvent| ev.stop_propagation()
                            role="dialog"
                            aria-modal="true"
                            aria-labelledby="attribute-modal-title"
                        >
                            <div class="flex items-start justify-between gap-4">
                                <div>
                                    <h2 id="attribute-modal-title" class="text-lg font-semibold text-slate-900">
                                        {move || if editing_attribute_id.get().is_none() { "Add attribute" } else { "Edit attribute" }}
                                    </h2>
                                    <p class="mt-1 text-sm text-slate-500">"Define the field details for this entity."</p>
                                </div>
                                <button
                                    type="button"
                                    on:click=close_modal
                                    class="rounded-lg border border-slate-300 bg-white p-2 text-slate-500 transition hover:bg-slate-50 hover:text-slate-700"
                                    aria-label="Close attribute modal"
                                >
                                    <i data-feather="x" class="h-4 w-4"></i>
                                </button>
                            </div>

                            <Show when=move || modal_error.get().is_some() fallback=|| ()>
                                <div class="mt-4 rounded-md border border-red-200 bg-red-50 p-3 text-sm text-red-700">
                                    {move || modal_error.get().unwrap_or_default()}
                                </div>
                            </Show>

                            <form on:submit=save_modal_attribute class="mt-6 space-y-5">
                                <div class="grid gap-5 md:grid-cols-2">
                                    <div class="md:col-span-2">
                                        <label for="attribute-name" class="mb-2 block text-sm font-medium text-slate-700">"Name"</label>
                                        <input
                                            id="attribute-name"
                                            type="text"
                                            prop:value=move || modal_draft.get().name
                                            on:input=handle_modal_name_input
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
                                            on:input=handle_modal_identifier_input
                                            class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 font-mono text-sm text-slate-900 outline-none transition placeholder:font-sans placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                            placeholder="attribute_identifier"
                                        />
                                    </div>

                                    <div>
                                        <label for="attribute-data-type" class="mb-2 block text-sm font-medium text-slate-700">"Data type"</label>
                                        <select
                                            id="attribute-data-type"
                                            prop:value=move || modal_draft.get().data_type
                                            on:change=handle_modal_data_type_change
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
                                            on:change=handle_modal_field_type_change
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
                                        on:click=close_modal
                                        class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 transition hover:bg-slate-100"
                                    >
                                        {t!("cancel")}
                                    </button>
                                    <button
                                        type="submit"
                                        class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                                    >
                                        <Show when=move || editing_attribute_id.get().is_none() fallback=|| ()>
                                            <i data-feather="plus" class="h-4 w-4"></i>
                                            <span>"Add attribute"</span>
                                        </Show>
                                        <Show when=move || editing_attribute_id.get().is_some() fallback=|| ()>
                                            <i data-feather="save" class="h-4 w-4"></i>
                                            <span>"Save changes"</span>
                                        </Show>
                                    </button>
                                </div>
                            </form>
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}
