#!/bin/sh
# Rebuild committed platform assets from the single SVG source. ImageMagick 7.
set -eu
cd "$(dirname "$0")/.."
for size in 16 24 32 48 64 128 256 512; do
    magick -background none assets/nexus-fm.svg -resize "${size}x${size}" \
        -strip "PNG32:assets/nexus-fm-${size}.png"
done
magick assets/nexus-fm-16.png assets/nexus-fm-24.png assets/nexus-fm-32.png \
    assets/nexus-fm-48.png assets/nexus-fm-64.png assets/nexus-fm-128.png \
    assets/nexus-fm-256.png assets/nexus-fm.ico
