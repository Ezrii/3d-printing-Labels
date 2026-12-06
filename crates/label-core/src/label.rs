//! Données imprimées sur une étiquette. Créées depuis le catalogue puis librement
//! modifiables : une étiquette n'est pas liée au catalogue après sa création.

use crate::catalog::{Brand, ColorEntry, Material};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LabelData {
    pub brand: String,
    /// Famille de matière (PLA, PETG…) : couleur d'accent.
    pub family: String,
    /// Titre (nom de la gamme).
    pub title: String,
    /// Code couleur du fabricant (gros chiffres).
    pub code: String,
    /// Nom français de la couleur (ligne sous le code).
    pub color_name: String,
    /// Nom anglais de la couleur, imprimé après le français quand il existe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_name_en: Option<String>,
    /// Couleur(s) de la pastille.
    pub hex: Vec<String>,
    pub diameter: f32,
    pub tolerance: f32,
    pub nozzle_min: Option<u16>,
    pub nozzle_max: Option<u16>,
    pub dry_temp: String,
    pub dry_hours: String,
    /// Accent imposé (sinon celui de la famille).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
}

impl Default for LabelData {
    fn default() -> Self {
        Self {
            brand: "Générique".into(),
            family: "PLA".into(),
            title: "PLA".into(),
            code: "00000".into(),
            color_name: "Blanc".into(),
            color_name_en: None,
            hex: vec!["#FFFFFF".into()],
            diameter: 1.75,
            tolerance: 0.03,
            nozzle_min: Some(190),
            nozzle_max: Some(230),
            dry_temp: "50".into(),
            dry_hours: "8".into(),
            accent: None,
        }
    }
}

impl LabelData {
    pub fn from_catalog(brand: &Brand, m: &Material, c: &ColorEntry) -> Self {
        Self {
            brand: brand.name.clone(),
            family: m.family.clone(),
            title: m.name.clone(),
            code: c.code.clone(),
            color_name: c.name.clone(),
            color_name_en: c
                .name_en
                .clone()
                .filter(|e| !e.trim().is_empty()),
            hex: if c.hex.is_empty() {
                vec!["#888888".into()]
            } else {
                c.hex.clone()
            },
            diameter: m.diameter,
            tolerance: m.tolerance,
            nozzle_min: m.nozzle_temp.map(|t| t.min),
            nozzle_max: m.nozzle_temp.map(|t| t.max),
            dry_temp: m
                .drying
                .as_ref()
                .map(|d| d.temp.clone())
                .unwrap_or_default(),
            dry_hours: m
                .drying
                .as_ref()
                .map(|d| d.hours.clone())
                .unwrap_or_default(),
            accent: None,
        }
    }

    pub fn accent(&self) -> String {
        self.accent
            .clone()
            .unwrap_or_else(|| crate::style::accent_for(&self.family).to_string())
    }

    /// « 1.75 ± 0.03 MM »
    pub fn diameter_text(&self) -> String {
        format!("{:.2} ± {:.2} MM", self.diameter, self.tolerance)
    }

    /// « 190–240 °C » (ou « — » si inconnu)
    pub fn nozzle_text(&self) -> String {
        match (self.nozzle_min, self.nozzle_max) {
            (Some(a), Some(b)) if a != b => format!("{a}–{b} °C"),
            (Some(a), _) | (None, Some(a)) => format!("{a} °C"),
            _ => "—".into(),
        }
    }

    /// « 50 °C · 8 H » (ou « — »)
    pub fn drying_text(&self) -> String {
        let t = self.dry_temp.trim().replace('-', "–");
        let h = self.dry_hours.trim().replace('-', "–");
        match (t.is_empty(), h.is_empty()) {
            (false, false) => format!("{t} °C · {h} H"),
            (false, true) => format!("{t} °C"),
            (true, false) => format!("{h} H"),
            _ => "—".into(),
        }
    }

    /// Lignes du nom de couleur, dans l'ordre d'impression : français puis anglais
    /// (en majuscules), anglais omis s'il est vide ou identique au français.
    pub fn color_lines(&self) -> Vec<String> {
        let fr = self.color_name.trim();
        let en = self.color_name_en.as_deref().map(str::trim).unwrap_or("");
        let mut v = Vec::new();
        if !fr.is_empty() {
            v.push(fr.to_uppercase());
        }
        if !en.is_empty() && !en.eq_ignore_ascii_case(fr) {
            v.push(en.to_uppercase());
        }
        v
    }

    /// Petite ligne sous le nom de couleur : « BAMBU LAB · PLA ».
    pub fn subline(&self) -> String {
        let b = self.brand.trim();
        if b.is_empty() {
            self.family.to_uppercase()
        } else {
            format!("{} · {}", b.to_uppercase(), self.family.to_uppercase())
        }
    }

    /// Couleurs de pastille valides (`#rrggbb`), au moins une.
    pub fn swatch_colors(&self) -> Vec<String> {
        let v: Vec<String> = self.hex.iter().filter_map(|h| normalize_hex(h)).collect();
        if v.is_empty() {
            vec!["#888888".into()]
        } else {
            v
        }
    }
}

/// Normalise `#abc`, `abcdef`, `#AABBCCFF` → `#AABBCC`.
pub fn normalize_hex(h: &str) -> Option<String> {
    let s = h.trim().trim_start_matches('#');
    let s = match s.len() {
        3 => s.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 | 8 => s[..6].to_string(),
        _ => return None,
    };
    if s.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(format!("#{}", s.to_uppercase()))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texts() {
        let d = LabelData::default();
        assert_eq!(d.diameter_text(), "1.75 ± 0.03 MM");
        assert_eq!(d.nozzle_text(), "190–230 °C");
        assert_eq!(d.drying_text(), "50 °C · 8 H");
        assert_eq!(normalize_hex("fff").unwrap(), "#FFFFFF");
        assert_eq!(normalize_hex("#5f6367ff").unwrap(), "#5F6367");
    }

    #[test]
    fn color_lines_fr_then_en() {
        let mut d = LabelData::default();
        d.color_name = "Blanc".into();
        d.color_name_en = Some("White".into());
        assert_eq!(d.color_lines(), vec!["BLANC", "WHITE"]);
        d.color_name_en = Some("blanc".into());
        assert_eq!(d.color_lines(), vec!["BLANC"]);
        d.color_name_en = None;
        assert_eq!(d.color_lines(), vec!["BLANC"]);
        d.color_name = String::new();
        d.color_name_en = Some("White".into());
        assert_eq!(d.color_lines(), vec!["WHITE"]);
    }
}
