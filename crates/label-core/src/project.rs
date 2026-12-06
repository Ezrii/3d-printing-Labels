//! Un projet = la liste des étiquettes à imprimer et les options de rendu.
//! Sauvegardé en JSON (`*.etiquettes.json`).

use crate::label::LabelData;
use crate::layout::{paginate, Placed};
use crate::render::{page_svg, PageMode, RenderOptions};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LabelItem {
    /// Identifiant stable (pour l'interface).
    pub id: u64,
    pub data: LabelData,
    /// Nombre d'exemplaires à imprimer.
    pub copies: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Project {
    #[serde(default)]
    pub items: Vec<LabelItem>,
    #[serde(default)]
    pub options: RenderOptions,
    /// Emplacements déjà utilisés sur la première feuille (feuille entamée).
    #[serde(default)]
    pub skip_slots: usize,
    #[serde(default)]
    next_id: u64,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            options: RenderOptions::default(),
            skip_slots: 0,
            next_id: 1,
        }
    }
}

impl Project {
    pub fn add(&mut self, data: LabelData, copies: u32) -> u64 {
        self.next_id = self
            .next_id
            .max(self.items.iter().map(|i| i.id).max().unwrap_or(0) + 1);
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(LabelItem {
            id,
            data,
            copies: copies.max(1),
        });
        id
    }

    pub fn remove(&mut self, id: u64) {
        self.items.retain(|i| i.id != id);
    }

    pub fn duplicate(&mut self, id: u64) -> Option<u64> {
        let pos = self.items.iter().position(|i| i.id == id)?;
        let mut it = self.items[pos].clone();
        self.next_id = self
            .next_id
            .max(self.items.iter().map(|i| i.id).max().unwrap_or(0) + 1);
        it.id = self.next_id;
        self.next_id += 1;
        let nid = it.id;
        self.items.insert(pos + 1, it);
        Some(nid)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut LabelItem> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn total_labels(&self) -> u32 {
        self.items.iter().map(|i| i.copies).sum()
    }

    /// Répartition en pages.
    pub fn layout(&self) -> Vec<Vec<Placed>> {
        let counts: Vec<u32> = self.items.iter().map(|i| i.copies).collect();
        paginate(&counts, self.skip_slots)
    }

    /// SVG de chaque page.
    pub fn pages_svg(&self, mode: PageMode, white_page: bool) -> Vec<String> {
        let labels: Vec<&LabelData> = self.items.iter().map(|i| &i.data).collect();
        self.layout()
            .iter()
            .map(|p| page_svg(p, &labels, &self.options, mode, white_page))
            .collect()
    }

    pub fn load(path: &Path) -> Result<Self> {
        let s = std::fs::read_to_string(path)
            .with_context(|| format!("lecture de {}", path.display()))?;
        serde_json::from_str(&s).context("projet invalide")
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(self)?)
            .with_context(|| format!("écriture de {}", path.display()))
    }
}
