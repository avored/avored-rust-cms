use leptos::prelude::*;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::protected_routes::AuthContext;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::api::SettingsApiClient;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    general: GeneralSettings,
    seo: SeoSettings,
    email: EmailSettings,
    assets: AssetSettings,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct GeneralSettings {
    site_name: String,
    logo_url: String,
    support_email: String,
    timezone: String,
    default_language: String,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            site_name: String::new(),
            logo_url: String::new(),
            support_email: String::new(),
            timezone: "UTC".into(),
            default_language: "en".into(),
        }
    }
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct SeoSettings {
    meta_title: String,
    meta_description: String,
    og_image_url: String,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct EmailSettings {
    smtp_host: String,
    smtp_port: String,
    sender_name: String,
    default_reply_to: String,
}

impl Default for EmailSettings {
    fn default() -> Self {
        Self {
            smtp_host: String::new(),
            smtp_port: "587".into(),
            sender_name: String::new(),
            default_reply_to: String::new(),
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct AssetSettings {
    allowed_mime_types: String,
    max_upload_size_mib: String,
}

impl Default for AssetSettings {
    fn default() -> Self {
        Self {
            allowed_mime_types: "image/*,application/pdf,audio/*,video/*,text/plain".into(),
            max_upload_size_mib: "50".into(),
        }
    }
}

#[component]
pub fn SettingPage() -> impl IntoView {
    #[cfg(target_arch = "wasm32")]
    let auth = use_context::<AuthContext>().expect("AuthContext should be provided");
    let form = RwSignal::new(Settings::default());
    let original = RwSignal::new(Settings::default());
    let active_tab = RwSignal::new("general".to_string());
    let loading = RwSignal::new(true);
    let saving = RwSignal::new(false);
    let dirty = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let success = RwSignal::new(String::new());

    #[cfg(target_arch = "wasm32")]
    {
        let token = auth.auth_token.get_untracked();
        if token.trim().is_empty() {
            error.set("Authentication is required to load settings.".into());
            loading.set(false);
        } else {
            leptos::task::spawn_local(async move {
                match SettingsApiClient::fetch(&token).await {
                    Ok(settings) => {
                        form.set(settings.clone());
                        original.set(settings);
                    }
                    Err(message) => error.set(message),
                }
                loading.set(false);
            });
        }
    }

    let on_save = move |_: leptos::ev::MouseEvent| {
        error.set(String::new());
        success.set(String::new());
        let current = form.get();
        if current.general.site_name.trim().is_empty() {
            active_tab.set("general".into());
            error.set("Site name is required in General settings.".into());
            return;
        }
        if current.general.support_email.trim().is_empty() {
            active_tab.set("general".into());
            error.set("Support email is required in General settings.".into());
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let token = auth.auth_token.get_untracked();
            if token.trim().is_empty() {
                error.set("Authentication is required to save settings.".into());
                return;
            }
            saving.set(true);
            leptos::task::spawn_local(async move {
                match SettingsApiClient::update(&current, &token).await {
                    Ok(updated) => {
                        form.set(updated.clone());
                        original.set(updated);
                        dirty.set(false);
                        success.set("Settings saved successfully.".into());
                    }
                    Err(message) => error.set(message),
                }
                saving.set(false);
            });
        }
    };
    let on_discard = move |_: leptos::ev::MouseEvent| {
        form.set(original.get_untracked());
        dirty.set(false);
        success.set("Changes discarded.".into());
    };

    let input = move |label: &'static str,
                      id: &'static str,
                      value: Signal<String>,
                      update: Callback<String>,
                      kind: &'static str,
                      placeholder: &'static str| {
        view! {
            <div><label for=id class="block text-sm font-medium text-slate-700">{label}</label><input id=id type=kind prop:value=move || value.get() on:input=move |ev| { update.run(event_target_value(&ev)); } class="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 shadow-sm focus:border-primary-500 focus:outline-none focus:ring-1 focus:ring-primary-500" placeholder=placeholder/></div>
        }
    };

    let set_string = move |f: fn(&mut Settings) -> &mut String| {
        let form = form;
        let dirty = dirty;
        Callback::new(move |value| {
            form.update(|state| *f(state) = value);
            dirty.set(true);
        })
    };
    let site = Signal::derive(move || form.get().general.site_name);
    let logo = Signal::derive(move || form.get().general.logo_url);
    let support = Signal::derive(move || form.get().general.support_email);
    let timezone = Signal::derive(move || form.get().general.timezone);
    let language = Signal::derive(move || form.get().general.default_language);
    let meta_title = Signal::derive(move || form.get().seo.meta_title);
    let meta_description = Signal::derive(move || form.get().seo.meta_description);
    let og_image = Signal::derive(move || form.get().seo.og_image_url);
    let smtp_host = Signal::derive(move || form.get().email.smtp_host);
    let smtp_port = Signal::derive(move || form.get().email.smtp_port);
    let sender_name = Signal::derive(move || form.get().email.sender_name);
    let reply_to = Signal::derive(move || form.get().email.default_reply_to);
    let allowed_mime_types = Signal::derive(move || form.get().assets.allowed_mime_types);
    let max_upload_size_mib = Signal::derive(move || form.get().assets.max_upload_size_mib);
    let update = move |field: fn(&mut Settings) -> &mut String| set_string(field);

    view! {
        <div class="min-h-full bg-slate-50 px-4 py-6 pb-24 sm:px-6 lg:px-8"><div class="mx-auto max-w-5xl">
            <div class="mb-8 flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between"><div><h1 class="text-3xl font-bold tracking-tight text-slate-900">"Settings"</h1><p class="mt-1 text-sm text-slate-500">"Manage global CMS preferences, metadata, email delivery, and integrations."</p></div>
                <div class="flex items-center gap-3"><button type="button" on:click=on_discard disabled=move || !dirty.get() || saving.get() class="rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 shadow-sm disabled:opacity-40">"Discard"</button><button type="button" on:click=on_save disabled=move || saving.get() class="rounded-lg bg-primary-600 px-5 py-2 text-sm font-semibold text-white shadow-sm disabled:opacity-50">{move || if saving.get() { "Saving..." } else { "Save Changes" }}</button></div>
            </div>
            <Show when=move || !error.get().is_empty() fallback=|| ()><div class="mb-6 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">{move || error.get()}</div></Show>
            <Show when=move || !success.get().is_empty() fallback=|| ()><div class="mb-6 rounded-lg border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800" role="status">{move || success.get()}</div></Show>
            <div class="mb-6 border-b border-slate-200"><nav class="-mb-px flex space-x-8" aria-label="Tabs">{["general", "seo", "email", "assets"].into_iter().map(|tab| { let label = match tab { "general" => "General", "seo" => "SEO & Metadata", "email" => "Email & Delivery", _ => "Assets" }; view! { <button type="button" on:click=move |_| active_tab.set(tab.into()) class=move || if active_tab.get() == tab { "border-primary-600 text-primary-600 font-semibold border-b-2 py-3 px-1 text-sm" } else { "border-transparent text-slate-500 border-b-2 py-3 px-1 text-sm" }>{label}</button> } }).collect_view()}</nav></div>
            <Show when=move || loading.get() fallback=move || view! {
                <Show when=move || active_tab.get() == "general" fallback=|| ()><section class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8"><h2 class="mb-6 text-base font-semibold text-slate-900">"General Information"</h2><div class="grid gap-6 sm:grid-cols-2">
                    {input("Site Name", "site_name", site, update(|s| &mut s.general.site_name), "text", "AvoRed CMS")}
                    {input("Logo URL", "logo_url", logo, update(|s| &mut s.general.logo_url), "text", "/assets/images/avored.svg")}
                    {input("Support Email", "support_email", support, update(|s| &mut s.general.support_email), "email", "support@example.com")}
                    {input("Timezone", "timezone", timezone, update(|s| &mut s.general.timezone), "text", "UTC")}
                    {input("Default Language", "default_language", language, update(|s| &mut s.general.default_language), "text", "en")}
                </div></section></Show>
                <Show when=move || active_tab.get() == "seo" fallback=|| ()><section class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8"><h2 class="mb-6 text-base font-semibold text-slate-900">"Search Engine & Social Metadata"</h2><div class="space-y-5">
                    {input("Default Meta Title", "meta_title", meta_title, update(|s| &mut s.seo.meta_title), "text", "AvoRed CMS")}
                    <div><label for="meta_description" class="block text-sm font-medium text-slate-700">"Default Meta Description"</label><textarea id="meta_description" rows="3" prop:value=move || meta_description.get() on:input=move |ev| update(|s| &mut s.seo.meta_description).run(event_target_value(&ev)) class="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 text-sm" placeholder="A modular, blazing fast open-source CMS built with Rust."></textarea></div>
                    {input("Social Share Image (OG Image URL)", "og_image_url", og_image, update(|s| &mut s.seo.og_image_url), "text", "https://example.com/og-image.jpg")}
                </div></section></Show>
                <Show when=move || active_tab.get() == "email" fallback=|| ()><section class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8"><h2 class="mb-6 text-base font-semibold text-slate-900">"Outbound Email Configuration"</h2><div class="grid gap-6 sm:grid-cols-2">
                    {input("SMTP Host", "smtp_host", smtp_host, update(|s| &mut s.email.smtp_host), "text", "smtp.mailtrap.io")}
                    {input("SMTP Port", "smtp_port", smtp_port, update(|s| &mut s.email.smtp_port), "text", "587")}
                    {input("Default Sender Name", "sender_name", sender_name, update(|s| &mut s.email.sender_name), "text", "AvoRed CMS")}
                    {input("Default Reply-To", "default_reply_to", reply_to, update(|s| &mut s.email.default_reply_to), "email", "no-reply@example.com")}
                </div></section></Show>
                <Show when=move || active_tab.get() == "assets" fallback=|| ()><section class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8"><h2 class="mb-2 text-base font-semibold text-slate-900">"Asset Upload Rules"</h2><p class="mb-6 text-sm text-slate-500">"Configure accepted file types and the maximum upload size per file."</p><div class="space-y-5">
                    {input("Maximum Upload Size (MiB)", "max_upload_size_mib", max_upload_size_mib, update(|s| &mut s.assets.max_upload_size_mib), "number", "50")}
                    <div><label for="allowed_mime_types" class="block text-sm font-medium text-slate-700">"Allowed MIME Types"</label><textarea id="allowed_mime_types" rows="4" prop:value=move || allowed_mime_types.get() on:input=move |ev| update(|s| &mut s.assets.allowed_mime_types).run(event_target_value(&ev)) class="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 text-sm" placeholder="image/*,application/pdf,audio/*,video/*,text/plain"></textarea><p class="mt-1 text-xs text-slate-500">"Comma-separated MIME types and type wildcards, e.g. image/*,application/pdf."</p></div>
                </div></section></Show>
            }><div class="p-16 text-center text-sm text-slate-500">"Loading settings..."</div></Show>
            <Show when=move || dirty.get() fallback=|| ()><div class="fixed bottom-6 left-1/2 z-40 flex -translate-x-1/2 items-center gap-4 rounded-xl border border-slate-200 bg-white px-6 py-3 shadow-xl"><span class="text-xs font-medium text-amber-700">"You have unsaved changes"</span><button type="button" on:click=on_discard disabled=move || saving.get() class="text-xs font-semibold">"Discard"</button><button type="button" on:click=on_save disabled=move || saving.get() class="rounded-lg bg-primary-600 px-4 py-1.5 text-xs font-semibold text-white">"Save Changes"</button></div></Show>
        </div></div>
    }
}
