#!/usr/bin/env bash
# Vercel runs this with studio/ as its project root.
set -euo pipefail
cd "$(dirname "$0")"

target=wasm32-unknown-unknown
bindgen_version=0.2.114 # Must match the exact wasm-bindgen crate in Cargo.toml.
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
mkdir -p tools

download() {
  curl --fail --silent --show-error --location --retry 3 --proto '=https' "$1" -o "$2"
}

if ! command -v rustup >/dev/null; then
  download https://sh.rustup.rs tools/rustup-init.sh
  sh tools/rustup-init.sh -y --no-modify-path --profile minimal --default-toolchain stable --target "$target"
elif ! rustup run stable rustc --version >/dev/null 2>&1; then
  rustup toolchain install stable --profile minimal --no-self-update --target "$target"
else
  rustup target add "$target" --toolchain stable
fi
export RUSTUP_TOOLCHAIN=stable

if [[ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $bindgen_version" ]]; then
  # Pin the checksum of the official prebuilt CLI so CI needn't compile a host tool.
  case "$(uname -sm)" in
    'Linux x86_64') sha=ce21be002bdbc22ede2a5cf250cb801d2106956fc3c529c75d9452729db3490c ;;
    'Linux aarch64') sha=39103878ad3c0016f2d04b7b4a6206c974240286852abac5736d017a43703958 ;;
    *) echo "Install wasm-bindgen-cli $bindgen_version before building on this host." >&2; exit 1 ;;
  esac
  package="wasm-bindgen-$bindgen_version-$(uname -m)-unknown-linux-musl"
  archive="tools/$package.tar.gz"
  download "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$bindgen_version/$package.tar.gz" "$archive"
  printf '%s  %s\n' "$sha" "$archive" | sha256sum --check -
  tar -xzf "$archive" -C tools "$package/wasm-bindgen"
  export PATH="$PWD/tools/$package:$PATH"
fi
wasm-bindgen --version

cargo build --locked --target "$target" --lib --profile web
mkdir -p dist
wasm-bindgen --target web --out-dir dist --out-name torus --no-typescript \
  "${CARGO_TARGET_DIR:-target}/$target/web/torus_studio.wasm"
cp index.html assets/demo.mp3 dist/
cp -R public/. dist/
