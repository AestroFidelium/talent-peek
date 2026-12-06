#!/usr/bin/env bash
# Render the Twitch listing PNGs from their SVG sources (needs resvg and imagemagick).
set -euo pipefail
cd "$(dirname "$0")"
for name in logo taskbar discovery; do
  resvg "src/$name.svg" "$name.png"
done
# The discovery image must have no alpha channel at all.
magick discovery.png -background '#0f0b1e' -alpha remove -alpha off discovery.png
