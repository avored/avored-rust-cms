use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};
use serde_json::Value;
use std::collections::HashMap;

use crate::interfaces::web::components::{CollectionRecordFields, Icon, IconName};
use crate::interfaces::web::pages::admin::entity::entity_types::{
    EntityOption,
};
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::entity::entity_types::{
    DataType, FieldType,
};
use crate::interfaces::web::protected_routes::AuthContext;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::{CollectionApiClient, EntityApiClient};

#[cfg(target_arch = "wasm32")]
fn normalize_form_value(
    value: Option<&Value>,
    field_type: FieldType,
    data_type: DataType,
) -> Value {
    let default = if field_type == FieldType::Checkbox {
        Value::Bool(false)
    } else if field_type == FieldType::Number || data_type == DataType::Integer {
        Value::from(0)
    } else {
        Value::String(String::new())
    };
    let Some(value) = value else {
        return default;
    };

    let value = match value {
        Value::Object(object) if object.len() == 1 => {
            let Some((kind, inner)) = object.iter().next() else {
                return default;
            };
            if matches!(kind.as_str(), "String" | "Bool" | "Number" | "Null")
                && !inner.is_object()
                && !inner.is_array()
            {
                inner.clone()
            } else {
                value.clone()
            }
        }
        other => other.clone(),
    };

    if value.is_null() {
        return default;
    }

    if field_type == FieldType::Checkbox {
        return Value::Bool(match value {
            Value::Bool(value) => value,
            Value::String(value) => value.parse::<bool>().unwrap_or(!value.is_empty()),
            Value::Number(value) => value.as_i64().unwrap_or_default() != 0,
            _ => false,
        });
    }

    if field_type == FieldType::Number || data_type == DataType::Integer {
        return match value {
            Value::Number(value) => Value::Number(value),
            Value::String(value) if data_type == DataType::Integer => value
                .parse::<i64>()
                .map(Value::from)
                .unwrap_or(Value::String(value)),
            Value::String(value) => value
                .parse::<f64>()
                .ok()
                .and_then(serde_json::Number::from_f64)
                .map(Value::Number)
                .unwrap_or(Value::String(value)),
            other => other,
        };
    }

    match value {
        Value::String(_) => value,
        other => Value::String(other.to_string()),
    }
}

#[cfg(target_arch = "wasm32")]
fn record_form_data(entity: &EntityOption, record: &Value) -> HashMap<String, Value> {
    entity
        .attributes
        .iter()
        .map(|attribute| {
            (
                attribute.identifier.clone(),
                normalize_form_value(
                    record.get(&attribute.identifier),
                    attribute.field_type,
                    attribute.data_type,
                ),
            )
        })
        .collect()
}

