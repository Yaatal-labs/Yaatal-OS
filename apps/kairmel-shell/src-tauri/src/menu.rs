//! Native shortcuts to Kairmel's creator and merchant workspaces that
//! navigate the single window to a configured Kairmel URL. This
//! is native OS chrome, not a page injected into the webview, so it needs
//! no Tauri IPC/capability grant to work.

use tauri::menu::{Menu, MenuEvent, MenuItem, Submenu};
use tauri::{App, Manager};
use url::Url;

use crate::config::FounderUrls;
use crate::kairmel::KairmelUrls;

const ID_CREER: &str = "kairmel-creer";
const ID_APPS: &str = "kairmel-apps";
const ID_DECOUVRIR: &str = "kairmel-decouvrir";
const ID_BOUTIQUE: &str = "kairmel-boutique";
const ID_COMMANDES: &str = "kairmel-commandes";
const ID_ARGENT: &str = "kairmel-argent";
const ID_DIRECT: &str = "kairmel-direct";
const ID_COMPTE: &str = "kairmel-compte";

const FOUNDER_ITEMS: [(&str, &str); 7] = [
    ("workspace-home", "Boo Home"),
    ("workspace-gloop", "Boo"),
    ("workspace-kairmel", "Build"),
    ("workspace-comma", "Team"),
    ("workspace-bocalines", "Front Desk agents"),
    ("workspace-box", "Box"),
    ("workspace-toolkits", "Toolkits"),
];

fn founder_target(urls: &KairmelUrls, founder: &FounderUrls, id: &str) -> Option<Url> {
    match id {
        "workspace-kairmel" => Some(urls.creer.clone()),
        "workspace-comma" => founder.comma.clone(),
        "workspace-bocalines" => founder.bocalines.clone(),
        "workspace-home" => Some(crate::bundled_page(crate::HOME_PAGE)),
        "workspace-gloop" => Some(crate::boo_app(&founder.gloop)),
        "workspace-box" => Some(crate::bundled_page(crate::BOX_PAGE)),
        "workspace-toolkits" => Some(crate::bundled_page(crate::TOOLKITS_PAGE)),
        _ => None,
    }
}

/// Build and attach the window menu, and wire its clicks to navigation.
pub fn install(app: &App, window_label: &'static str, urls: KairmelUrls, founder: FounderUrls) -> tauri::Result<()> {
    let creer = MenuItem::with_id(app, ID_CREER, "Créer", true, None::<&str>)?;
    let apps = MenuItem::with_id(app, ID_APPS, "Mes apps", true, None::<&str>)?;
    let decouvrir = MenuItem::with_id(app, ID_DECOUVRIR, "Découvrir", true, None::<&str>)?;
    let boutique = MenuItem::with_id(app, ID_BOUTIQUE, "Boutique", true, None::<&str>)?;
    let commandes = MenuItem::with_id(app, ID_COMMANDES, "Commandes", true, None::<&str>)?;
    let argent = MenuItem::with_id(app, ID_ARGENT, "Argent", true, None::<&str>)?;
    let direct = MenuItem::with_id(app, ID_DIRECT, "Direct", true, None::<&str>)?;
    let compte = MenuItem::with_id(app, ID_COMPTE, "Compte", true, None::<&str>)?;
    let workspaces = Submenu::with_items(
        app,
        "Build",
        true,
        &[
            &creer, &apps, &decouvrir, &boutique, &commandes, &argent, &direct, &compte,
        ],
    )?;
    let switcher = Submenu::new(app, "Add-ons", true)?;
    for (id, label) in FOUNDER_ITEMS {
        if founder_target(&urls, &founder, id).is_some() {
            switcher.append(&MenuItem::with_id(app, id, label, true, None::<&str>)?)?;
        }
    }
    let menu = Menu::with_items(app, &[&switcher, &workspaces])?;
    app.set_menu(menu)?;

    app.on_menu_event(move |app, event| handle_menu_event(app, event, window_label, &urls, &founder));

    Ok(())
}

