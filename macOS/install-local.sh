#!/bin/bash
# Install a verified normal build. Keep the previous app and user preferences.
set -eu
cd "$(dirname "$0")"
arch=$(uname -m)
app=/Applications/MiScenes.app
src="dist/$arch/MiScenes.app"
codesign --verify --deep --strict "$src"
test "$(lipo -archs "$src/Contents/MacOS/MiScenes")" = "$arch"
if pgrep -f "^$app/Contents/MacOS/MiScenes( |$)" >/dev/null; then
  echo '请先退出正在运行的 MiScenes。'
  exit 1
fi
mkdir -p backups
backup=$(mktemp -d "$PWD/backups/install.XXXXXXXX")
if defaults read local.miscenes.mac >/dev/null 2>&1; then
  defaults export local.miscenes.mac "$backup/user.plist"
fi
ditto "$src" "$backup/MiScenes.app"
codesign --verify --deep --strict "$backup/MiScenes.app"
if test -e "$app"; then
  test "$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist")" = local.miscenes.mac
  mv "$app" "$backup/Original.app"
fi
if ! mv "$backup/MiScenes.app" "$app"; then
  if test -d "$backup/Original.app"; then mv "$backup/Original.app" "$app"; fi
  exit 1
fi
echo "备份目录 $backup"
open "$app"
