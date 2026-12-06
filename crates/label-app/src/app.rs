//! Application : état global et assemblage des panneaux.

use crate::actions;
use crate::ui::catalog_editor::{CatalogEditor, Dialog, EditorEvent};
use crate::ui::picker::{PickerEvent, PickerState};
use crate::ui::preview::PreviewState;
use crate::ui::{editor, list, theme};
use crate::update::{self, UpdateResult, Version};
use egui::{RichText, Ui};
use label_core::catalog::{ColorEntry, Material};
use label_core::{Catalog, LabelData, Project};
use std::path::PathBuf;

const STORAGE_KEY: &str = "filament-labels";

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Persisted {
    catalog_path: Option<PathBuf>,
}

pub struct FilamentLabelsApp {
    catalog: Catalog,
    catalog_path: PathBuf,
    catalog_dirty: bool,
    project: Project,
    project_path: Option<PathBuf>,
    project_dirty: bool,
    /// Incrémenté à chaque modification du rendu.
    rev: u64,
    selected: Option<u64>,
    picker: PickerState,
    preview: PreviewState,
    cat_editor: CatalogEditor,
    dialog: Option<Dialog>,
    status: Option<(String, bool, f64)>,
    show_help: bool,
    /// Vérification de version en cours (résultat attendu par le canal).
    update_rx: Option<std::sync::mpsc::Receiver<UpdateResult>>,
    /// L'utilisateur a demandé la vérification : on affiche aussi les cas « à jour » et « erreur ».
    update_manual: bool,
    /// Version plus récente publiée sur GitHub, si elle existe.
    update_available: Option<Version>,
    /// Dernier résultat de vérification, affiché dans « À propos ».
    update_last: Option<UpdateResult>,
    show_about: bool,
}

