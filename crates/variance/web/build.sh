#!/usr/bin/env sh
# Builds Variance for the browser into target/web (index.html, variance.js, variance_bg.wasm):
# a static folder that any web server, GitHub Pages included, can serve as it is. The website
# publishes it under app/ (site/build.py --app target/web).
#
# Needs the wasm32-unknown-unknown target (rustup target add wasm32-unknown-unknown) and the
# wasm-bindgen command of the same version as the wasm-bindgen crate in Cargo.lock
# (cargo install wasm-bindgen-cli --version <that version> --locked).
set -eu

root=$(cd "$(dirname "$0")/../../.." && pwd)
out="$root/target/web"
# Cargo stores host build scripts under <target-dir>/web for this profile. Keep those
# incremental build inputs outside the static directory that is refreshed below.
build_dir="$root/target/browser-build"

cargo build --manifest-path "$root/Cargo.toml" --locked --profile web \
  --target-dir "$build_dir" --target wasm32-unknown-unknown -p variance
rm -rf "$out"
wasm-bindgen --target web --no-typescript --remove-name-section --out-dir "$out" \
  "$build_dir/wasm32-unknown-unknown/web/variance.wasm"
cp "$root/crates/variance/assets/variance.png" "$out/"

# The page needs the size of the code (progress of the download) and a number that changes with
# it (a new version is never mixed with the files that a browser kept from the previous one).
size=$(wc -c < "$out/variance_bg.wasm" | tr -d ' ')
build=$(cat "$out/variance.js" "$out/variance_bg.wasm" | cksum | cut -d ' ' -f 1)
sed -e "s/__SIZE__/$size/" -e "s/__BUILD__/$build/" \
  "$root/crates/variance/web/index.html" > "$out/index.html"
echo "Browser version in $out ($size bytes of code)"
