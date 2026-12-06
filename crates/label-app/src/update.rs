//! Vérification de version : lit les tags du dépôt GitHub et compare au numéro de cette version.

use serde::Deserialize;
use std::sync::mpsc;
use std::time::Duration;

/// Fichier publié sur `main` avec le numéro de la dernière version (`version.json`).
/// Lu sur raw.githubusercontent.com : pas de limite de débit comme l'API.
pub const VERSION_URL: &str =
    "https://raw.githubusercontent.com/Ezrii/3d-printing-Labels/main/version.json";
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateResult {
    UpToDate,
    Available(Version),
    Failed(String),
}

/// Compare la version publiée à la version courante.
pub fn compare(latest: Version, current: Version) -> UpdateResult {
    if latest > current {
        UpdateResult::Available(latest)
    } else {
        UpdateResult::UpToDate
    }
}

#[derive(Deserialize)]
struct VersionFile {
    version: String,
}

/// Dernière version publiée, lue dans `version.json` sur la branche principale.
pub fn fetch_latest() -> anyhow::Result<Version> {
    use anyhow::{anyhow, Context};
    let file: VersionFile = ureq::get(VERSION_URL)
        .set(
            "User-Agent",
            concat!("filament-labels/", env!("CARGO_PKG_VERSION")),
        )
        .timeout(Duration::from_secs(10))
        .call()
        .context("connexion impossible")?
        .into_json()
        .context("version.json illisible")?;
    Version::parse(&file.version)
        .ok_or_else(|| anyhow!("numéro de version invalide : {}", file.version))
}

/// Vérifie la version en bloquant ; à appeler hors du thread de l'interface.
pub fn check() -> UpdateResult {
    match fetch_latest() {
        Ok(latest) => compare(latest, Version::current()),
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

    #[test]
    fn parse_accepts_plain_and_v_prefixed_versions() {
        assert_eq!(Version::parse("v1.2.3"), Version::parse("1.2.3"));
        assert_eq!(Version::parse("1.2").map(|v| v.patch), Some(0));
        assert_eq!(Version::parse("1.0.0-rc1"), None);
        assert_eq!(Version::parse("1.2.3.4"), None);
        assert_eq!(Version::parse("n'importe quoi"), None);
    }

    #[test]
    fn compare_reports_update_and_up_to_date() {
        let cur = Version::parse("1.0.0").unwrap();
        let new = Version::parse("1.10.0").unwrap();
        assert_eq!(compare(new, cur), UpdateResult::Available(new));
        assert_eq!(compare(cur, cur), UpdateResult::UpToDate);
        assert_eq!(
            compare(Version::parse("0.9.0").unwrap(), cur),
            UpdateResult::UpToDate
        );
    }
}
