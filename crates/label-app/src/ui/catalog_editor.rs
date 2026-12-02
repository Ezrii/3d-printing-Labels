//! Édition du catalogue de référence : marques, gammes, couleurs.
//! Les modifications sont écrites dans le fichier JSON du catalogue.

use super::theme::{self, AMBER, BLUE, MUTED, RED};
use egui::{RichText, Ui};
use label_core::catalog::{Brand, Catalog, ColorEntry, Drying, Material, TempRange};
use label_core::style;

/// Formulaire d'une gamme. Retourne `true` si modifiée.
pub fn material_form(
    ui: &mut Ui,
    m: &mut Material,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> bool {
    let mut ch = false;
    egui::Grid::new(("matform", id))
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(RichText::new("Nom de la gamme").color(MUTED));
            ch |= ui.text_edit_singleline(&mut m.name).changed();
            ui.end_row();
            ui.label(RichText::new("Matériau").color(MUTED));
            ui.horizontal(|ui| {
                ch |= ui
                    .add(egui::TextEdit::singleline(&mut m.family).desired_width(90.0))
                    .changed();
                egui::ComboBox::from_id_salt("famcombo")
                    .selected_text("")
                    .width(28.0)
                    .show_ui(ui, |ui| {
                        for f in style::known_families() {
                            if ui.selectable_label(m.family == f, f).clicked() {
                                m.family = f.into();
                                ch = true;
                            }
                        }
                    });
                let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                ui.painter().circle_filled(
                    r.center(),
                    7.0,
                    theme::hex_color(style::accent_for(&m.family)),
                );
            });
            ui.end_row();
            ui.label(RichText::new("Diamètre (mm)").color(MUTED));
            ui.horizontal(|ui| {
                ch |= ui
                    .add(
                        egui::DragValue::new(&mut m.diameter)
                            .speed(0.01)
                            .range(0.5..=5.0)
                            .fixed_decimals(2),
                    )
                    .changed();
                ui.label("±");
                ch |= ui
                    .add(
                        egui::DragValue::new(&mut m.tolerance)
                            .speed(0.005)
                            .range(0.0..=0.5)
                            .fixed_decimals(2),
                    )
                    .changed();
            });
            ui.end_row();
            ui.label(RichText::new("Buse (°C)").color(MUTED));
            ui.horizontal(|ui| {
                let mut on = m.nozzle_temp.is_some();
                if ui.checkbox(&mut on, "").changed() {
                    m.nozzle_temp = on.then_some(TempRange { min: 190, max: 230 });
                    ch = true;
                }
                if let Some(t) = m.nozzle_temp.as_mut() {
                    ch |= ui
                        .add(egui::DragValue::new(&mut t.min).range(100..=450))
                        .changed();
                    ui.label("–");
                    ch |= ui
                        .add(egui::DragValue::new(&mut t.max).range(100..=450))
                        .changed();
                }
            });
            ui.end_row();
            ui.label(RichText::new("Séchage").color(MUTED));
            ui.horizontal(|ui| {
                let mut on = m.drying.is_some();
                if ui.checkbox(&mut on, "").changed() {
                    m.drying = on.then(|| Drying {
                        temp: "50".into(),
                        hours: "8".into(),
                    });
                    ch = true;
                }
                if let Some(d) = m.drying.as_mut() {
                    ch |= ui
                        .add(egui::TextEdit::singleline(&mut d.temp).desired_width(60.0))
                        .changed();
                    ui.label("°C");
                    ch |= ui
                        .add(egui::TextEdit::singleline(&mut d.hours).desired_width(50.0))
                        .changed();
                    ui.label("h");
                }
            });
            ui.end_row();
        });
    ch
}

