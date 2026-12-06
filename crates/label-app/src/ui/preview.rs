//! Prévisualisation des planches A4 (rendu réel des SVG), avec sélection au clic.

use super::theme::{self, MUTED};
use egui::{Color32, Pos2, Rect, RichText, Stroke, Ui};
use label_core::layout::{self, Placed, PAGE_H, PAGE_W, SLOTS_PER_PAGE};
use label_core::render::PageMode;
use label_core::{export, style, Project};

/// Résolution du rendu d'aperçu (pixels par mm).
const PX_PER_MM: f32 = 5.0;

pub struct PreviewState {
    textures: Vec<egui::TextureHandle>,
    layout: Vec<Vec<Placed>>,
    rendered_rev: Option<u64>,
    last_change: f64,
    pub zoom: f32,
    pub error: Option<String>,
}

impl Default for PreviewState {
    fn default() -> Self {
        Self {
            textures: Vec::new(),
            layout: Vec::new(),
            rendered_rev: None,
            last_change: 0.0,
            zoom: 1.0,
            error: None,
        }
    }
}

impl PreviewState {
    fn refresh(&mut self, ctx: &egui::Context, project: &Project, rev: u64) {
        let now = ctx.input(|i| i.time);
        if self.rendered_rev == Some(rev) {
            return;
        }
        // Petit délai pendant la saisie pour garder l'interface fluide.
        if self.rendered_rev.is_some() && now - self.last_change < 0.12 {
            ctx.request_repaint_after(std::time::Duration::from_millis(130));
            return;
        }
        self.last_change = now;
        self.rendered_rev = Some(rev);
        self.layout = project.layout();
        self.error = None;
        let pages = project.pages_svg(PageMode::Print, true);
        let mut textures = Vec::with_capacity(pages.len());
        for (i, svg) in pages.iter().enumerate() {
            match export::rasterize(svg, PX_PER_MM) {
                Ok(bmp) => {
                    let img = egui::ColorImage::from_rgba_unmultiplied(
                        [bmp.width as usize, bmp.height as usize],
                        &bmp.rgba,
                    );
                    textures.push(ctx.load_texture(
                        format!("page-{i}"),
                        img,
                        egui::TextureOptions::LINEAR,
                    ));
                }
                Err(e) => self.error = Some(e.to_string()),
            }
        }
        self.textures = textures;
    }

    /// Affiche les pages. Retourne l'id de l'étiquette cliquée.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        project: &Project,
        rev: u64,
        selected: Option<u64>,
    ) -> Option<u64> {
        self.refresh(ui.ctx(), project, rev);
        let mut clicked = None;
        if let Some(e) = &self.error {
            ui.colored_label(theme::RED, e);
        }
        if self.textures.is_empty() {
            empty_page(ui, project.skip_slots);
            return None;
        }
        let n_pages = self.textures.len();
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let avail = ui.available_width() - 24.0;
                let w = (avail * self.zoom).clamp(260.0, 3000.0);
                let h = w * PAGE_H / PAGE_W;
                for (pi, tex) in self.textures.iter().enumerate() {
                    let placed = self.layout.get(pi).cloned().unwrap_or_default();
                    ui.horizontal(|ui| {
                        ui.add_space(((avail - w) / 2.0).max(0.0) + 12.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "PAGE {} / {}  ·  {} ÉTIQUETTE(S)",
                                    pi + 1,
                                    n_pages,
                                    placed.len()
                                ))
                                .font(egui::FontId::new(14.0, theme::antonio()))
                                .color(MUTED),
                            );
                            let (rect, resp) =
                                ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
                            let p = ui.painter();
                            p.rect_filled(
                                rect.translate(egui::vec2(4.0, 6.0)),
                                4.0,
                                Color32::from_black_alpha(90),
                            );
                            p.image(
                                tex.id(),
                                rect,
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );
                            let k = w / PAGE_W;
                            let slot_rect = |slot: usize| {
                                let (x, y) = layout::slot_origin(slot);
                                Rect::from_min_size(
                                    rect.min + egui::vec2(x * k, y * k),
                                    egui::vec2(style::LABEL_W * k, style::LABEL_H * k),
                                )
                            };
                            // emplacements vides / déjà utilisés
                            for s in 0..SLOTS_PER_PAGE {
                                if placed.iter().any(|pl| pl.slot == s) {
                                    continue;
                                }
                                let r = slot_rect(s);
                                if pi == 0 && s < project.skip_slots {
                                    p.rect_filled(r, 6.0 * k, Color32::from_gray(225));
                                    p.text(
                                        r.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "déjà utilisé",
                                        egui::FontId::proportional(10.0 * k / 2.5),
                                        Color32::from_gray(150),
                                    );
                                } else {
                                    p.rect_stroke(
                                        r,
                                        6.0 * k,
                                        Stroke::new(1.0, Color32::from_gray(215)),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                            }
                            // surbrillance de la sélection
                            if let Some(sel) = selected {
                                for pl in &placed {
                                    if project.items.get(pl.item).map(|i| i.id) == Some(sel) {
                                        p.rect_stroke(
                                            slot_rect(pl.slot).expand(2.5),
                                            8.0 * k,
                                            Stroke::new(3.0, theme::AMBER),
                                            egui::StrokeKind::Outside,
                                        );
                                    }
                                }
                            }
                            if let Some(pos) = resp.hover_pos() {
                                let mm = (pos - rect.min) / k;
                                if let Some(slot) = layout::slot_at(mm.x, mm.y) {
                                    if let Some(pl) = placed.iter().find(|pl| pl.slot == slot) {
                                        p.rect_stroke(
                                            slot_rect(slot).expand(1.0),
                                            7.0 * k,
                                            Stroke::new(1.5, theme::BLUE),
                                            egui::StrokeKind::Outside,
                                        );
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                        if resp.clicked() {
                                            clicked = project.items.get(pl.item).map(|i| i.id);
                                        }
                                    }
                                }
                            }
                        });
                    });
                    ui.add_space(18.0);
                }
            });
        clicked
    }
}

fn empty_page(ui: &mut Ui, skip: usize) {
    let avail = ui.available_size();
    let h = (avail.y - 40.0).max(200.0);
    let w = h * PAGE_W / PAGE_H;
    ui.vertical_centered(|ui| {
        ui.add_space(12.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 4.0, Color32::from_gray(245));
        let k = w / PAGE_W;
        for s in 0..SLOTS_PER_PAGE {
            let (x, y) = layout::slot_origin(s);
            let r = Rect::from_min_size(
                rect.min + egui::vec2(x * k, y * k),
                egui::vec2(style::LABEL_W * k, style::LABEL_H * k),
            );
            if s < skip {
                p.rect_filled(r, 6.0 * k, Color32::from_gray(215));
            } else {
                p.rect_stroke(
                    r,
                    6.0 * k,
                    Stroke::new(1.0, Color32::from_gray(205)),
                    egui::StrokeKind::Inside,
                );
            }
        }
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "Planche A4 vide",
            egui::FontId::new(22.0, theme::antonio()),
            Color32::from_gray(150),
        );
    });
}
