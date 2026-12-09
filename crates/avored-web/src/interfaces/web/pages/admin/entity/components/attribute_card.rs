use leptos::prelude::*;
use rust_i18n::t;

use super::super::entity_types::AttributeDraft;

#[component]
pub fn AttributeCard<FEdit, FRemove>(
    attribute: AttributeDraft,
    on_edit: FEdit,
    on_remove: FRemove,
) -> impl IntoView
where
    FEdit: Fn(AttributeDraft) + 'static + Send + Sync,
    FRemove: Fn(String) + 'static + Send + Sync,
{
    let attr_for_edit = attribute.clone();
    let attr_id_for_remove = attribute.id.clone();
    let name = attribute.name;
    let field_type_str = attribute.field_type.to_string();
    let identifier = attribute.identifier;
    let data_type_str = attribute.data_type.to_string();
    let is_required = attribute.is_required;

    view! {
        <div class="flex flex-col gap-3 rounded-xl border border-slate-200 bg-white p-4 sm:flex-row sm:items-center sm:justify-between">
            <div>
                <div class="flex items-center gap-2">
                    <p class="font-medium text-slate-900">{name}</p>
                    <span class="rounded-full bg-primary-50 px-2 py-0.5 text-[11px] font-medium text-primary-700">
                        {field_type_str}
                    </span>
                    <Show when=move || is_required fallback=|| ()>
                        <span class="rounded-full bg-amber-50 px-2 py-0.5 text-[11px] font-medium text-amber-700">
                            {t!("required_field")}
                        </span>
                    </Show>
                </div>
                <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-slate-500">
                    <span class="rounded bg-slate-100 px-2 py-1 font-mono">{identifier}</span>
                    <span class="rounded bg-slate-100 px-2 py-1">{data_type_str}</span>
                </div>
            </div>
            <div class="flex items-center gap-2">
                <button
                    type="button"
                    on:click=move |_| on_edit(attr_for_edit.clone())
                    class="inline-flex items-center justify-center gap-2 rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                >
                    <i data-feather="edit-3" class="h-4 w-4"></i>
                    {t!("edit")}
                </button>
                <button
                    type="button"
                    on:click=move |_| on_remove(attr_id_for_remove.clone())
                    class="inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 transition hover:bg-slate-50"
                >
                    {t!("remove")}
                </button>
            </div>
        </div>
    }
}