/// Formulaire d'une couleur.
pub fn color_form(
    ui: &mut Ui,
    c: &mut ColorEntry,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> bool {
    let mut ch = false;
    egui::Grid::new(("colform", id))
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(RichText::new("Code").color(MUTED));
            ch |= ui.text_edit_singleline(&mut c.code).changed();
            ui.end_row();
            ui.label(RichText::new("Nom (FR)").color(MUTED));
            ch |= ui.text_edit_singleline(&mut c.name).changed();
            ui.end_row();
            ui.label(RichText::new("Nom (EN)").color(MUTED));
            let mut en = c.name_en.clone().unwrap_or_default();
            if ui.text_edit_singleline(&mut en).changed() {
                c.name_en = (!en.trim().is_empty()).then_some(en);
                ch = true;
            }
            ui.end_row();
            ui.label(RichText::new("Couleur(s)").color(MUTED));
            ch |= hex_list(ui, &mut c.hex);
            ui.end_row();
            ui.label(RichText::new("Aspect").color(MUTED));
            egui::ComboBox::from_id_salt("finish")
                .selected_text(&c.finish)
                .show_ui(ui, |ui| {
                    for f in [
                        "uni",
                        "dégradé",
                        "multicolore",
                        "mat",
                        "soie",
                        "pailleté",
                        "translucide",
                    ] {
                        ch |= ui
                            .selectable_value(&mut c.finish, f.to_string(), f)
                            .changed();
                    }
                });
            ui.end_row();
        });
    ch
}

fn hex_list(ui: &mut Ui, hex: &mut Vec<String>) -> bool {
    let mut ch = false;
    ui.horizontal(|ui| {
        let mut remove = None;
        let n = hex.len();
        for (i, h) in hex.iter_mut().enumerate() {
            let mut col = theme::hex_color(h);
            if ui.color_edit_button_srgba(&mut col).changed() {
                *h = theme::to_hex(col);
                ch = true;
            }
            if n > 1 && ui.small_button("✕").clicked() {
                remove = Some(i);
            }
        }
        if let Some(i) = remove {
            hex.remove(i);
            ch = true;
        }
        if hex.len() < 6
            && ui
                .small_button("+")
                .on_hover_text("Ajouter une couleur (dégradé / multicolore)")
                .clicked()
        {
            hex.push(hex.last().cloned().unwrap_or_else(|| "#888888".into()));
            ch = true;
        }
    });
    ch
}

/// Fenêtres de création rapide depuis le sélecteur.
#[allow(clippy::enum_variant_names)]
pub enum Dialog {
    NewBrand {
        name: String,
    },
    NewMaterial {
        brand: String,
        material: Material,
    },
    NewColor {
        brand: String,
        material: String,
        color: ColorEntry,
    },
}

/// Résultat d'un dialogue validé : (marque, famille, gamme, code couleur) à sélectionner.
pub type Created = (String, String, String, Option<String>);

