#!/usr/bin/env python3
"""Generate the updater feed (updates.json) for a built + signed artifact.

Emits the same schema the 0.1.x Tauri updater used, so the endpoint
(https://trigr.pancake.wtf/updates.json) stays compatible across the rewrite.

Usage:
  python release/make_updates.py \
      --version 0.2.0 \
      --url "https://github.com/TrigrApp/Trigr/releases/download/v0.2.0/trigr_0.2.0_windows_x64.zip" \
      --sig-file target/.../trigr_0.2.0_windows_x64.zip.sig \
      --notes-file release/notes-0.2.0.txt \
      --out website/public/updates.json
"""
from __future__ import annotations

import argparse
import base64
import json
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

SEMVER = re.compile(r"^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.]+)?$")


def main() -> None:
    ap = argparse.ArgumentParser(description="Build updates.json for the trigr updater")
    ap.add_argument("--version", required=True)
    ap.add_argument("--url", required=True, help="download URL for the windows-x86_64 artifact")
    ap.add_argument("--sig-file", required=True, help="minisign signature file (text)")
    ap.add_argument("--notes", help="release notes string (or --notes-file)")
    ap.add_argument("--notes-file", help="file with release notes")
    ap.add_argument("--platform", default="windows-x86_64")
    ap.add_argument("--download-base", default=None,
                    help="if set, --sig-file/--out are resolved against website/public downloads copy")
    ap.add_argument("--out", required=True, help="path of the produced updates.json")
    args = ap.parse_args()

    if not SEMVER.match(args.version):
        sys.exit(f"ERROR: --version {args.version!r} is not valid semver")
    if not args.url.startswith("https://"):
        sys.exit("ERROR: --url must be https")
    if bool(args.notes) == bool(args.notes_file):
        sys.exit("ERROR: pass exactly one of --notes / --notes-file")

    sig_path = Path(args.sig_file)
    if not sig_path.exists():
        sys.exit(f"ERROR: signature file not found: {sig_path}")
    sig_text = sig_path.read_text(encoding="utf-8")
    if "untrusted comment" not in sig_text:
        sys.exit("ERROR: signature file does not look like a minisign signature")

    notes = Path(args.notes_file).read_text(encoding="utf-8").strip() if args.notes_file else args.notes

    feed = {
        "version": args.version,
        "pub_date": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "notes": notes,
        "platforms": {
            args.platform: {
                "url": args.url,
                "signature": base64.b64encode(sig_text.encode("utf-8")).decode("ascii"),
            }
        },
    }

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(feed, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {out} (version {args.version}, platform {args.platform}, {len(feed['platforms'][args.platform]['signature'])} b64 sig chars)")


if __name__ == "__main__":
    main()
