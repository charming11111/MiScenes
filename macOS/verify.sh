#!/bin/bash
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
for arch in x86_64 arm64; do
  zip="dist/MiScenes-$arch.zip"
  ditto -x -k "$zip" "$tmp/$arch"
  for base in dist "$tmp"; do
    app="$base/$arch/MiScenes.app"
    bin="$app/Contents/MacOS/MiScenes"
    plutil -lint "$app/Contents/Info.plist"
    cmp README.md "$app/Contents/Resources/使用说明.txt"
    cmp 功能对照.md "$app/Contents/Resources/功能对照.md"
    cmp MiScenes.icns "$app/Contents/Resources/MiScenes.icns"
    codesign --verify --deep --strict --verbose=2 "$app"
    codesign -dv "$app" 2>&1 | grep 'Signature=adhoc'
    test "$(lipo -archs "$bin")" = "$arch"
    file "$bin"
  done
  cmp "$bin" "dist/$arch/MiScenes.app/Contents/MacOS/MiScenes"
  if [ "$(uname -m)" = "$arch" ]; then "$bin" --test; "$bin" --smoke; fi
done
shasum -a 256 dist/*.zip >dist/SHA256SUMS
shasum -a 256 -c dist/SHA256SUMS
