#!/usr/bin/env python3
"""Extract a version's section from CHANGELOG.md for GitHub Release notes.

Usage: python release/notes.py 0.2.0   (prints the section body)
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("version", nargs="?", default=None,
                    help="e.g. 0.2.0 (v prefix ok); default: top Unreleased entry")
    args = ap.parse_args()
    version = (args.version or "Unreleased").lstrip("v")

    text = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    pattern = re.compile(
        rf"(?ms)^## \[{re.escape(version)}\].*?$\n(.*?)(?=^## \[|\Z)"
    )
    m = pattern.search(text)
    if not m:
        sys.exit(f"ERROR: no [{version}] section in CHANGELOG.md")
    body = m.group(1).strip()
    if not body:
        sys.exit(f"ERROR: [{version}] section is empty")
    print(body)


if __name__ == "__main__":
    main()
