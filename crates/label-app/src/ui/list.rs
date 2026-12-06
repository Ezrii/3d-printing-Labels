//! Liste des étiquettes du projet : sélection, exemplaires, ordre, duplication, suppression.

use super::theme::{self, MUTED, RED};
use egui::{RichText, Ui};
use label_core::Project;

pub enum ListAction {
    Remove(u64),
    Duplicate(u64),
    Move(u64, isize),
    Changed,
}

pub fn show(ui: &mut Ui, project: &mut Project, selected: &mut Option<u64>) -> Option<ListAction> {
    let mut action = None;
    if project.items.is_empty() {
        ui.label(
            RichText::new(
                "Aucune étiquette. Choisissez une couleur puis « Ajouter à la planche ».",
            )
            .color(MUTED),
        );
        return None;
    }
    let n = project.items.len();
    for (idx, item) in project.items.iter_mut().enumerate() {
        let is_sel = *selected == Some(item.id);
        let accent = theme::hex_color(&item.data.accent());
        let frame = egui::Frame::new()
            .fill(if is_sel {
                accent.gamma_multiply(0.28)
            } else {
                theme::WIDGET
            })
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(6, 4))
            .stroke(if is_sel {
                egui::Stroke::new(1.5, accent)
            } else {
                egui::Stroke::NONE
            });
        let resp = frame
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    theme::swatch(ui, &item.data.swatch_colors(), 9.0, accent);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            RichText::new(format!(
                                "{}  {}",
                                item.data.code,
                                item.data.title.to_uppercase()
                            ))
                            .font(egui::FontId::new(14.0, theme::antonio())),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} · {}",
                                item.data.color_name, item.data.brand
                            ))
                            .small()
                            .color(MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        if ui
                            .small_button(RichText::new("🗑").color(RED))
                            .on_hover_text("Supprimer")
                            .clicked()
                        {
                            action = Some(ListAction::Remove(item.id));
                        }
                        if ui.small_button("⎘").on_hover_text("Dupliquer").clicked() {
                            action = Some(ListAction::Duplicate(item.id));
                        }
                        if ui
                            .add_enabled(idx + 1 < n, egui::Button::new("⏷").small())
                            .on_hover_text("Descendre")
                            .clicked()
                        {
                            action = Some(ListAction::Move(item.id, 1));
                        }
                        if ui
                            .add_enabled(idx > 0, egui::Button::new("⏶").small())
                            .on_hover_text("Monter")
                            .clicked()
                        {
                            action = Some(ListAction::Move(item.id, -1));
                        }
                        if ui
                            .add(
                                egui::DragValue::new(&mut item.copies)
                                    .range(1..=160)
                                    .suffix(" ×"),
                            )
                            .on_hover_text("Exemplaires")
                            .changed()
                        {
                            action.get_or_insert(ListAction::Changed);
                        }
                    });
                });
            })
            .response
            .interact(egui::Sense::click());
        if resp.clicked() {
            *selected = Some(item.id);
        }
        ui.add_space(2.0);
    }
    action
}
