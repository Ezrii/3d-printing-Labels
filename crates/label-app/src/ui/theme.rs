//! Thème visuel « console de bord » : fond sombre, accents de la charte, titres en Antonio.

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, RichText, Stroke,
    Ui,
};
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(0x11, 0x13, 0x19);
pub const PANEL: Color32 = Color32::from_rgb(0x17, 0x1A, 0x22);
pub const CARD: Color32 = Color32::from_rgb(0x1F, 0x23, 0x2E);
pub const WIDGET: Color32 = Color32::from_rgb(0x27, 0x2C, 0x39);
pub const HOVER: Color32 = Color32::from_rgb(0x32, 0x38, 0x48);
pub const TEXT: Color32 = Color32::from_rgb(0xE4, 0xE7, 0xEE);
pub const MUTED: Color32 = Color32::from_rgb(0x8C, 0x93, 0xA6);
/// Bleu de la charte (accent PLA), éclairci pour l'écran.
pub const BLUE: Color32 = Color32::from_rgb(0x6F, 0x82, 0xE8);
/// Ambre « console » pour l'action principale.
pub const AMBER: Color32 = Color32::from_rgb(0xF2, 0xA9, 0x3B);
pub const RED: Color32 = Color32::from_rgb(0xE0, 0x5A, 0x50);

pub fn antonio() -> FontFamily {
    FontFamily::Name("antonio".into())
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "antonio".into(),
        Arc::new(FontData::from_static(label_core::font::BOLD_TTF)),
    );
    fonts.families.insert(antonio(), vec!["antonio".into()]);
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = CARD;
    v.extreme_bg_color = BG;
    v.faint_bg_color = CARD;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = BLUE.gamma_multiply(0.55);
    v.selection.stroke = Stroke::new(1.0, BLUE);
    v.hyperlink_color = BLUE;
    v.window_corner_radius = CornerRadius::same(10);
    v.window_stroke = Stroke::new(1.0, HOVER);
    let r = CornerRadius::same(6);
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x2A, 0x2F, 0x3C));
    v.widgets.inactive.bg_fill = WIDGET;
    v.widgets.inactive.weak_bg_fill = WIDGET;
    v.widgets.hovered.bg_fill = HOVER;
    v.widgets.hovered.weak_bg_fill = HOVER;
    v.widgets.active.bg_fill = BLUE.gamma_multiply(0.7);
    v.widgets.active.weak_bg_fill = BLUE.gamma_multiply(0.7);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size.y = 26.0;
        s.text_styles
            .insert(egui::TextStyle::Heading, FontId::new(22.0, antonio()));
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(14.0));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(14.0));
    });
}

/// Titre de section : barre d'accent + libellé en capitales Antonio.
pub fn section(ui: &mut Ui, title: &str, accent: Color32) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(4.0, 18.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 2.0, accent);
        ui.label(
            RichText::new(title.to_uppercase())
                .font(FontId::new(17.0, antonio()))
                .color(accent),
        );
    });
    ui.add_space(2.0);
}

/// Carte (cadre arrondi).
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    // largeur intérieure = largeur dispo − marges (10+10) − bordure (1+1)
    let inner_w = (ui.available_width() - 22.0).max(50.0);
    egui::Frame::new()
        .fill(CARD)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x2A, 0x2F, 0x3C)))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            add(ui)
        })
        .inner
}

/// Bouton plein (action principale).
pub fn primary_button(ui: &mut Ui, text: &str, color: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .color(Color32::from_rgb(0x15, 0x17, 0x1D))
                .strong(),
        )
        .fill(color)
        .corner_radius(CornerRadius::same(13))
        .min_size(egui::vec2(0.0, 30.0)),
    )
}

/// Couleur egui depuis `#rrggbb`.
pub fn hex_color(h: &str) -> Color32 {
    label_core::label::normalize_hex(h)
        .and_then(|s| {
            let v = u32::from_str_radix(&s[1..], 16).ok()?;
            Some(Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
        })
        .unwrap_or(Color32::GRAY)
}

pub fn to_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

/// Pastille ronde (une ou plusieurs couleurs en parts).
pub fn paint_swatch(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    colors: &[String],
    ring: Color32,
) {
    painter.circle_filled(center, radius + 2.0, ring);
    painter.circle_filled(center, radius + 0.8, Color32::WHITE);
    if colors.len() <= 1 {
        painter.circle_filled(
            center,
            radius,
            colors
                .first()
                .map(|c| hex_color(c))
                .unwrap_or(Color32::GRAY),
        );
        return;
    }
    let n = colors.len();
    for (i, c) in colors.iter().enumerate() {
        let a0 = std::f32::consts::TAU * i as f32 / n as f32 - std::f32::consts::FRAC_PI_2;
        let a1 = std::f32::consts::TAU * (i + 1) as f32 / n as f32 - std::f32::consts::FRAC_PI_2;
        let steps = 16;
        let mut pts = vec![center];
        for k in 0..=steps {
            let a = a0 + (a1 - a0) * k as f32 / steps as f32;
            pts.push(center + egui::vec2(a.cos(), a.sin()) * radius);
        }
        painter.add(egui::Shape::convex_polygon(pts, hex_color(c), Stroke::NONE));
    }
}

pub fn swatch(ui: &mut Ui, colors: &[String], radius: f32, ring: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(radius * 2.0 + 6.0, radius * 2.0 + 6.0),
        egui::Sense::hover(),
    );
    paint_swatch(ui.painter(), rect.center(), radius, colors, ring);
    resp
}
