#!/usr/bin/env python3
"""Verify every family in fonts/manifest.json (docs/tipografi-stratejisi.md §7, steps 1–4) and write
fonts/<id>/verification.json, the generated block of fonts/<id>/card.md and fonts/INDEX.md.

Needs the fonts on disk (fetch.py) and fontTools (requirements.txt):
    python3 -I fonts/_tools/verify.py
Output is deterministic: rerunning on the same files leaves git clean.
"""
import hashlib
import json
import re
import sys
from pathlib import Path

from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent

# SHA-256 of the SIL OFL 1.1 text from "PREAMBLE" to the end, whitespace collapsed to single spaces.
# All 14 upstream repositories in the manifest (Adobe, IBM, Google, JetBrains, Vercel, independent foundries) ship this exact text.
OFL_1_1_BODY_SHA256 = "65a67a379d9157a5d3e26b95313206afe983db9743688fc98d9545c9f24bbe7d"

TURKISH = "ÇçĞğİıÖöŞşÜüÂâÎîÛû"
TURKISH_LIRA = 0x20BA
BASIC_LATIN = range(0x20, 0x7F)
LATIN_1_LETTERS = [c for c in range(0xC0, 0x100) if c not in (0xD7, 0xF7)]
LATIN_EXTENDED_A = range(0x100, 0x180)
GREEK = [c for c in range(0x391, 0x3CA) if c != 0x3A2]
CYRILLIC = [*range(0x410, 0x450), 0x401, 0x451]

BEGIN, END = "<!-- verify:begin -->", "<!-- verify:end -->"


def license_record(path):
    text = path.read_text(encoding="utf-8")
    start = text.find("PREAMBLE")
    body = re.sub(r"\s+", " ", text[start:]).strip() if start >= 0 else ""
    header = text[:start] if start >= 0 else text
    reserved = re.findall(r"Reserved Font Names?\s*[\"“‘']([^\"”’']+)[\"”’']", header)
    copyright_lines = [line.strip() for line in header.splitlines() if line.strip().lower().startswith("copyright")]
    return {
        "file": path.name,
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "ofl_1_1_body": hashlib.sha256(body.encode()).hexdigest() == OFL_1_1_BODY_SHA256,
        "copyright": copyright_lines,
        "reserved_font_names": reserved,
    }


def coverage(cmap, codepoints):
    codepoints = list(codepoints)
    missing = [c for c in codepoints if c not in cmap]
    return {"covered": len(codepoints) - len(missing), "total": len(codepoints), "missing": [f"U+{c:04X}" for c in missing]}


def has_turkish_locl(font):
    if "GSUB" not in font:
        return False
    table = font["GSUB"].table
    if not table.ScriptList or not table.FeatureList:
        return False
    for script in table.ScriptList.ScriptRecord:
        if script.ScriptTag != "latn":
            continue
        for lang in script.Script.LangSysRecord:
            if lang.LangSysTag != "TRK ":
                continue
            tags = {table.FeatureList.FeatureRecord[i].FeatureTag for i in lang.LangSys.FeatureIndex}
            return "locl" in tags
    return False


def has_fi_ligature(font, cmap):
    """True when the `liga` feature forms f+i into one glyph. In Turkish that ligature can hide the dot that
    tells i from ı, so a font with it and without a TRK `locl` needs `liga` handled at shaping time (A2.2)."""
    if "GSUB" not in font or ord("f") not in cmap or ord("i") not in cmap:
        return False
    table = font["GSUB"].table
    if not table.FeatureList or not table.LookupList:
        return False
    f, i = cmap[ord("f")], cmap[ord("i")]
    for record in table.FeatureList.FeatureRecord:
        if record.FeatureTag != "liga":
            continue
        for index in record.Feature.LookupListIndex:
            lookup = table.LookupList.Lookup[index]
            for sub in lookup.SubTable:
                sub = sub.ExtSubTable if lookup.LookupType == 7 else sub
                if getattr(sub, "LookupType", lookup.LookupType) != 4:
                    continue
                if any(lig.Component == [i] for lig in sub.ligatures.get(f, [])):
                    return True
    return False


def name(font, name_id):
    record = font["name"].getName(name_id, 3, 1, 0x409) or font["name"].getName(name_id, 1, 0, 0)
    return str(record) if record else None


