//! Charte graphique des étiquettes (identique à la Skill « etiquettes-filament »
//! et au Design System « Étiquettes filament »). Toutes les dimensions sont en millimètres.

/// Largeur d'une étiquette.
pub const LABEL_W: f32 = 90.0;
/// Hauteur d'une étiquette.
pub const LABEL_H: f32 = 30.0;
/// Rayon des coins (étiquette et contour de découpe).
pub const LABEL_R: f32 = 6.0;
/// Épaisseur par défaut de l'entourage imprimé (repère Scan&Cut).
pub const BORDER_W: f32 = 0.8;

/// Texte principal, entourage.
pub const INK: &str = "#1B1F2A";
/// Texte secondaire.
pub const MUTED: &str = "#5A6070";
/// Fond gris argent de l'étiquette.
pub const BG: &str = "#EDEFF2";
/// Trait de découpe (calque DECOUPE).
pub const CUT: &str = "#FF0000";
/// Accent de repli.
pub const DEFAULT_ACCENT: &str = "#3A4150";

/// Couleur d'accent par famille de matière. La recherche se fait sur la famille
/// complète (`PLA-CF`), puis sur son préfixe avant `-` (`PLA`).
const ACCENTS: &[(&str, &str)] = &[
    ("PLA", "#2B3A8F"),
    ("PLA+", "#3D4FB8"),
    ("PLA-CF", "#2B3A8F"),
    ("PETG", "#B8352E"),
    ("PET", "#B8352E"),
    ("PETG-CF", "#B8352E"),
    ("PET-CF", "#B8352E"),
    ("ABS", "#A04F0E"),
    ("ASA", "#8E5A00"),
    ("TPU", "#6B3FA0"),
    ("PA", "#14706F"),
    ("PAHT", "#14706F"),
    ("PA-CF", "#14706F"),
    ("PPA", "#14706F"),
    ("PPS", "#14706F"),
    ("PC", "#1F6E43"),
    ("PVA", "#5F646E"),
    ("SUPPORT", "#5F646E"),
];

/// Accent d'une famille de matière.
pub fn accent_for(family: &str) -> &'static str {
    let f = family.trim().to_uppercase();
    let find = |k: &str| ACCENTS.iter().find(|(n, _)| *n == k).map(|(_, c)| *c);
    find(&f)
        .or_else(|| find(f.split('-').next().unwrap_or("")))
        .or_else(|| find(f.split_whitespace().next().unwrap_or("")))
        .unwrap_or(DEFAULT_ACCENT)
}

/// Familles connues de la charte (pour les listes déroulantes).
pub fn known_families() -> Vec<&'static str> {
    ACCENTS.iter().map(|(n, _)| *n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accents() {
        assert_eq!(accent_for("pla"), "#2B3A8F");
        assert_eq!(accent_for("PPA-CF"), "#14706F");
        assert_eq!(accent_for("Bois"), DEFAULT_ACCENT);
    }
}
