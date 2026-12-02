//! Emplacements des fichiers : catalogue, fichiers temporaires.

use std::path::PathBuf;

/// Dossier de l'exécutable.
fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|p| p.to_path_buf())
}

/// Dossier de données utilisateur (repli si le dossier de l'exécutable n'est pas inscriptible).
fn user_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("filament-labels")
}

fn writable(dir: &std::path::Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write-test");
    let ok = std::fs::write(&probe, b"ok").is_ok();
    let _ = std::fs::remove_file(probe);
    ok
}

/// Catalogue par défaut : `catalog/filaments.json` à côté de l'exécutable
/// (application portable), sinon dans le dossier de données utilisateur.
/// La variable d'environnement `FILAMENT_LABELS_CATALOG` peut l'imposer.
pub fn default_catalog_path() -> PathBuf {
    if let Some(p) = std::env::var_os("FILAMENT_LABELS_CATALOG") {
        return PathBuf::from(p);
    }
    if let Some(dir) = exe_dir() {
        let existing = dir.join("catalog").join("filaments.json");
        if existing.exists() || writable(&dir.join("catalog")) {
            return existing;
        }
    }
    user_data_dir().join("filaments.json")
}

/// Fichier temporaire pour l'impression.
pub fn temp_pdf() -> PathBuf {
    let dir = std::env::temp_dir().join("filament-labels");
    let _ = std::fs::create_dir_all(&dir);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    dir.join(format!("impression-{stamp}.pdf"))
}
