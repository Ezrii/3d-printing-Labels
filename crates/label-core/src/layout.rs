//! Mise en page sur planches A4 : 2 colonnes × 8 rangées = 16 étiquettes, centrées.

use crate::style::{LABEL_H, LABEL_W};

pub const PAGE_W: f32 = 210.0;
pub const PAGE_H: f32 = 297.0;
pub const COLS: usize = 2;
pub const ROWS: usize = 8;
pub const GAP_X: f32 = 8.0;
pub const GAP_Y: f32 = 5.0;
pub const SLOTS_PER_PAGE: usize = COLS * ROWS;

/// Coin haut-gauche (mm) de l'emplacement `slot` (0..16) sur la page.
pub fn slot_origin(slot: usize) -> (f32, f32) {
    let mx = (PAGE_W - COLS as f32 * LABEL_W - (COLS as f32 - 1.0) * GAP_X) / 2.0;
    let my = (PAGE_H - ROWS as f32 * LABEL_H - (ROWS as f32 - 1.0) * GAP_Y) / 2.0;
    let (c, r) = (slot % COLS, slot / COLS);
    (
        mx + c as f32 * (LABEL_W + GAP_X),
        my + r as f32 * (LABEL_H + GAP_Y),
    )
}

/// Emplacement sous un point (mm) de la page, s'il y en a un.
pub fn slot_at(x: f32, y: f32) -> Option<usize> {
    (0..SLOTS_PER_PAGE).find(|&s| {
        let (ox, oy) = slot_origin(s);
        x >= ox && x <= ox + LABEL_W && y >= oy && y <= oy + LABEL_H
    })
}

/// Une étiquette placée : index de l'élément source dans le projet + emplacement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub item: usize,
    pub slot: usize,
}

/// Répartit les étiquettes (avec leurs exemplaires) sur des pages.
/// `counts[i]` = nombre d'exemplaires de l'élément `i`.
/// `skip` = nombre d'emplacements déjà utilisés sur la première feuille.
pub fn paginate(counts: &[u32], skip: usize) -> Vec<Vec<Placed>> {
    let skip = skip.min(SLOTS_PER_PAGE - 1);
    let mut pages: Vec<Vec<Placed>> = Vec::new();
    let mut pos = skip;
    for (item, &n) in counts.iter().enumerate() {
        for _ in 0..n {
            let page = pos / SLOTS_PER_PAGE;
            while pages.len() <= page {
                pages.push(Vec::new());
            }
            pages[page].push(Placed {
                item,
                slot: pos % SLOTS_PER_PAGE,
            });
            pos += 1;
        }
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages() {
        let p = paginate(&[3, 14], 2);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0][0], Placed { item: 0, slot: 2 });
        assert_eq!(p[0].len(), 14);
        assert_eq!(p[1].len(), 3);
        assert_eq!(slot_at(15.0, 20.0), Some(0));
    }
}
