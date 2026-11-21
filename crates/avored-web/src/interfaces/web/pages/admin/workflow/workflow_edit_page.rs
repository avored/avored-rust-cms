use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use std::collections::HashMap;
use std::str::FromStr;

use crate::interfaces::web::protected_routes::AuthContext;

use super::components::WorkflowActionRow;
use super::workflow_types::{WorkflowAction, WorkflowEvent};

#[cfg(target_arch = "wasm32")]
use super::workflow_types::{UpdateWorkflowPayload, WorkflowTrigger};
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::WorkflowApiClient;
#[cfg(target_arch = "wasm32")]
use leptos_router::hooks::use_navigate;

#[component]
pub fn WorkflowEditPage() -> impl IntoView {
    let params = use_params_map();
    let workflow_id = move || params.read().get("id").unwrap_or_default();

    let name = RwSignal::new(String::new());
    let trigger_entity_type = RwSignal::new(String::new());
    let trigger_event = RwSignal::new(WorkflowEvent::Created);
    let is_active = RwSignal::new(true);
    let actions = RwSignal::new(vec![WorkflowAction::default_webhook()]);

    let loading = RwSignal::new(true);
    let submitting = RwSignal::new(false);
    let general_error = RwSignal::new(Option::<String>::None);
    let field_errors = RwSignal::new(HashMap::<String, String>::new());

    let auth_context = use_context::<AuthContext>();

    let auth_context_for_token = auth_context.clone();
    let auth_context_for_effect = auth_context.clone();

    let auth_token = Signal::derive(move || {
        auth_context_for_token
            .as_ref()
            .map(|ctx| ctx.auth_token.get())
            .unwrap_or_default()
    });

    Effect::new(move |_| {
        let id_val = workflow_id();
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
                match WorkflowApiClient::fetch_workflow(&id_val, &token).await {
                    Ok(wf) => {
                        name.set(wf.name);
                        trigger_entity_type.set(wf.trigger.entity_type);
                        trigger_event.set(wf.trigger.event);
                        is_active.set(wf.is_active);
                        if !wf.actions.is_empty() {
                            actions.set(wf.actions);
                        } else {
                            actions.set(vec![WorkflowAction::default_webhook()]);
                        }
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

    let add_action = move |_| {
        actions.update(|list| {
            list.push(WorkflowAction::default_webhook());
        });
    };

    let remove_action = move |index: usize| {
        actions.update(|list| {
            if list.len() > 1 && index < list.len() {
                list.remove(index);
            }
        });
    };

    let on_action_type_change = move |index: usize, new_type: String| {
        actions.update(|list| {
            if index < list.len() {
                let current = &list[index];
                if current.action_type() != new_type {
                    if new_type == "email" {
                        list[index] = WorkflowAction::default_email();
                    } else {
                        list[index] = WorkflowAction::default_webhook();
                    }
                }
            }
        });
    };

    let on_action_update = move |index: usize, updated: WorkflowAction| {
        actions.update(|list| {
            if index < list.len() {
                list[index] = updated;
            }
        });
    };

    let on_submit_form = move |ev: SubmitEvent| {
        ev.prevent_default();

        let name_val = name.get().trim().to_string();
        let entity_type_val = trigger_entity_type.get().trim().to_string();
        let current_actions = actions.get();

        let mut errors = HashMap::new();
        if name_val.is_empty() {
            errors.insert("name".to_string(), "Workflow name is required.".to_string());
        }

        if entity_type_val.is_empty() {
            errors.insert(
                "trigger.entity_type".to_string(),
                "Trigger entity type is required.".to_string(),
            );
        }

        if current_actions.is_empty() {
            errors.insert(
                "actions".to_string(),
                "At least one action is required.".to_string(),
            );
        }

        for (i, action) in current_actions.iter().enumerate() {
            match action {
                WorkflowAction::Webhook { url } => {
                    if url.trim().is_empty() {
                        errors.insert(
                            format!("actions[{i}].url"),
                            "Webhook URL is required.".to_string(),
                        );
                    }
                }
                WorkflowAction::Email {
                    template_id,
                    recipient,
                } => {
                    if template_id.trim().is_empty() {
                        errors.insert(
                            format!("actions[{i}].template_id"),
                            "Template ID is required.".to_string(),
                        );
                    }
                    if recipient.trim().is_empty() {
                        errors.insert(
                            format!("actions[{i}].recipient"),
                            "Recipient is required.".to_string(),
                        );
                    }
                }
            }
        }

        if !errors.is_empty() {
            field_errors.set(errors);
            return;
        }

        field_errors.set(HashMap::new());
        general_error.set(None);

        let id_val = workflow_id();
        let token = auth_token.get();

        #[cfg(target_arch = "wasm32")]
        {
            submitting.set(true);
            let navigate = use_navigate();

            let payload = UpdateWorkflowPayload {
                name: name_val,
                trigger: WorkflowTrigger {
                    entity_type: entity_type_val,
                    event: trigger_event.get(),
                },
                is_active: is_active.get(),
                actions: current_actions,
            };

            leptos::task::spawn_local(async move {
                match WorkflowApiClient::update_workflow(&id_val, &payload, &token).await {
                    Ok(_) => {
                        navigate("/admin/workflows", Default::default());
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
            let _ = (
                &id_val,
                &name_val,
                &entity_type_val,
                &trigger_event,
                &is_active,
                &current_actions,
                &token,
            );
        }
    };

    view! {
        <div class="min-h-full bg-slate-50 px-4 py-6 sm:px-6 lg:px-8">
            <div class="mx-auto max-w-5xl">
                <div class="mb-8 flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                    <div>
                        <a href="/admin/workflows" class="mb-3 inline-flex items-center gap-2 text-sm font-medium text-slate-500 transition hover:text-primary-600">
                            <i data-feather="arrow-left" class="h-4 w-4"></i>
                            "Back to workflows"
                        </a>
                        <h1 class="text-3xl font-semibold tracking-tight text-slate-900">"Edit workflow"</h1>
                        <p class="mt-2 max-w-2xl text-sm leading-6 text-slate-500">"Update the trigger and actions for this workflow definition."</p>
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
                            <div class="flex items-center gap-2 rounded-xl border border-slate-200 bg-white p-8 text-sm text-slate-500">
                                <i data-feather="loader" class="h-4 w-4 animate-spin"></i>
                                "Loading workflow..."
                            </div>
                        }
                    }
                >
                    <form on:submit=on_submit_form class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                        <div class="grid gap-6 px-5 py-6 sm:px-8">
                            <div>
                                <label for="workflow-name" class="mb-2 block text-sm font-medium text-slate-700">"Name"</label>
                                <input
                                    id="workflow-name"
                                    name="name"
                                    type="text"
                                    prop:value=move || name.get()
                                    on:input=move |ev| name.set(event_target_value(&ev))
                                    aria-invalid=move || if field_errors.get().contains_key("name") { "true" } else { "false" }
                                    class=move || {
                                        if field_errors.get().contains_key("name") {
                                            "w-full rounded-lg border border-red-400 ring-2 ring-red-100 focus:border-red-500 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400"
                                        } else {
                                            "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                        }
                                    }
                                    autocomplete="off"
                                    placeholder="New lead notification"
                                />
                                {move || field_errors.get().get("name").cloned().map(|err| {
                                    view! { <p class="mt-2 text-xs font-medium text-red-600">{err}</p> }
                                })}
                            </div>

                            <div class="grid gap-6 md:grid-cols-2">
                                <div>
                                    <label for="workflow-entity-type" class="mb-2 block text-sm font-medium text-slate-700">"Entity type"</label>
                                    <input
                                        id="workflow-entity-type"
                                        name="trigger_entity_type"
                                        type="text"
                                        prop:value=move || trigger_entity_type.get()
                                        on:input=move |ev| trigger_entity_type.set(event_target_value(&ev))
                                        aria-invalid=move || if field_errors.get().contains_key("trigger.entity_type") { "true" } else { "false" }
                                        class=move || {
                                            if field_errors.get().contains_key("trigger.entity_type") {
                                                "w-full rounded-lg border border-red-400 ring-2 ring-red-100 focus:border-red-500 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400"
                                            } else {
                                                "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                            }
                                        }
                                        autocomplete="off"
                                        placeholder="contact"
                                    />
                                    {move || field_errors.get().get("trigger.entity_type").cloned().map(|err| {
                                        view! { <p class="mt-2 text-xs font-medium text-red-600">{err}</p> }
                                    })}
                                </div>

                                <div>
                                    <label for="workflow-trigger-event" class="mb-2 block text-sm font-medium text-slate-700">"Trigger event"</label>
                                    <select
                                        id="workflow-trigger-event"
                                        name="trigger_event"
                                        prop:value=move || trigger_event.get().to_string()
                                        on:change=move |ev| {
                                            let val = event_target_value(&ev);
                                            if let Ok(ev_type) = WorkflowEvent::from_str(&val) {
                                                trigger_event.set(ev_type);
                                            }
                                        }
                                        class="w-full rounded-lg border border-slate-300 bg-white px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                    >
                                        <option value="created">"Created"</option>
                                        <option value="updated">"Updated"</option>
                                    </select>
                                </div>
                            </div>

                            <div class="flex items-center justify-between rounded-lg border border-slate-200 bg-slate-50 px-3 py-3">
                                <div>
                                    <p class="text-sm font-medium text-slate-800">"Workflow enabled"</p>
                                    <p class="text-xs text-slate-500">"Turn this rule on immediately after saving."</p>
                                </div>
                                <label class="relative inline-flex cursor-pointer items-center">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || is_active.get()
                                        on:change=move |ev| is_active.set(event_target_checked(&ev))
                                        class="peer sr-only"
                                    />
                                    <span class="h-6 w-11 rounded-full bg-slate-200 transition peer-checked:bg-primary-600"></span>
                                    <span class="absolute left-1 top-1 h-4 w-4 rounded-full bg-white shadow transition peer-checked:translate-x-5"></span>
                                </label>
                            </div>

                            <div class="space-y-5">
                                <div class="flex items-center justify-between">
                                    <h2 class="text-lg font-semibold text-slate-900">"Actions"</h2>
                                    <button
                                        type="button"
                                        on:click=add_action
                                        class="inline-flex items-center gap-2 rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                                    >
                                        <i data-feather="plus" class="h-4 w-4"></i>
                                        "Add action"
                                    </button>
                                </div>

                                {move || {
                                    let total = Signal::derive(move || actions.get().len());
                                    actions.get().into_iter().enumerate().map(|(index, action)| {
                                        view! {
                                            <WorkflowActionRow
                                                index=index
                                                action=action
                                                total_actions=total
                                                field_errors=field_errors.into()
                                                on_type_change=on_action_type_change
                                                on_update=on_action_update
                                                on_remove=remove_action
                                            />
                                        }
                                    }).collect_view()
                                }}
                            </div>
                        </div>

                        <div class="flex flex-col-reverse gap-3 border-t border-slate-200 bg-slate-50 px-5 py-4 sm:flex-row sm:justify-end sm:px-8">
                            <a href="/admin/workflows" class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 transition hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2">
                                "Cancel"
                            </a>
                            <button
                                type="submit"
                                disabled=move || submitting.get()
                                class="inline-flex items-center justify-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60"
                            >
                                <Show when=move || !submitting.get() fallback=|| view! { <i data-feather="loader" class="h-4 w-4 animate-spin"></i> }>
                                    <span>"Save workflow"</span>
                                </Show>
                                <Show when=move || submitting.get() fallback=|| ()>
                                    <span>"Saving..."</span>
                                </Show>
                            </button>
                        </div>
                    </form>
                </Show>
            </div>
        </div>
    }
}
