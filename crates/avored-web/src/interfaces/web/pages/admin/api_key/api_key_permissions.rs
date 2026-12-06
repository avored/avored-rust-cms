use leptos::prelude::*;

use super::api_key_types::ApiKeyPermission;

const PERMISSION_OPTIONS: [(&str, &str, &str, &str); 5] = [
    (
        "GET",
        "/api/v1/entities",
        "Paginate / list entity records",
        "blue",
    ),
    (
        "POST",
        "/api/v1/entities",
        "Create a new entity record",
        "emerald",
    ),
    (
        "GET",
        "/api/v1/entities/{id}",
        "Fetch a record by ID",
        "blue",
    ),
    (
        "PATCH",
        "/api/v1/entities/{id}",
        "Update a record by ID",
        "amber",
    ),
    (
        "DELETE",
        "/api/v1/entities/{id}",
        "Delete a record by ID",
        "rose",
    ),
];

pub fn permission_keys(permissions: &[ApiKeyPermission]) -> Vec<String> {
    PERMISSION_OPTIONS
        .iter()
        .filter(|(method, endpoint, _, _)| {
            permissions
                .iter()
                .any(|permission| permission.method == *method && permission.endpoint == *endpoint)
        })
        .map(|(method, endpoint, _, _)| format!("{method}:{endpoint}"))
        .collect()
}

pub fn preserved_permissions(permissions: &[ApiKeyPermission]) -> Vec<ApiKeyPermission> {
    permissions
        .iter()
        .filter(|permission| {
            !PERMISSION_OPTIONS.iter().any(|(method, endpoint, _, _)| {
                permission.method == *method && permission.endpoint == *endpoint
            })
        })
        .cloned()
        .collect()
}

pub fn selected_permissions(selected: &[String]) -> Vec<ApiKeyPermission> {
    PERMISSION_OPTIONS
        .iter()
        .filter(|(method, endpoint, _, _)| {
            let key = format!("{method}:{endpoint}");
            selected.iter().any(|selected| selected == &key)
        })
        .map(|(method, endpoint, _, _)| ApiKeyPermission {
            method: (*method).to_string(),
            endpoint: (*endpoint).to_string(),
        })
        .collect()
}

pub fn permission_fields(selected: RwSignal<Vec<String>>) -> impl IntoView {
    view! {
        <div class="mt-4 divide-y divide-slate-100 rounded-lg border border-slate-200 bg-slate-50/50">
            <For
                each=|| PERMISSION_OPTIONS.to_vec()
                key=|(method, endpoint, _, _)| format!("{method}:{endpoint}")
                let:option
            >
                {
                    let (method, endpoint, description, color) = option;
                    let permission_key = format!("{method}:{endpoint}");
                    let change_key = permission_key.clone();
                    let color_classes = match color {
                        "blue" => "bg-blue-50 text-blue-700",
                        "emerald" => "bg-emerald-50 text-emerald-700",
                        "amber" => "bg-amber-50 text-amber-700",
                        _ => "bg-rose-50 text-rose-700",
                    };
                    view! {
                        <label class="flex cursor-pointer items-center justify-between p-4 hover:bg-slate-100/50">
                            <div class="flex items-center gap-3">
                                <input
                                    type="checkbox"
                                    prop:checked=move || selected.get().contains(&permission_key)
                                    on:change=move |ev| {
                                        let checked = event_target_checked(&ev);
                                        selected.update(|permissions| {
                                            if checked {
                                                if !permissions.contains(&change_key) {
                                                    permissions.push(change_key.clone());
                                                }
                                            } else {
                                                permissions.retain(|key| key != &change_key);
                                            }
                                        });
                                    }
                                    class="h-4 w-4 rounded border-slate-300 text-primary-600 focus:ring-primary-500"
                                />
                                <div>
                                    <span class=format!("inline-flex items-center rounded-md px-2 py-0.5 text-xs font-semibold {color_classes}")>{method}</span>
                                    <span class="ml-2 font-mono text-xs text-slate-800">{endpoint}</span>
                                </div>
                            </div>
                            <span class="text-xs text-slate-500">{description}</span>
                        </label>
                    }
                }

            </For>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::preserved_permissions;
    use crate::interfaces::web::pages::admin::api_key::api_key_types::ApiKeyPermission;

    #[test]
    fn keeps_permissions_not_editable_in_the_current_form() {
        let unlisted = ApiKeyPermission {
            method: "PUT".into(),
            endpoint: "/api/v1/entities/{id}".into(),
        };
        let permissions = vec![
            ApiKeyPermission {
                method: "GET".into(),
                endpoint: "/api/v1/entities".into(),
            },
            unlisted.clone(),
        ];

        assert_eq!(preserved_permissions(&permissions), vec![unlisted]);
    }
}
