#!/bin/bash
set -eu
cd "$(dirname "$0")"
other=arm64
if [ "$(uname -m)" = arm64 ]; then other=x86_64; fi
bash build.sh "$other" >cross.log 2>&1 &
arm=$!
bash render.sh >native.log 2>&1
wait "$arm"
bash verify.sh >verify.log 2>&1
cp Screens/after/dark-main.png preview.png
cat dist/SHA256SUMS
