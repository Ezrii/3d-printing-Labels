//! Sélecteur : marque → matériau → gamme → couleur, puis « Ajouter à la planche ».

use super::theme::{self, AMBER, BLUE, MUTED};
use egui::{Color32, RichText, Ui};
use label_core::catalog::Catalog;
use label_core::LabelData;

/// Demandes du sélecteur vers l'application.
#[allow(clippy::large_enum_variant)]
pub enum PickerEvent {
    Add(LabelData, u32),
    AddBlank,
    NewBrand,
    NewMaterial { brand: String, family: String },
    NewColor { brand: String, material: String },
}

pub struct PickerState {
    pub brand: String,
    pub family: String,
    pub material: String,
    pub color: Option<String>,
    pub search: String,
    pub copies: u32,
}

impl Default for PickerState {
    fn default() -> Self {
        Self {
            brand: String::new(),
            family: String::new(),
            material: String::new(),
            color: None,
            search: String::new(),
            copies: 1,
        }
    }
}

impl PickerState {
    /// Garde une sélection cohérente avec le catalogue.
    fn fix(&mut self, cat: &Catalog) {
        if cat.brand(&self.brand).is_none() {
            self.brand = cat
                .brands
                .first()
                .map(|b| b.name.clone())
                .unwrap_or_default();
            self.family.clear();
        }
        let Some(b) = cat.brand(&self.brand) else {
            return;
        };
        let fams = b.families();
        if !fams.contains(&self.family) {
            self.family = if fams.iter().any(|f| f == "PLA") {
                "PLA".into()
            } else {
                fams.first().cloned().unwrap_or_default()
            };
            self.material.clear();
        }
        if !b
            .materials_of(&self.family)
            .any(|m| m.name == self.material)
        {
            self.material = b
                .materials_of(&self.family)
                .find(|m| m.name.contains("Basic"))
                .or_else(|| b.materials_of(&self.family).next())
                .map(|m| m.name.clone())
                .unwrap_or_default();
            self.color = None;
        }
        if let (Some(m), Some(c)) = (b.material(&self.material), &self.color) {
            if !m.colors.iter().any(|x| &x.code == c) {
                self.color = None;
            }
        }
    }

    /// Sélectionne directement une entrée (après création).
    pub fn select(&mut self, brand: &str, family: &str, material: &str, color: Option<&str>) {
        self.brand = brand.into();
        self.family = family.into();
        self.material = material.into();
        self.color = color.map(|s| s.into());
    }

