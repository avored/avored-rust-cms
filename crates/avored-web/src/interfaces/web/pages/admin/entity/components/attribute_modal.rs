use leptos::ev::{KeyboardEvent, MouseEvent, SubmitEvent};
use leptos::prelude::*;
use rust_i18n::t;
use std::str::FromStr;

use super::super::entity_types::{AttributeDraft, DataType, FieldType};
use super::super::entity_utils::to_identifier;

#[component]
pub fn AttributeModal<FClose, FSave>(
    is_open: Signal<bool>,
    draft: RwSignal<AttributeDraft>,
    is_new: Signal<bool>,
    error_message: RwSignal<Option<String>>,
    on_close: FClose,
    on_save: FSave,
) -> impl IntoView
where
    FClose: Fn() + 'static + Send + Sync + Copy,
    FSave: Fn(AttributeDraft) + 'static + Send + Sync + Copy,
{
    let identifier_touched = RwSignal::new(false);

    // Reset touched state when open toggles
    Effect::new(move |_| {
        if is_open.get() {
            identifier_touched.set(!is_new.get());
        }
    });

    let on_modal_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let current_draft = draft.get();
        let trimmed_name = current_draft.name.trim().to_string();
        let trimmed_identifier = current_draft.identifier.trim().to_string();

        if trimmed_name.is_empty() || trimmed_identifier.is_empty() {
            error_message.set(Some(t!("attribute_required_fields").to_string()));
            return;
        }

        let mut final_draft = current_draft;
        final_draft.name = trimmed_name;
        final_draft.identifier = trimmed_identifier;

        on_save(final_draft);
    };

    let on_name_input = move |ev: leptos::ev::Event| {
        let val = event_target_value(&ev);
        draft.update(|d| {
            d.name = val.clone();
            if !identifier_touched.get() && is_new.get() {
                d.identifier = to_identifier(&val);
            }
        });
    };

    let on_identifier_input = move |ev: leptos::ev::Event| {
        identifier_touched.set(true);
        let val = event_target_value(&ev);
        draft.update(|d| {
            d.identifier = val;
        });
    };

    let on_data_type_change = move |ev: leptos::ev::Event| {
        let val = event_target_value(&ev);
        if let Ok(dt) = DataType::from_str(&val) {
            draft.update(|d| d.data_type = dt);
        }
    };

    let on_field_type_change = move |ev: leptos::ev::Event| {
        let val = event_target_value(&ev);
        if let Ok(ft) = FieldType::from_str(&val) {
            draft.update(|d| {
                d.field_type = ft;
                if ft != FieldType::Select {
                    if let Some(config) = d.config.as_object_mut() {
                        config.remove("options");
                    }
                }
            });
        }
    };

    let on_options_input = move |ev: leptos::ev::Event| {
        let options: Vec<serde_json::Value> = event_target_value(&ev)
            .lines()
            .map(str::trim)
            .filter(|option| !option.is_empty())
            .map(|option| serde_json::Value::String(option.to_string()))
            .collect();
        draft.update(|d| {
            let mut config = d.config.as_object().cloned().unwrap_or_default();
            if options.is_empty() {
                config.remove("options");
            } else {
                config.insert("options".to_string(), serde_json::Value::Array(options));
            }
            d.config = serde_json::Value::Object(config);
        });
    };

    let on_required_change = move |ev: leptos::ev::Event| {
        let is_required = event_target_checked(&ev);
        draft.update(|d| d.is_required = is_required);
    };

    view! {
        <Show when=move || is_open.get() fallback=|| ()>
            <div
                class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 px-4"
                tabindex="-1"
                on:keydown=move |ev: KeyboardEvent| {
                    if ev.key() == "Escape" {
                        on_close();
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
                                {move || if is_new.get() { t!("add_attribute") } else { t!("edit_attribute") }}
                            </h2>
                            <p class="mt-1 text-sm text-slate-500">{t!("attribute_details_description")}</p>
                        </div>
                        <button
                            type="button"
                            on:click=move |_| on_close()
                            class="rounded-lg border border-slate-300 bg-white p-2 text-slate-500 transition hover:bg-slate-50 hover:text-slate-700"
                            aria-label="Close attribute modal"
                        >
                            <i data-feather="x" class="h-4 w-4"></i>
                        </button>
                    </div>

                    <Show when=move || error_message.get().is_some() fallback=|| ()>
                        <div class="mt-4 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700">
                            <i data-feather="alert-circle" class="mt-0.5 h-4 w-4 shrink-0"></i>
                            <span>{move || error_message.get().unwrap_or_default()}</span>
                        </div>
                    </Show>

                    <form on:submit=on_modal_submit class="mt-6 space-y-5">
                        <div class="grid gap-5 md:grid-cols-2">
                            <div class="md:col-span-2">
                                <label for="attribute-name" class="mb-2 block text-sm font-medium text-slate-700">{t!("name")}</label>
                                <input
                                    id="attribute-name"
                                    type="text"
                                    prop:value=move || draft.get().name
                                    on:input=on_name_input
                                    class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                    placeholder={t!("attribute_name_placeholder")}
                                />
                            </div>

                            <div>
                                <label for="attribute-identifier" class="mb-2 block text-sm font-medium text-slate-700">{t!("identifier")}</label>
                                <input
                                    id="attribute-identifier"
                                    type="text"
                                    prop:value=move || draft.get().identifier
                                    on:input=on_identifier_input
                                    disabled=move || !is_new.get()
                                    class=move || {
                                        let base = "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 font-mono text-sm text-slate-900 outline-none transition placeholder:font-sans placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100 disabled:cursor-not-allowed disabled:bg-slate-100 disabled:text-slate-500";
                                        if !is_new.get() {
                                            format!("{base} cursor-not-allowed bg-slate-100 text-slate-500")
                                        } else {
                                            base.to_string()
                                        }
                                    }
                                    placeholder="attribute_identifier"
                                />
                            </div>

                            <div>
                                <label for="attribute-data-type" class="mb-2 block text-sm font-medium text-slate-700">{t!("data_type")}</label>
                                <select
                                    id="attribute-data-type"
                                    prop:value=move || draft.get().data_type.to_string()
                                    on:change=on_data_type_change
                                    class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                >
                                    {DataType::ALL.into_iter().map(|dt| {
                                        let val = dt.to_string();
                                        view! {
                                            <option value=val.clone()>{val.clone()}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </div>

                            <div class="md:col-span-2">
                                <label for="attribute-field-type" class="mb-2 block text-sm font-medium text-slate-700">{t!("field_type")}</label>
                                <select
                                    id="attribute-field-type"
                                    prop:value=move || draft.get().field_type.to_string()
                                    on:change=on_field_type_change
                                    class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                >
                                    {FieldType::ALL.into_iter().map(|ft| {
                                        let val = ft.to_string();
                                        view! {
                                            <option value=val.clone()>{val.clone()}</option>
                                        }
                                    }).collect_view()}
                                </select>
                            </div>

                            <Show
                                when=move || draft.get().field_type == FieldType::Select
                                fallback=|| ()
                            >
                                <div class="md:col-span-2">
                                    <label for="attribute-options" class="mb-2 block text-sm font-medium text-slate-700">
                                        {t!("select_options")}
                                    </label>
                                    <textarea
                                        id="attribute-options"
                                        prop:value=move || {
                                            draft
                                                .get()
                                                .config
                                                .get("options")
                                                .and_then(serde_json::Value::as_array)
                                                .map(|options| {
                                                    options
                                                        .iter()
                                                        .filter_map(serde_json::Value::as_str)
                                                        .collect::<Vec<_>>()
                                                        .join("\n")
                                                })
                                                .unwrap_or_default()
                                        }
                                        on:input=on_options_input
                                        rows="3"
                                        class="w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                    ></textarea>
                                    <p class="mt-1 text-xs text-slate-500">{t!("select_options_help")}</p>
                                </div>
                            </Show>

                            <label class="md:col-span-2 flex items-center gap-2 text-sm font-medium text-slate-700">
                                <input
                                    type="checkbox"
                                    prop:checked=move || draft.get().is_required
                                    on:change=on_required_change
                                    class="h-4 w-4 rounded border-slate-300 text-primary-600 focus:ring-primary-500"
                                />
                                {t!("required_field")}
                            </label>
                        </div>

                        <div class="flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
                            <button
                                type="button"
                                on:click=move |_| on_close()
                                class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 transition hover:bg-slate-100"
                            >
                                {t!("cancel")}
                            </button>
                            <button
                                type="submit"
                                class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2"
                            >
                                <Show
                                    when=move || is_new.get()
                                    fallback=move || {
                                        view! {
                                            <i data-feather="save" class="h-4 w-4"></i>
                                            <span>{t!("save_changes")}</span>
                                        }
                                    }
                                >
                                    <i data-feather="plus" class="h-4 w-4"></i>
                                    <span>{t!("add_attribute")}</span>
                                </Show>
                            </button>
                        </div>
                    </form>
                </div>
            </div>
        </Show>
    }
}
