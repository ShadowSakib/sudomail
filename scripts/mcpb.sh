#!/usr/bin/env bash
# Packs Sudomail's Claude Desktop extension, dist/Sudomail-<version>.mcpb: the manifest
# (assistants/mcpb/manifest.json), the icon, and the assistants' helper as the app ships it
# (signed, so the app trusts it), which relays to the installed Sudomail. Run after
# bundle-macos.sh (and sign-macos.sh): it takes the helper from target/bundle/Sudomail.app,
# made universal when the Intel build is there too. Elsewhere, pass the helper:
#   scripts/mcpb.sh path/to/sudomail-mcp
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
HELPER="${1:-}"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/server" dist
if [ -z "$HELPER" ]; then
  arm=target/bundle/Sudomail.app/Contents/MacOS/sudomail-mcp
  intel=target/bundle-x86_64-apple-darwin/Sudomail.app/Contents/MacOS/sudomail-mcp
  [ -f "$arm" ] || { echo "error: no $arm: run scripts/bundle-macos.sh first" >&2; exit 1; }
  if [ -f "$intel" ]; then
    lipo -create "$arm" "$intel" -output "$scratch/server/sudomail-mcp"
    # Joined, the two need signing again, as the helper.
    SUDOMAIL_SIGN_IDENTIFIER=com.sudomail.app.mcp scripts/sign-macos.sh "$scratch/server/sudomail-mcp"
  else
    cp "$arm" "$scratch/server/sudomail-mcp"
  fi
else
  cp "$HELPER" "$scratch/server/$(basename "$HELPER")"
fi
sed "s/@VERSION@/$VERSION/" assistants/mcpb/manifest.json >"$scratch/manifest.json"
cp assets/app-icons/borealis.png "$scratch/icon.png"
out="$PWD/dist/Sudomail-$VERSION.mcpb"
rm -f "$out"
(cd "$scratch" && zip -qr -X "$out" manifest.json icon.png server)
echo "Packed $out"
