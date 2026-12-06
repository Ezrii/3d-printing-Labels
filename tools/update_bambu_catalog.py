#!/usr/bin/env python3
"""Met à jour la marque "Bambu Lab" du catalogue (catalog/filaments.json) depuis les sources officielles.

- Codes, noms de couleur (FR/EN) et couleurs hex : table officielle de Bambu Studio
  (resources/profiles/BBL/filament/filaments_color_codes.json).
- Températures buse : profils Bambu Studio "Bambu <gamme> @base" (tables ci-dessous).
- Séchage : wiki Bambu Lab, tableau "Filament Drying Recommendations" (étuve).

Les autres marques du fichier ne sont pas touchées. Dans la marque Bambu Lab, les couleurs
marquées "custom": true et les gammes marquées "custom": true sont conservées.

Usage : python3 tools/update_bambu_catalog.py [--catalog catalog/filaments.json] [--src fichier.json]
"""
import argparse, datetime, json, os, shutil, urllib.request

SRC_URL = ("https://raw.githubusercontent.com/bambulab/BambuStudio/master/"
           "resources/profiles/BBL/filament/filaments_color_codes.json")
BRAND = "Bambu Lab"

# Traduction française des noms de couleur qui n'en ont pas dans la source officielle
# (la source ne fournit que l'anglais pour ces couleurs). Clé = nom anglais exact.
# Les noms propres ou ambigus non traduits restent en anglais et sont signalés à l'exécution.
FR_NAMES = {
    "Absolute Black": "Noir absolu", "Apricot": "Abricot", "Aurora Purple": "Violet aurore",
    "Avocado Green": "Vert avocat", "Baby Blue": "Bleu bébé", "Beige": "Beige", "Black": "Noir",
    "Blaze": "Brasier", "Blue": "Bleu", "Bright Green": "Vert vif", "Bronze": "Bronze",
    "Caramel": "Caramel", "Champagne": "Champagne", "Cherry Pink": "Rose cerise",
    "Cobalt Blue Metallic": "Bleu cobalt métallisé", "Cocoa Brown": "Brun cacao",
    "Copper Brown Metallic": "Brun cuivre métallisé", "Crystal Blue": "Bleu cristal", "Cyan": "Cyan",
    "Dark Beige": "Beige foncé", "Dark Blue": "Bleu foncé", "Dark Brown": "Brun foncé",
    "Dark Gray": "Gris foncé", "Dark Green": "Vert foncé", "Dark Ivory": "Ivoire foncé",
    "Dawn Radiance": "Aube radieuse", "Frozen": "Givré", "Grape Jelly": "Gelée de raisin",
    "Grass Green": "Vert herbe", "Gray": "Gris", "Green": "Vert", "Hot Pink": "Rose vif",
    "Ice Blue": "Bleu glacé", "Iridium Gold Metallic": "Or iridium métallisé",
    "Iron Gray Metallic": "Gris fer métallisé", "Lavender": "Lavande", "Lemon Yellow": "Jaune citron",
    "Light Cyan": "Cyan clair", "Light Jade": "Jade clair", "Lime": "Citron vert",
    "Lime Green": "Vert citron", "Magenta": "Magenta", "Mandarin Orange": "Orange mandarine",
    "Matte Beige": "Beige mat", "Mellow Yellow": "Jaune doux", "Milky Pink": "Rose laiteux",
    "Misty Blue": "Bleu brumeux", "Mystic Magenta": "Magenta mystique", "Nature": "Naturel",
    "Navy Blue": "Bleu marine", "Neon Orange": "Orange fluo", "Olive": "Olive", "Orange": "Orange",
    "Oxide Green Metallic": "Vert oxyde métallisé", "Phantom Blue": "Bleu fantôme",
    "Pine Green": "Vert pin", "Pink": "Rose", "Pure White": "Blanc pur", "Purple": "Violet",
    "Quicksilver": "Vif-argent", "Red": "Rouge", "Reflex Blue": "Bleu réflex",
    "Rose Beige": "Beige rosé", "Rose Beige/Flesh": "Beige rosé / chair", "Silver": "Argenté",
    "Sunflower Yellow": "Jaune tournesol", "Teal": "Sarcelle", "Transparent": "Transparent",
    "Turquoise": "Turquoise", "Violet": "Violet", "White": "Blanc", "Yellow": "Jaune",
}

