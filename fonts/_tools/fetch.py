#!/usr/bin/env python3
"""Download the font files listed in fonts/manifest.json from their pinned upstream commits
and verify each one against its recorded size and SHA-256 (docs/adr/0020-font-dosyalari-depo-disinda.md).

Usage: python3 fonts/_tools/fetch.py [family-id ...]
Files already present with the right hash are left alone, so a rerun downloads nothing.
"""
import hashlib
import json
import sys
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def fetch(family, entry):
    dest = ROOT / family["id"] / entry["path"].rsplit("/", 1)[-1]
    if dest.exists() and sha256(dest.read_bytes()) == entry["sha256"]:
        return "var"
    url = f"https://raw.githubusercontent.com/{family['repo']}/{family['commit']}/{urllib.parse.quote(entry['path'])}"
    with urllib.request.urlopen(url, timeout=60) as response:
        data = response.read()
    if len(data) != entry["size"] or sha256(data) != entry["sha256"]:
        raise ValueError(f"{url}: boyut ya da SHA-256 manifestle eşleşmiyor")
    dest.parent.mkdir(exist_ok=True)
    partial = dest.with_name(dest.name + ".part")
    partial.write_bytes(data)
    partial.replace(dest)
    return "indirildi"


def main():
    manifest = json.loads((ROOT / "manifest.json").read_text(encoding="utf-8"))
    wanted = set(sys.argv[1:])
    families = [f for f in manifest["families"] if not wanted or f["id"] in wanted]
    unknown = wanted - {f["id"] for f in families}
    if unknown:
        print("HATA: manifestte olmayan aile:", ", ".join(sorted(unknown)), file=sys.stderr)
        return 2
    failures = 0
    for family in families:
        for entry in family["files"]:
            try:
                status = fetch(family, entry)
            except (OSError, ValueError) as e:
                print("HATA:", e, file=sys.stderr)
                failures += 1
                continue
            print(f"{status:9} {family['id']}/{entry['path'].rsplit('/', 1)[-1]}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
