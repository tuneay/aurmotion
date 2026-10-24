#!/usr/bin/env python3
"""Report relative Markdown links that point to files that do not exist.

Usage: python3 -I scripts/coord/check_md_links.py <file.md> [<file.md> ...]
"""
import re
import sys
from pathlib import Path

LINK = re.compile(r"\]\(([^)#\s]+)(#[^)]*)?\)")


def main():
    broken = 0
    for name in sys.argv[1:]:
        path = Path(name)
        for match in LINK.finditer(path.read_text(encoding="utf-8")):
            target = match.group(1)
            if target.startswith(("http://", "https://", "mailto:")):
                continue
            if not (path.parent / target).exists():
                print(f"{name}: broken link {target}")
                broken += 1
    print(f"{broken} broken links")
    return 1 if broken else 0


if __name__ == "__main__":
    sys.exit(main())
