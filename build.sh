#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/smarthome_mounts.wasm -o smarthome-mounts/smarthome-mounts.wasm
"$CLI" plugin check smarthome-mounts
"$CLI" plugin test smarthome-mounts --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs smarthome-mounts
rm -f smarthome-mounts.zip
(cd smarthome-mounts && zip -rq ../smarthome-mounts.zip plugin.json smarthome-mounts.wasm icons)
echo "done: smarthome-mounts.zip"
