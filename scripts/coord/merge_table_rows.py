#!/usr/bin/env python3
"""Resolve merge conflicts where both sides added or updated Markdown table rows.

Used by the coordinating session when merging step branches (docs/oturumlar/koordinator-devir.md).
Rows are keyed by their first cell; when both sides carry the same row, the one that is no
longer pending (no "| ⬜ |") wins. ADR index rows are sorted by number.

Caveats: when both sides changed the same row and neither is pending (e.g. two "⏳" rows), the
first side wins; check such rows by hand. Only use on Markdown tables, never on code.

Usage: python3 -I scripts/coord/merge_table_rows.py <file> [<file> ...]
"""
import re
import sys
from pathlib import Path

CONFLICT = re.compile(r"<<<<<<< [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n", re.S)


def key(line):
    cells = line.split("|")
    return cells[1].strip() if len(cells) > 2 else line


def merge(match):
    rows = {}
    for line in match.group(1).splitlines(True) + match.group(2).splitlines(True):
        k = key(line)
        if k not in rows or "| ⬜ |" in rows[k]:
            rows[k] = line
    lines = list(rows.values())
    if all(re.match(r"\| \[\d{4}\]", line) for line in lines):
        lines.sort(key=lambda line: line[3:7])
    return "".join(lines)


def main():
    for name in sys.argv[1:]:
        path = Path(name)
        text, count = CONFLICT.subn(merge, path.read_text(encoding="utf-8"))
        if "<<<<<<<" in text:
            print(f"{name}: unresolved conflict left", file=sys.stderr)
            return 1
        path.write_text(text, encoding="utf-8")
        print(f"{name}: resolved {count} block(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
