//! Actions sur fichiers : projets, exports PDF / SVG, impression.

use anyhow::{Context, Result};
use label_core::render::PageMode;
use label_core::{export, layout, Project};
use std::path::{Path, PathBuf};

pub const PROJECT_EXT: &str = "json";

pub fn pick_project_to_open() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Ouvrir un projet d'étiquettes")
        .add_filter("Projet d'étiquettes", &[PROJECT_EXT])
        .pick_file()
}

pub fn pick_project_to_save(current: Option<&Path>) -> Option<PathBuf> {
    let mut d = rfd::FileDialog::new()
        .set_title("Enregistrer le projet")
        .add_filter("Projet d'étiquettes", &[PROJECT_EXT]);
    d = match current {
        Some(p) => d.set_file_name(
            p.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("etiquettes.json"),
        ),
        None => d.set_file_name("etiquettes.json"),
    };
    d.save_file()
}

pub fn pick_catalog() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Ouvrir un catalogue de filaments")
        .add_filter("Catalogue JSON", &["json"])
        .pick_file()
}

/// PDF de toutes les pages, à taille réelle.
pub fn build_pdf(project: &Project) -> Result<Vec<u8>> {
    let pages = project.pages_svg(PageMode::Print, false);
    anyhow::ensure!(!pages.is_empty(), "aucune étiquette à imprimer");
    export::pages_to_pdf(&pages, layout::PAGE_W, layout::PAGE_H)
}

pub fn export_pdf(project: &Project) -> Result<Option<PathBuf>> {
    let pdf = build_pdf(project)?;
    let Some(path) = rfd::FileDialog::new()
        .set_title("Exporter en PDF")
        .add_filter("PDF", &["pdf"])
        .set_file_name("etiquettes.pdf")
        .save_file()
    else {
        return Ok(None);
    };
    std::fs::write(&path, pdf).with_context(|| format!("écriture de {}", path.display()))?;
    Ok(Some(path))
}

/// Écrit un PDF temporaire et l'ouvre dans la visionneuse du système pour l'imprimer.
pub fn print(project: &Project) -> Result<PathBuf> {
    let pdf = build_pdf(project)?;
    let path = crate::paths::temp_pdf();
    std::fs::write(&path, pdf)?;
    open::that_detached(&path).with_context(|| format!("ouverture de {}", path.display()))?;
    Ok(path)
}

/// Exporte `page-N.svg` (impression + découpe) et `page-N-decoupe.svg` dans un dossier.
pub fn export_svg(project: &Project) -> Result<Option<(PathBuf, usize)>> {
    let print = project.pages_svg(PageMode::Print, false);
    anyhow::ensure!(!print.is_empty(), "aucune étiquette à exporter");
    let cut = project.pages_svg(PageMode::CutOnly, false);
    let Some(dir) = rfd::FileDialog::new()
        .set_title("Dossier d'export SVG")
        .pick_folder()
    else {
        return Ok(None);
    };
    for (i, (p, c)) in print.iter().zip(cut.iter()).enumerate() {
        std::fs::write(dir.join(format!("page-{}.svg", i + 1)), p)?;
        std::fs::write(dir.join(format!("page-{}-decoupe.svg", i + 1)), c)?;
    }
    Ok(Some((dir, print.len())))
}
