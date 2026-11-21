use leptos::prelude::*;
use std::collections::HashMap;

use super::super::workflow_types::WorkflowAction;

#[component]
pub fn WorkflowActionRow<FTypeChange, FUpdate, FRemove>(
    index: usize,
    action: WorkflowAction,
    total_actions: Signal<usize>,
    field_errors: Signal<HashMap<String, String>>,
    on_type_change: FTypeChange,
    on_update: FUpdate,
    on_remove: FRemove,
) -> impl IntoView
where
    FTypeChange: Fn(usize, String) + 'static + Send + Sync + Copy,
    FUpdate: Fn(usize, WorkflowAction) + 'static + Send + Sync + Copy,
    FRemove: Fn(usize) + 'static + Send + Sync + Copy,
{
    let current_type = action.action_type().to_string();
    let is_webhook = current_type == "webhook";
    let is_email = current_type == "email";

    let url_key = format!("actions[{index}].url");
    let template_key = format!("actions[{index}].template_id");
    let recipient_key = format!("actions[{index}].recipient");

    let can_remove = move || total_actions.get() > 1;

    view! {
        <div class="rounded-xl border border-slate-200 bg-slate-50 p-4">
            <div class="mb-4 flex items-center justify-between gap-3">
                <p class="text-sm font-medium text-slate-700">
                    "Action " {index + 1}
                </p>
                <Show
                    when=can_remove
                    fallback=|| ()
                >
                    <button
                        type="button"
                        on:click=move |_| on_remove(index)
                        class="inline-flex items-center gap-2 text-sm font-medium text-red-600 hover:text-red-700"
                    >
                        <i data-feather="trash-2" class="h-4 w-4"></i>
                        "Remove"
                    </button>
                </Show>
            </div>

            <div class="grid gap-4 md:grid-cols-2">
                <div class="md:col-span-2">
                    <label class="mb-2 block text-sm font-medium text-slate-700">"Action type"</label>
                    <select
                        prop:value=current_type.clone()
                        on:change=move |ev| {
                            let val = event_target_value(&ev);
                            on_type_change(index, val);
                        }
                        class="w-full rounded-lg border border-slate-300 bg-white px-3.5 py-2.5 text-sm text-slate-900 outline-none transition focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                    >
                        <option value="webhook" selected=is_webhook>"Webhook"</option>
                        <option value="email" selected=is_email>"Email"</option>
                    </select>
                </div>

                {match action {
                    WorkflowAction::Webhook { url } => {
                        let url_key_cloned = url_key.clone();
                        let url_err_key = url_key.clone();
                        view! {
                            <div class="md:col-span-2">
                                <label for=format!("workflow-action-url-{index}") class="mb-2 block text-sm font-medium text-slate-700">"Webhook URL"</label>
                                <input
                                    id=format!("workflow-action-url-{index}")
                                    type="url"
                                    prop:value=url.clone()
                                    on:input=move |ev| {
                                        let new_url = event_target_value(&ev);
                                        on_update(index, WorkflowAction::Webhook { url: new_url });
                                    }
                                    class=move || {
                                        if field_errors.get().contains_key(&url_key_cloned) {
                                            "w-full rounded-lg border border-red-400 ring-2 ring-red-100 focus:border-red-500 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400"
                                        } else {
                                            "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                        }
                                    }
                                    placeholder="https://example.com/webhook"
                                />
                                {move || field_errors.get().get(&url_err_key).cloned().map(|err| {
                                    view! { <p class="mt-2 text-xs font-medium text-red-600">{err}</p> }
                                })}
                            </div>
                        }.into_any()
                    }
                    WorkflowAction::Email { template_id, recipient } => {
                        let tmpl_key_cloned = template_key.clone();
                        let tmpl_err_key = template_key.clone();
                        let recip_key_cloned = recipient_key.clone();
                        let recip_err_key = recipient_key.clone();
                        let tmpl_recipient = recipient.clone();
                        let recip_tmpl_id = template_id.clone();

                        view! {
                            <div class="md:col-span-2">
                                <label for=format!("workflow-action-template-{index}") class="mb-2 block text-sm font-medium text-slate-700">"Template ID"</label>
                                <input
                                    id=format!("workflow-action-template-{index}")
                                    type="text"
                                    prop:value=template_id.clone()
                                    on:input=move |ev| {
                                        let new_tmpl = event_target_value(&ev);
                                        on_update(index, WorkflowAction::Email {
                                            template_id: new_tmpl,
                                            recipient: tmpl_recipient.clone(),
                                        });
                                    }
                                    class=move || {
                                        if field_errors.get().contains_key(&tmpl_key_cloned) {
                                            "w-full rounded-lg border border-red-400 ring-2 ring-red-100 focus:border-red-500 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400"
                                        } else {
                                            "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                        }
                                    }
                                    placeholder="welcome-email"
                                />
                                {move || field_errors.get().get(&tmpl_err_key).cloned().map(|err| {
                                    view! { <p class="mt-2 text-xs font-medium text-red-600">{err}</p> }
                                })}
                            </div>

                            <div class="md:col-span-2">
                                <label for=format!("workflow-action-recipient-{index}") class="mb-2 block text-sm font-medium text-slate-700">"Recipient"</label>
                                <input
                                    id=format!("workflow-action-recipient-{index}")
                                    type="email"
                                    prop:value=recipient.clone()
                                    on:input=move |ev| {
                                        let new_recip = event_target_value(&ev);
                                        on_update(index, WorkflowAction::Email {
                                            template_id: recip_tmpl_id.clone(),
                                            recipient: new_recip,
                                        });
                                    }
                                    class=move || {
                                        if field_errors.get().contains_key(&recip_key_cloned) {
                                            "w-full rounded-lg border border-red-400 ring-2 ring-red-100 focus:border-red-500 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400"
                                        } else {
                                            "w-full rounded-lg border border-slate-300 px-3.5 py-2.5 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-primary-500 focus:ring-2 focus:ring-primary-100"
                                        }
                                    }
                                    placeholder="alerts@example.com"
                                />
                                {move || field_errors.get().get(&recip_err_key).cloned().map(|err| {
                                    view! { <p class="mt-2 text-xs font-medium text-red-600">{err}</p> }
                                })}
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}
