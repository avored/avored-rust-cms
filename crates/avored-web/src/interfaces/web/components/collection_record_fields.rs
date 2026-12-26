use leptos::prelude::*;
use rust_i18n::t;
use serde_json::Value;
use std::collections::HashMap;

use crate::interfaces::web::pages::admin::entity::entity_types::{
    DataType, EntityAttributeResponse, FieldType,
};

fn field_value(form_data: RwSignal<HashMap<String, Value>>, identifier: &str) -> String {
    form_data.with(|values| {
        values
            .get(identifier)
            .map(|value| match value {
                Value::String(value) => value.clone(),
                other => other.to_string(),
            })
            .unwrap_or_default()
    })
}

fn update_text_value(
    form_data: RwSignal<HashMap<String, Value>>,
    identifier: String,
    event: leptos::ev::Event,
) {
    let value = event_target_value(&event);
    form_data.update(|values| {
        values.insert(identifier, Value::String(value));
    });
}

fn update_number_value(
    form_data: RwSignal<HashMap<String, Value>>,
    identifier: String,
    data_type: DataType,
    event: leptos::ev::Event,
) {
    let value = event_target_value(&event);
    let parsed = if data_type == DataType::Integer {
        value
            .parse::<i64>()
            .map(Value::from)
            .unwrap_or_else(|_| Value::String(value))
    } else {
        value
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or_else(|| Value::String(value))
    };
    form_data.update(|values| {
        values.insert(identifier, parsed);
    });
}

#[component]
pub fn CollectionRecordFields(
    attributes: Signal<Vec<EntityAttributeResponse>>,
    form_data: RwSignal<HashMap<String, Value>>,
) -> impl IntoView {
    view! {
        <div class="grid gap-5 md:grid-cols-2">
            <For
                each=move || attributes.get()
                key=|attribute| attribute.id.clone()
                let:attribute
            >
                {
                    let identifier = attribute.identifier.clone();
                    let name = attribute.name.clone();
                    let field_type = attribute.field_type;
                    let data_type = attribute.data_type;
                    let is_required = attribute.is_required;
                    let options: Vec<String> = attribute
                        .config
                        .get("options")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect();
                    let field_id = format!("field-{identifier}");
                    let is_wide = field_type == FieldType::Textarea;

                    let field_control = match (field_type, data_type) {
                        (FieldType::Select, _) if !options.is_empty() => {
                        let value_identifier = identifier.clone();
                        let event_identifier = identifier.clone();
                        view! {
                            <select
                                id=field_id.clone()
                                required=is_required
                                prop:value=move || field_value(form_data, &value_identifier)
                                on:change=move |event| {
                                    update_text_value(form_data, event_identifier.clone(), event);
                                }
                                class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                            >
                                <option value="" disabled=is_required>{t!("select_option_placeholder")}</option>
                                {options.into_iter().map(|option| view! {
                                    <option value=option.clone()>{option.clone()}</option>
                                }).collect_view()}
                            </select>
                        }
                        .into_any()
                    }
                    // TEXT area
                    (FieldType::Textarea, _) => {
                        let value_identifier = identifier.clone();
                        let event_identifier = identifier.clone();
                        view! {
                            <textarea
                                id=field_id.clone()
                                required=is_required
                                prop:value=move || field_value(form_data, &value_identifier)
                                on:input=move |event| {
                                    update_text_value(form_data, event_identifier.clone(), event);
                                }
                                rows="4"
                                class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                            ></textarea>
                        }
                        .into_any()
                    }
                    // CHECKBOX
                    (FieldType::Checkbox, _) => {
                        let checked_identifier = identifier.clone();
                        let event_identifier = identifier.clone();
                        let checkbox_name = name.clone();
                        view! {
                            <label class="inline-flex items-center gap-2 rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-700">
                                <input
                                    id=field_id.clone()
                                    type="checkbox"
                                    prop:checked=move || {
                                        form_data.with(|values| {
                                            values
                                                .get(&checked_identifier)
                                                .and_then(Value::as_bool)
                                                .unwrap_or(false)
                                        })
                                    }
                                    on:change=move |event| {
                                        let checked = event_target_checked(&event);
                                        form_data.update(|values| {
                                            values.insert(
                                                event_identifier.clone(),
                                                Value::Bool(checked),
                                            );
                                        });
                                    }
                                    class="h-4 w-4 rounded border-slate-300 text-primary-600 focus:ring-primary-500"
                                />
                                <span>{checkbox_name}</span>
                            </label>
                        }
                        .into_any()
                    }
                    // NUMBER or INTEGER
                    (FieldType::Number, _) | (_, DataType::Integer) => {
                        let value_identifier = identifier.clone();
                        let event_identifier = identifier.clone();
                        view! {
                            <input
                                id=field_id.clone()
                                type="number"
                                required=is_required
                                prop:value=move || field_value(form_data, &value_identifier)
                                on:input=move |event| {
                                    update_number_value(
                                        form_data,
                                        event_identifier.clone(),
                                        data_type,
                                        event,
                                    );
                                }
                                class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                            />
                        }
                        .into_any()
                    }
                    // DATE
                    (FieldType::Date, _) | (_, DataType::Date) => {
                        let value_identifier = identifier.clone();
                        let event_identifier = identifier.clone();
                        view! {
                            <input
                                id=field_id.clone()
                                type="date"
                                required=is_required
                                prop:value=move || field_value(form_data, &value_identifier)
                                on:input=move |event| {
                                    update_text_value(form_data, event_identifier.clone(), event);
                                }
                                class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                            />
                        }
                        .into_any()
                    }
                    _ => {
                        let value_identifier = identifier.clone();
                        let event_identifier = identifier.clone();
                        view! {
                            <input
                                id=field_id.clone()
                                type="text"
                                required=is_required
                                prop:value=move || field_value(form_data, &value_identifier)
                                on:input=move |event| {
                                    update_text_value(form_data, event_identifier.clone(), event);
                                }
                                class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                            />
                        }
                        .into_any()
                    }
                    };

                    view! {
                        <div class=move || {
                            if is_wide {
                                "space-y-2 md:col-span-2"
                            } else {
                                "space-y-2"
                            }
                        }>
                            <label
                                class="block text-sm font-medium text-slate-700"
                                for=field_id
                            >
                                {name}
                            </label>
                            {field_control}
                        </div>
                    }
                }
            </For>
        </div>
    }
}
