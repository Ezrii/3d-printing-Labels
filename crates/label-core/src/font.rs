//! Vectorisation du texte : chaque glyphe de la police Antonio (OFL, embarquée)
//! est converti en tracé SVG. Le rendu ne dépend donc d'aucune police installée.

use std::fmt::Write as _;
use std::sync::OnceLock;
use ttf_parser::{Face, OutlineBuilder};

/// Police Antonio Bold (OFL), réutilisable par l'interface.
pub static BOLD_TTF: &[u8] = include_bytes!("../assets/fonts/Antonio-Bold.ttf");
/// Police Antonio Regular (OFL).
pub static REGULAR_TTF: &[u8] = include_bytes!("../assets/fonts/Antonio-Regular.ttf");

/// Graisse de la police.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Bold,
}

/// Alignement horizontal par rapport au point d'ancrage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Start,
    Middle,
    End,
}

/// Police vectorielle prête à l'emploi.
pub struct VectorFont {
    face: Face<'static>,
    cap: f32,
}

impl VectorFont {
    fn new(data: &'static [u8]) -> Self {
        let face = Face::parse(data, 0).expect("police embarquée invalide");
        let cap = face
            .capital_height()
            .map(|c| c as f32)
            .unwrap_or(0.7 * face.units_per_em() as f32);
        Self { face, cap }
    }

    /// Police de la graisse demandée (chargée une seule fois).
    pub fn get(weight: Weight) -> &'static VectorFont {
        static BOLD: OnceLock<VectorFont> = OnceLock::new();
        static REGULAR: OnceLock<VectorFont> = OnceLock::new();
        match weight {
            Weight::Bold => BOLD.get_or_init(|| VectorFont::new(BOLD_TTF)),
            Weight::Regular => REGULAR.get_or_init(|| VectorFont::new(REGULAR_TTF)),
        }
    }

    fn glyph(&self, c: char) -> ttf_parser::GlyphId {
        self.face
            .glyph_index(c)
            .or_else(|| self.face.glyph_index('?'))
            .unwrap_or(ttf_parser::GlyphId(0))
    }

    /// Largeur (mm) du texte pour une hauteur de capitale donnée (mm).
    pub fn width(&self, text: &str, cap_mm: f32) -> f32 {
        let s = cap_mm / self.cap;
        text.chars()
            .map(|c| self.face.glyph_hor_advance(self.glyph(c)).unwrap_or(0) as f32)
            .sum::<f32>()
            * s
    }

    /// Tracé SVG (`d`) du texte. `y` est la ligne de base. Le texte est rétréci
    /// proportionnellement s'il dépasse `max_w` ; il n'est jamais coupé.
    pub fn path(
        &self,
        text: &str,
        x: f32,
        y: f32,
        cap_mm: f32,
        max_w: Option<f32>,
        anchor: Anchor,
    ) -> String {
        let mut cap = cap_mm;
        let mut w = self.width(text, cap);
        if let Some(m) = max_w {
            if w > m && w > 0.0 {
                cap *= m / w;
                w = m;
            }
        }
        let x0 = match anchor {
            Anchor::Start => x,
            Anchor::Middle => x - w / 2.0,
            Anchor::End => x - w,
        };
        let s = cap / self.cap;
        let mut b = PathBuilder {
            out: String::new(),
            s,
            dx: x0,
            dy: y,
        };
        let mut adv = 0.0f32;
        for c in text.chars() {
            let g = self.glyph(c);
            b.dx = x0 + adv * s;
            self.face.outline_glyph(g, &mut b);
            adv += self.face.glyph_hor_advance(g).unwrap_or(0) as f32;
        }
        b.out
    }
}

struct PathBuilder {
    out: String,
    s: f32,
    dx: f32,
    dy: f32,
}

impl PathBuilder {
    fn pt(&mut self, x: f32, y: f32) {
        let px = self.dx + x * self.s;
        let py = self.dy - y * self.s;
        let _ = write!(self.out, "{} {} ", num(px), num(py));
    }
}

/// Nombre compact (3 décimales max, sans zéros inutiles).
pub fn num(v: f32) -> String {
    let s = format!("{:.3}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.to_string()
    }
}

impl OutlineBuilder for PathBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        self.out.push('M');
        self.pt(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.out.push('L');
        self.pt(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.out.push('Q');
        self.pt(x1, y1);
        self.pt(x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.out.push('C');
        self.pt(x1, y1);
        self.pt(x2, y2);
        self.pt(x, y);
    }
    fn close(&mut self) {
        self.out.push('Z');
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shrink_to_fit() {
        let f = VectorFont::get(Weight::Bold);
        let w = f.width("13108", 10.0);
        assert!(w > 10.0 && w < 30.0);
        let p = f.path("1.75 ± 0.03 MM", 0.0, 10.0, 2.8, Some(19.5), Anchor::Start);
        assert!(p.starts_with('M'));
    }
}
