mod box_status;
mod config;
mod kairmel;
#[cfg(desktop)]
mod menu;
mod native_auth;
#[cfg(desktop)]
mod reachability;
#[cfg(desktop)]
mod sidecar;

use std::sync::Arc;
#[cfg(desktop)]
use std::time::Duration;
use std::time::Instant;

use serde_json::{json, Value};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_opener::OpenerExt;

use kairmel::{should_open_externally, should_stay_in_webview};
use native_auth::PendingLogin;
use url::Url;

const MAIN_WINDOW: &str = "main";
const OFFLINE_PAGE: &str = "offline.html";
#[cfg(desktop)]
const REACHABILITY_TIMEOUT: Duration = Duration::from_secs(3);

/// Start a native Google sign-in: remember a fresh verifier and open the
/// system browser at the start URL carrying the matching challenge.
fn start_native_google_login(app: &AppHandle, pending: &PendingLogin, start: &Url) {
    let verifier = match native_auth::generate_verifier() {
        Ok(v) => v,
        Err(err) => {
            eprintln!("native google sign-in: no secure randomness available: {err}");
            return;
        }
    };
    let target =
        native_auth::build_system_browser_url(start, &native_auth::challenge_for(&verifier));
    pending.begin(verifier, Instant::now());
    if let Err(err) = app.opener().open_url(target.as_str(), None::<&str>) {
        eprintln!("native google sign-in: could not open the system browser: {err}");
    }
}

/// Handle `com.kairmel.app://auth/callback?code=...`: on a valid link with a
/// live pending verifier, load the exchange URL in the main WebView. Anything
/// else is ignored without navigating.
fn handle_deep_link(app: &AppHandle, origin: &Url, pending: &PendingLogin, link: &Url) {
    let Some(code) = native_auth::parse_callback(link) else {
        eprintln!("native google sign-in: ignoring unrecognised deep link");
        return;
    };
    let Some(verifier) = pending.take(Instant::now()) else {
        eprintln!("native google sign-in: no pending login (missing, used or expired); ignoring");
        return;
    };
    let Some(exchange) = native_auth::build_exchange_url(origin, &code, &verifier) else {
        eprintln!("native google sign-in: could not build the exchange URL");
        return;
    };
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        eprintln!("native google sign-in: main window not found");
        return;
    };
    if let Err(err) = window.navigate(exchange) {
        eprintln!("native google sign-in: navigation failed: {err}");
        return;
    }
    #[cfg(desktop)]
    {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

const BOX_PAGE: &str = "box.html";
const TOOLKITS_PAGE: &str = "toolkits.html";

#[cfg(desktop)]
fn bundled_page(page: &str) -> Url {
    let base = if cfg!(windows) {
        "http://tauri.localhost/"
    } else {
        "tauri://localhost/"
    };
    Url::parse(base).unwrap().join(page).unwrap()
}

fn require_bundled_page(window: &WebviewWindow, page: &str) -> Result<(), &'static str> {
    let url = window.url().map_err(|_| "Page unavailable")?;
    if kairmel::is_bundled_page(&url, page) {
        Ok(())
    } else {
        Err("Page unavailable")
    }
}

/// The Boo add-on entry opens the live Boo web app (/app) on the configured origin.
pub(crate) fn boo_app(origin: &Url) -> Url {
    origin.join("/app").unwrap_or_else(|_| origin.clone())
}

#[tauri::command]
fn workspace_links(
    window: WebviewWindow,
    urls: State<'_, kairmel::KairmelUrls>,
    founder: State<'_, config::FounderUrls>,
) -> Result<Value, &'static str> {
    if require_bundled_page(&window, BOX_PAGE).is_ok() {
        return Ok(json!({ "box": founder.local_box.as_str() }));
    }
    if require_bundled_page(&window, TOOLKITS_PAGE).is_ok() {
        return Ok(json!({
            "gloop": founder.gloop.as_str(),
            "engine": founder.engine.as_ref().map(Url::as_str),
        }));
    }
    require_bundled_page(&window, OFFLINE_PAGE)?;
    Ok(json!({
        "kairmel": urls.creer.as_str(),
        "comma": founder.comma.as_ref().map(Url::as_str),
        "bocalines": founder.bocalines.as_ref().map(Url::as_str),
        "gloop": boo_app(&founder.gloop).as_str(),
        "box": BOX_PAGE,
        "toolkits": TOOLKITS_PAGE,
    }))
}

#[tauri::command]
async fn box_status(
    window: WebviewWindow,
    founder: State<'_, config::FounderUrls>,
) -> Result<Value, &'static str> {
    require_bundled_page(&window, BOX_PAGE)?;
    box_status::read(&founder.local_box).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let urls = config::load();
    let founder = config::FounderUrls::load();
    let mut allowed_origins = vec![urls.origin.clone(), urls.marche.clone()];
    allowed_origins.extend(founder.origins().cloned());

    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build());

    let app = builder
        .manage(founder.clone())
        .manage(urls.clone())
        .invoke_handler(tauri::generate_handler![workspace_links, box_status])
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_opener::init())
        .setup(move |app| {
            #[cfg(desktop)]
            let start_url = if reachability::is_reachable(&urls.origin, REACHABILITY_TIMEOUT) {
                WebviewUrl::External(urls.creer.clone())
            } else {
                WebviewUrl::App(OFFLINE_PAGE.into())
            };

            #[cfg(mobile)]
            let start_url = WebviewUrl::App(OFFLINE_PAGE.into());
            #[cfg(desktop)]
            app.manage(std::sync::Mutex::new(sidecar::Sidecar::start(&founder.local_box)));

            let nav_origins = allowed_origins.clone();
            let app_handle = app.handle().clone();
            let pending = Arc::new(PendingLogin::default());
            let kairmel_origin = urls.origin.clone();

            {
                let app_handle = app_handle.clone();
                let pending = pending.clone();
                let kairmel_origin = kairmel_origin.clone();
                app.deep_link().on_open_url(move |event| {
                    for link in event.urls() {
                        handle_deep_link(&app_handle, &kairmel_origin, &pending, &link);
                    }
                });
            }
            let window = WebviewWindowBuilder::new(app, MAIN_WINDOW, start_url);
            #[cfg(desktop)]
            let window = window
                .title("Boo")
                .min_inner_size(900.0, 600.0)
                .inner_size(1280.0, 800.0);
            window
                .on_navigation(move |url| {
                    if native_auth::is_google_start(url, &kairmel_origin) {
                        start_native_google_login(&app_handle, &pending, url);
                        return false;
                    }
                    if should_stay_in_webview(url, &nav_origins) {
                        return true;
                    }
                    if should_open_externally(url) {
                        let _ = app_handle.opener().open_url(url.as_str(), None::<&str>);
                    }
                    false
                })
                .build()?;

            #[cfg(desktop)]
            menu::install(app, MAIN_WINDOW, urls, founder)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building the Boo app shell");
    app.run(|_app, _event| {
        #[cfg(desktop)]
        if matches!(_event, tauri::RunEvent::Exit) {
            let sidecar = _app.state::<std::sync::Mutex<Option<sidecar::Sidecar>>>();
            let _ = sidecar.lock().unwrap().take();
        }
    });
}
