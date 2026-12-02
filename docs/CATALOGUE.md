# Catalogue de filaments — format et mise à jour

Le catalogue est un fichier JSON **séparé du programme** : `catalog/filaments.json`.

- Au premier lancement, l'application crée ce fichier à côté de `filament-labels.exe`
  (dossier `catalog/`). Si ce dossier n'est pas inscriptible, elle utilise
  `%APPDATA%\filament-labels\filaments.json`.
- La variable d'environnement `FILAMENT_LABELS_CATALOG` permet d'imposer un autre chemin.
- Dans l'application : **Catalogue → ⟳ Recharger** relit le fichier après une modification
  externe (script, IA, éditeur de texte).
- Chaque enregistrement depuis l'application garde une copie `filaments.json.bak`.

## Structure

```json
{
  "schema_version": 1,
  "updated": "2026-12-02",
  "brands": [
    {
      "name": "Bambu Lab",
      "materials": [
        {
          "name": "PLA Basic",
          "family": "PLA",
          "diameter": 1.75,
          "tolerance": 0.03,
          "nozzle_temp": { "min": 190, "max": 240 },
          "drying": { "temp": "50", "hours": "8" },
          "bambu_id": "GFA00",
          "notes": "texte libre affiché en avertissement (facultatif)",
          "colors": [
            { "code": "10100", "name": "Blanc de jade", "name_en": "Jade White", "hex": ["#FFFFFF"], "finish": "uni" },
            { "code": "10902", "name": "Océan à prairie", "hex": ["#307FE2", "#54FF9B"], "finish": "dégradé" }
          ]
        }
      ]
    }
  ]
}
```

| Champ | Obligatoire | Rôle |
| --- | --- | --- |
| `brands[].name` | oui | Marque (menu « Marque »). Unique. |
| `materials[].name` | oui | Gamme, imprimée en titre de l'étiquette. Unique dans la marque. |
| `materials[].family` | oui | Matériau (menu « Matériau ») : `PLA`, `PLA+`, `PLA-CF`, `PETG`, `PETG-CF`, `PET-CF`, `ABS`, `ASA`, `TPU`, `PA`, `PA-CF`, `PAHT`, `PPA-CF`, `PPS-CF`, `PC`, `PVA`, `SUPPORT`… Choisit la couleur d'accent ; une famille inconnue prend l'accent gris. |
| `diameter`, `tolerance` | non | mm, défaut 1.75 et 0.03. |
| `nozzle_temp` | non | `{min, max}` en °C. Absent = « — » sur l'étiquette. |
| `drying` | non | `{temp, hours}` en **texte** pour accepter les plages : `"60–70"`, `"8–12"`. |
| `custom` | non | `true` = entrée créée à la main : conservée par `tools/update_bambu_catalog.py`. L'application le met automatiquement sur ce que vous créez. |
| `colors[].code` | oui | Code fabricant (gros chiffres). Unique dans la gamme. Texte libre pour les autres marques (ex. `SL-04`). |
| `colors[].name` | oui | Nom affiché (français de préférence). |
| `colors[].name_en` | non | Nom anglais (recherche). |
| `colors[].hex` | oui | Liste de couleurs `#RRGGBB` ; plusieurs = pastille en parts (dégradé / multicolore). |
| `colors[].finish` | non | `uni`, `dégradé`, `multicolore`, `mat`, `soie`… |

Les champs inconnus sont ignorés à la lecture (mais perdus à l'enregistrement depuis l'application).

## Mise à jour automatique de Bambu Lab

```bash
python3 tools/update_bambu_catalog.py            # télécharge la table officielle de Bambu Studio
python3 tools/update_bambu_catalog.py --src fichier.json   # depuis un fichier local
```

Le script remplace la marque « Bambu Lab » par la table officielle
(`BambuStudio/resources/profiles/BBL/filament/filaments_color_codes.json`) et garde :
les autres marques, et les gammes / couleurs marquées `"custom": true`.
Températures buse : profils Bambu Studio ; séchage : wiki Bambu Lab (étuve).

## Mise à jour par une IA

Donnez à l'IA ce fichier (`docs/CATALOGUE.md`) et `catalog/filaments.json`, avec une consigne du type :

> Mets à jour `catalog/filaments.json` en respectant `docs/CATALOGUE.md` :
> ajoute la marque Sunlu avec ses gammes PLA+ 2.0 et PETG (codes, noms FR, couleurs hex,
> températures buse et séchage indiquées par le fabricant). Ne modifie pas les autres marques,
> mets `"custom": true` sur ce que tu ajoutes, garde `schema_version` à 1, mets `updated`
> à la date du jour, et vérifie que le JSON est valide.

Règles à rappeler à l'IA :

1. Ne jamais inventer un code ou une couleur : laisser la couleur absente plutôt que deviner,
   ou le signaler dans `notes`.
2. Une valeur incertaine (température, séchage) va dans `notes`.
3. Conserver tout ce qui porte `"custom": true`.
4. Valider le résultat : `python3 -m json.tool catalog/filaments.json > /dev/null`.

Puis, dans l'application : **Catalogue → ⟳ Recharger**.
