//! Vérification de version : lit les tags du dépôt GitHub et compare au numéro de cette version.

use serde::Deserialize;
use std::sync::mpsc;
use std::time::Duration;

/// Dépôt dont on lit les tags (`vX.Y.Z`).
pub const REPO: &str = "Ezrii/3d-printing-Labels";
/// Page où télécharger la version à jour.
pub const RELEASES_URL: &str = "https://github.com/Ezrii/3d-printing-Labels/releases";

/// Numéro de version `majeur.mineur.correctif`, comparable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    /// Version de cette application (Cargo.toml).
    pub fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("version de Cargo.toml valide")
    }

    /// Accepte `1.2.3` et `v1.2.3` (ou `1.2`, avec correctif 0). Refuse les pré-versions (`-rc1`).
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        let s = s.strip_prefix('v').unwrap_or(s);
        let mut parts = s.split('.').map(|p| p.parse::<u32>().ok());
        let major = parts.next()??;
        let minor = parts.next().unwrap_or(Some(0))?;
        let patch = parts.next().unwrap_or(Some(0))?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Résultat d'une vérification.
#[derive(Debug, PartialEq, Eq)]
pub enum UpdateResult {
    UpToDate,
    Available(Version),
    Failed(String),
}

/// Version la plus élevée parmi les noms de tags (les tags qui ne sont pas des versions sont ignorés).
pub fn newest_tag(names: &[String]) -> Option<Version> {
    names.iter().filter_map(|n| Version::parse(n)).max()
}

/// Compare les tags de GitHub à la version courante.
pub fn compare(names: &[String], current: Version) -> UpdateResult {
    match newest_tag(names) {
        Some(v) if v > current => UpdateResult::Available(v),
        Some(_) => UpdateResult::UpToDate,
        None => UpdateResult::Failed("aucun tag de version trouvé sur GitHub".into()),
    }
}

#[derive(Deserialize)]
struct TagRef {
    name: String,
}

/// Noms des tags du dépôt, lus sur l'API GitHub (une seule page de 100 tags).
pub fn fetch_tag_names() -> anyhow::Result<Vec<String>> {
    use anyhow::Context;
    let url = format!("https://api.github.com/repos/{REPO}/tags?per_page=100");
    let tags: Vec<TagRef> = ureq::get(&url)
        .set(
            "User-Agent",
            concat!("filament-labels/", env!("CARGO_PKG_VERSION")),
        )
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(10))
        .call()
        .context("connexion à GitHub impossible")?
        .into_json()
        .context("réponse de GitHub illisible")?;
    Ok(tags.into_iter().map(|t| t.name).collect())
}

/// Vérifie la version en bloquant ; à appeler hors du thread de l'interface.
pub fn check() -> UpdateResult {
    match fetch_tag_names() {
        Ok(names) => compare(&names, Version::current()),
        Err(e) => UpdateResult::Failed(format!("{e:#}")),
    }
}

/// Lance la vérification dans un thread. Le résultat arrive par le canal, et l'interface est réveillée.
pub fn spawn_check(ctx: egui::Context) -> mpsc::Receiver<UpdateResult> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(check());
        ctx.request_repaint();
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parse_accepts_tags_and_rejects_prereleases() {
        assert_eq!(Version::parse("v1.2.3"), Version::parse("1.2.3"));
        assert_eq!(Version::parse("1.2").map(|v| v.patch), Some(0));
        assert_eq!(Version::parse("v1.0.0-rc1"), None);
        assert_eq!(Version::parse("release-2"), None);
        assert_eq!(Version::parse("1.2.3.4"), None);
    }

    #[test]
    fn newest_ignores_non_versions_and_orders_numerically() {
        let t = names(&["v1.10.0", "v1.9.0", "latest", "v0.1.0-beta", "v1.2.0"]);
        assert_eq!(newest_tag(&t).map(|v| v.to_string()), Some("1.10.0".into()));
    }

    #[test]
    fn compare_reports_update_and_up_to_date() {
        let cur = Version::parse("1.0.0").unwrap();
        assert_eq!(
            compare(&names(&["v1.0.0", "v1.1.0"]), cur),
            UpdateResult::Available(Version::parse("1.1.0").unwrap())
        );
        assert_eq!(
            compare(&names(&["v1.0.0", "v0.9.0"]), cur),
            UpdateResult::UpToDate
        );
        assert!(matches!(
            compare(&names(&["main"]), cur),
            UpdateResult::Failed(_)
        ));
    }
}