fn start_load_collection_record(
    entity_id: String,
    record_id: String,
    token: String,
    entities_options: RwSignal<Vec<EntityOption>>,
    current_entity: RwSignal<Option<EntityOption>>,
    form_data: RwSignal<HashMap<String, Value>>,
    loading: RwSignal<bool>,
    error: RwSignal<Option<String>>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.trim().is_empty() {
            entities_options.set(Vec::new());
            current_entity.set(None);
            form_data.set(HashMap::new());
            error.set(Some(
                "Authentication is required to load collection records.".to_string(),
            ));
            loading.set(false);
            return;
        }

        loading.set(!entity_id.is_empty() && !record_id.is_empty());
        error.set(None);
        leptos::task::spawn_local(async move {
            match EntityApiClient::fetch_entity_options(&token).await {
                Ok(options) => entities_options.set(options),
                Err(message) => error.set(Some(message)),
            }

            if entity_id.is_empty() {
                current_entity.set(None);
                form_data.set(HashMap::new());
                loading.set(false);
                return;
            }
            if record_id.is_empty() {
                current_entity.set(None);
                form_data.set(HashMap::new());
                error.set(Some("A collection record ID is required.".to_string()));
                loading.set(false);
                return;
            }

            let entity = match EntityApiClient::fetch_entity(&entity_id, &token).await {
                Ok(entity) => EntityOption {
                    id: entity.id,
                    name: entity.name,
                    identifier: entity.identifier,
                    attributes: entity.attributes,
                },
                Err((message, _)) => {
                    current_entity.set(None);
                    form_data.set(HashMap::new());
                    error.set(Some(message));
                    loading.set(false);
                    return;
                }
            };

            match CollectionApiClient::fetch_collection(&entity_id, &record_id, &token).await {
                Ok(record) => {
                    form_data.set(record_form_data(&entity, &record));
                    current_entity.set(Some(entity));
                }
                Err(message) => {
                    current_entity.set(None);
                    form_data.set(HashMap::new());
                    error.set(Some(message));
                }
            }
            loading.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        entity_id,
        record_id,
        token,
        entities_options,
        current_entity,
        form_data,
        loading,
        error,
    );
}

fn start_update_collection(
    entity_id: String,
    record_id: String,
    token: String,
    form_data: HashMap<String, Value>,
    submitting: RwSignal<bool>,
    error: RwSignal<Option<String>>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if entity_id.is_empty() || record_id.is_empty() {
            error.set(Some(
                "Please select an entity and record first.".to_string(),
            ));
            return;
        }
        if token.trim().is_empty() {
            error.set(Some(
                "Authentication is required to update collection records.".to_string(),
            ));
            return;
        }

        let payload = Value::Object(form_data.into_iter().collect());
        submitting.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            match CollectionApiClient::update_collection(&entity_id, &record_id, &payload, &token)
                .await
            {
                Ok(()) => redirect_to_collections(&entity_id, error),
                Err(message) => error.set(Some(message)),
            }
            submitting.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (entity_id, record_id, token, form_data, submitting, error);
}

#[cfg(target_arch = "wasm32")]
fn redirect_to_collections(entity_id: &str, error: RwSignal<Option<String>>) {
    let url = format!("/admin/collections?entity_id={entity_id}");
    match web_sys::window() {
        Some(window) => {
            if let Err(message) = window.location().set_href(&url) {
                error.set(Some(format!(
                    "Record saved, but navigation failed: {message:?}"
                )));
            }
        }
        None => error.set(Some(
            "Record saved, but the browser window is unavailable.".to_string(),
        )),
    }
}

#[component]
pub fn CollectionEditPage() -> impl IntoView {
    let auth_context = use_context::<AuthContext>().expect("AuthContext should be provided");
    let query_params = use_query_map();
    let route_params = use_params_map();
    let entity_id = move || query_params.read().get("entity_id").unwrap_or_default();
    let record_id = move || route_params.read().get("id").unwrap_or_default();
    let loading = RwSignal::new(false);
    let submitting = RwSignal::new(false);
    let error = RwSignal::new(Option::<String>::None);
    let entities_options = RwSignal::new(Vec::<EntityOption>::new());
    let selected_entity_id = RwSignal::new(entity_id());
    let current_entity = RwSignal::new(None::<EntityOption>);
    let form_data = RwSignal::new(HashMap::<String, Value>::new());
    let auth_token = auth_context.auth_token;

    Effect::new(move |_| {
        let selected = entity_id();
        let selected_record = record_id();
        selected_entity_id.set(selected.clone());
        start_load_collection_record(
            selected,
            selected_record,
            auth_token.get(),
            entities_options,
            current_entity,
            form_data,
            loading,
            error,
        );
    });

    view! {
        <div class="min-h-full bg-slate-50 px-4 py-6 sm:px-6 lg:px-8">
            <div class="mx-auto max-w-5xl">
                <div class="mb-8 flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                    <div>
                        <a
                            href="/admin/collections"
                            class="mb-3 inline-flex items-center gap-2 text-sm font-medium text-slate-500 transition hover:text-primary-600"
                        >
                            <Icon name=IconName::ArrowLeft class="h-4 w-4" />
                            "Back to collections"
                        </a>
                        <h1 class="text-3xl font-semibold tracking-tight text-slate-900">
                            "Edit record"
                        </h1>
                        <p class="mt-2 max-w-2xl text-sm leading-6 text-slate-500">
                            "Update the selected record for this entity."
                        </p>
                    </div>
                </div>

                <Show when=move || error.get().is_some() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <Icon
                            name=IconName::AlertCircle
                            class="mt-0.5 h-4 w-4 shrink-0"
                        />
                        <span>{move || error.get().unwrap_or_default()}</span>
                    </div>
                </Show>

                <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                    <div class="flex border-b border-slate-200">
                        <div class="w-64 border-r border-slate-200 bg-slate-50/50 p-4">
                            <h2 class="mb-3 px-3 text-xs font-semibold uppercase tracking-wider text-slate-500">
                                "Entities"
                            </h2>
                            <ul class="space-y-1">
                                <For
                                    each=move || entities_options.get()
                                    key=|entity| entity.id.clone()
                                    let:entity
                                >
                                    <li>
                                        {
                                            let entity_id = entity.id.clone();
                                            let class_entity_id = entity_id.clone();
                                            let entity_name = entity.name.clone();
                                            let record_id = record_id();
                                            view! {
                                                <a
                                                    href=format!(
                                                        "/admin/collections/{record_id}/edit?entity_id={entity_id}"
                                                    )
                                                    class=move || {
                                                        if selected_entity_id.get()
                                                            == class_entity_id
                                                        {
                                                            "block rounded-lg px-3 py-2 text-sm transition bg-primary-700 text-white font-semibold shadow-xs"
                                                        } else {
                                                            "block rounded-lg px-3 py-2 text-sm transition hover:bg-slate-100 hover:text-slate-900"
                                                        }
                                                    }
                                                >
                                                    {entity_name}
                                                </a>
                                            }
                                        }
                                    </li>
                                </For>
                            </ul>
                        </div>

                        <div class="flex-1 p-6">
                            <Show when=move || selected_entity_id.get().is_empty() fallback=|| ()>
                                <div class="py-16 text-center">
                                    <Icon
                                        name=IconName::Layers
                                        class="mx-auto h-10 w-10 text-slate-300"
                                    />
                                    <h3 class="mt-3 text-base font-medium text-slate-900">"Select an Entity"</h3>
                                    <p class="mt-1 text-sm text-slate-500">"Choose an entity to edit a collection record."</p>
                                </div>
                            </Show>

                            <Show when=move || !selected_entity_id.get().is_empty() fallback=|| ()>
                                <div class="space-y-6">
                                    <div class="flex items-center justify-between gap-4">
                                        <div>
                                            <p class="text-xs font-medium uppercase tracking-wide text-slate-500">"Entity"</p>
                                            <h2 class="mt-1 text-xl font-semibold text-slate-900">
                                                {move || {
                                                    current_entity
                                                        .get()
                                                        .map(|entity| entity.name)
                                                        .unwrap_or_else(|| "Loading...".to_string())
                                                }}
                                            </h2>
                                        </div>
                                        <a
                                            href=move || format!(
                                                "/admin/collections?entity_id={}",
                                                selected_entity_id.get()
                                            )
                                            class="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 shadow-sm hover:bg-slate-50"
                                        >
                                            "Cancel"
                                        </a>
                                    </div>

                                    <form
                                        on:submit=move |event| {
                                            event.prevent_default();
                                            start_update_collection(
                                                selected_entity_id.get_untracked(),
                                                record_id(),
                                                auth_token.get_untracked(),
                                                form_data.get_untracked(),
                                                submitting,
                                                error,
                                            );
                                        }
                                        class="space-y-5"
                                    >
                                        <Show when=move || loading.get() fallback=|| ()>
                                            <div class="flex items-center gap-2 text-sm text-slate-500">
                                                <Icon
                                                    name=IconName::Loader
                                                    class="h-4 w-4 animate-spin"
                                                />
                                                "Loading record..."
                                            </div>
                                        </Show>

                                        <Show
                                            when=move || !loading.get() && current_entity.get().is_some()
                                            fallback=|| ()
                                        >
                                            <CollectionRecordFields
                                                attributes=Signal::derive(move || {
                                                    current_entity
                                                        .get()
                                                        .map(|entity| entity.attributes)
                                                        .unwrap_or_default()
                                                })
                                                form_data=form_data
                                            />
                                        </Show>

                                        <div class="flex items-center justify-end gap-3 border-t border-slate-200 pt-5">
                                            <a
                                                href=move || format!(
                                                    "/admin/collections?entity_id={}",
                                                    selected_entity_id.get()
                                                )
                                                class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 transition hover:bg-slate-100"
                                            >
                                                "Cancel"
                                            </a>
                                            <button
                                                type="submit"
                                                disabled=move || submitting.get() || loading.get()
                                                class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 disabled:cursor-not-allowed disabled:opacity-60"
                                            >
                                                <Show when=move || submitting.get() fallback=|| ()>
                                                    <Icon
                                                        name=IconName::Loader
                                                        class="h-4 w-4 animate-spin"
                                                    />
                                                </Show>
                                                {move || {
                                                    if submitting.get() {
                                                        "Saving..."
                                                    } else {
                                                        "Save changes"
                                                    }
                                                }}
                                            </button>
                                        </div>
                                    </form>
                                </div>
                            </Show>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
