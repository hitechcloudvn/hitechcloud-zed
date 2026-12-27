#!/usr/bin/env python3
"""Fail if the repository contains things that must never be published.

Complements gitleaks (generic secrets) with rules for this public repository:

1. No IPv4 address literals at all, except loopback, 0.0.0.0 and the RFC 5737 documentation ranges.
   Public endpoints are always referred to by host name.
2. No internal or staff-only host names (`*-int.hitechcloud.vn`, `manage-*.hitechcloud.vn`).
3. No real-looking HiTechCloud tokens, AI Gateway keys or private keys. Placeholders such as
   `hbuat_...`, `sk-...` or `<token>` are allowed.

Scans tracked and untracked (not ignored) files.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RULES = [
    ("internal host", re.compile(r"\b[a-z0-9-]+-int\.hitechcloud\.vn\b", re.I)),
    ("staff-only host", re.compile(r"\bmanage-[a-z0-9-]+\.hitechcloud\.vn\b", re.I)),
    ("HiTechCloud token", re.compile(r"\bhbuat_[A-Za-z0-9_-]{16,}")),
    ("API key", re.compile(r"\bsk-[A-Za-z0-9_-]{20,}")),
    ("private key", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")),
]
IPV4 = re.compile(r"(?<![\d.])(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})(?![\d.])")
ALLOWED_IPV4_PREFIXES = ("127.", "0.0.0.0", "192.0.2.", "198.51.100.", "203.0.113.")
SKIP = {"scripts/scan_public.py"}


def files() -> list[Path]:
    try:
        cmd = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"]
        out = subprocess.run(cmd, cwd=ROOT, capture_output=True, check=True).stdout  # noqa: S603, S607
        names = [n for n in out.decode().split("\0") if n]
    except (OSError, subprocess.CalledProcessError):
        names = [p.relative_to(ROOT).as_posix() for p in ROOT.rglob("*") if p.is_file() and ".git" not in p.parts]
    return [ROOT / n for n in names if n not in SKIP and (ROOT / n).is_file()]


def ipv4_hits(line: str) -> list[str]:
    hits = []
    for match in IPV4.finditer(line):
        if any(int(x) > 255 for x in match.groups()):
            continue  # version numbers such as 1.2.3.400
        if not match.group(0).startswith(ALLOWED_IPV4_PREFIXES):
            hits.append("IPv4 literal")
    return hits


def main() -> int:
    hits = 0
    for path in files():
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        for lineno, line in enumerate(text.splitlines(), 1):
            labels = [label for label, rule in RULES if rule.search(line)] + ipv4_hits(line)
            for label in labels:
                print(f"{path.relative_to(ROOT)}:{lineno}: {label}", file=sys.stderr)
                hits += 1
    if hits:
        print(f"{hits} forbidden item(s) found", file=sys.stderr)
        return 1
    print("Public content scan passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