impl Dialog {
    /// Affiche le dialogue. `Some(Ok(..))` = validé, `Some(Err(()))` = annulé.
    pub fn show(&mut self, ctx: &egui::Context, cat: &mut Catalog) -> Option<Result<Created, ()>> {
        let mut result = None;
        let title = match self {
            Dialog::NewBrand { .. } => "NOUVELLE MARQUE",
            Dialog::NewMaterial { .. } => "NOUVELLE GAMME",
            Dialog::NewColor { .. } => "NOUVELLE COULEUR",
        };
        let modal = egui::Modal::new(egui::Id::unique("quick-add")).show(ctx, |ui| {
            ui.set_width(420.0);
            theme::section(ui, title, AMBER);
            let mut error = None;
            match self {
                Dialog::NewBrand { name } => {
                    ui.label(
                        RichText::new("Nom de la marque (ex. Sunlu, Prusament, eSun…)")
                            .color(MUTED),
                    );
                    let r = ui.text_edit_singleline(name);
                    if !r.has_focus() && r.ctx.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                    if name.trim().is_empty() {
                        error = Some("Saisissez un nom.");
                    } else if cat.brand(name.trim()).is_some() {
                        error = Some("Cette marque existe déjà.");
                    }
                    ui.label(
                        RichText::new("Ajoutez ensuite une gamme (+ à côté de « Gamme »).")
                            .small()
                            .color(MUTED),
                    );
                }
                Dialog::NewMaterial { brand, material } => {
                    ui.label(RichText::new(format!("Marque : {brand}")).color(MUTED));
                    material_form(ui, material, "new");
                    if material.name.trim().is_empty() || material.family.trim().is_empty() {
                        error = Some("Nom et matériau obligatoires.");
                    } else if cat
                        .brand(brand)
                        .and_then(|b| b.material(material.name.trim()))
                        .is_some()
                    {
                        error = Some("Cette gamme existe déjà dans la marque.");
                    }
                }
                Dialog::NewColor {
                    brand,
                    material,
                    color,
                } => {
                    ui.label(RichText::new(format!("{brand} · {material}")).color(MUTED));
                    color_form(ui, color, "new");
                    let exists = cat
                        .brand(brand)
                        .and_then(|b| b.material(material))
                        .is_some_and(|m| m.colors.iter().any(|c| c.code == color.code.trim()));
                    if color.code.trim().is_empty() || color.name.trim().is_empty() {
                        error = Some("Code et nom obligatoires.");
                    } else if exists {
                        error = Some("Ce code existe déjà dans la gamme.");
                    }
                }
            }
            if let Some(e) = error {
                ui.colored_label(RED, e);
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Annuler").clicked() {
                    result = Some(Err(()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let ok = ui
                        .add_enabled_ui(error.is_none(), |ui| {
                            theme::primary_button(ui, "  CRÉER  ", AMBER)
                        })
                        .inner;
                    let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ok.clicked() || (enter && error.is_none()) {
                        result = Some(Ok(()));
                    }
                });
            });
        });
        if modal.should_close() && result.is_none() {
            result = Some(Err(()));
        }
        match result {
            Some(Ok(())) => Some(Ok(self.apply(cat))),
            Some(Err(())) => Some(Err(())),
            None => None,
        }
    }

    fn apply(&mut self, cat: &mut Catalog) -> Created {
        match self {
            Dialog::NewBrand { name } => {
                let n = name.trim().to_string();
                cat.brands.push(Brand {
                    name: n.clone(),
                    materials: Vec::new(),
                });
                (n, String::new(), String::new(), None)
            }
            Dialog::NewMaterial { brand, material } => {
                let mut m = material.clone();
                m.name = m.name.trim().into();
                m.family = m.family.trim().to_uppercase();
                m.custom = true;
                let out = (brand.clone(), m.family.clone(), m.name.clone(), None);
                if let Some(b) = cat.brand_mut(brand) {
                    b.materials.push(m);
                }
                out
            }
            Dialog::NewColor {
                brand,
                material,
                color,
            } => {
                let mut c = color.clone();
                c.code = c.code.trim().into();
                c.custom = true;
                let mut family = String::new();
                if let Some(m) = cat
                    .brand_mut(brand)
                    .and_then(|b| b.materials.iter_mut().find(|m| &m.name == material))
                {
                    family = m.family.clone();
                    m.colors.push(c.clone());
                }
                (brand.clone(), family, material.clone(), Some(c.code))
            }
        }
    }
}

/// Fenêtre complète d'édition du catalogue.
#[derive(Default)]
pub struct CatalogEditor {
    pub open: bool,
    brand: usize,
    material: usize,
    filter: String,
}

pub enum EditorEvent {
    Changed,
    Save,
    Reload,
    OpenOther,
}

