//! Reads the build-time Kairmel configuration (Kairmel / Marché URLs and the
//! workspace paths) and turns it into validated URLs. Panicking here is
//! intentional: a shell pointed at a bad or unsafe URL should refuse to
//! start rather than silently fall back to something the operator did not
//! choose.

use url::Url;

use crate::kairmel::{
    join_path, validate_kairmel_url, KairmelUrls, DEFAULT_COMMA_URL, DEFAULT_KAIRMEL_MARCHE_URL, DEFAULT_KAIRMEL_URL,
    DEFAULT_PATH_APPS, DEFAULT_PATH_ARGENT, DEFAULT_PATH_BOUTIQUE, DEFAULT_PATH_COMMANDES,
    DEFAULT_PATH_COMPTE, DEFAULT_PATH_CREER, DEFAULT_PATH_DECOUVRIR, DEFAULT_PATH_DIRECT,
};

#[derive(Clone)]
pub struct FounderUrls {
    pub comma: Option<Url>,
    pub bocalines: Option<Url>,
    pub gloop: Url,
    pub engine: Option<Url>,
    pub local_box: Url,
}

impl FounderUrls {
    pub fn load() -> Self {
        Self {
            comma: Some(configured_url(
                "COMMA_URL",
                option_env!("COMMA_URL").unwrap_or(DEFAULT_COMMA_URL),
            )),
            bocalines: option_env!("BOCALINES_URL").map(|raw| configured_url("BOCALINES_URL", raw)),
            engine: option_env!("ENGINE_URL").map(|raw| configured_url("ENGINE_URL", raw)),
            gloop: configured_url(
                "GLOOP_URL",
                option_env!("GLOOP_URL").unwrap_or("https://growthlooplab.com"),
            ),
            local_box: configured_url(
                "BOX_URL",
                option_env!("BOX_URL").unwrap_or("http://127.0.0.1:8000"),
            ),
        }
    }

    pub fn origins(&self) -> impl Iterator<Item = &Url> {
        self.comma
            .iter()
            .chain(self.bocalines.iter())
            .chain(self.engine.iter())
            .chain([&self.gloop, &self.local_box])
    }
}

fn configured_url(name: &str, raw: &str) -> Url {
    validate_kairmel_url(raw).unwrap_or_else(|err| panic!("{name}: {err}"))
}