# ligne produit -> (famille pour l'accent, buse min, buse max)  [profils BambuStudio]
LINES = {
    "PLA Basic": ("PLA", 190, 240), "PLA Matte": ("PLA", 190, 240), "PLA Lite": ("PLA", 190, 240),
    "PLA Pure": ("PLA", 190, 220), "PLA Silk": ("PLA", 190, 240), "PLA Silk+": ("PLA", 190, 240),
    "PLA Tough": ("PLA", 190, 240), "PLA Tough+": ("PLA", 220, 250), "PLA Translucent": ("PLA", 190, 240),
    "PLA Sparkle": ("PLA", 190, 240), "PLA Metal": ("PLA", 190, 240), "PLA Marble": ("PLA", 190, 240),
    "PLA Galaxy": ("PLA", 190, 240), "PLA Glow": ("PLA", 190, 240), "PLA Wood": ("PLA", 190, 240),
    "PLA Dynamic": ("PLA", 190, 240), "PLA Palette": ("PLA", 190, 240), "PLA Aero": ("PLA", 210, 260),
    "PLA-CF": ("PLA-CF", 210, 250),
    "PETG Basic": ("PETG", 230, 270), "PETG HF": ("PETG", 230, 270), "PETG Matte": ("PETG", 230, 270),
    "PETG Translucent": ("PETG", 230, 270), "PETG-CF": ("PETG-CF", 240, 270), "PET-CF": ("PET-CF", 260, 290),
    "ABS": ("ABS", 240, 280), "ABS-GF": ("ABS", 240, 280),
    "ASA": ("ASA", 240, 280), "ASA Aero": ("ASA", 240, 280), "ASA-CF": ("ASA", 250, 280),
    "PC": ("PC", 260, 290), "PC FR": ("PC", 260, 290),
    "PA6-CF": ("PA-CF", 260, 300), "PA6-GF": ("PA", 260, 300), "PAHT-CF": ("PAHT", 260, 300),
    "PPA-CF": ("PPA-CF", 280, 320), "PPS-CF": ("PPS-CF", 310, 340),
    "TPU 85A": ("TPU", 200, 240), "TPU 90A": ("TPU", 200, 240), "TPU 95A": ("TPU", 200, 250),
    "TPU 95A HF": ("TPU", 200, 250), "TPU for AMS": ("TPU", 220, 240), "TPU 75A (2.85mm)": ("TPU", None, None),
    "PVA": ("PVA", 210, 250), "Support for PLA": ("SUPPORT", 190, 240),
    "Support for PLA/PETG": ("SUPPORT", 190, 240), "Support for ABS": ("SUPPORT", 240, 270),
    "Support for PA/PET": ("SUPPORT", None, None),
}

# séchage en étuve (°C, h) — wiki Bambu Lab ; None = ligne absente du tableau, déduite par analogie
DRY = {
    "PLA Basic": ("50", "8"), "PLA Matte": ("50", "8"), "PLA Silk": ("50", "8"), "PLA Silk+": ("50", "8"),
    "PLA-CF": ("50–60", "8"), "PLA Wood": ("55–65", "8"), "PLA Aero": ("55", "8"),
    "Support for PLA": ("50–60", "8"), "Support for PLA/PETG": ("50–60", "8"),
    "PETG Basic": ("60–70", "8"), "PETG HF": ("60–70", "8"), "PETG Matte": ("60–70", "8"),
    "PETG Translucent": ("60–70", "8"), "PETG-CF": ("60–70", "8"),
    "ABS": ("75–85", "8"), "ASA": ("75–85", "8"), "Support for ABS": ("80", "4"), "ASA Aero": ("80", "8"),
    "TPU 85A": ("65–75", "8"), "TPU 90A": ("65–75", "8"), "TPU 95A": ("65–75", "8"),
    "TPU 95A HF": ("65–75", "8"), "TPU for AMS": ("65–75", "8"), "TPU 75A (2.85mm)": ("65–75", "8"),
    "PC": ("75–85", "8"), "PC FR": ("75–85", "8"), "PVA": ("80", "8–12"),
    "Support for PA/PET": ("75–85", "8–12"), "PA6-CF": ("75–85", "8–12"), "PA6-GF": ("75–85", "8–12"),
    "PAHT-CF": ("75–85", "8–12"), "PET-CF": ("75–85", "8–12"),
    "PPA-CF": ("100–130", "8–12"), "PPS-CF": ("110–140", "8–12"),
}
DRY_BY_ANALOGY = {  # lignes non listées dans le tableau du wiki
    "PLA Lite": "PLA Basic", "PLA Pure": "PLA Basic", "PLA Tough": "PLA Basic", "PLA Tough+": "PLA Basic",
    "PLA Translucent": "PLA Basic", "PLA Sparkle": "PLA Basic", "PLA Metal": "PLA Basic",
    "PLA Marble": "PLA Basic", "PLA Galaxy": "PLA Basic", "PLA Glow": "PLA Basic",
    "PLA Dynamic": "PLA Basic", "PLA Palette": "PLA Basic", "ABS-GF": "ABS", "ASA-CF": "ASA",
}
KIND = {"单色": "uni", "渐变色": "dégradé", "多拼色": "multicolore"}




