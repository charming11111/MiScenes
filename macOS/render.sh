#!/bin/bash
set -eu
export MI_SCREENS="$PWD/Screens/after"
mkdir -p "$MI_SCREENS"
bash build.sh "$(uname -m)"
