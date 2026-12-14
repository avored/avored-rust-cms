use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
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
fn default_form_data(entity: &EntityOption) -> HashMap<String, Value> {
    entity
        .attributes
        .iter()
        .map(|attribute| {
            let value = if attribute.field_type == FieldType::Checkbox {
                Value::Bool(false)
            } else if attribute.field_type == FieldType::Number
                || attribute.data_type == DataType::Integer
            {
                Value::from(0)
            } else {
                Value::String(String::new())
            };
            (attribute.identifier.clone(), value)
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
fn redirect_to_collections(entity_id: &str, error: RwSignal<Option<String>>) {
    let url = format!("/admin/collections?entity_id={entity_id}");
    match web_sys::window() {
        Some(window) => {
            if let Err(message) = window.location().set_href(&url) {
                error.set(Some(format!(
                    "Record created, but navigation failed: {message:?}"
                )));
            }
        }
        None => error.set(Some(
            "Record created, but the browser window is unavailable.".to_string(),
        )),
    }
}


fn start_load_create_entity(
    entity_id: String,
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
                "Authentication is required to load collection fields.".to_string(),
            ));
            loading.set(false);
            return;
        }

        loading.set(!entity_id.is_empty());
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

            match EntityApiClient::fetch_entity(&entity_id, &token).await {
                Ok(entity) => {
                    let entity = EntityOption {
                        id: entity.id,
                        name: entity.name,
                        identifier: entity.identifier,
                        attributes: entity.attributes,
                    };
                    form_data.set(default_form_data(&entity));
                    current_entity.set(Some(entity));
                }
                Err((message, _)) => {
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
        token,
        entities_options,
        current_entity,
        form_data,
        loading,
        error,
    );
}

fn start_create_collection(
    entity_id: String,
    token: String,
    form_data: HashMap<String, Value>,
    submitting: RwSignal<bool>,
    error: RwSignal<Option<String>>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if entity_id.is_empty() {
            error.set(Some("Please select an entity first.".to_string()));
            return;
        }
        if token.trim().is_empty() {
            error.set(Some(
                "Authentication is required to create a collection record.".to_string(),
            ));
            return;
        }

        let payload = Value::Object(form_data.into_iter().collect());
        submitting.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            match CollectionApiClient::create_collection(&entity_id, &payload, &token).await {
                Ok(()) => redirect_to_collections(&entity_id, error),
                Err(message) => error.set(Some(message)),
            }
            submitting.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (entity_id, token, form_data, submitting, error);
}

#[component]
pub fn CollectionCreatePage() -> impl IntoView {
    let auth_context = use_context::<AuthContext>().expect("AuthContext should be provided");
    let params = use_query_map();
    let entity_id = move || params.read().get("entity_id").unwrap_or_default();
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
        selected_entity_id.set(selected.clone());
        start_load_create_entity(
            selected,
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
                            "Create record"
                        </h1>
                        <p class="mt-2 max-w-2xl text-sm leading-6 text-slate-500">
                            "Create a new record for the selected entity."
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
                                            view! {
                                                <a
                                                    href=format!(
                                                        "/admin/collections/create?entity_id={entity_id}"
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
                                    <p class="mt-1 text-sm text-slate-500">"Choose an entity from the list to create a collection record."</p>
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
                                            start_create_collection(
                                                selected_entity_id.get_untracked(),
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
                                                "Loading entity fields..."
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

                                        <Show
                                            when=move || {
                                                current_entity
                                                    .get()
                                                    .is_some_and(|entity| entity.attributes.is_empty())
                                            }
                                            fallback=|| ()
                                        >
                                            <div class="rounded-xl border border-dashed border-slate-300 bg-slate-50 px-4 py-8 text-center text-sm text-slate-500">
                                                "This entity has no custom attributes yet. You can still create a record with system fields."
                                            </div>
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
                                                        "Creating..."
                                                    } else {
                                                        "Create record"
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