impl FilamentLabelsApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        let persisted: Persisted = cc
            .storage
            .and_then(|s| eframe::get_value(s, STORAGE_KEY))
            .unwrap_or_default();
        let catalog_path = persisted
            .catalog_path
            .filter(|p| p.exists())
            .unwrap_or_else(crate::paths::default_catalog_path);
        let (catalog, status) = match Catalog::load_or_init(&catalog_path) {
            Ok(c) => (c, None),
            Err(e) => (
                Catalog::embedded(),
                Some((
                    format!("Catalogue illisible ({e:#}) : catalogue intégré utilisé"),
                    true,
                    0.0,
                )),
            ),
        };
        // `filament-labels projet.json` : ouvre directement un projet.
        let arg_project = std::env::args_os().nth(1).map(PathBuf::from);
        let project = arg_project.as_deref().and_then(|p| Project::load(p).ok());
        let project_path = project.as_ref().and(arg_project);
        // Vérification silencieuse au démarrage.
        let update_rx = Some(update::spawn_check(cc.egui_ctx.clone()));
        Self {
            catalog,
            catalog_path,
            catalog_dirty: false,
            project: project.unwrap_or_default(),
            project_path,
            project_dirty: false,
            rev: 1,
            selected: None,
            picker: PickerState::default(),
            preview: PreviewState::default(),
            cat_editor: CatalogEditor::default(),
            dialog: None,
            status,
            show_help: false,
            update_rx,
            update_manual: false,
            update_available: None,
            update_last: None,
            show_about: false,
        }
    }

    /// Lance une vérification de version (sans doublon).
    fn start_update_check(&mut self, ctx: &egui::Context, manual: bool) {
        if self.update_rx.is_some() {
            return;
        }
        self.update_rx = Some(update::spawn_check(ctx.clone()));
        self.update_manual = manual;
        if manual {
            self.info(ctx, "Recherche de mises à jour…");
        }
    }

    fn on_update_result(&mut self, ctx: &egui::Context, res: UpdateResult) {
        let current = Version::current();
        self.update_last = Some(res.clone());
        match res {
            UpdateResult::UpToDate => {
                if self.update_manual {
                    self.info(ctx, format!("Version à jour ({current})"));
                }
            }
            UpdateResult::Available(v) => {
                self.update_available = Some(v);
                if self.update_manual {
                    self.info(
                        ctx,
                        format!("Nouvelle version disponible : {v} (vous avez {current})"),
                    );
                }
            }
            UpdateResult::Failed(e) => {
                if self.update_manual {
                    self.error(ctx, format!("Vérification impossible : {e}"));
                }
            }
        }
    }

    fn touch(&mut self) {
        self.rev += 1;
        self.project_dirty = true;
    }

    fn info(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        self.status = Some((msg.into(), false, ctx.input(|i| i.time)));
    }

    fn error(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        self.status = Some((msg.into(), true, ctx.input(|i| i.time)));
    }

    fn save_catalog(&mut self, ctx: &egui::Context) {
        match self.catalog.save(&self.catalog_path) {
            Ok(()) => {
                self.catalog_dirty = false;
                self.info(
                    ctx,
                    format!("Catalogue enregistré : {}", self.catalog_path.display()),
                );
            }
            Err(e) => self.error(
                ctx,
                format!("Enregistrement du catalogue impossible : {e:#}"),
            ),
        }
    }

    fn load_catalog(&mut self, ctx: &egui::Context, path: PathBuf) {
        match Catalog::load(&path) {
            Ok(c) => {
                self.catalog = c;
                self.catalog_path = path;
                self.catalog_dirty = false;
                self.info(
                    ctx,
                    format!("Catalogue chargé : {} couleurs", self.catalog.color_count()),
                );
            }
            Err(e) => self.error(ctx, format!("{e:#}")),
        }
    }

    // ----- actions projet -----

    fn new_project(&mut self) {
        self.project = Project::default();
        self.project_path = None;
        self.project_dirty = false;
        self.selected = None;
        self.rev += 1;
    }

    fn open_project(&mut self, ctx: &egui::Context) {
        let Some(path) = actions::pick_project_to_open() else {
            return;
        };
        match Project::load(&path) {
            Ok(p) => {
                self.project = p;
                self.project_path = Some(path);
                self.project_dirty = false;
                self.selected = None;
                self.rev += 1;
                self.info(ctx, "Projet ouvert");
            }
            Err(e) => self.error(ctx, format!("{e:#}")),
        }
    }

    fn save_project(&mut self, ctx: &egui::Context, save_as: bool) {
        let path = match (&self.project_path, save_as) {
            (Some(p), false) => p.clone(),
            _ => match actions::pick_project_to_save(self.project_path.as_deref()) {
                Some(p) => p,
                None => return,
            },
        };
        match self.project.save(&path) {
            Ok(()) => {
                self.project_path = Some(path);
                self.project_dirty = false;
                self.info(ctx, "Projet enregistré");
            }
            Err(e) => self.error(ctx, format!("{e:#}")),
        }
    }

    fn print(&mut self, ctx: &egui::Context) {
        match actions::print(&self.project) {
            Ok(_) => self.info(
                ctx,
                "PDF ouvert : imprimez en « Taille réelle » / 100 %, sans « Ajuster à la page ».",
            ),
            Err(e) => self.error(ctx, format!("Impression : {e:#}")),
        }
    }

    // ----- panneaux -----

    fn toolbar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 30.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 3.0, theme::AMBER);
            ui.label(
                RichText::new("FILAMENT LABELS")
                    .font(egui::FontId::new(26.0, theme::antonio()))
                    .color(theme::TEXT),
            );
            ui.add_space(16.0);
            if ui.button("🗋 Nouveau").clicked() {
                self.new_project();
            }
            if ui.button("📂 Ouvrir…").clicked() {
                self.open_project(&ctx);
            }
            if ui
                .button(if self.project_dirty {
                    "💾 Enregistrer *"
                } else {
                    "💾 Enregistrer"
                })
                .on_hover_text("Ctrl+S")
                .clicked()
            {
                self.save_project(&ctx, false);
            }
            if ui.button("Enregistrer sous…").clicked() {
                self.save_project(&ctx, true);
            }
            ui.separator();
            let has = !self.project.items.is_empty();
            if ui
                .add_enabled_ui(has, |ui| {
                    theme::primary_button(ui, "  IMPRIMER  ", theme::AMBER)
                })
                .inner
                .on_hover_text("Ctrl+P · ouvre le PDF à imprimer en taille réelle")
                .clicked()
            {
                self.print(&ctx);
            }
            if ui
                .add_enabled(has, egui::Button::new("PDF…"))
                .on_hover_text("Exporter toutes les planches en PDF A4")
                .clicked()
            {
                match actions::export_pdf(&self.project) {
                    Ok(Some(p)) => self.info(&ctx, format!("PDF exporté : {}", p.display())),
                    Ok(None) => {}
                    Err(e) => self.error(&ctx, format!("{e:#}")),
                }
            }
            if ui
                .add_enabled(has, egui::Button::new("SVG Scan&Cut…"))
                .on_hover_text("Une paire de SVG par page : impression + découpe seule")
                .clicked()
            {
                match actions::export_svg(&self.project) {
                    Ok(Some((d, n))) => self.info(
                        &ctx,
                        format!("{n} page(s) exportée(s) dans {}", d.display()),
                    ),
                    Ok(None) => {}
                    Err(e) => self.error(&ctx, format!("{e:#}")),
                }
            }
            ui.separator();
            if ui.button("📚 Catalogue").clicked() {
                self.cat_editor.open = !self.cat_editor.open;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("?").on_hover_text("Aide").clicked() {
                    self.show_help = true;
                }
                if let Some(v) = self.update_available {
                    ui.hyperlink_to(
                        RichText::new(format!("Version {v} disponible")).color(theme::AMBER),
                        update::RELEASES_URL,
                    );
                }
                let pages = self.project.layout().len();
                ui.label(
                    RichText::new(format!(
                        "{} ÉTIQUETTE(S) · {} PAGE(S)",
                        self.project.total_labels(),
                        pages
                    ))
                    .font(egui::FontId::new(16.0, theme::antonio()))
                    .color(theme::MUTED),
                );
            });
        });
    }

    fn left_panel(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                theme::card(ui, |ui| {
                    theme::section(ui, "Ajouter une étiquette", theme::AMBER);
                    if let Some(ev) = self.picker.show(ui, &self.catalog) {
                        match ev {
                            PickerEvent::Add(data, copies) => {
                                let label =
                                    format!("{} {} ajouté ({copies}×)", data.code, data.color_name);
                                self.selected = Some(self.project.add(data, copies));
                                self.touch();
                                self.info(&ctx, label);
                            }
                            PickerEvent::AddBlank => {
                                self.selected = Some(self.project.add(LabelData::default(), 1));
                                self.touch();
                            }
                            PickerEvent::NewBrand => {
                                self.dialog = Some(Dialog::NewBrand {
                                    name: String::new(),
                                })
                            }
                            PickerEvent::NewMaterial { brand, family } => {
                                let mut m = Material::default();
                                if !family.is_empty() {
                                    m.family = family;
                                }
                                self.dialog = Some(Dialog::NewMaterial { brand, material: m });
                            }
                            PickerEvent::NewColor { brand, material } => {
                                self.dialog = Some(Dialog::NewColor {
                                    brand,
                                    material,
                                    color: ColorEntry {
                                        code: String::new(),
                                        ..Default::default()
                                    },
                                })
                            }
                        }
                    }
                });
                if let Some(id) = self.selected {
                    if let Some(item) = self.project.get_mut(id) {
                        ui.add_space(8.0);
                        let accent = theme::hex_color(&item.data.accent());
                        let changed = theme::card(ui, |ui| {
                            theme::section(ui, "Modifier l'étiquette", accent);
                            editor::show(ui, item)
                        });
                        if changed {
                            self.touch();
                        }
                    }
                }
                ui.add_space(8.0);
                theme::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        theme::section(ui, "Étiquettes de la planche", theme::BLUE);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !self.project.items.is_empty()
                                && ui.small_button("Tout effacer").clicked()
                            {
                                self.project.items.clear();
                                self.selected = None;
                                self.touch();
                            }
                        });
                    });
                    if let Some(a) = list::show(ui, &mut self.project, &mut self.selected) {
                        match a {
                            list::ListAction::Remove(id) => {
                                self.project.remove(id);
                                if self.selected == Some(id) {
                                    self.selected = None;
                                }
                            }
                            list::ListAction::Duplicate(id) => {
                                self.selected = self.project.duplicate(id)
                            }
                            list::ListAction::Move(id, d) => {
                                if let Some(i) = self.project.items.iter().position(|x| x.id == id)
                                {
                                    let j = (i as isize + d)
                                        .clamp(0, self.project.items.len() as isize - 1)
                                        as usize;
                                    self.project.items.swap(i, j);
                                }
                            }
                            list::ListAction::Changed => {}
                        }
                        self.touch();
                    }
                });
            });
    }

    fn preview_panel(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            theme::section(ui, "Aperçu des planches A4", theme::BLUE);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(
                    egui::Slider::new(&mut self.preview.zoom, 0.3..=2.5)
                        .show_value(false)
                        .text("Zoom"),
                );
            });
        });
        ui.horizontal_wrapped(|ui| {
            let o = &mut self.project.options;
            let mut ch = false;
            ch |= ui.checkbox(&mut o.background, "Fond argent").changed();
            ui.label(RichText::new("Entourage").color(theme::MUTED));
            ch |= ui
                .add(
                    egui::Slider::new(&mut o.border, 0.0..=2.0)
                        .step_by(0.1)
                        .suffix(" mm"),
                )
                .changed();
            ch |= ui
                .checkbox(&mut o.cut_layer, "Tracé de découpe")
                .on_hover_text("Contour rouge 0,1 mm (calque DECOUPE)")
                .changed();
            ui.label(RichText::new("Feuille entamée").color(theme::MUTED))
                .on_hover_text("Nombre d'emplacements déjà utilisés sur la première feuille");
            ch |= ui
                .add(egui::DragValue::new(&mut self.project.skip_slots).range(0..=15))
                .changed();
            if ch {
                self.touch();
            }
        });
        ui.separator();
        if let Some(id) = self
            .preview
            .show(ui, &self.project, self.rev, self.selected)
        {
            self.selected = Some(id);
        }
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        let now = ui.ctx().input(|i| i.time);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Catalogue : {} · {} couleurs",
                    self.catalog_path.display(),
                    self.catalog.color_count()
                ))
                .small()
                .color(theme::MUTED),
            );
            if let Some((msg, err, t)) = &self.status {
                if *err || now - t < 8.0 {
                    ui.separator();
                    ui.label(RichText::new(msg).small().color(if *err {
                        theme::RED
                    } else {
                        theme::AMBER
                    }));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("v{}", Version::current()))
                        .small()
                        .color(theme::MUTED),
                );
                if ui.small_button("À propos").clicked() {
                    self.show_about = true;
                }
            });
        });
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_about;
        let checking = self.update_rx.is_some();
        egui::Window::new("À propos")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(440.0)
            .show(ctx, |ui| {
                ui.heading("Filament Labels");
                ui.label(format!("Version {}", Version::current()));
                ui.label(
                    "Générateur d'étiquettes de filament pour bobines Bambu Lab et autres marques.",
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Licence du code : Apache License 2.0 (fichier LICENSE).")
                        .small(),
                );
                ui.label(RichText::new("Police Antonio : SIL Open Font License 1.1.").small());
                ui.label(
                    RichText::new("Données Bambu Lab : Bambu Studio (AGPL-3.0) et wiki Bambu Lab.")
                        .small(),
                );
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!checking, egui::Button::new("Vérifier les mises à jour"))
                        .clicked()
                    {
                        self.start_update_check(ctx, true);
                    }
                    if checking {
                        ui.spinner();
                        ui.label(
                            RichText::new("Recherche en cours…")
                                .small()
                                .color(theme::MUTED),
                        );
                    }
                });
                match &self.update_last {
                    Some(UpdateResult::UpToDate) => {
                        ui.label("Vous avez la dernière version.");
                    }
                    Some(UpdateResult::Available(v)) => {
                        ui.hyperlink_to(
                            RichText::new(format!("Version {v} disponible : la télécharger"))
                                .color(theme::AMBER),
                            update::RELEASES_URL,
                        );
                    }
                    Some(UpdateResult::Failed(e)) => {
                        ui.label(
                            RichText::new(format!("Vérification impossible : {e}"))
                                .color(theme::RED),
                        );
                    }
                    None => {}
                }
            });
        self.show_about = open;
    }

    fn help_window(&mut self, ctx: &egui::Context) {
        egui::Window::new("AIDE").open(&mut self.show_help).collapsible(false).default_width(520.0).show(ctx, |ui| {
            ui.label("1. Choisissez la marque, le matériau, la gamme puis la couleur, et cliquez « Ajouter à la planche » (ou double-cliquez la couleur).");
            ui.label("2. Les étiquettes se placent sur des planches A4 de 16 (90 × 30 mm). Cliquez une étiquette dans l'aperçu ou la liste pour la modifier.");
            ui.label("3. « Imprimer » ouvre le PDF : imprimez en taille réelle (100 %) sur papier autocollant A4.");
            ui.label("4. Scan&Cut : l'entourage sombre sert de repère au scan ; l'export SVG fournit aussi un fichier de découpe seule.");
            ui.label("5. Filament non Bambu Lab : + à côté de Marque, puis + Gamme et + Couleur. Tout est enregistré dans le catalogue JSON.");
            ui.separator();
            ui.label(RichText::new("Raccourcis : Ctrl+S enregistrer · Ctrl+P imprimer · Suppr supprimer l'étiquette sélectionnée").small().color(theme::MUTED));
        });
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let (save, print, del) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::S),
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::P),
                i.key_pressed(egui::Key::Delete),
            )
        });
        if save {
            self.save_project(ctx, false);
        }
        if print && !self.project.items.is_empty() {
            self.print(ctx);
        }
        if del && !ctx.egui_wants_keyboard_input() {
            if let Some(id) = self.selected.take() {
                self.project.remove(id);
                self.touch();
            }
        }
    }
}