    pub fn show(&mut self, ui: &mut Ui, cat: &Catalog) -> Option<PickerEvent> {
        self.fix(cat);
        let mut ev = None;
        let combo_w = ui.available_width() - 90.0;

        egui::Grid::new("picker-grid")
            .num_columns(3)
            .spacing([8.0, 8.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Marque").color(MUTED));
                egui::ComboBox::from_id_salt("brand")
                    .width(combo_w - 40.0)
                    .selected_text(&self.brand)
                    .show_ui(ui, |ui| {
                        for b in &cat.brands {
                            ui.selectable_value(&mut self.brand, b.name.clone(), &b.name);
                        }
                    });
                if ui
                    .button("+")
                    .on_hover_text("Nouvelle marque (filament non Bambu Lab…)")
                    .clicked()
                {
                    ev = Some(PickerEvent::NewBrand);
                }
                ui.end_row();

                let brand = cat.brand(&self.brand);
                ui.label(RichText::new("Matériau").color(MUTED));
                egui::ComboBox::from_id_salt("family")
                    .width(combo_w - 40.0)
                    .selected_text(&self.family)
                    .show_ui(ui, |ui| {
                        if let Some(b) = brand {
                            for f in b.families() {
                                ui.selectable_value(&mut self.family, f.clone(), f);
                            }
                        }
                    });
                ui.label("");
                ui.end_row();

                ui.label(RichText::new("Gamme").color(MUTED));
                egui::ComboBox::from_id_salt("material")
                    .width(combo_w - 40.0)
                    .selected_text(&self.material)
                    .show_ui(ui, |ui| {
                        if let Some(b) = brand {
                            for m in b.materials_of(&self.family) {
                                ui.selectable_value(&mut self.material, m.name.clone(), &m.name);
                            }
                        }
                    });
                if ui
                    .add_enabled(brand.is_some(), egui::Button::new("+"))
                    .on_hover_text("Nouvelle gamme dans cette marque")
                    .clicked()
                {
                    ev = Some(PickerEvent::NewMaterial {
                        brand: self.brand.clone(),
                        family: self.family.clone(),
                    });
                }
                ui.end_row();
            });

        let Some(brand) = cat.brand(&self.brand) else {
            ui.label(
                RichText::new("Le catalogue est vide : créez une marque avec +.").color(MUTED),
            );
            return ev;
        };
        let material = brand.material(&self.material);

        if let Some(m) = material {
            let mut info = format!("Ø {:.2} ± {:.2} mm", m.diameter, m.tolerance);
            if let Some(t) = m.nozzle_temp {
                info += &format!("  ·  buse {}–{} °C", t.min, t.max);
            }
            if let Some(d) = &m.drying {
                info += &format!("  ·  séchage {} °C {} h", d.temp, d.hours);
            }
            ui.label(RichText::new(info).small().color(MUTED));
            if let Some(n) = &m.notes {
                ui.label(RichText::new(format!("⚠ {n}")).small().color(AMBER));
            }
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Couleur").color(MUTED));
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("🔍 code ou nom…")
                    .desired_width(ui.available_width() - 40.0),
            );
            if ui
                .add_enabled(material.is_some(), egui::Button::new("+"))
                .on_hover_text("Nouvelle couleur dans cette gamme")
                .clicked()
            {
                ev = Some(PickerEvent::NewColor {
                    brand: self.brand.clone(),
                    material: self.material.clone(),
                });
            }
        });

        let accent = theme::hex_color(label_core::style::accent_for(&self.family));
        egui::ScrollArea::vertical()
            .id_salt("colors")
            .max_height(260.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let Some(m) = material else { return };
                let q = self.search.trim().to_lowercase();
                let chip_w = ((ui.available_width() - 8.0) / 2.0).max(120.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    for c in m.colors.iter().filter(|c| {
                        q.is_empty()
                            || c.code.to_lowercase().contains(&q)
                            || c.name.to_lowercase().contains(&q)
                            || c.name_en
                                .as_deref()
                                .unwrap_or("")
                                .to_lowercase()
                                .contains(&q)
                    }) {
                        let selected = self.color.as_deref() == Some(c.code.as_str());
                        let (rect, resp) =
                            ui.allocate_exact_size(egui::vec2(chip_w, 34.0), egui::Sense::click());
                        let p = ui.painter();
                        let fill = if selected {
                            accent.gamma_multiply(0.35)
                        } else if resp.hovered() {
                            theme::HOVER
                        } else {
                            theme::WIDGET
                        };
                        p.rect_filled(rect, 17.0, fill);
                        if selected {
                            p.rect_stroke(
                                rect,
                                17.0,
                                egui::Stroke::new(1.5, accent),
                                egui::StrokeKind::Inside,
                            );
                        }
                        theme::paint_swatch(
                            p,
                            rect.left_center() + egui::vec2(17.0, 0.0),
                            10.0,
                            &c.hex,
                            accent,
                        );
                        let tx = rect.left() + 36.0;
                        p.text(
                            egui::pos2(tx, rect.top() + 4.0),
                            egui::Align2::LEFT_TOP,
                            &c.code,
                            egui::FontId::new(13.0, theme::antonio()),
                            Color32::WHITE,
                        );
                        let name = elide(&c.name, ((chip_w - 40.0) / 6.2) as usize);
                        p.text(
                            egui::pos2(tx, rect.bottom() - 4.0),
                            egui::Align2::LEFT_BOTTOM,
                            name,
                            egui::FontId::proportional(11.5),
                            MUTED,
                        );
                        let resp = resp.on_hover_text(format!(
                            "{} — {}{}",
                            c.code,
                            c.name,
                            c.name_en
                                .as_ref()
                                .map(|e| format!(" ({e})"))
                                .unwrap_or_default()
                        ));
                        if resp.clicked() {
                            self.color = Some(c.code.clone());
                        }
                        if resp.double_clicked() {
                            ev = Some(PickerEvent::Add(
                                LabelData::from_catalog(brand, m, c),
                                self.copies,
                            ));
                        }
                    }
                });
            });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Exemplaires").color(MUTED));
            ui.add(egui::DragValue::new(&mut self.copies).range(1..=160));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let chosen = material.and_then(|m| {
                    let code = self.color.as_ref()?;
                    m.colors.iter().find(|c| &c.code == code).map(|c| (m, c))
                });
                let btn = ui
                    .add_enabled_ui(chosen.is_some(), |ui| {
                        theme::primary_button(ui, "  AJOUTER À LA PLANCHE  ", AMBER)
                    })
                    .inner;
                if btn.clicked() {
                    if let Some((m, c)) = chosen {
                        ev = Some(PickerEvent::Add(
                            LabelData::from_catalog(brand, m, c),
                            self.copies,
                        ));
                    }
                }
            });
        });
        ui.horizontal(|ui| {
            if ui
                .link(RichText::new("+ Étiquette libre (hors catalogue)").color(BLUE))
                .clicked()
            {
                ev = Some(PickerEvent::AddBlank);
            }
            ui.label(
                RichText::new("· double-clic sur une couleur = ajout direct")
                    .small()
                    .color(MUTED),
            );
        });
        ev
    }
}

fn elide(s: &str, max: usize) -> String {
    if s.chars().count() <= max.max(4) {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.max(4) - 1).collect();
        format!("{t}…")
    }
}
