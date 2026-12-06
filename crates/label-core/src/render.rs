//! Rendu SVG d'une étiquette et d'une planche A4, fidèle à la charte.
//! Coordonnées en millimètres (viewBox de la page = 210 × 297).

use crate::font::{num, Anchor, VectorFont, Weight};
use crate::label::LabelData;
use crate::layout::{slot_origin, Placed, PAGE_H, PAGE_W};
use crate::style::*;
use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RenderOptions {
    /// Fond gris argent (sinon blanc : économise l'encre).
    pub background: bool,
    /// Épaisseur de l'entourage imprimé, en mm (0 = aucun).
    pub border: f32,
    /// Ajoute le calque DECOUPE (contours rouges 0.1 mm).
    pub cut_layer: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            background: true,
            border: BORDER_W,
            cut_layer: true,
        }
    }
}

/// Contour arrondi (rectangle à coins de rayon `r`).
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> String {
    let n = num;
    format!(
        "M{},{}H{}A{r},{r} 0 0 1 {},{}V{}A{r},{r} 0 0 1 {},{}H{}A{r},{r} 0 0 1 {},{}V{}A{r},{r} 0 0 1 {},{}Z",
        n(x + r), n(y), n(x + w - r), n(x + w), n(y + r), n(y + h - r), n(x + w - r), n(y + h),
        n(x + r), n(x), n(y + h - r), n(y + r), n(x + r), n(y),
        r = n(r)
    )
}

fn swatch(out: &mut String, cx: f32, cy: f32, r: f32, colors: &[String]) {
    if colors.len() == 1 {
        let _ = write!(
            out,
            r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#,
            num(cx),
            num(cy),
            num(r),
            colors[0]
        );
        return;
    }
    let n = colors.len() as f32;
    for (i, c) in colors.iter().enumerate() {
        let a0 = std::f32::consts::TAU * i as f32 / n - std::f32::consts::FRAC_PI_2;
        let a1 = std::f32::consts::TAU * (i as f32 + 1.0) / n - std::f32::consts::FRAC_PI_2;
        let large = if a1 - a0 > std::f32::consts::PI { 1 } else { 0 };
        let _ = write!(
            out,
            r#"<path d="M{},{}L{},{}A{r},{r} 0 {large} 1 {},{}Z" fill="{c}"/>"#,
            num(cx),
            num(cy),
            num(cx + r * a0.cos()),
            num(cy + r * a0.sin()),
            num(cx + r * a1.cos()),
            num(cy + r * a1.sin()),
            r = num(r)
        );
    }
}

