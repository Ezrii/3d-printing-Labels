//! Catalogue de référence des filaments, stocké dans un fichier JSON séparé
//! (`catalog/filaments.json`) pour pouvoir être mis à jour par un script ou une IA.
//!
//! Hiérarchie : marque → gamme (ex. « PLA Basic », famille « PLA ») → couleurs.
//! Le schéma complet est décrit dans `docs/CATALOGUE.md`.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Version du schéma JSON gérée par ce code.
pub const SCHEMA_VERSION: u32 = 1;

/// Catalogue complet embarqué dans le binaire (utilisé au premier lancement).
pub const DEFAULT_CATALOG_JSON: &str = include_str!("../../../catalog/filaments.json");

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Catalog {
    #[serde(default = "schema_version")]
    pub schema_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    #[serde(default)]
    pub brands: Vec<Brand>,
}

fn schema_version() -> u32 {
    SCHEMA_VERSION
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Brand {
    pub name: String,
    #[serde(default)]
    pub materials: Vec<Material>,
}

/// Une gamme de filament (ex. Bambu Lab « PLA Matte »).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Material {
    /// Nom de la gamme, imprimé en titre de l'étiquette.
    pub name: String,
    /// Famille de matière (PLA, PETG, ABS, TPU…) : choisit la couleur d'accent.
    pub family: String,
    #[serde(default = "d_diameter")]
    pub diameter: f32,
    #[serde(default = "d_tolerance")]
    pub tolerance: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nozzle_temp: Option<TempRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drying: Option<Drying>,
    /// Entrée créée à la main (conservée par les mises à jour automatiques).
    #[serde(default, skip_serializing_if = "is_false")]
    pub custom: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bambu_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default)]
    pub colors: Vec<ColorEntry>,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            name: "Nouvelle gamme".into(),
            family: "PLA".into(),
            diameter: d_diameter(),
            tolerance: d_tolerance(),
            nozzle_temp: Some(TempRange { min: 190, max: 230 }),
            drying: Some(Drying {
                temp: "50".into(),
                hours: "8".into(),
            }),
            custom: true,
            bambu_id: None,
            notes: None,
            colors: Vec::new(),
        }
    }
}

fn d_diameter() -> f32 {
    1.75
}
fn d_tolerance() -> f32 {
    0.03
}
fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct TempRange {
    pub min: u16,
    pub max: u16,
}

/// Séchage recommandé. Valeurs textuelles pour accepter les plages (« 60–70 »).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Drying {
    pub temp: String,
    pub hours: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ColorEntry {
    /// Code du fabricant (ex. « 10100 »), affiché en gros sur l'étiquette.
    pub code: String,
    /// Nom affiché (français de préférence).
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_en: Option<String>,
    /// Une couleur, ou plusieurs pour un filament dégradé / multicolore.
    pub hex: Vec<String>,
    /// « uni », « dégradé », « multicolore »…
    #[serde(default = "d_finish")]
    pub finish: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub custom: bool,
}

fn d_finish() -> String {
    "uni".into()
}

impl Default for ColorEntry {
    fn default() -> Self {
        Self {
            code: String::new(),
            name: "Nouvelle couleur".into(),
            name_en: None,
            hex: vec!["#888888".into()],
            finish: d_finish(),
            custom: true,
        }
    }
}

impl Catalog {
    pub fn from_json(s: &str) -> Result<Self> {
        let c: Catalog = serde_json::from_str(s).context("catalogue JSON invalide")?;
        Ok(c)
    }

    pub fn embedded() -> Self {
        Self::from_json(DEFAULT_CATALOG_JSON).expect("catalogue embarqué invalide")
    }

    pub fn load(path: &Path) -> Result<Self> {
        let s = std::fs::read_to_string(path)
            .with_context(|| format!("lecture de {}", path.display()))?;
        Self::from_json(&s)
    }

    /// Charge le catalogue ; s'il n'existe pas, y écrit le catalogue embarqué.
    pub fn load_or_init(path: &Path) -> Result<Self> {
        if path.exists() {
            Self::load(path)
        } else {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).ok();
            }
            std::fs::write(path, DEFAULT_CATALOG_JSON)
                .with_context(|| format!("création de {}", path.display()))?;
            Ok(Self::embedded())
        }
    }

    /// Enregistre (avec une copie `.bak` de la version précédente).
    pub fn save(&self, path: &Path) -> Result<()> {
        if path.exists() {
            let _ = std::fs::copy(path, path.with_extension("json.bak"));
        }
        let mut s = serde_json::to_string_pretty(self)?;
        s.push('\n');
        std::fs::write(path, s).with_context(|| format!("écriture de {}", path.display()))
    }

    pub fn brand(&self, name: &str) -> Option<&Brand> {
        self.brands.iter().find(|b| b.name == name)
    }

    pub fn brand_mut(&mut self, name: &str) -> Option<&mut Brand> {
        self.brands.iter_mut().find(|b| b.name == name)
    }

    pub fn brand_names(&self) -> Vec<String> {
        self.brands.iter().map(|b| b.name.clone()).collect()
    }

    /// Recherche d'une couleur par code (toutes marques, ou une seule).
    pub fn find_code(
        &self,
        code: &str,
        brand: Option<&str>,
    ) -> Option<(&Brand, &Material, &ColorEntry)> {
        self.brands
            .iter()
            .filter(|b| brand.is_none_or(|n| n == b.name))
            .flat_map(|b| b.materials.iter().map(move |m| (b, m)))
            .flat_map(|(b, m)| m.colors.iter().map(move |c| (b, m, c)))
            .find(|(_, _, c)| c.code == code)
    }

    pub fn color_count(&self) -> usize {
        self.brands
            .iter()
            .flat_map(|b| &b.materials)
            .map(|m| m.colors.len())
            .sum()
    }
}

impl Brand {
    /// Familles de matière présentes dans la marque (triées).
    pub fn families(&self) -> Vec<String> {
        let mut v: Vec<String> = self.materials.iter().map(|m| m.family.clone()).collect();
        v.sort();
        v.dedup();
        v
    }

    pub fn materials_of<'a>(&'a self, family: &'a str) -> impl Iterator<Item = &'a Material> + 'a {
        self.materials.iter().filter(move |m| m.family == family)
    }

    pub fn material(&self, name: &str) -> Option<&Material> {
        self.materials.iter().find(|m| m.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_catalog() {
        let c = Catalog::embedded();
        assert!(c.color_count() > 300);
        let (b, m, col) = c.find_code("13108", None).unwrap();
        assert_eq!(b.name, "Bambu Lab");
        assert_eq!(m.name, "PLA Silk+");
        assert_eq!(col.hex[0], "#5F6367");
        let s = serde_json::to_string(&c).unwrap();
        assert_eq!(Catalog::from_json(&s).unwrap(), c);
    }
}