/// Build the configured Kairmel URLs from compile-time environment
/// variables, falling back to the documented defaults for anything unset.
pub fn load() -> KairmelUrls {
    let origin = configured_url(
        "KAIRMEL_URL",
        option_env!("KAIRMEL_URL").unwrap_or(DEFAULT_KAIRMEL_URL),
    );
    let marche = configured_url(
        "KAIRMEL_MARCHE_URL",
        option_env!("KAIRMEL_MARCHE_URL").unwrap_or(DEFAULT_KAIRMEL_MARCHE_URL),
    );

    let creer_path = option_env!("KAIRMEL_PATH_CREER").unwrap_or(DEFAULT_PATH_CREER);
    let apps_path = option_env!("KAIRMEL_PATH_APPS").unwrap_or(DEFAULT_PATH_APPS);
    let decouvrir_path = option_env!("KAIRMEL_PATH_DECOUVRIR").unwrap_or(DEFAULT_PATH_DECOUVRIR);
    let boutique_path = option_env!("KAIRMEL_PATH_BOUTIQUE").unwrap_or(DEFAULT_PATH_BOUTIQUE);
    let commandes_path = option_env!("KAIRMEL_PATH_COMMANDES").unwrap_or(DEFAULT_PATH_COMMANDES);
    let argent_path = option_env!("KAIRMEL_PATH_ARGENT").unwrap_or(DEFAULT_PATH_ARGENT);
    let direct_path = option_env!("KAIRMEL_PATH_DIRECT").unwrap_or(DEFAULT_PATH_DIRECT);
    let compte_path = option_env!("KAIRMEL_PATH_COMPTE").unwrap_or(DEFAULT_PATH_COMPTE);

    let creer = join_path(&origin, creer_path)
        .unwrap_or_else(|err| panic!("KAIRMEL_PATH_CREER={creer_path:?}: {err}"));
    let apps = join_path(&origin, apps_path)
        .unwrap_or_else(|err| panic!("KAIRMEL_PATH_APPS={apps_path:?}: {err}"));
    let decouvrir = join_path(&origin, decouvrir_path)
        .unwrap_or_else(|err| panic!("KAIRMEL_PATH_DECOUVRIR={decouvrir_path:?}: {err}"));
    let boutique = join_path(&origin, boutique_path)
        .unwrap_or_else(|err| panic!("KAIRMEL_PATH_BOUTIQUE={boutique_path:?}: {err}"));
    let commandes = join_path(&origin, commandes_path)
        .unwrap_or_else(|err| panic!("KAIRMEL_PATH_COMMANDES={commandes_path:?}: {err}"));
    let argent = join_path(&origin, argent_path)
        .unwrap_or_else(|err| panic!("KAIRMEL_PATH_ARGENT={argent_path:?}: {err}"));
    let direct = join_path(&origin, direct_path)
        .unwrap_or_else(|err| panic!("KAIRMEL_PATH_DIRECT={direct_path:?}: {err}"));
    let compte = join_path(&origin, compte_path)
        .unwrap_or_else(|err| panic!("KAIRMEL_PATH_COMPTE={compte_path:?}: {err}"));

    KairmelUrls {
        origin,
        marche,
        creer,
        apps,
        decouvrir,
        boutique,
        commandes,
        argent,
        direct,
        compte,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kairmel::is_internal_navigation;

    #[test]
    fn founder_allowlist_contains_only_configured_exact_origins() {
        let mut urls = FounderUrls {
            comma: None,
            bocalines: None,
            engine: None,
            gloop: configured_url("GLOOP_URL", "https://growthlooplab.com"),
            local_box: configured_url("BOX_URL", "http://127.0.0.1:8000"),
        };
        let comma = Url::parse("https://comma.example").unwrap();
        assert!(!is_internal_navigation(&comma, &urls.origins().cloned().collect::<Vec<_>>()));
        urls.comma = Some(comma);
        let bocalines = configured_url("BOCALINES_URL", "https://bocalines.example/agents");
        assert!(!is_internal_navigation(&bocalines, &urls.origins().cloned().collect::<Vec<_>>()));
        urls.bocalines = Some(bocalines);
        let engine = configured_url("ENGINE_URL", "https://engine.example:8443");
        assert!(!is_internal_navigation(&engine, &urls.origins().cloned().collect::<Vec<_>>()));
        urls.engine = Some(engine);
        let origins: Vec<_> = urls.origins().cloned().collect();
        for raw in [
            "https://comma.example/settings",
            "https://bocalines.example/settings",
            "https://growthlooplab.com/boo",
            "https://engine.example:8443/search",
            "http://127.0.0.1:8000/v1/models",
        ] {
            assert!(is_internal_navigation(&Url::parse(raw).unwrap(), &origins));
        }
        for raw in [
            "https://comma.example:8443",
            "https://bocalines.example:8443",
            "https://engine.example",
            "https://engine.example.evil:8443",
            "https://growthlooplab.com.example",
            "http://127.0.0.1:8001",
        ] {
            assert!(!is_internal_navigation(&Url::parse(raw).unwrap(), &origins));
        }
    }

    #[test]
    #[should_panic(expected = "COMMA_URL: http is only allowed on loopback")]
    fn founder_config_rejects_plaintext_remote_origins() {
        configured_url("COMMA_URL", "http://comma.example");
    }

    #[test]
    #[should_panic(expected = "BOCALINES_URL: http is only allowed on loopback")]
    fn bocalines_config_rejects_plaintext_remote_origins() {
        configured_url("BOCALINES_URL", "http://bocalines.example");
    }

    #[test]
    #[should_panic(expected = "ENGINE_URL: http is only allowed on loopback")]
    fn engine_config_rejects_plaintext_remote_origins() {
        configured_url("ENGINE_URL", "http://engine.example");
    }

    #[test]
    fn bocalines_config_accepts_loopback_http() {
        let raw = "http://127.0.0.1:8080/agents";
        assert_eq!(configured_url("BOCALINES_URL", raw).as_str(), raw);
    }
}