fn handle_menu_event(
    app: &tauri::AppHandle,
    event: MenuEvent,
    window_label: &str,
    urls: &KairmelUrls,
    founder: &FounderUrls,
) {
    let id = event.id().as_ref();
    let Some(target) = founder_target(urls, founder, id)
        .or_else(|| target_for_menu_id(urls, id).cloned()) else {
        return;
    };
    if let Some(window) = app.get_webview_window(window_label) {
        let _ = window.navigate(target);
        let _ = window.set_focus();
    }
}

fn target_for_menu_id<'a>(urls: &'a KairmelUrls, id: &str) -> Option<&'a Url> {
    match id {
        ID_CREER => Some(&urls.creer),
        ID_APPS => Some(&urls.apps),
        ID_DECOUVRIR => Some(&urls.decouvrir),
        ID_BOUTIQUE => Some(&urls.boutique),
        ID_COMMANDES => Some(&urls.commandes),
        ID_ARGENT => Some(&urls.argent),
        ID_DIRECT => Some(&urls.direct),
        ID_COMPTE => Some(&urls.compte),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn configured_urls() -> KairmelUrls {
        let target = |path| Url::parse(&format!("https://merchant.example:8443/{path}")).unwrap();
        KairmelUrls {
            origin: target(""),
            marche: Url::parse("https://market.example/").unwrap(),
            creer: target("workspace/create"),
            apps: target("workspace/apps"),
            decouvrir: target("workspace/discover"),
            boutique: target("merchant/shop"),
            commandes: target("merchant/orders?status=paid"),
            argent: target("merchant/money"),
            direct: target("merchant/live"),
            compte: target("merchant/account"),
        }
    }

    #[test]
    fn switcher_uses_configured_destinations_and_omits_unset_workspaces() {
        let urls = configured_urls();
        let mut founder = FounderUrls {
            comma: None,
            bocalines: None,
            engine: None,
            gloop: Url::parse("https://growthlooplab.com/boo").unwrap(),
            local_box: Url::parse("http://127.0.0.1:8000").unwrap(),
        };
        assert_eq!(founder_target(&urls, &founder, "workspace-comma"), None);
        founder.comma = Some(Url::parse("https://comma.example/").unwrap());
        assert_eq!(founder_target(&urls, &founder, "workspace-comma"), founder.comma);
        assert_eq!(founder_target(&urls, &founder, "workspace-bocalines"), None);
        founder.bocalines = Some(Url::parse("https://bocalines.example/agents").unwrap());
        assert_eq!(
            founder_target(&urls, &founder, "workspace-bocalines"),
            founder.bocalines,
        );
        assert_eq!(founder_target(&urls, &founder, "workspace-kairmel"), Some(urls.creer.clone()));
        assert_eq!(founder_target(&urls, &founder, "workspace-gloop"), Some(crate::boo_app(&founder.gloop)));
        assert_eq!(crate::boo_app(&founder.gloop).as_str(), "https://growthlooplab.com/app");
        assert_eq!(founder_target(&urls, &founder, "workspace-box").unwrap().path(), "/box.html");
        assert_eq!(founder_target(&urls, &founder, "workspace-home").unwrap().path(), "/offline.html");
        assert_eq!(FOUNDER_ITEMS[0], ("workspace-home", "Boo Home"));
        assert_eq!(
            founder_target(&urls, &founder, "workspace-toolkits").unwrap().path(),
            "/toolkits.html",
        );
    }

    #[test]
    fn every_workspace_menu_id_uses_its_configured_destination() {
        let urls = configured_urls();
        for (id, target) in [
            ("kairmel-creer", &urls.creer),
            ("kairmel-apps", &urls.apps),
            ("kairmel-decouvrir", &urls.decouvrir),
            ("kairmel-boutique", &urls.boutique),
            ("kairmel-commandes", &urls.commandes),
            ("kairmel-argent", &urls.argent),
            ("kairmel-direct", &urls.direct),
            ("kairmel-compte", &urls.compte),
        ] {
            assert_eq!(target_for_menu_id(&urls, id), Some(target), "{id}");
        }
    }

    #[test]
    fn unrelated_menu_ids_do_not_navigate() {
        let urls = configured_urls();
        for id in ["", "quit", "kairmel-commandes-other"] {
            assert_eq!(target_for_menu_id(&urls, id), None, "{id}");
        }
    }
}
