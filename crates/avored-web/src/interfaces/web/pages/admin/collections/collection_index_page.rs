use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use rust_i18n::t;

use crate::interfaces::web::components::{Icon, IconName};
use crate::interfaces::web::pages::admin::collections::collection_types::CollectionRecord;
use crate::interfaces::web::pages::admin::entity::entity_types::EntityOption;
use crate::interfaces::web::protected_routes::AuthContext;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::{CollectionApiClient, EntityApiClient};

const PAGE_SIZE: u64 = 25;

fn start_fetch_collections(
    token: String,
    entity_id: String,
    page: u64,
    loading: RwSignal<bool>,
    general_error: RwSignal<Option<String>>,
    entities_options: RwSignal<Vec<EntityOption>>,
    current_entity: RwSignal<Option<EntityOption>>,
    collections: RwSignal<Vec<CollectionRecord>>,
    total: RwSignal<u64>,
    last_page: RwSignal<u64>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.trim().is_empty() {
            general_error.set(Some(
                "Authentication is required to load collections.".to_string(),
            ));
            collections.set(Vec::new());
            total.set(0);
            last_page.set(1);
            loading.set(false);
            return;
        }

        loading.set(true);
        general_error.set(None);

        leptos::task::spawn_local(async move {
            match EntityApiClient::fetch_entity_options(&token).await {
                Ok(response) => {
                    let selected = response
                        .iter()
                        .find(|entity| entity.id == entity_id)
                        .cloned();
                    entities_options.set(response);
                    current_entity.set(selected);
                }
                Err(error) => general_error.set(Some(error)),
            }

            if entity_id.is_empty() {
                current_entity.set(None);
                collections.set(Vec::new());
                total.set(0);
                last_page.set(1);
            } else {
                match CollectionApiClient::fetch_collections(&entity_id, page, PAGE_SIZE, &token)
                    .await
                {
                    Ok(response) => {
                        current_entity.set(Some(response.entity));
                        collections.set(response.data);
                        total.set(response.pagination.total);
                        last_page.set(response.pagination.last_page.max(1));
                    }
                    Err(error) => {
                        general_error.set(Some(error));
                        collections.set(Vec::new());
                        total.set(0);
                        last_page.set(1);
                    }
                }
            }
            loading.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        token,
        entity_id,
        page,
        loading,
        general_error,
        entities_options,
        current_entity,
        collections,
        total,
        last_page,
    );
}

fn start_fetch_collection_page(
    token: String,
    entity_id: String,
    page: u64,
    loading: RwSignal<bool>,
    general_error: RwSignal<Option<String>>,
    current_entity: RwSignal<Option<EntityOption>>,
    collections: RwSignal<Vec<CollectionRecord>>,
    total: RwSignal<u64>,
    last_page: RwSignal<u64>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.trim().is_empty() || entity_id.is_empty() {
            general_error.set(Some(
                "Authentication and an entity are required to load collections.".to_string(),
            ));
            loading.set(false);
            return;
        }

        loading.set(true);
        general_error.set(None);
        leptos::task::spawn_local(async move {
            match CollectionApiClient::fetch_collections(&entity_id, page, PAGE_SIZE, &token).await
            {
                Ok(response) => {
                    current_entity.set(Some(response.entity));
                    collections.set(response.data);
                    total.set(response.pagination.total);
                    last_page.set(response.pagination.last_page.max(1));
                }
                Err(error) => {
                    general_error.set(Some(error));
                    collections.set(Vec::new());
                    total.set(0);
                    last_page.set(1);
                }
            }
            loading.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        token,
        entity_id,
        page,
        loading,
        general_error,
        current_entity,
        collections,
        total,
        last_page,
    );
}

fn start_delete_collection(
    token: String,
    entity_id: String,
    record_id: String,
    page: RwSignal<u64>,
    loading: RwSignal<bool>,
    general_error: RwSignal<Option<String>>,
    current_entity: RwSignal<Option<EntityOption>>,
    collections: RwSignal<Vec<CollectionRecord>>,
    total: RwSignal<u64>,
    last_page: RwSignal<u64>,
    delete_modal_open: RwSignal<bool>,
    record_to_delete: RwSignal<Option<CollectionRecord>>,
    deleting: RwSignal<bool>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if token.trim().is_empty() {
            general_error.set(Some(
                "Authentication is required to delete collection records.".to_string(),
            ));
            return;
        }

        deleting.set(true);
        general_error.set(None);
        leptos::task::spawn_local(async move {
            match CollectionApiClient::delete_collection(&entity_id, &record_id, &token).await {
                Ok(()) => {
                    delete_modal_open.set(false);
                    record_to_delete.set(None);

                    let updated_total = total.get_untracked().saturating_sub(1);
                    let updated_last_page = updated_total.div_ceil(PAGE_SIZE).max(1);
                    let target_page = page.get_untracked().min(updated_last_page);
                    total.set(updated_total);
                    last_page.set(updated_last_page);

                    if target_page != page.get_untracked() {
                        page.set(target_page);
                    }
                    start_fetch_collection_page(
                        token,
                        entity_id,
                        target_page,
                        loading,
                        general_error,
                        current_entity,
                        collections,
                        total,
                        last_page,
                    );
                }
                Err(error) => general_error.set(Some(error)),
            }
            deleting.set(false);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (
        token,
        entity_id,
        record_id,
        page,
        loading,
        general_error,
        current_entity,
        collections,
        total,
        last_page,
        delete_modal_open,
        record_to_delete,
        deleting,
    );
}

fn normalize_surreal_value(value: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;

    match value {
        Value::Array(values) => Value::Array(values.iter().map(normalize_surreal_value).collect()),
        Value::Object(object) if object.len() == 1 => {
            let Some((kind, value)) = object.iter().next() else {
                return Value::Object(object.clone());
            };
            match kind.as_str() {
                "String" => value.clone(),
                "Bool" => Value::Bool(value.as_bool().unwrap_or(false)),
                "Number" => value
                    .as_f64()
                    .and_then(serde_json::Number::from_f64)
                    .map(Value::Number)
                    .unwrap_or(Value::from(0)),
                "Null" => Value::Null,
                "RecordId" => {
                    let table = value
                        .get("table")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let key = value
                        .get("key")
                        .map(normalize_surreal_value)
                        .map(|key| match key {
                            Value::String(value) => value,
                            other => other.to_string(),
                        })
                        .unwrap_or_default();
                    Value::String(format!("{table}:{key}"))
                }
                "Array" => value
                    .as_array()
                    .map(|values| {
                        Value::Array(values.iter().map(normalize_surreal_value).collect())
                    })
                    .unwrap_or_else(|| Value::Array(Vec::new())),
                "Object" => value
                    .as_object()
                    .map(|object| {
                        Value::Object(
                            object
                                .iter()
                                .map(|(key, value)| (key.clone(), normalize_surreal_value(value)))
                                .collect(),
                        )
                    })
                    .unwrap_or_else(|| Value::Object(serde_json::Map::new())),
                _ => Value::Object(object.clone()),
            }
        }
        Value::Object(object) => Value::Object(
            object
                .iter()
                .map(|(key, value)| (key.clone(), normalize_surreal_value(value)))
                .collect(),
        ),
        _ => value.clone(),
    }
}

fn record_identifier(record: &CollectionRecord) -> String {
    let Some(record_id) = record.get("id").and_then(|value| value.get("RecordId")) else {
        return "-".to_string();
    };
    let Some(key) = record_id.get("key") else {
        return "-".to_string();
    };
    let key = key
        .get("String")
        .unwrap_or(key)
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| key.to_string());
    if key.is_empty() {
        "-".to_string()
    } else {
        key
    }
}

fn attribute_value(record: &CollectionRecord, identifier: &str) -> String {
    if identifier == "id" {
        return record_identifier(record);
    }
    let Some(value) = record.get(identifier) else {
        return "-".to_string();
    };
    let value = normalize_surreal_value(value);
    match value {
        serde_json::Value::Null => "-".to_string(),
        serde_json::Value::String(value) => value,
        serde_json::Value::Object(_) | serde_json::Value::Array(_) => value.to_string(),
        _ => value.to_string(),
    }
}

#[component]
pub fn CollectionIndexPage() -> impl IntoView {
    let auth_context = use_context::<AuthContext>().expect("AuthContext should be provided");
    let params = use_query_map();
    let entity_id = move || params.read().get("entity_id").unwrap_or_default();
    let loading = RwSignal::new(true);
    let general_error = RwSignal::new(Option::<String>::None);
    let entities_options = RwSignal::new(Vec::<EntityOption>::new());
    let selected_entity_id = RwSignal::new(entity_id());
    let current_entity = RwSignal::new(None::<EntityOption>);
    let collections = RwSignal::new(Vec::<CollectionRecord>::new());
    let total = RwSignal::new(0_u64);
    let page = RwSignal::new(1_u64);
    let last_page = RwSignal::new(1_u64);
    let delete_modal_open = RwSignal::new(false);
    let record_to_delete = RwSignal::new(None::<CollectionRecord>);
    let deleting = RwSignal::new(false);
    let auth_token = auth_context.auth_token;

    Effect::new(move |_| {
        let current_entity_id = entity_id();
        selected_entity_id.set(current_entity_id.clone());
        page.set(1);
        start_fetch_collections(
            auth_token.get(),
            current_entity_id,
            1,
            loading,
            general_error,
            entities_options,
            current_entity,
            collections,
            total,
            last_page,
        );
    });

    view! {
        <div class="min-h-full bg-slate-50 px-4 py-6 sm:px-6 lg:px-8">
            <div class="mx-auto">
                <div class="mb-8 flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                    <div>
                        <h1 class="text-3xl font-semibold tracking-tight text-slate-900">
                            {t!("collections")}
                        </h1>
                    </div>
                </div>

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
                                                    href=format!("/admin/collections?entity_id={entity_id}")
                                                    class=move || {
                                                        if selected_entity_id.get() == class_entity_id {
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
                            <Show when=move || general_error.get().is_some() fallback=|| ()>
                                <div class="mb-4 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                                    <Icon
                                        name=IconName::AlertCircle
                                        class="mt-0.5 h-4 w-4 shrink-0"
                                    />
                                    <span>{move || general_error.get().unwrap_or_default()}</span>
                                </div>
                            </Show>

                            <Show when=move || selected_entity_id.get().is_empty() fallback=|| ()>
                                <div class="py-16 text-center">
                                    <Icon
                                        name=IconName::Layers
                                        class="mx-auto h-10 w-10 text-slate-300"
                                    />
                                    <h3 class="mt-3 text-base font-medium text-slate-900">"Select an Entity"</h3>
                                    <p class="mt-1 text-sm text-slate-500">"Choose an entity from the list to view and manage its collections."</p>
                                </div>
                            </Show>

                            <Show when=move || !selected_entity_id.get().is_empty() fallback=|| ()>
                                <div>
                                    <div class="mb-4 flex items-center justify-between">
                                        <div>
                                            <h2 class="text-lg font-semibold text-slate-900">
                                                {move || current_entity.get().map(|entity| entity.name).unwrap_or_default()}
                                            </h2>
                                            <Show when=move || current_entity.get().is_some() fallback=|| ()>
                                                <p class="text-xs text-slate-500">
                                                    "Table: "
                                                    <span class="font-mono">
                                                        {move || current_entity.get().map(|entity| entity.identifier).unwrap_or_default()}
                                                    </span>
                                                    " · "
                                                    <span>{move || total.get()}</span>
                                                    " records"
                                                </p>
                                            </Show>
                                        </div>
                                        <div class="ml-auto">
                                            <a
                                                href=move || format!(
                                                    "/admin/collections/create?entity_id={}",
                                                    selected_entity_id.get()
                                                )
                                                class="rounded-md bg-primary-600 px-3 py-2 text-sm font-semibold text-white shadow-sm hover:bg-primary-500 focus-visible:outline focus-visible:outline-offset-2 focus-visible:outline-primary-600"
                                            >
                                                "Create"
                                            </a>
                                        </div>
                                        <Show when=move || loading.get() fallback=|| ()>
                                            <div class="flex items-center gap-2 text-sm text-slate-500">
                                                <Icon
                                                    name=IconName::Loader
                                                    class="h-4 w-4 animate-spin"
                                                />
                                                "Loading records..."
                                            </div>
                                        </Show>
                                    </div>

                                    <div class="overflow-x-auto rounded-lg border border-slate-200">
                                        <table class="min-w-full divide-y divide-slate-200 text-left text-sm">
                                            <thead class="bg-slate-50 font-medium text-slate-600">
                                                <tr>
                                                    <th scope="col" class="px-4 py-3">"ID"</th>
                                                    <For
                                                        each=move || current_entity.get().map(|entity| entity.attributes).unwrap_or_default()
                                                        key=|attribute| attribute.id.clone()
                                                        let:attribute
                                                    >
                                                        <th scope="col" class="px-4 py-3">{attribute.name}</th>
                                                    </For>
                                                    <th scope="col" class="px-4 py-3 text-right">"Actions"</th>
                                                </tr>
                                            </thead>
                                            <tbody class="divide-y divide-slate-100 bg-white">
                                                <Show when=move || loading.get() fallback=|| ()>
                                                    <For each=|| vec![0_u8, 1, 2] key=|index| *index let:_index>
                                                        <tr class="animate-pulse">
                                                            <td class="whitespace-nowrap px-4 py-3"><div class="h-4 w-12 rounded bg-slate-200"></div></td>
                                                            <For
                                                                each=move || current_entity.get().map(|entity| entity.attributes).unwrap_or_default()
                                                                key=|attribute| attribute.id.clone()
                                                                let:_attribute
                                                            >
                                                                <td class="whitespace-nowrap px-4 py-3"><div class="h-4 w-24 rounded bg-slate-200"></div></td>
                                                            </For>
                                                            <td class="whitespace-nowrap px-4 py-3 text-right"><div class="ml-auto h-8 w-16 rounded-md bg-slate-200"></div></td>
                                                        </tr>
                                                    </For>
                                                </Show>

                                                <Show when=move || !loading.get() && !collections.get().is_empty() fallback=|| ()>
                                                    <For
                                                        each=move || collections.get()
                                                        key=|item| record_identifier(item)
                                                        let:item
                                                    >
                                                        {
                                                            let id = record_identifier(&item);
                                                            let item_for_attributes = item.clone();
                                                            let item_for_delete = item.clone();
                                                            view! {
                                                                <tr class="transition hover:bg-slate-50">
                                                                    <td class="whitespace-nowrap px-4 py-3 font-mono text-xs text-slate-600">
                                                                        {id.clone()}
                                                                    </td>
                                                                    <For
                                                                        each=move || current_entity.get().map(|entity| entity.attributes).unwrap_or_default()
                                                                        key=|attribute| attribute.id.clone()
                                                                        let:attribute
                                                                    >
                                                                        {
                                                                            let value = attribute_value(
                                                                                &item_for_attributes,
                                                                                &attribute.identifier,
                                                                            );
                                                                            view! {
                                                                                <td class="whitespace-nowrap px-4 py-3 text-slate-800">{value}</td>
                                                                            }
                                                                        }
                                                                    </For>
                                                                    <td class="whitespace-nowrap px-4 py-3 text-right">
                                                                        <div class="flex items-center justify-end gap-2">
                                                                            <a
                                                                                href=move || format!(
                                                                                    "/admin/collections/{id}/edit?entity_id={}",
                                                                                    selected_entity_id.get()
                                                                                )
                                                                                aria-label="Edit collection record"
                                                                                title="Edit collection record"
                                                                                class="inline-flex items-center justify-center rounded-md border border-slate-300 bg-white p-2 text-slate-700 shadow-sm transition hover:bg-slate-50 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary-600"
                                                                            >
                                                                                <Icon
                                                                                    name=IconName::Edit
                                                                                    class="h-4 w-4"
                                                                                />
                                                                                <span class="sr-only">"Edit"</span>
                                                                            </a>
                                                                            <button
                                                                                type="button"
                                                                                on:click=move |_| {
                                                                                    record_to_delete.set(Some(item_for_delete.clone()));
                                                                                    general_error.set(None);
                                                                                    delete_modal_open.set(true);
                                                                                }
                                                                                aria-label="Delete collection record"
                                                                                title="Delete collection record"
                                                                                class="inline-flex items-center justify-center rounded-md border border-red-200 bg-red-50 p-2 text-red-700 shadow-sm transition hover:bg-red-100 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
                                                                            >
                                                                                <Icon
                                                                                    name=IconName::Trash
                                                                                    class="h-4 w-4"
                                                                                />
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

                                        <Show when=move || !loading.get() && collections.get().is_empty() fallback=|| ()>
                                            <div class="py-12 text-center text-slate-500">
                                                <p class="text-sm">"No records found in this collection."</p>
                                            </div>
                                        </Show>
                                    </div>

                                    <Show when=move || delete_modal_open.get() fallback=|| ()>
                                        <div
                                            class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 px-4"
                                            on:click=move |_| {
                                                delete_modal_open.set(false);
                                                record_to_delete.set(None);
                                            }
                                            on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                                if ev.key() == "Escape" {
                                                    delete_modal_open.set(false);
                                                    record_to_delete.set(None);
                                                }
                                            }
                                        >
                                            <div
                                                class="w-full max-w-md rounded-xl bg-white p-6 shadow-xl"
                                                on:click=|ev: leptos::ev::MouseEvent| ev.stop_propagation()
                                                role="dialog"
                                                aria-modal="true"
                                                aria-labelledby="delete-collection-title"
                                            >
                                                <h2 id="delete-collection-title" class="text-lg font-semibold text-slate-900">"Delete record?"</h2>
                                                <p class="mt-2 text-sm leading-6 text-slate-500">"This will remove the selected collection record from the table."</p>
                                                <p class="mt-3 rounded-lg bg-slate-50 px-3 py-2 font-mono text-xs text-slate-700">
                                                    {move || record_to_delete.get().as_ref().map(record_identifier).unwrap_or_default()}
                                                </p>
                                                <div class="mt-6 flex justify-end gap-3">
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            delete_modal_open.set(false);
                                                            record_to_delete.set(None);
                                                        }
                                                        class="rounded-lg border border-slate-300 px-4 py-2.5 text-sm font-medium text-slate-700 hover:bg-slate-50"
                                                    >
                                                        "Cancel"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            let Some(record) = record_to_delete.get_untracked() else {
                                                                return;
                                                            };
                                                            let record_id = record_identifier(&record);
                                                            if record_id == "-" {
                                                                general_error.set(Some(
                                                                    "The selected record does not have a valid ID.".to_string(),
                                                                ));
                                                                return;
                                                            }
                                                            start_delete_collection(
                                                                auth_token.get_untracked(),
                                                                selected_entity_id.get_untracked(),
                                                                record_id,
                                                                page,
                                                                loading,
                                                                general_error,
                                                                current_entity,
                                                                collections,
                                                                total,
                                                                last_page,
                                                                delete_modal_open,
                                                                record_to_delete,
                                                                deleting,
                                                            );
                                                        }
                                                        disabled=move || deleting.get()
                                                        class="rounded-lg bg-red-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-red-700 disabled:cursor-not-allowed disabled:opacity-60"
                                                    >
                                                        {move || if deleting.get() { "Deleting..." } else { "Delete record" }}
                                                    </button>
                                                </div>
                                            </div>
                                        </div>
                                    </Show>

                                    <Show when=move || { total.get() > 0 } fallback=|| ()>
                                        <div class="mt-4 flex items-center justify-between border-t border-slate-200 pt-4">
                                            <div class="text-xs text-slate-500">
                                                "Showing "
                                                <span class="font-medium text-slate-700">
                                                    {move || if total.get() == 0 { 0 } else { (page.get() - 1) * PAGE_SIZE + 1 }}
                                                </span>
                                                " to "
                                                <span class="font-medium text-slate-700">
                                                    {move || (page.get() * PAGE_SIZE).min(total.get())}
                                                </span>
                                                " of "
                                                <span class="font-medium text-slate-700">{move || total.get()}</span>
                                                " records"
                                            </div>
                                            <div class="flex items-center gap-2">
                                                <button
                                                    type="button"
                                                    on:click=move |_| {
                                                        let current_page = page.get_untracked();
                                                        if current_page > 1 && !loading.get_untracked() {
                                                            let target_page = current_page - 1;
                                                            page.set(target_page);
                                                            start_fetch_collection_page(
                                                                auth_token.get_untracked(),
                                                                selected_entity_id.get_untracked(),
                                                                target_page,
                                                                loading,
                                                                general_error,
                                                                current_entity,
                                                                collections,
                                                                total,
                                                                last_page,
                                                            );
                                                        }
                                                    }
                                                    disabled=move || page.get() <= 1 || loading.get()
                                                    class="inline-flex items-center gap-1 rounded-md border border-slate-300 bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 shadow-xs hover:bg-slate-100 disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-400"
                                                >
                                                    "Previous"
                                                </button>
                                                <span class="px-2 text-xs text-slate-600">
                                                    {t!("page")}
                                                    <span class="font-semibold text-slate-800">{move || page.get()}</span>
                                                    {t!("of")}
                                                    <span class="font-semibold text-slate-800">{move || last_page.get()}</span>
                                                </span>
                                                <button
                                                    type="button"
                                                    on:click=move |_| {
                                                        let current_page = page.get_untracked();
                                                        if current_page < last_page.get_untracked()
                                                            && !loading.get_untracked()
                                                        {
                                                            let target_page = current_page + 1;
                                                            page.set(target_page);
                                                            start_fetch_collection_page(
                                                                auth_token.get_untracked(),
                                                                selected_entity_id.get_untracked(),
                                                                target_page,
                                                                loading,
                                                                general_error,
                                                                current_entity,
                                                                collections,
                                                                total,
                                                                last_page,
                                                            );
                                                        }
                                                    }
                                                    disabled={move || page.get() >= last_page.get() || loading.get()}
                                                    class="inline-flex items-center gap-1 rounded-md border border-slate-300 bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 shadow-xs hover:bg-slate-100 disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-400"
                                                >
                                                    "Next"
                                                </button>
                                            </div>
                                        </div>
                                    </Show>
                                </div>
                            </Show>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