/// Groupe SVG d'une étiquette placée en (`ox`, `oy`) mm.
pub fn label_svg(d: &LabelData, ox: f32, oy: f32, opt: &RenderOptions) -> String {
    let bold = VectorFont::get(Weight::Bold);
    let reg = VectorFont::get(Weight::Regular);
    let a = d.accent();
    let (w, h) = (LABEL_W, LABEL_H);
    let mut g = String::with_capacity(16 * 1024);
    let _ = write!(g, r#"<g transform="translate({},{})">"#, num(ox), num(oy));
    let bg = if opt.background { BG } else { "#FFFFFF" };
    let _ = write!(
        g,
        r#"<path d="{}" fill="{bg}"/>"#,
        rrect(0.0, 0.0, w, h, LABEL_R)
    );
    if opt.border > 0.0 {
        let hb = opt.border / 2.0;
        let _ = write!(
            g,
            r#"<path d="{}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
            rrect(hb, hb, w - opt.border, h - opt.border, LABEL_R - hb),
            num(opt.border)
        );
    }
    let mut p = |d: String, fill: &str| {
        let _ = write!(g, r#"<path d="{d}" fill="{fill}"/>"#);
    };
    // bloc gauche : code, noms de couleur (FR au-dessus, EN dessous), marque · famille
    p(
        bold.path(&d.code, 15.5, 15.6, 9.0, Some(23.0), Anchor::Middle),
        &a,
    );
    let lines = d.color_lines();
    let slots: &[f32] = match lines.len() {
        2 => &[19.5, 22.9],
        1 => &[21.2],
        _ => &[],
    };
    for (line, y) in lines.iter().zip(slots) {
        p(
            reg.path(line, 15.5, *y, 2.1, Some(23.0), Anchor::Middle),
            INK,
        );
    }
    p(
        reg.path(&d.subline(), 15.5, 26.4, 1.9, Some(23.0), Anchor::Middle),
        MUTED,
    );
    // titre
    p(
        bold.path(
            &d.title.to_uppercase(),
            34.5,
            8.6,
            4.2,
            Some(w - 34.5 - 6.0),
            Anchor::Start,
        ),
        &a,
    );
    // champs
    let rows = [
        ("DIAMÈTRE", d.diameter_text()),
        ("IMPRESSION", d.nozzle_text()),
        ("SÉCHAGE", d.drying_text()),
    ];
    for (i, (k, v)) in rows.iter().enumerate() {
        let y = 16.9 + i as f32 * 4.6;
        p(bold.path(k, 41.5, y, 1.7, Some(10.0), Anchor::Start), &a);
        p(reg.path(v, 52.5, y, 2.8, Some(19.5), Anchor::Start), INK);
    }
    // barres verticales doubles, filet et coude
    let _ = write!(
        g,
        r#"<rect x="28.6" y="3" width="2.2" height="24" fill="{a}"/><rect x="31.8" y="3" width="0.8" height="24" fill="{a}"/><rect x="34.5" y="10.2" width="{}" height="0.9" fill="{a}"/><rect x="34.5" y="10.2" width="5" height="3.2" fill="{a}"/>"#,
        num(w - 34.5 - 5.0)
    );
    // pastille couleur
    let (cx, cy, r) = (w - 9.5, 19.6, 6.2);
    let _ = write!(
        g,
        r##"<circle cx="{}" cy="{}" r="{}" fill="{a}"/><circle cx="{}" cy="{}" r="{}" fill="#FFFFFF"/>"##,
        num(cx),
        num(cy),
        num(r + 1.2),
        num(cx),
        num(cy),
        num(r + 0.45)
    );
    swatch(&mut g, cx, cy, r, &d.swatch_colors());
    g.push_str("</g>");
    g
}

/// Contour de découpe d'une étiquette.
pub fn cut_svg(ox: f32, oy: f32) -> String {
    format!(
        r#"<path d="{}" fill="none" stroke="{CUT}" stroke-width="0.1"/>"#,
        rrect(ox, oy, LABEL_W, LABEL_H, LABEL_R)
    )
}

/// Ce qu'une page doit contenir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageMode {
    /// Impression (calque IMPRESSION, + DECOUPE si demandé).
    Print,
    /// Contours de découpe uniquement.
    CutOnly,
}

/// Document SVG complet d'une page A4.
/// `labels` donne pour chaque étiquette placée ses données.
pub fn page_svg(
    placed: &[Placed],
    labels: &[&LabelData],
    opt: &RenderOptions,
    mode: PageMode,
    white_page: bool,
) -> String {
    let mut s = String::with_capacity(256 * 1024);
    let _ = write!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" width="{PAGE_W}mm" height="{PAGE_H}mm" viewBox="0 0 {PAGE_W} {PAGE_H}">"#
    );
    if white_page {
        let _ = write!(
            s,
            r##"<rect width="{PAGE_W}" height="{PAGE_H}" fill="#FFFFFF"/>"##
        );
    }
    if mode == PageMode::Print {
        s.push_str(r#"<g id="IMPRESSION" inkscape:groupmode="layer" inkscape:label="IMPRESSION">"#);
        for pl in placed {
            if let Some(d) = labels.get(pl.item) {
                let (ox, oy) = slot_origin(pl.slot);
                s.push_str(&label_svg(d, ox, oy, opt));
            }
        }
        s.push_str("</g>");
    }
    if mode == PageMode::CutOnly || opt.cut_layer {
        s.push_str(r#"<g id="DECOUPE" inkscape:groupmode="layer" inkscape:label="DECOUPE">"#);
        for pl in placed {
            let (ox, oy) = slot_origin(pl.slot);
            s.push_str(&cut_svg(ox, oy));
        }
        s.push_str("</g>");
    }
    s.push_str("</svg>");
    s
}

/// SVG d'une étiquette seule (90 × 30 mm), pour les vignettes.
pub fn single_label_svg(d: &LabelData, opt: &RenderOptions) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}mm" height="{h}mm" viewBox="-0.5 -0.5 {vw} {vh}">{}</svg>"#,
        label_svg(d, 0.0, 0.0, opt),
        w = LABEL_W + 1.0,
        h = LABEL_H + 1.0,
        vw = LABEL_W + 1.0,
        vh = LABEL_H + 1.0
    )
}
