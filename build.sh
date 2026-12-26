#!/usr/bin/env bash
# Builds the component, checks and tests the package and packs reference-parts.zip (without tests).
# Needs: Rust with wasm32-unknown-unknown, wasm-tools, solidcraft-cli (on PATH or in $SOLIDCRAFT_CLI).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/reference_parts.wasm -o reference-parts/reference-parts.wasm
"$CLI" plugin check reference-parts
"$CLI" plugin test reference-parts --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs reference-parts
rm -f reference-parts.zip
(cd reference-parts && zip -rq ../reference-parts.zip plugin.json reference-parts.wasm icons choices)
echo "done: reference-parts.zip"
