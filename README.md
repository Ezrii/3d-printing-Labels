# 3d-printing-Labels — Filament Labels

Générateur d'étiquettes pour bobines de filament d'impression 3D, en Rust.
Les étiquettes (90 × 30 mm, style console de bord) se composent sur des planches A4,
s'impriment à taille réelle sur papier autocollant, puis se découpent à la Brother Scan&Cut.

![Capture de l'application](docs/capture.png)

## Fonctionnalités

- **Sélection guidée** : marque → matériau (PLA, PETG, ABS…) → gamme → couleur, avec recherche
  par code ou nom. Tout le catalogue Bambu Lab est inclus (48 gammes, 342 couleurs).
- **Aperçu en direct** : les étiquettes apparaissent sur les planches A4 au fur et à mesure.
  Cliquez une étiquette dans l'aperçu pour la sélectionner.
- **Ajouter, modifier, dupliquer, réordonner, supprimer** une étiquette. Chaque valeur imprimée est
  modifiable (code, titre, couleur(s) de la pastille, diamètre, températures, séchage, accent).
- **Plusieurs pages** : 16 étiquettes par planche, pages ajoutées automatiquement ;
  option « feuille entamée » pour réutiliser une planche déjà commencée.
- **Impression à la bonne taille** : PDF A4 vectoriel à l'échelle 1:1 (texte vectorisé, police intégrée).
- **Scan&Cut** : entourage sombre réglable (repère de scan), calque de découpe rouge 0,1 mm,
  export SVG par page (impression + découpe seule).
- **Filaments d'autres marques** : bouton `+` à côté de Marque / Gamme / Couleur, ou fenêtre
  **Catalogue** pour tout éditer. Tout est enregistré dans le fichier JSON de référence.
- **Catalogue séparé** (`catalog/filaments.json`), modifiable par script ou par une IA
  (voir [docs/CATALOGUE.md](docs/CATALOGUE.md)), rechargeable à chaud.
- **Projets** enregistrables (`.json`) ; `filament-labels.exe projet.json` ouvre un projet.

Raccourcis : `Ctrl+S` enregistrer · `Ctrl+P` imprimer · `Suppr` supprimer l'étiquette sélectionnée.

## Imprimer

1. **Imprimer** ouvre le PDF dans la visionneuse du système.
2. Dans la boîte d'impression : **Taille réelle / 100 %**, jamais « Ajuster à la page ».
3. Papier autocollant A4, puis découpe à la Scan&Cut :
   - *Découpe directe* : scannez la planche imprimée, l'entourage sombre sert de repère ;
   - ou CanvasWorkspace : importez le `page-N.svg` (calques IMPRESSION + DECOUPE) ou `page-N-decoupe.svg`.

## Charte graphique

Identique à la Skill « etiquettes-filament » et au Design System « Étiquettes filament » :
étiquette 90 × 30 mm, coins de 6 mm, fond `#EDEFF2`, texte `#1B1F2A`, police Antonio (OFL),
accent par matière (PLA `#2B3A8F`, PETG `#B8352E`, ABS `#A04F0E`, ASA `#8E5A00`, TPU `#6B3FA0`,
PA `#14706F`, PC `#1F6E43`, PVA/Support `#5F646E`), pastille de la couleur réelle du filament.
Valeurs dans `crates/label-core/src/style.rs`.

## Compiler

Prérequis : [Rust](https://rustup.rs) stable.

```bash
# Windows x86_64 (sur Windows)
cargo build --release -p label-app
# → target/release/filament-labels.exe

# Windows x86_64 depuis Linux (MinGW)
rustup target add x86_64-pc-windows-gnu
sudo apt install gcc-mingw-w64-x86-64
cargo build --release -p label-app --target x86_64-pc-windows-gnu

# Linux (dépendances : libgtk-3-dev, libxkbcommon-dev)
cargo build --release -p label-app

cargo test --workspace
```

La CI GitHub (`.github/workflows/build.yml`) produit l'exécutable Windows en artefact.

Distribution : copiez `filament-labels.exe` avec le dossier `catalog/` à côté
(sinon le catalogue intégré est recréé au premier lancement).

## Architecture

```
crates/
  label-core/            bibliothèque, sans interface graphique
    catalog.rs           catalogue JSON (marques → gammes → couleurs)
    label.rs             données imprimées sur une étiquette
    style.rs             charte : dimensions, couleurs, accents
    font.rs              texte → tracés vectoriels (Antonio embarquée)
    render.rs            SVG d'une étiquette et d'une page
    layout.rs            planches A4 (2 × 8), pagination
    export.rs            PDF multi-pages 1:1, rendu bitmap
    project.rs           projet = liste d'étiquettes + options
    examples/demo_sheet.rs
  label-app/             interface (egui / eframe)
    app.rs               état et assemblage des panneaux
    actions.rs           fichiers : projets, exports, impression
    paths.rs             emplacement du catalogue
    ui/                  un module par panneau : picker, list, editor, preview, catalog_editor, theme
catalog/filaments.json   catalogue de référence
tools/update_bambu_catalog.py   mise à jour Bambu Lab depuis les sources officielles
docs/CATALOGUE.md        format du catalogue, procédure de mise à jour par IA
```

Ajouter une fonctionnalité :
- nouveau format d'étiquette ou d'export → `label-core` (testable sans interface) ;
- nouveau panneau → un module dans `label-app/src/ui/`, appelé depuis `app.rs`.

## Licences

Code : voir [LICENSE](LICENSE). Police Antonio : SIL Open Font License 1.1
(`crates/label-core/assets/fonts/OFL.txt`). Données Bambu Lab : issues de Bambu Studio (AGPL-3.0)
et du wiki Bambu Lab.
