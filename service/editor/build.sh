#!/bin/sh
# Makes the app for browsers, for the server to hand out: service/editor/build.sh [folder]. Say that folder to the server with
# EXCALIPANEL_EDITOR. It needs Rust with the target wasm32-unknown-unknown, and gets the rest by itself. Only
# brotli or node have to be there already for the smallest files. FEATURES=browser-tests makes the one for service/tests/browser, which nobody else should get.
set -eu
cd "$(dirname "$0")/../.."
out="${1:-target/editor}"
tools="${TOOLS:-target/editor-tools}"
target="${CARGO_TARGET_DIR:-target}"
mkdir -p "$out" "$tools"
rm -f "$out"/*

binaryen=133
# this one has to be of the same version as in the app
version="$(sed -n '/^name = "wasm-bindgen"$/{n;s/version = "\(.*\)"/\1/p;}' Cargo.lock)"
bindgen="${WASM_BINDGEN:-$tools/wasm-bindgen-$version}"
if [ ! -x "$bindgen" ]; then
  name="wasm-bindgen-$version-$(uname -m)-unknown-linux-musl"
  echo "Getting wasm-bindgen $version"
  if curl -fsSL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$version/$name.tar.gz" -o "$tools/$name.tar.gz"; then
    tar -xzf "$tools/$name.tar.gz" -C "$tools" "$name/wasm-bindgen"
    mv "$tools/$name/wasm-bindgen" "$bindgen"
    rm -r "$tools/$name" "$tools/$name.tar.gz"
  else
    cargo install wasm-bindgen-cli --version "$version" --locked --root "$tools/cargo"
    mv "$tools/cargo/bin/wasm-bindgen" "$bindgen"
  fi
fi

cargo rustc --locked --lib --crate-type cdylib --profile editor --target wasm32-unknown-unknown --features "${FEATURES:-}" ${JOBS:+-j "$JOBS"}
"$bindgen" --target web --no-typescript --out-name excalipanel --out-dir "$out" "$target/wasm32-unknown-unknown/editor/excalidraw_rs.wasm"

if [ -n "${QUICK:-}" ]; then
  # while working on it
  cp service/editor/index.html service/editor/editor.js service/editor/editor.css service/editor/page.js "$out"
  exit
fi

optimize="${WASM_OPT:-$tools/wasm-opt-$binaryen}"
if [ ! -x "$optimize" ]; then
  echo "Getting wasm-opt $binaryen"
  if curl -fsSL "https://github.com/WebAssembly/binaryen/releases/download/version_$binaryen/binaryen-version_$binaryen-$(uname -m)-linux.tar.gz" -o "$tools/binaryen.tar.gz"; then
    tar -xzf "$tools/binaryen.tar.gz" -C "$tools" "binaryen-version_$binaryen/bin/wasm-opt"
    mv "$tools/binaryen-version_$binaryen/bin/wasm-opt" "$optimize"
    rm -r "$tools/binaryen-version_$binaryen" "$tools/binaryen.tar.gz"
  elif command -v npm >/dev/null && npm install --prefix "$tools" --no-save --no-audit --no-fund --ignore-scripts binaryen@134.0.0; then
    # the same, but it takes some minutes
    optimize="$tools/node_modules/.bin/wasm-opt"
  fi
fi
if [ -x "$optimize" ]; then
  "$optimize" -Os --strip-debug --strip-producers --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue \
    "$out/excalipanel_bg.wasm" -o "$out/small.wasm" && mv "$out/small.wasm" "$out/excalipanel_bg.wasm"
else
  echo "There's no wasm-opt, so it stays larger"
fi

cp service/editor/index.html service/editor/editor.js service/editor/editor.css service/editor/page.js "$out"
for f in "$out"/*.wasm "$out"/*.js; do
  gzip -9 -k -n "$f"
  if command -v brotli >/dev/null; then
    brotli -q 11 -f "$f"
  elif command -v node >/dev/null; then
    node -e 'const z=require("zlib"),f=require("fs"),n=process.argv[1],b=f.readFileSync(n);f.writeFileSync(n+".br",z.brotliCompressSync(b,{params:{[z.constants.BROTLI_PARAM_QUALITY]:11,[z.constants.BROTLI_PARAM_LGWIN]:24,[z.constants.BROTLI_PARAM_SIZE_HINT]:b.length}}))' "$f"
  fi
done
ls -l "$out"
