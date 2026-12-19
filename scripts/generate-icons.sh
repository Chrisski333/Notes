#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Regenerates every platform icon from the SVG sources in assets/icon/.
#
#   notes-icon.svg                     Windows, Linux (original artwork)
#   notes-icon-macos.svg               macOS  (Apple icon grid, squircle)
#   notes-icon-ios.svg                 iOS / iPadOS (opaque full-bleed square)
#   notes-icon-android-*.svg           Android adaptive icon layers
#
# Requirements: Node.js, the project's npm dependencies, Python 3 with
# Pillow, and Playwright with Chromium (used by render-svg.cjs to rasterise
# SVG files).
set -euo pipefail
cd "$(dirname "$0")/.."
A=assets/icon
I=src-tauri/icons
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# 1. Windows / Linux icons from the original artwork.
npx tauri icon "$A/notes-icon.svg" -o "$I"

# 2. macOS: replace the .icns with the squircle variant.
npx tauri icon "$A/notes-icon-macos.svg" -o "$TMP/macos"
cp "$TMP/macos/icon.icns" "$I/icon.icns"

# 3. iOS / iPadOS: full-bleed variant; the App Store rejects alpha channels.
npx tauri icon "$A/notes-icon-ios.svg" -o "$TMP/ios"
rm -rf "$I/ios" && cp -r "$TMP/ios/ios" "$I/ios"
python3 -c "
import glob
from PIL import Image
for f in glob.glob('$I/ios/*.png'):
    Image.open(f).convert('RGB').save(f)
"

# 4. Android: adaptive icon layers (108 dp) plus legacy square/round icons
#    (48 dp) for every density.
rm -rf "$I/android"
for d in mdpi:1 hdpi:1.5 xhdpi:2 xxhdpi:3 xxxhdpi:4; do
  n=${d%%:*}; f=${d##*:}; out="$I/android/mipmap-$n"; mkdir -p "$out"
  a=$(python3 -c "print(round(108*$f))"); l=$(python3 -c "print(round(48*$f))")
  node scripts/render-svg.cjs "$out/ic_launcher_foreground.png" "$a" "$A/notes-icon-android-foreground.svg"
  node scripts/render-svg.cjs "$out/ic_launcher_background.png" "$a" "$A/notes-icon-android-background.svg"
  cp "$out/ic_launcher_foreground.png" "$out/ic_launcher_monochrome.png"
  node scripts/render-svg.cjs "$out/ic_launcher.png" "$l" "$A/notes-icon-android-background.svg" "$A/notes-icon-android-foreground.svg" --mask squircle
  node scripts/render-svg.cjs "$out/ic_launcher_round.png" "$l" "$A/notes-icon-android-background.svg" "$A/notes-icon-android-foreground.svg" --mask circle
done
mkdir -p "$I/android/mipmap-anydpi-v26"
for n in ic_launcher ic_launcher_round; do
  cat > "$I/android/mipmap-anydpi-v26/$n.xml" <<'XML'
<?xml version="1.0" encoding="utf-8"?>
<!-- Adaptive launcher icon (Android 8+): the launcher applies its own mask
     shape; the monochrome layer is used for themed icons (Android 13+).
     SPDX-License-Identifier: GPL-3.0-or-later -->
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome" />
</adaptive-icon>
XML
done
echo "Icons regenerated."
