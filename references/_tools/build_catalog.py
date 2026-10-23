#!/usr/bin/env python3
"""Validate every references/<format>/<id>-<slug>/meta.json, regenerate catalog.json + INDEX.md,
and sync the usage column of techniques.md."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REQUIRED = ["id", "slug", "title", "brand", "format", "quality_tier", "tech", "style", "techniques", "use_when", "avoid"]
TIERS = {"A", "B", "C"}


def load_entries():
    entries, errors = [], []
    for meta_path in sorted(ROOT.glob("*/*/meta.json")):
        fmt_dir, ref_dir = meta_path.parent.parent.name, meta_path.parent.name
        if fmt_dir.startswith("_"):
            continue
        try:
            meta = json.loads(meta_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as e:
            errors.append(f"{meta_path}: geçersiz JSON ({e})")
            continue
        missing = [k for k in REQUIRED if k not in meta]
        if missing:
            errors.append(f"{meta_path}: eksik alanlar {missing}")
        if meta.get("format") != fmt_dir:
            errors.append(f"{meta_path}: format '{meta.get('format')}' ama klasör '{fmt_dir}'")
        if ref_dir != f"{meta.get('id')}-{meta.get('slug')}":
            errors.append(f"{meta_path}: klasör adı '{ref_dir}' id-slug ile eşleşmiyor")
        if meta.get("quality_tier") not in TIERS:
            errors.append(f"{meta_path}: quality_tier A/B/C olmalı")
        meta["path"] = str(meta_path.parent.relative_to(ROOT))
        entries.append(meta)
    ids = [e.get("id") for e in entries]
    for dup in {i for i in ids if ids.count(i) > 1}:
        errors.append(f"tekrarlanan id: {dup}")
    return sorted(entries, key=lambda e: e.get("id", "")), errors


def write_index(entries):
    lines = [
        "# Referans İndeksi",
        "",
        "> Bu dosya `_tools/build_catalog.py` tarafından üretilir. Elle düzenleme.",
        "",
        "| ID | Başlık | Format | Çıta | Süre | Tema | Teknikler |",
        "|---|---|---|---|---|---|---|",
    ]
    for e in entries:
        tech = e.get("tech", {})
        lines.append(
            f"| [{e['id']}]({e['path']}/breakdown.md) | {e.get('title', '')} | `{e.get('format', '')}` "
            f"| **{e.get('quality_tier', '')}** | {tech.get('duration_s', '')} sn "
            f"| {e.get('style', {}).get('theme', '')} | {len(e.get('techniques', []))} |"
        )
    (ROOT / "INDEX.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


def sync_technique_usage(entries, errors):
    """Rewrite the 'Görüldüğü yer' column of techniques.md from meta.json technique lists."""
    path = ROOT / "techniques.md"
    usage = {}
    for e in entries:
        for t in e.get("techniques", []):
            if isinstance(t, str) and t.startswith("NEW:"):
                errors.append(f"{e['id']}: eşlenmemiş teknik {t}")
                continue
            usage.setdefault(t, []).append(e["id"])
    known, out = set(), []
    for line in path.read_text(encoding="utf-8").splitlines():
        m = re.match(r"\| (T\d+) \|", line)
        if m:
            cells = line.split("|")
            # cells: ['', ID, Teknik, Aile, Ne yapar, Görüldüğü yer, Durum, '']
            known.add(m.group(1))
            cells[5] = " " + (", ".join(sorted(usage.get(m.group(1), []))) or "—") + " "
            line = "|".join(cells)
        out.append(line)
    for t in sorted(set(usage) - known):
        errors.append(f"techniques.md'de tanımı olmayan teknik: {t} ({', '.join(usage[t])})")
    path.write_text("\n".join(out) + "\n", encoding="utf-8")


def main():
    entries, errors = load_entries()
    sync_technique_usage(entries, errors)
    for err in errors:
        print("HATA:", err, file=sys.stderr)
    (ROOT / "catalog.json").write_text(
        json.dumps({"count": len(entries), "references": entries}, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    write_index(entries)
    print(f"{len(entries)} referans kataloglandı, {len(errors)} hata.")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