impl eframe::App for FilamentLabelsApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.shortcuts(&ctx);
        let received = self.update_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(res) = received {
            self.update_rx = None;
            self.on_update_result(&ctx, res);
        }

        egui::Panel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(10, 8)),
            )
            .show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(10, 4)),
            )
            .show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("left")
            .resizable(true)
            .default_size(440.0)
            .size_range(360.0..=700.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ui, |ui| self.left_panel(ui));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ui, |ui| self.preview_panel(ui));

        // fenêtres
        let path = self.catalog_path.display().to_string();
        if let Some(ev) = self
            .cat_editor
            .show(&ctx, &mut self.catalog, &path, self.catalog_dirty)
        {
            match ev {
                EditorEvent::Changed => self.catalog_dirty = true,
                EditorEvent::Save => self.save_catalog(&ctx),
                EditorEvent::Reload => self.load_catalog(&ctx, self.catalog_path.clone()),
                EditorEvent::OpenOther => {
                    if let Some(p) = actions::pick_catalog() {
                        self.load_catalog(&ctx, p);
                    }
                }
            }
        }
        if let Some(mut d) = self.dialog.take() {
            match d.show(&ctx, &mut self.catalog) {
                None => self.dialog = Some(d),
                Some(Err(())) => {}
                Some(Ok((brand, family, material, color))) => {
                    self.picker
                        .select(&brand, &family, &material, color.as_deref());
                    self.save_catalog(&ctx);
                }
            }
        }
        if self.show_help {
            self.help_window(&ctx);
        }
        if self.show_about {
            self.about_window(&ctx);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(
            storage,
            STORAGE_KEY,
            &Persisted {
                catalog_path: Some(self.catalog_path.clone()),
            },
        );
    }
}
