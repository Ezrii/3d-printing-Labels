//! Cœur du générateur d'étiquettes de filament.
//!
//! - [`catalog`] : le catalogue de référence (marques → gammes → couleurs), stocké en JSON.
//! - [`label`]   : les données affichées sur une étiquette ([`label::LabelData`]).
//! - [`style`]   : la charte graphique (dimensions, couleurs, accents par matière).
//! - [`font`]    : vectorisation du texte (police Antonio embarquée).
//! - [`render`]  : rendu SVG d'une étiquette et d'une page A4.
//! - [`layout`]  : mise en page des étiquettes sur des planches A4.
//! - [`export`]  : export PDF multi-pages, SVG, et rendu bitmap pour la prévisualisation.
//! - [`project`] : un projet = la liste des étiquettes à imprimer (sauvegardable).
//!
//! Aucune dépendance à l'interface graphique : ce crate peut servir à une CLI ou à des tests.

pub mod catalog;
pub mod export;
pub mod font;
pub mod label;
pub mod layout;
pub mod project;
pub mod render;
pub mod style;

pub use catalog::Catalog;
pub use label::LabelData;
pub use project::{LabelItem, Project};
