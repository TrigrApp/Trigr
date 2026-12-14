#!/usr/bin/env python3
"""Keep the app version in sync from the single repo-root VERSION file.

Usage:
  python release/bump.py --set 0.3.0   # write VERSION, then sync everywhere
  python release/bump.py               # re-sync everywhere from VERSION
  python release/bump.py --check       # verify every location matches VERSION (exit 1 on drift)
  python release/bump.py --check --allow-missing   # desktop/ not created yet is OK

Synced locations (the 0.1.x release checklist, now automated):
  engine/Cargo.toml        version = "..."
  desktop/Cargo.toml       version = "..."  (skipped with --allow-missing)
  website/package.json     "version": "..."
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SEMVER = re.compile(r"^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.]+)?$")


def read_version() -> str:
    return (ROOT / "VERSION").read_text(encoding="utf-8").strip()


def cargo_version(path: Path) -> str:
    m = re.search(r'(?m)^version = "([^"]+)"', path.read_text(encoding="utf-8"))
    if not m:
        raise SystemExit(f"ERROR: no 'version = \"...\"' in {path}")
    return m.group(1)


def set_cargo(path: Path, version: str) -> None:
    text = path.read_text(encoding="utf-8")
    new, n = re.subn(r'(?m)^version = "[^"]+"', f'version = "{version}"', text, count=1)
    if n != 1:
        raise SystemExit(f"ERROR: could not patch version in {path}")
    path.write_text(new, encoding="utf-8")


def package_json_version(path: Path) -> str:
    return json.loads(path.read_text(encoding="utf-8")).get("version", "")


def set_package_json(path: Path, version: str) -> None:
    text = path.read_text(encoding="utf-8")
    new, n = re.subn(
        r'("version"\s*:\s*")[^"]+(")', rf"\g<1>{version}\g<2>", text, count=1
    )
    if n != 1:
        raise SystemExit(f"ERROR: could not patch version in {path}")
    path.write_text(new, encoding="utf-8")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--set", metavar="X.Y.Z", help="update VERSION itself first")
    ap.add_argument("--check", action="store_true", help="verify only; exit 1 on drift")
    ap.add_argument("--allow-missing", action="store_true",
                    help="tolerate a not-yet-created desktop crate")
    args = ap.parse_args()

    if args.set:
        if not SEMVER.match(args.set):
            raise SystemExit(f"ERROR: {args.set!r} is not valid semver")
        (ROOT / "VERSION").write_text(args.set + "\n", encoding="utf-8")

    version = read_version()
    if not SEMVER.match(version):
        raise SystemExit(f"ERROR: VERSION {version!r} is not valid semver")

    cargo_files = [ROOT / "engine" / "Cargo.toml", ROOT / "desktop" / "Cargo.toml"]
    website_pkg = ROOT / "website" / "package.json"

    ok = True
    for path in cargo_files:
        if not path.exists():
            if args.check and not args.allow_missing:
                print(f"DRIFT: {path.relative_to(ROOT)} missing")
                ok = False
            elif not args.check:
                if not args.allow_missing:
                    raise SystemExit(f"ERROR: {path} missing (create it or pass --allow-missing)")
                print(f"skip (missing): {path.relative_to(ROOT)}")
            continue
        current = cargo_version(path)
        if args.check:
            mark = "ok" if current == version else "DRIFT"
            print(f"{path.relative_to(ROOT)}: {current} ({mark})")
            ok &= current == version
        elif current != version:
            set_cargo(path, version)
            print(f"synced: {path.relative_to(ROOT)} -> {version}")
        else:
            print(f"already {version}: {path.relative_to(ROOT)}")

    if website_pkg.exists():
        current = package_json_version(website_pkg)
        if args.check:
            mark = "ok" if current == version else "DRIFT"
            print(f"website/package.json: {current} ({mark})")
            ok &= current == version
        elif current != version:
            set_package_json(website_pkg, version)
            print(f"synced: website/package.json -> {version}")
        else:
            print(f"already {version}: website/package.json")

    if args.check and not ok:
        print("VERSION DRIFT DETECTED — run `python release/bump.py` to sync.")
        sys.exit(1)


if __name__ == "__main__":
    main()