def build_brand(rows):
    materials = {}
    for r in rows:
        line = r["fila_type"]
        fam, lo, hi = LINES.get(line, (line.split()[0].upper(), None, None))
        m = materials.get(line)
        if m is None:
            dry = DRY.get(line) or DRY.get(DRY_BY_ANALOGY.get(line, ""), None)
            notes = []
            if line not in DRY and line in DRY_BY_ANALOGY:
                notes.append("séchage déduit de " + DRY_BY_ANALOGY[line])
            if lo is None:
                notes.append("températures buse non publiées par Bambu Lab")
            m = {
                "name": line.replace(" (2.85mm)", ""),
                "family": fam,
                "diameter": 2.85 if "2.85" in line else 1.75,
                "tolerance": 0.03,
                "nozzle_temp": {"min": lo, "max": hi} if lo is not None else None,
                "drying": {"temp": dry[0], "hours": dry[1]} if dry else None,
                "bambu_id": r.get("fila_id"),
                "notes": "; ".join(notes) or None,
                "colors": [],
            }
            materials[line] = m
        names = r.get("fila_color_name", {})
        en = names.get("en") or None
        fr = names.get("fr") or FR_NAMES.get(en or "") or en or ""
        if en and fr == en and en not in FR_NAMES:
            print(f"  ! nom FR manquant (anglais conservé) : {r['fila_color_code']} {en}")
        m["colors"].append({
            "code": r["fila_color_code"],
            "name": fr,
            "name_en": en,
            "hex": [h[:7].upper() for h in r["fila_color"]],
            "finish": KIND.get(r.get("fila_color_type"), "uni"),
        })
    out = sorted(materials.values(), key=lambda m: (m["family"], m["name"]))
    for m in out:
        m["colors"].sort(key=lambda c: c["code"])
        for k in [k for k, v in m.items() if v is None]:
            del m[k]
        for c in m["colors"]:
            if c.get("name_en") is None:
                c.pop("name_en", None)
    return out


def merge(catalog, fresh):
    brands = catalog.setdefault("brands", [])
    old = next((b for b in brands if b["name"] == BRAND), None)
    if old is None:
        brands.insert(0, {"name": BRAND, "materials": fresh})
        return
    by_name = {m["name"]: m for m in fresh}
    for om in old.get("materials", []):
        if om.get("custom"):
            if om["name"] not in by_name:
                fresh.append(om)
            continue
        nm = by_name.get(om["name"])
        keep = [c for c in om.get("colors", []) if c.get("custom")]
        if nm is not None:
            codes = {c["code"] for c in nm["colors"]}
            nm["colors"] += [c for c in keep if c["code"] not in codes]
    old["materials"] = fresh


def main():
    ap = argparse.ArgumentParser()
    here = os.path.dirname(os.path.abspath(__file__))
    ap.add_argument("--catalog", default=os.path.join(here, "..", "catalog", "filaments.json"))
    ap.add_argument("--src", help="filaments_color_codes.json local (sinon téléchargé)")
    a = ap.parse_args()
    data = json.load(open(a.src, encoding="utf-8")) if a.src else json.load(urllib.request.urlopen(SRC_URL))
    if os.path.exists(a.catalog):
        catalog = json.load(open(a.catalog, encoding="utf-8"))
        shutil.copyfile(a.catalog, a.catalog + ".bak")
    else:
        catalog = {"schema_version": 1, "brands": []}
    fresh = build_brand(data["data"])
    merge(catalog, fresh)
    catalog["schema_version"] = 1
    catalog["updated"] = datetime.date.today().isoformat()
    with open(a.catalog, "w", encoding="utf-8") as f:
        json.dump(catalog, f, ensure_ascii=False, indent=2)
        f.write("\n")
    n = sum(len(m["colors"]) for m in fresh)
    print(f"{a.catalog} : {BRAND} = {len(fresh)} gammes, {n} couleurs")


if __name__ == "__main__":
    main()
