#!/bin/bash
set -euo pipefail
dir=${1:?ZIP directory required}
version=${2:?App version required}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for arch in arm64 x86_64; do
  folder="$tmp/$arch"
  mkdir "$folder"
  ditto -x -k "$dir/MiScenes-$arch.zip" "$folder"
  app="$folder/MiScenes.app"
  test "$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")" = "$version"
  test "$(lipo -archs "$app/Contents/MacOS/MiScenes")" = "$arch"
  codesign --verify --deep --strict "$app"
  ln -s /Applications "$folder/Applications"
  dmg="$dir/MiScenes-$version-$arch.dmg"
  hdiutil create -ov -volname "MiScenes $version $arch" -fs HFS+ -srcfolder "$folder" -format UDZO "$dmg"
  hdiutil verify "$dmg"
  mount="$tmp/mount-$arch"
  mkdir "$mount"
  hdiutil attach -readonly -nobrowse -mountpoint "$mount" "$dmg"
  trap 'hdiutil detach "$mount" || true' EXIT
  codesign --verify --deep --strict "$mount/MiScenes.app"
  cmp "$app/Contents/MacOS/MiScenes" "$mount/MiScenes.app/Contents/MacOS/MiScenes"
  test "$(readlink "$mount/Applications")" = /Applications
  hdiutil detach "$mount"
  trap 'rm -rf "$tmp"' EXIT
  shasum -a 256 "$dmg"
done
