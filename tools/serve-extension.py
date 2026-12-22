#!/usr/bin/env python3
"""Serves extension/ on localhost for a look at it in a browser, never from its cache.

`python3 -m http.server` says nothing about caching, so a browser keeps the scripts and
styles it has and mixes them with a new page: after an edit the overlay looks half old and
its tooltips break.

    python3 tools/serve-extension.py [PORT]      (default 8766)
"""

import sys
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

EXTENSION = Path(__file__).resolve().parent.parent / "extension"


class Uncached(SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8766
    with ThreadingHTTPServer(("127.0.0.1", port), partial(Uncached, directory=EXTENSION)) as server:
        print(f"http://localhost:{port}/video_overlay.html#demo=match&talents=0")
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == "__main__":
    main()