def font_record(path):
    data = path.read_bytes()
    font = TTFont(path)
    cmap = font.getBestCmap()
    os2, hhea = font["OS/2"], font["hhea"]
    axes = []
    instances = []
    if "fvar" in font:
        fvar = font["fvar"]
        axes = [
            {"tag": a.axisTag, "name": name(font, a.axisNameID), "min": a.minValue, "default": a.defaultValue, "max": a.maxValue}
            for a in fvar.axes
        ]
        instances = [name(font, i.subfamilyNameID) for i in fvar.instances]
    return {
        "file": path.name,
        "sha256": hashlib.sha256(data).hexdigest(),
        "size": len(data),
        "family": name(font, 16) or name(font, 1),
        "style": name(font, 17) or name(font, 2),
        "version": name(font, 5),
        "vendor": os2.achVendID.strip(),
        "license_name_id_13": name(font, 13),
        "glyphs": font["maxp"].numGlyphs,
        "metrics": {
            "units_per_em": font["head"].unitsPerEm,
            "hhea_ascender": hhea.ascent,
            "hhea_descender": hhea.descent,
            "hhea_line_gap": hhea.lineGap,
            "typo_ascender": os2.sTypoAscender,
            "typo_descender": os2.sTypoDescender,
            "typo_line_gap": os2.sTypoLineGap,
            "win_ascent": os2.usWinAscent,
            "win_descent": os2.usWinDescent,
            "use_typo_metrics": bool(os2.fsSelection & (1 << 7)),
            "x_height": getattr(os2, "sxHeight", None),
            "cap_height": getattr(os2, "sCapHeight", None),
        },
        "axes": axes,
        "named_instances": instances,
        "coverage": {
            "turkish": coverage(cmap, map(ord, TURKISH)),
            "turkish_lira": TURKISH_LIRA in cmap,
            "turkish_locl": has_turkish_locl(font),
            "fi_ligature": has_fi_ligature(font, cmap),
            "basic_latin": coverage(cmap, BASIC_LATIN),
            "latin_1_letters": coverage(cmap, LATIN_1_LETTERS),
            "latin_extended_a": coverage(cmap, LATIN_EXTENDED_A),
            "greek_basic": coverage(cmap, GREEK),
            "cyrillic_basic": coverage(cmap, CYRILLIC),
        },
    }


def verify_family(family):
    folder = ROOT / family["id"]
    errors = []
    licenses, fonts = [], []
    for entry in family["files"]:
        path = folder / entry["path"].rsplit("/", 1)[-1]
        if not path.exists():
            errors.append(f"{path.relative_to(ROOT)}: dosya yok; önce fetch.py")
            continue
        if hashlib.sha256(path.read_bytes()).hexdigest() != entry["sha256"]:
            errors.append(f"{path.relative_to(ROOT)}: SHA-256 manifestle eşleşmiyor")
            continue
        (fonts if path.suffix == ".ttf" else licenses).append(path)
    if errors:
        return None, errors
    record = {
        "id": family["id"],
        "name": family["name"],
        "role": family["role"],
        "source": {"repo": f"https://github.com/{family['repo']}", "commit": family["commit"]},
        "licenses": [license_record(p) for p in licenses],
        "fonts": [font_record(p) for p in fonts],
    }
    record["checks"] = checks(record)
    return record, []


def checks(record):
    fonts = record["fonts"]
    cov = [f["coverage"] for f in fonts]
    return {
        "license_ofl_1_1": bool(record["licenses"]) and all(lic["ofl_1_1_body"] for lic in record["licenses"]),
        "license_in_font_names_ofl": all("Open Font License" in (f["license_name_id_13"] or "") for f in fonts),
        "turkish_complete": all(not c["turkish"]["missing"] for c in cov),
        "latin_extended_a_complete": all(not c["latin_extended_a"]["missing"] for c in cov),
    }


def fmt(value):
    return f"{value:g}" if isinstance(value, float) else str(value)


def axes_text(font):
    if not font["axes"]:
        return "statik"
    return ", ".join(f"`{a['tag']}` {fmt(a['min'])}–{fmt(a['max'])} (varsayılan {fmt(a['default'])})" for a in font["axes"])


def cov_text(c):
    text = f"{c['covered']}/{c['total']}"
    return text if not c["missing"] else f"{text} (eksik: {', '.join(c['missing'])})"


def yes_no(value):
    return "evet" if value else "**hayır**"


