#!/bin/sh
# Builds the web app into dist/. Needs: rustup target add wasm32-unknown-unknown,
# cargo install wasm-bindgen-cli --version 0.2.130
set -eu
cd "$(dirname "$0")"
cargo build --release -p bioreso-app --target wasm32-unknown-unknown
rm -rf dist
mkdir -p dist/fonts
wasm-bindgen --target web --remove-name-section --remove-producers-section --no-typescript --out-dir dist target/wasm32-unknown-unknown/release/bioreso_app.wasm
cp app/index.html app/style.css dist/
cp app/assets/fonts/* dist/fonts/
cp app/assets/BODY-LICENSE.md dist/BODY-LICENSE.txt
# New names for new contents, so that no browser keeps an old version.
build=$(cat dist/bioreso_app_bg.wasm dist/bioreso_app.js dist/style.css | sha256sum | cut -c1-12)
sed -i "s/BUILD/$build/g" dist/index.html
