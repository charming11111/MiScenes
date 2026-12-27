#!/bin/bash
set -eu
cd "$(dirname "$0")"
arch=$1
case "$arch" in arm64|x86_64) ;; *) exit 2;; esac
out="dist/$arch/MiScenes.app"
bin="$out/Contents/MacOS/MiScenes"
mkdir -p "$out/Contents/"{MacOS,Resources}
cp Info.plist "$out/Contents/"
cp MiScenes.icns 功能对照.md "$out/Contents/Resources/"
cp README.md "$out/Contents/Resources/使用说明.txt"
swiftc -module-cache-path "$PWD/.cache/$arch" -target "$arch-apple-macos13" main.swift Studio.swift Runtime.swift Navigation.swift Checks.swift Bench.swift Permissions.swift Remote.swift Design.swift Extras.swift Draft.swift Battery.swift Adapt.swift Update.swift Native.swift MenuIcon.swift Windows.swift -o "$bin"
codesign --force --sign - "$out"
codesign --verify --deep --strict --verbose=2 "$out"
test "$(lipo -archs "$bin")" = "$arch"
file "$bin"
if [ "$(uname -m)" = "$arch" ]; then "$bin" --test; "$bin" --smoke; fi
ditto -c -k --keepParent "$out" "dist/MiScenes-$arch.zip"
unzip -tq "dist/MiScenes-$arch.zip"