def card_block(record):
    lines = [BEGIN, "", "_Bu blok `fonts/_tools/verify.py` tarafından üretilir; elle düzenlenmez._", ""]
    source = record["source"]
    lines += [
        f"- **Kaynak:** [{source['repo'].removeprefix('https://github.com/')}]({source['repo']}) @ `{source['commit']}`",
    ]
    for lic in record["licenses"]:
        rfn = ", ".join(f"“{n}”" for n in lic["reserved_font_names"]) or "yok"
        lines += [
            f"- **Lisans:** `{lic['file']}`, SHA-256 `{lic['sha256']}`",
            f"  - OFL 1.1 metniyle birebir: {yes_no(lic['ofl_1_1_body'])} · Saklı font adı (RFN): {rfn}",
            f"  - {'; '.join(lic['copyright'])}",
        ]
    for font in record["fonts"]:
        m, c = font["metrics"], font["coverage"]
        lines += [
            "",
            f"#### `{font['file']}`",
            "",
            "| Alan | Değer |",
            "|---|---|",
            f"| SHA-256 | `{font['sha256']}` |",
            f"| Ad, stil, sürüm | {font['family']} · {font['style']} · {font['version']} |",
            f"| Eksenler | {axes_text(font)} |",
            f"| Adlı örnekler | {len(font['named_instances'])} |",
            f"| Glif sayısı | {font['glyphs']} |",
            f"| Metrikler (UPM {m['units_per_em']}) | x-yüksekliği {m['x_height']}, büyük harf {m['cap_height']}; "
            f"typo {m['typo_ascender']}/{m['typo_descender']}/{m['typo_line_gap']}, "
            f"hhea {m['hhea_ascender']}/{m['hhea_descender']}/{m['hhea_line_gap']}, "
            f"win {m['win_ascent']}/{m['win_descent']}, USE_TYPO_METRICS {yes_no(m['use_typo_metrics'])} |",
            f"| Türkçe ({len(TURKISH)} harf) | {cov_text(c['turkish'])} |",
            f"| Latin Genişletilmiş-A | {cov_text(c['latin_extended_a'])} |",
            f"| Temel Latin · Latin-1 harfleri | {cov_text(c['basic_latin'])} · {cov_text(c['latin_1_letters'])} |",
            f"| ₺ (U+20BA) | {yes_no(c['turkish_lira'])} |",
            f"| `locl` (latn/TRK) | {yes_no(c['turkish_locl'])} |",
            f"| `liga` ile f+i ligatürü | {'var' if c['fi_ligature'] else 'yok'} |",
            f"| Yunan · Kiril (temel, bilgi) | {c['greek_basic']['covered']}/{c['greek_basic']['total']} · "
            f"{c['cyrillic_basic']['covered']}/{c['cyrillic_basic']['total']} |",
        ]
    lines += ["", END]
    return "\n".join(lines)


def write_card(record, errors):
    path = ROOT / record["id"] / "card.md"
    if not path.exists():
        errors.append(f"{path.relative_to(ROOT)}: kart yok")
        return
    text = path.read_text(encoding="utf-8")
    start, end = text.find(BEGIN), text.find(END)
    if start < 0 or end < start:
        errors.append(f"{path.relative_to(ROOT)}: {BEGIN} … {END} işaretleri yok")
        return
    path.write_text(text[:start] + card_block(record) + text[end + len(END) :], encoding="utf-8")


def turkish_fi_risk(font):
    return font["coverage"]["fi_ligature"] and not font["coverage"]["turkish_locl"]


def write_index(records):
    lines = [
        "# Font doğrulama dizini",
        "",
        "_`fonts/_tools/verify.py` tarafından üretilir; elle düzenlenmez._ Kurallar: [`README.md`](README.md).",
        "",
        "| Aile | Rol | Sürüm | Eksenler | OFL 1.1 | RFN | Türkçe | Lat. Gen.-A | ₺ | `locl` TRK | f+i riski |",
        "|---|---|---|---|---|---|---|---|---|---|---|",
    ]
    for r in records:
        fonts = r["fonts"]
        tags = sorted({a["tag"] for f in fonts for a in f["axes"]}, key=str.lower) or ["statik"]
        lat = min(f["coverage"]["latin_extended_a"]["covered"] for f in fonts)
        rfn = ", ".join(sorted({n for lic in r["licenses"] for n in lic["reserved_font_names"]})) or "—"
        lines.append(
            f"| [{r['name']}]({r['id']}/card.md) | {r['role']} | {fonts[0]['version'].split(';')[0]} "
            f"| {', '.join(tags)} · {len(fonts)} dosya | {yes_no(r['checks']['license_ofl_1_1'])} | {rfn} "
            f"| {yes_no(r['checks']['turkish_complete'])} | {lat}/128 "
            f"| {yes_no(all(f['coverage']['turkish_lira'] for f in fonts))} "
            f"| {yes_no(all(f['coverage']['turkish_locl'] for f in fonts))} "
            f"| {'**var**' if any(turkish_fi_risk(f) for f in fonts) else 'yok'} |"
        )
    (ROOT / "INDEX.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main():
    manifest = json.loads((ROOT / "manifest.json").read_text(encoding="utf-8"))
    records, errors = [], []
    for family in manifest["families"]:
        record, family_errors = verify_family(family)
        errors += family_errors
        if record is None:
            continue
        (ROOT / family["id"] / "verification.json").write_text(
            json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        write_card(record, errors)
        records.append(record)
    if not errors:
        write_index(records)
    for err in errors:
        print("HATA:", err, file=sys.stderr)
    failed = [r["id"] for r in records if not all(r["checks"].values())]
    print(f"{len(records)} aile doğrulandı, {len(errors)} hata; kontrolü geçmeyen: {', '.join(failed) or 'yok'}.")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
