#!/usr/bin/env python3
"""Packs the extension into the zip Twitch's developer console takes (Files, Version Assets).

    python3 tools/package-extension.py      writes dist/talent-peek-extension.zip

Twitch wants the files at the archive's root and nothing the extension does not use
(guidelines, 2.8), so the archive holds what the page reaches: the files its text names,
and those that theirs name. A named file that does not exist stops the script.
"""

import re
import sys
import zipfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
EXTENSION = REPO / "extension"
ARCHIVE = REPO / "dist" / "talent-peek-extension.zip"

PAGE = "video_overlay.html"
# The sample matches are for a look at the page without Twitch.
LEFT_OUT = {"demo.js"}

TEXT = {".html", ".css", ".js"}
# A file of ours as a page, a style or a script names it; the start rules out the tail of a URL.
NAMED = re.compile(r"(?<![\w./-])(?:\./)?([A-Za-z0-9][\w'/-]*\.(?:js|css|png|otf))\b")
# A name put together at run time: this script cannot follow it.
PUT_TOGETHER = re.compile(r"\}[\w'/-]*\.(?:js|css|png|otf)\b")


def named_in(path):
    """The files `path` names, relative to the extension's folder; none for an image or font."""
    if path.suffix not in TEXT:
        return set()
    text = path.read_text(encoding="utf-8")
    if made := PUT_TOGETHER.search(text):
        sys.exit(f"{path.name} puts a file's name together (…{made[0]}): write it out")
    return set(NAMED.findall(text)) - LEFT_OUT


def reached():
    """The page and every file it needs."""
    found, queue = set(), [PAGE]
    while queue:
        name = queue.pop()
        if name in found:
            continue
        path = EXTENSION / name
        if not path.is_file():
            sys.exit(f"a file the extension names does not exist: {name}")
        found.add(name)
        queue.extend(named_in(path) - found)
    return sorted(found)


def main():
    names = reached()
    ARCHIVE.parent.mkdir(exist_ok=True)
    with zipfile.ZipFile(ARCHIVE, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name in names:
            # A fixed date and mode: the same files always make the same archive.
            entry = zipfile.ZipInfo(name)
            entry.external_attr = 0o644 << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(entry, (EXTENSION / name).read_bytes())
    on_disk = {p.relative_to(EXTENSION).as_posix() for p in EXTENSION.rglob("*") if p.is_file()}
    for name in sorted(on_disk - set(names)):
        print(f"left out: {name}", file=sys.stderr)
    size = ARCHIVE.stat().st_size / 1e6
    print(f"{ARCHIVE}: {len(names)} files, {size:.1f} MB")


if __name__ == "__main__":
    main()
