//! Modification d'une étiquette (toutes les valeurs imprimées).

use super::theme::{self, MUTED};
use egui::{RichText, Ui};
use label_core::{style, LabelItem};

/// Retourne `true` si l'étiquette a changé.
pub fn show(ui: &mut Ui, item: &mut LabelItem) -> bool {
    let d = &mut item.data;
    let mut changed = false;
    egui::Grid::new(("editor", item.id))
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            let w = ui.available_width().max(160.0);
            let mut text = |ui: &mut Ui, label: &str, v: &mut String| {
                ui.label(RichText::new(label).color(MUTED));
                changed |= ui
                    .add(egui::TextEdit::singleline(v).desired_width(w))
                    .changed();
                ui.end_row();
            };
            text(ui, "Code", &mut d.code);
            text(ui, "Titre (gamme)", &mut d.title);
            text(ui, "Nom de couleur (FR)", &mut d.color_name);
            text(ui, "Marque", &mut d.brand);
            let mut en = d.color_name_en.clone().unwrap_or_default();
            ui.label(RichText::new("Nom de couleur (EN)").color(MUTED));
            if ui
                .add(egui::TextEdit::singleline(&mut en).desired_width(w))
                .changed()
            {
                d.color_name_en = (!en.trim().is_empty()).then_some(en);
                changed = true;
            }
            ui.end_row();

            ui.label(RichText::new("Matériau").color(MUTED));
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::TextEdit::singleline(&mut d.family).desired_width(80.0))
                    .changed();
                egui::ComboBox::from_id_salt(("fam", item.id))
                    .selected_text("")
                    .width(28.0)
                    .show_ui(ui, |ui| {
                        for f in style::known_families() {
                            if ui.selectable_label(d.family == f, f).clicked() {
                                d.family = f.to_string();
                                changed = true;
                            }
                        }
                    });
            });
            ui.end_row();

            ui.label(RichText::new("Pastille").color(MUTED));
            ui.horizontal_wrapped(|ui| {
                let mut remove = None;
                let n = d.hex.len();
                for (i, h) in d.hex.iter_mut().enumerate() {
                    let mut c = theme::hex_color(h);
                    if ui.color_edit_button_srgba(&mut c).changed() {
                        *h = theme::to_hex(c);
                        changed = true;
                    }
                    if n > 1 && ui.small_button("✕").clicked() {
                        remove = Some(i);
                    }
                }
                if let Some(i) = remove {
                    d.hex.remove(i);
                    changed = true;
                }
                if d.hex.len() < 6
                    && ui
                        .small_button("+")
                        .on_hover_text("Ajouter une couleur (multicolore)")
                        .clicked()
                {
                    d.hex
                        .push(d.hex.last().cloned().unwrap_or_else(|| "#888888".into()));
                    changed = true;
                }
            });
            ui.end_row();

            ui.label(RichText::new("Diamètre (mm)").color(MUTED));
            ui.horizontal(|ui| {
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut d.diameter)
                            .speed(0.01)
                            .range(0.5..=5.0)
                            .fixed_decimals(2),
                    )
                    .changed();
                ui.label("±");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut d.tolerance)
                            .speed(0.005)
                            .range(0.0..=0.5)
                            .fixed_decimals(2),
                    )
                    .changed();
            });
            ui.end_row();

            ui.label(RichText::new("Buse (°C)").color(MUTED));
            ui.horizontal(|ui| {
                let mut on = d.nozzle_min.is_some();
                if ui.checkbox(&mut on, "").changed() {
                    changed = true;
                    if on {
                        d.nozzle_min = Some(190);
                        d.nozzle_max = Some(230);
                    } else {
                        d.nozzle_min = None;
                        d.nozzle_max = None;
                    }
                }
                if let (Some(a), Some(b)) = (d.nozzle_min.as_mut(), d.nozzle_max.as_mut()) {
                    changed |= ui.add(egui::DragValue::new(a).range(100..=450)).changed();
                    ui.label("–");
                    changed |= ui.add(egui::DragValue::new(b).range(100..=450)).changed();
                }
            });
            ui.end_row();

            ui.label(RichText::new("Séchage").color(MUTED));
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::TextEdit::singleline(&mut d.dry_temp).desired_width(60.0))
                    .changed();
                ui.label("°C");
                changed |= ui
                    .add(egui::TextEdit::singleline(&mut d.dry_hours).desired_width(50.0))
                    .changed();
                ui.label("h");
            });
            ui.end_row();

            ui.label(RichText::new("Accent").color(MUTED));
            ui.horizontal(|ui| {
                let mut custom = d.accent.is_some();
                if ui.checkbox(&mut custom, "personnalisé").changed() {
                    d.accent = custom.then(|| style::accent_for(&d.family).to_string());
                    changed = true;
                }
                if let Some(a) = d.accent.as_mut() {
                    let mut c = theme::hex_color(a);
                    if ui.color_edit_button_srgba(&mut c).changed() {
                        *a = theme::to_hex(c);
                        changed = true;
                    }
                } else {
                    ui.label(
                        RichText::new(format!("auto ({})", style::accent_for(&d.family)))
                            .small()
                            .color(MUTED),
                    );
                }
            });
            ui.end_row();

            ui.label(RichText::new("Exemplaires").color(MUTED));
            changed |= ui
                .add(egui::DragValue::new(&mut item.copies).range(1..=160))
                .changed();
            ui.end_row();
        });
    changed
}
