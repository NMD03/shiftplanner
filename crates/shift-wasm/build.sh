#!/bin/sh
# Builds the WebAssembly package into crates/shift-wasm/pkg.
# Needs wasm-bindgen-cli in the same version as wasm-bindgen in Cargo.lock.
set -e
cd "$(dirname "$0")/../.."
cargo build --release -p shift-wasm --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir crates/shift-wasm/pkg \
    target/wasm32-unknown-unknown/release/shift_wasm.wasm
