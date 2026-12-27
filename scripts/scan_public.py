#!/usr/bin/env python3
"""Fail if the repository contains things that must never be published.

Complements gitleaks (generic secrets) with HiTechCloud-specific rules: internal hosts, the staff
MCP server, server IP addresses, private address ranges and real-looking tokens. Placeholders such as
`hbuat_...`, `sk-...` or `<token>` are allowed.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RULES = [
    ("staff MCP server", re.compile(r"manage-mcp", re.I)),
    ("internal host", re.compile(r"[a-z0-9-]+-int\.hitechcloud\.vn", re.I)),
    ("private IPv4", re.compile(r"\b(?:10\.\d{1,3}|192\.168|172\.(?:1[6-9]|2\d|3[01]))\.\d{1,3}\.\d{1,3}\b")),
    ("server IPv4", re.compile(r"\b(?:116\.118\.2|103\.249\.117|45\.119\.82)\.\d{1,3}\b")),
    ("HiTechCloud token", re.compile(r"\bhbuat_[A-Za-z0-9_-]{16,}")),
    ("API key", re.compile(r"\bsk-[A-Za-z0-9_-]{20,}")),
    ("private key", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")),
]
SKIP = {"scripts/scan_public.py"}


def tracked_files() -> list[Path]:
    try:
        out = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"], cwd=ROOT, capture_output=True, check=True).stdout
        names = [n for n in out.decode().split("\0") if n]
    except (OSError, subprocess.CalledProcessError):
        names = [p.relative_to(ROOT).as_posix() for p in ROOT.rglob("*") if p.is_file() and ".git" not in p.parts]
    return [ROOT / n for n in names if n not in SKIP]


def main() -> int:
    hits = 0
    for path in tracked_files():
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        for lineno, line in enumerate(text.splitlines(), 1):
            for label, rule in RULES:
                if rule.search(line):
                    print(f"{path.relative_to(ROOT)}:{lineno}: {label}: {line.strip()[:120]}", file=sys.stderr)
                    hits += 1
    if hits:
        print(f"{hits} forbidden item(s) found", file=sys.stderr)
        return 1
    print("Public content scan passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
