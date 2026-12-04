#!/usr/bin/env bash
set -euo pipefail

app_dir="$(cd "$(dirname "$0")/.." && pwd)"
repo_dir="$(cd "$app_dir/../.." && pwd)"
output="${1:-"$app_dir/dist"}"
mkdir -p "$output"
output="$(cd "$output" && pwd)"
staging="$(mktemp -d)"
trap 'rm -r -- "$staging"' EXIT
app="$staging/Strata Demo.app"
mkdir -p "$app/Contents/MacOS"
mkdir -p "$app/Contents/Resources"

export CARGO_TARGET_DIR="$repo_dir/target"
cargo build --locked --release --manifest-path "$repo_dir/Cargo.toml" -p strata-native
install -m 755 "$CARGO_TARGET_DIR/release/strata-native" "$app/Contents/MacOS/strata-native"
cp "$app_dir/packaging/Info.plist" "$app/Contents/Info.plist"
cp "$app_dir/assets/OFL.txt" "$app/Contents/Resources/Atkinson-Hyperlegible-OFL.txt"

if [[ -n "${STRATA_SIGNING_IDENTITY:-}" ]]; then
  codesign --force --timestamp --options runtime --sign "$STRATA_SIGNING_IDENTITY" "$app"
else
  codesign --force --sign - "$app"
fi

arch="$(uname -m)"
hdiutil create -volname 'Strata Demo' -srcfolder "$staging" -format UDZO "$output/Strata-Demo-macOS-$arch.dmg"