impl CatalogEditor {
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        cat: &mut Catalog,
        path: &str,
        dirty: bool,
    ) -> Option<EditorEvent> {
        let mut ev = None;
        let mut open = self.open;
        egui::Window::new(
            RichText::new("CATALOGUE DE FILAMENTS").font(egui::FontId::new(18.0, theme::antonio())),
        )
        .open(&mut open)
        .default_size([1080.0, 640.0])
        .min_size([820.0, 420.0])
        .resizable(true)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("📄 {path}")).small().color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if dirty {
                        "  ENREGISTRER *  "
                    } else {
                        "  ENREGISTRER  "
                    };
                    if theme::primary_button(ui, label, if dirty { AMBER } else { BLUE }).clicked()
                    {
                        ev = Some(EditorEvent::Save);
                    }
                    if ui
                        .button("⟳ Recharger")
                        .on_hover_text("Relire le fichier (après une mise à jour par script ou IA)")
                        .clicked()
                    {
                        ev = Some(EditorEvent::Reload);
                    }
                    if ui.button("📂 Autre catalogue…").clicked() {
                        ev = Some(EditorEvent::OpenOther);
                    }
                });
            });
            ui.label(
                RichText::new(format!(
                    "{} marques · {} couleurs",
                    cat.brands.len(),
                    cat.color_count()
                ))
                .small()
                .color(MUTED),
            );
            ui.separator();
            let h = ui.available_height();
            let changed = ui
                .horizontal_top(|ui| {
                    let mut changed = false;
                    // --- marques
                    ui.allocate_ui(egui::vec2(200.0, h), |ui| {
                        ui.vertical(|ui| {
                            theme::section(ui, "Marques", BLUE);
                            egui::ScrollArea::vertical()
                                .id_salt("brands")
                                .max_height(h - 80.0)
                                .show(ui, |ui| {
                                    for (i, b) in cat.brands.iter().enumerate() {
                                        if ui
                                            .selectable_label(
                                                self.brand == i,
                                                format!("{}  ({})", b.name, b.materials.len()),
                                            )
                                            .clicked()
                                        {
                                            self.brand = i;
                                            self.material = 0;
                                        }
                                    }
                                });
                            ui.horizontal(|ui| {
                                if ui.button("+ Marque").clicked() {
                                    cat.brands.push(Brand {
                                        name: format!("Marque {}", cat.brands.len() + 1),
                                        materials: vec![],
                                    });
                                    self.brand = cat.brands.len() - 1;
                                    changed = true;
                                }
                                if ui
                                    .add_enabled(
                                        !cat.brands.is_empty(),
                                        egui::Button::new(RichText::new("🗑").color(RED)),
                                    )
                                    .on_hover_text("Supprimer la marque et tout son contenu")
                                    .clicked()
                                {
                                    cat.brands.remove(self.brand.min(cat.brands.len() - 1));
                                    self.brand = 0;
                                    changed = true;
                                }
                            });
                            if let Some(b) = cat.brands.get_mut(self.brand) {
                                ui.label(RichText::new("Nom").small().color(MUTED));
                                changed |= ui.text_edit_singleline(&mut b.name).changed();
                            }
                        });
                    });
                    ui.separator();
                    // --- gammes
                    let Some(brand) = cat.brands.get_mut(self.brand) else {
                        return changed;
                    };
                    ui.allocate_ui(egui::vec2(330.0, h), |ui| {
                        ui.vertical(|ui| {
                            theme::section(ui, "Gammes", BLUE);
                            egui::ScrollArea::vertical()
                                .id_salt("mats")
                                .max_height((h * 0.45).max(120.0))
                                .show(ui, |ui| {
                                    for (i, m) in brand.materials.iter().enumerate() {
                                        let acc = theme::hex_color(style::accent_for(&m.family));
                                        ui.horizontal(|ui| {
                                            let (r, _) = ui.allocate_exact_size(
                                                egui::vec2(10.0, 10.0),
                                                egui::Sense::hover(),
                                            );
                                            ui.painter().circle_filled(r.center(), 5.0, acc);
                                            if ui
                                                .selectable_label(
                                                    self.material == i,
                                                    format!(
                                                        "{}  ·  {}  ({})",
                                                        m.family,
                                                        m.name,
                                                        m.colors.len()
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                self.material = i;
                                            }
                                        });
                                    }
                                });
                            ui.horizontal(|ui| {
                                if ui.button("+ Gamme").clicked() {
                                    brand.materials.push(Material::default());
                                    self.material = brand.materials.len() - 1;
                                    changed = true;
                                }
                                if ui
                                    .add_enabled(
                                        !brand.materials.is_empty(),
                                        egui::Button::new(RichText::new("🗑").color(RED)),
                                    )
                                    .on_hover_text("Supprimer la gamme et ses couleurs")
                                    .clicked()
                                {
                                    brand
                                        .materials
                                        .remove(self.material.min(brand.materials.len() - 1));
                                    self.material = 0;
                                    changed = true;
                                }
                            });
                            if let Some(m) = brand.materials.get_mut(self.material) {
                                ui.separator();
                                changed |=
                                    material_form(ui, m, ("edit", self.brand, self.material));
                                if let Some(n) = &m.notes {
                                    ui.label(RichText::new(format!("⚠ {n}")).small().color(AMBER));
                                }
                            }
                        });
                    });
                    ui.separator();
                    // --- couleurs
                    let Some(m) = brand.materials.get_mut(self.material) else {
                        return changed;
                    };
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            theme::section(ui, "Couleurs", BLUE);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.filter)
                                    .hint_text("🔍 filtrer")
                                    .desired_width(140.0),
                            );
                            if ui.button("+ Couleur").clicked() {
                                m.colors.push(ColorEntry::default());
                                self.filter.clear();
                                changed = true;
                            }
                        });
                        let acc = theme::hex_color(style::accent_for(&m.family));
                        let q = self.filter.to_lowercase();
                        let mut remove = None;
                        egui::ScrollArea::vertical()
                            .id_salt("cols")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui::Grid::new("colgrid")
                                    .striped(true)
                                    .num_columns(6)
                                    .spacing([8.0, 4.0])
                                    .show(ui, |ui| {
                                        for t in
                                            ["", "Code", "Nom (FR)", "Nom (EN)", "Couleur(s)", ""]
                                        {
                                            ui.label(RichText::new(t).small().color(MUTED));
                                        }
                                        ui.end_row();
                                        for (i, c) in m.colors.iter_mut().enumerate() {
                                            if !q.is_empty()
                                                && !c.code.to_lowercase().contains(&q)
                                                && !c.name.to_lowercase().contains(&q)
                                            {
                                                continue;
                                            }
                                            theme::swatch(ui, &c.hex, 8.0, acc);
                                            changed |= ui
                                                .add_sized(
                                                    [64.0, 22.0],
                                                    egui::TextEdit::singleline(&mut c.code),
                                                )
                                                .changed();
                                            changed |= ui
                                                .add_sized(
                                                    [150.0, 22.0],
                                                    egui::TextEdit::singleline(&mut c.name),
                                                )
                                                .changed();
                                            let mut en = c.name_en.clone().unwrap_or_default();
                                            if ui
                                                .add_sized(
                                                    [120.0, 22.0],
                                                    egui::TextEdit::singleline(&mut en),
                                                )
                                                .changed()
                                            {
                                                c.name_en = (!en.trim().is_empty()).then_some(en);
                                                changed = true;
                                            }
                                            changed |=
                                                ui.horizontal(|ui| hex_list(ui, &mut c.hex)).inner;
                                            if ui
                                                .small_button(RichText::new("🗑").color(RED))
                                                .clicked()
                                            {
                                                remove = Some(i);
                                            }
                                            ui.end_row();
                                        }
                                    });
                            });
                        if let Some(i) = remove {
                            m.colors.remove(i);
                            changed = true;
                        }
                    });
                    changed
                })
                .inner;
            if changed && ev.is_none() {
                ev = Some(EditorEvent::Changed);
            }
        });
        self.open = open;
        ev
    }
}
