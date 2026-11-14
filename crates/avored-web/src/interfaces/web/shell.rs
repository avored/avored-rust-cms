use crate::interfaces::web::web_routes::WebApp;
use leptos::prelude::*;
use leptos_meta::*;

#[component]
pub fn Shell() -> impl IntoView {
    // log::info!("Shell component mounted");
    #[cfg(feature = "ssr")]
    let vite_dev_server = std::env::var("VITE_DEV_SERVER").ok();
    #[cfg(not(feature = "ssr"))]
    let vite_dev_server: Option<String> = None;

    let app_script_src = vite_dev_server
        .as_ref()
        .map(|url| format!("{url}/resources/js/app.ts"))
        .unwrap_or_else(|| format!("/assets/js/app.js?v={}", chrono::Utc::now().timestamp()));

    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <link rel="icon" type="image/x-icon" href="/assets/images/favicon.ico"/>
                <Stylesheet id="app-styles" href={format!("/public/pkg/avored-rust-cms.css?v={}", chrono::Utc::now().timestamp())} />
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <MetaTags/>
            </head>
            <body>
                <WebApp/>
                {vite_dev_server.as_ref().map(|url| view! {
                    <script type="module" src=format!("{url}/@vite/client")></script>
                })}
                <script type="module" src=app_script_src></script>
                <script type="module">
                    {r#"import init, { hydrate } from '/public/pkg/avored-rust-cms.js';
                    await init('/public/pkg/avored-rust-cms.wasm').then(hydrate);
                    window.leptos_hydrated = true;
                    console.log('Leptos hydrated');
                    window.dispatchEvent(new CustomEvent('leptos-hydrated'));"#}
                </script>
            </body>
        </html>
    }
}
