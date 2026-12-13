use leptos::ev::SubmitEvent;
use leptos::prelude::*;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::protected_routes::AuthContext;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::{
    AdminProfile, AdminProfileApiClient, ChangeAdminPassword, UpdateAdminProfile,
};
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::protected_routes::LoggedInUser;
#[cfg(target_arch = "wasm32")]
use gloo_storage::Storage;

#[component]
pub fn AdminProfilePage() -> impl IntoView {
    #[cfg(target_arch = "wasm32")]
    let auth = use_context::<AuthContext>().expect("AuthContext should be provided");
    #[cfg(target_arch = "wasm32")]
    let auth_token = auth.auth_token;
    #[cfg(target_arch = "wasm32")]
    let logged_in_user = auth.logged_in_user;
    let active_tab = RwSignal::new("profile");
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let current_password = RwSignal::new(String::new());
    let new_password = RwSignal::new(String::new());
    let confirm_password = RwSignal::new(String::new());
    let loading = RwSignal::new(true);
    let submitting_profile = RwSignal::new(false);
    let submitting_password = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let success = RwSignal::new(String::new());
    #[cfg(target_arch = "wasm32")]
    {
        let token = auth_token.get_untracked();
        if token.trim().is_empty() {
            error.set("Authentication is required to load profile details.".into());
            loading.set(false);
        } else {
            leptos::task::spawn_local(async move {
                match AdminProfileApiClient::fetch(&token).await {
                    Ok(profile) => {
                        name.set(profile.name);
                        email.set(profile.email);
                    }
                    Err(message) => error.set(message),
                }
                loading.set(false);
            });
        }
    }

    let on_profile_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        error.set(String::new());
        success.set(String::new());

        let name_value = name.get().trim().to_string();
        let email_value = email.get().trim().to_string();
        if name_value.is_empty() {
            error.set("Name is required.".into());
            return;
        }
        if email_value.is_empty() {
            error.set("Email is required.".into());
            return;
        }
        if submitting_profile.get_untracked() {
            return;
        }

        #[cfg(target_arch = "wasm32")]
        {
            let token = auth_token.get_untracked();
            if token.trim().is_empty() {
                error.set("Authentication is required to update profile details.".into());
                return;
            }

            submitting_profile.set(true);
            leptos::task::spawn_local(async move {
                let updated = AdminProfileApiClient::update(
                    &UpdateAdminProfile {
                        name: name_value,
                        email: email_value,
                    },
                    &token,
                )
                .await;

                match updated {
                    Ok(()) => {
                        success.set("Profile updated successfully.".into());
                        match AdminProfileApiClient::fetch(&token).await {
                            Ok(profile) => {
                                name.set(profile.name.clone());
                                email.set(profile.email.clone());
                                if let Err(message) = sync_profile(&profile, logged_in_user) {
                                    error.set(format!(
                                        "Profile was saved, but the refreshed profile could not be synchronized: {message}"
                                    ));
                                }
                            }
                            Err(message) => error.set(format!(
                                "Profile was saved, but the refreshed profile could not be synchronized: {message}"
                            )),
                        }
                    }
                    Err(message) => error.set(message),
                }
                submitting_profile.set(false);
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (name_value, email_value);
        }
    };

    let on_password_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        error.set(String::new());
        success.set(String::new());

        let current_value = current_password.get();
        let new_value = new_password.get();
        let confirm_value = confirm_password.get();
        if current_value.is_empty() {
            error.set("Current password is required.".into());
            return;
        }
        if new_value.is_empty() {
            error.set("New password is required.".into());
            return;
        }
        if new_value.encode_utf16().count() < 6 {
            error.set("New password must be at least 6 characters.".into());
            return;
        }
        if new_value != confirm_value {
            error.set("New password and confirm password do not match.".into());
            return;
        }
        if submitting_password.get_untracked() {
            return;
        }

        #[cfg(target_arch = "wasm32")]
        {
            let token = auth_token.get_untracked();
            if token.trim().is_empty() {
                error.set("Authentication is required to update the password.".into());
                return;
            }

            submitting_password.set(true);
            leptos::task::spawn_local(async move {
                match AdminProfileApiClient::change_password(
                    &ChangeAdminPassword {
                        current_password: current_value,
                        new_password: new_value,
                        confirm_password: confirm_value,
                    },
                    &token,
                )
                .await
                {
                    Ok(response) => {
                        success.set(if response.message.is_empty() {
                            "Password updated successfully.".into()
                        } else {
                            response.message
                        });
                        current_password.set(String::new());
                        new_password.set(String::new());
                        confirm_password.set(String::new());
                    }
                    Err(message) => error.set(message),
                }
                submitting_password.set(false);
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (current_value, new_value, confirm_value);
        }
    };

    view! {
        <div class="min-h-full bg-slate-50 px-4 py-6 sm:px-6 lg:px-8">
            <div class="mx-auto max-w-4xl">
                <div class="mb-8">
                    <h1 class="text-3xl font-semibold tracking-tight text-slate-900">"Admin Profile"</h1>
                    <p class="mt-2 text-sm text-slate-500">
                        "Manage your administrator profile details and account password."
                    </p>
                </div>

                <Show when=move || !error.get().is_empty() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">
                        <i data-feather="alert-circle" class="mt-0.5 h-4 w-4 shrink-0"></i>
                        <span>{move || error.get()}</span>
                    </div>
                </Show>

                <Show when=move || !success.get().is_empty() fallback=|| ()>
                    <div class="mb-6 flex items-start gap-3 rounded-lg border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800" role="status">
                        <i data-feather="check-circle" class="mt-0.5 h-4 w-4 shrink-0 text-emerald-600"></i>
                        <span>{move || success.get()}</span>
                    </div>
                </Show>

                <div class="mb-6 border-b border-slate-200">
                    <nav class="-mb-px flex space-x-8" aria-label="Tabs">
                        <button
                            type="button"
                            on:click=move |_| active_tab.set("profile")
                            class=move || if active_tab.get() == "profile" {
                                "whitespace-nowrap border-b-2 border-primary-600 py-3 px-1 text-sm font-medium text-primary-600 transition-colors"
                            } else {
                                "whitespace-nowrap border-b-2 border-transparent py-3 px-1 text-sm text-slate-500 transition-colors hover:border-slate-300 hover:text-slate-700"
                            }
                        >
                            "Profile Details"
                        </button>
                        <button
                            type="button"
                            on:click=move |_| active_tab.set("password")
                            class=move || if active_tab.get() == "password" {
                                "whitespace-nowrap border-b-2 border-primary-600 py-3 px-1 text-sm font-medium text-primary-600 transition-colors"
                            } else {
                                "whitespace-nowrap border-b-2 border-transparent py-3 px-1 text-sm text-slate-500 transition-colors hover:border-slate-300 hover:text-slate-700"
                            }
                        >
                            "Change Password"
                        </button>
                    </nav>
                </div>

                <Show when=move || active_tab.get() == "profile" fallback=|| ()>
                    <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                        <Show when=move || loading.get() fallback=|| ()>
                            <div class="flex items-center justify-center p-12 text-sm text-slate-500">
                                <i data-feather="loader" class="mr-2 h-5 w-5 animate-spin"></i>
                                "Loading profile details..."
                            </div>
                        </Show>

                        <Show when=move || !loading.get() fallback=|| ()>
                            <form on:submit=move |ev| on_profile_submit(ev) class="space-y-6 p-6 sm:p-8">
                                <div>
                                    <label for="name" class="block text-sm font-medium text-slate-700">"Full Name"</label>
                                    <input
                                        id="name"
                                        type="text"
                                        prop:value=move || name.get()
                                        on:input=move |ev| name.set(event_target_value(&ev))
                                        required
                                        class="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 shadow-sm focus:border-primary-500 focus:outline-none focus:ring-1 focus:ring-primary-500"
                                        placeholder="Your Name"
                                    />
                                </div>

                                <div>
                                    <label for="email" class="block text-sm font-medium text-slate-700">"Email Address"</label>
                                    <input
                                        id="email"
                                        type="email"
                                        prop:value=move || email.get()
                                        on:input=move |ev| email.set(event_target_value(&ev))
                                        required
                                        class="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 shadow-sm focus:border-primary-500 focus:outline-none focus:ring-1 focus:ring-primary-500"
                                        placeholder="admin@example.com"
                                    />
                                </div>

                                <div class="flex justify-end border-t border-slate-100 pt-4">
                                    <button
                                        type="submit"
                                        disabled=move || submitting_profile.get()
                                        class="inline-flex items-center gap-2 rounded-lg bg-primary-600 px-4 py-2 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2 disabled:opacity-50"
                                    >
                                        <Show when=move || submitting_profile.get() fallback=|| "Save Changes">
                                            "Saving..."
                                        </Show>
                                    </button>
                                </div>
                            </form>
                        </Show>
                    </div>
                </Show>

                <Show when=move || active_tab.get() == "password" fallback=|| ()>
                    <div class="overflow-hidden rounded-xl border border-slate-200 bg-white shadow-sm">
                        <form on:submit=move |ev| on_password_submit(ev) class="space-y-6 p-6 sm:p-8">
                            <div>
                                <label for="current_password" class="block text-sm font-medium text-slate-700">"Current Password"</label>
                                <input
                                    id="current_password"
                                    type="password"
                                    prop:value=move || current_password.get()
                                    on:input=move |ev| current_password.set(event_target_value(&ev))
                                    required
                                    class="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 shadow-sm focus:border-primary-500 focus:outline-none focus:ring-1 focus:ring-primary-500"
                                    placeholder="••••••••"
                                />
                            </div>

                            <div>
                                <label for="new_password" class="block text-sm font-medium text-slate-700">"New Password"</label>
                                <input
                                    id="new_password"
                                    type="password"
                                    prop:value=move || new_password.get()
                                    on:input=move |ev| new_password.set(event_target_value(&ev))
                                    required
                                    class="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 shadow-sm focus:border-primary-500 focus:outline-none focus:ring-1 focus:ring-primary-500"
                                    placeholder="Minimum 6 characters"
                                />
                            </div>

                            <div>
                                <label for="confirm_password" class="block text-sm font-medium text-slate-700">"Confirm New Password"</label>
                                <input
                                    id="confirm_password"
                                    type="password"
                                    prop:value=move || confirm_password.get()
                                    on:input=move |ev| confirm_password.set(event_target_value(&ev))
                                    required
                                    class="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 shadow-sm focus:border-primary-500 focus:outline-none focus:ring-1 focus:ring-primary-500"
                                    placeholder="Repeat new password"
                                />
                            </div>

                            <div class="flex justify-end border-t border-slate-100 pt-4">
                                <button
                                    type="submit"
                                    disabled=move || submitting_password.get()
                                    class="inline-flex items-center gap-2 rounded-lg bg-primary-600 px-4 py-2 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:ring-offset-2 disabled:opacity-50"
                                >
                                    <Show when=move || submitting_password.get() fallback=|| "Update Password">
                                        "Updating..."
                                    </Show>
                                </button>
                            </div>
                        </form>
                    </div>
                </Show>
            </div>
        </div>
    }
}

#[cfg(target_arch = "wasm32")]
fn sync_profile(
    profile: &AdminProfile,
    logged_in_user: RwSignal<Option<LoggedInUser>>,
) -> Result<(), String> {
    let stored_profile = LoggedInUser {
        id: profile.id.clone(),
        name: profile.name.clone(),
        email: profile.email.clone(),
    };
    gloo_storage::LocalStorage::set("auth_user", &stored_profile)
        .map_err(|error| format!("Failed to update stored profile: {error}"))?;

    logged_in_user.set(Some(stored_profile));

    let window = web_sys::window().ok_or_else(|| "Browser window is unavailable.".to_string())?;
    let event = web_sys::Event::new("auth-profile-updated")
        .map_err(|error| format!("Failed to create profile update event: {error:?}"))?;
    window
        .dispatch_event(&event)
        .map_err(|error| format!("Failed to dispatch profile update event: {error:?}"))?;

    Ok(())
}
