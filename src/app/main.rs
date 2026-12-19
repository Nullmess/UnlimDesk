use std::sync::atomic::{AtomicUsize, Ordering};
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};

const APP_URL: &str = "https://unlim-cloud.web.app/login";
const LOGOUT_PATH: &str = "/__unlimdesk/logout";
const ALLOWED_ORIGINS: [&str; 5] = [
    "https://unlim-cloud.web.app",
    "https://vesta.web.telegram.org",
    "https://venus.web.telegram.org",
    "https://web.telegram.org",
    "https://telegram.org",
];

static POPUP_COUNT: AtomicUsize = AtomicUsize::new(0);

fn is_allowed(url: &Url) -> bool {
    ALLOWED_ORIGINS.contains(&url.origin().ascii_serialization().as_str())
}

fn is_logout(url: &Url) -> bool {
    is_allowed(url) && url.path() == LOGOUT_PATH
}

fn open_external(url: &Url) {
    if matches!(url.scheme(), "http" | "https") {
        if let Err(error) = tauri_plugin_opener::open_url(url.as_str(), None::<&str>) {
            eprintln!("Impossible d'ouvrir le lien externe {error}");
        }
    }
}

fn logout(app: &AppHandle) {
    let app = app.clone();
    // Thread dédié pour ne pas bloquer le thread de navigation
    std::thread::spawn(move || {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.clear_all_browsing_data();
            let _ = window.navigate(APP_URL.parse().expect("APP_URL invalide"));
        }
    });
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let nav_handle = app.handle().clone();
            let popup_handle = app.handle().clone();

            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(APP_URL.parse()?))
                .title("UnlimDesk")
                .inner_size(1270.0, 890.0)
                .min_inner_size(900.0, 650.0)
                .initialization_script(include_str!("enhance.js"))
                .on_navigation(move |url| {
                    if is_logout(url) {
                        logout(&nav_handle);
                        return false;
                    }
                    if is_allowed(url) {
                        return true;
                    }
                    open_external(url);
                    false
                })
                .on_new_window(move |url, features| {
                    if !is_allowed(&url) {
                        open_external(&url);
                        return NewWindowResponse::Deny;
                    }
                    let id = POPUP_COUNT.fetch_add(1, Ordering::Relaxed);
                    match WebviewWindowBuilder::new(
                        &popup_handle,
                        format!("popup-{id}"),
                        WebviewUrl::External("about:blank".parse().expect("URL invalide")),
                    )
                    .window_features(features)
                    .title("UnlimDesk")
                    .build()
                    {
                        Ok(window) => NewWindowResponse::Create { window },
                        Err(_) => NewWindowResponse::Deny,
                    }
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running UnlimDesk");
}
