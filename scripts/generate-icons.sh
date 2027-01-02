#!/bin/sh
# Rebuild committed platform assets from the single SVG source. ImageMagick 7.
set -eu
cd "$(dirname "$0")/.."
for size in 16 24 32 48 64 128 256 512; do
    magick -background none assets/n1fm.svg -resize "${size}x${size}" \
        -strip "PNG32:assets/n1fm-${size}.png"
done
magick assets/n1fm-16.png assets/n1fm-24.png assets/n1fm-32.png \
    assets/n1fm-48.png assets/n1fm-64.png assets/n1fm-128.png \
    assets/n1fm-256.png assets/n1fm.ico
