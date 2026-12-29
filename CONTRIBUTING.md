# Contributing to Torus Studio

[Open an issue](https://github.com/CullyLine/TorusWTF/issues/new/choose) to report a problem or suggest an idea. For a visual issue, a scene name, a layer and a timestamp in the bundled demo make the problem much easier to reproduce. Report security issues privately using [SECURITY.md](SECURITY.md).

## Get started

The desktop and browser apps share a Rust crate in `studio/`. Install stable Rust with rustup. For a Windows desktop build, use the MSVC toolchain with the C++ build tools and Windows SDK.

```sh
cd studio
rustup component add rustfmt clippy
cargo run --release --locked --bin torus
```

Choose **Play demo**. Press **L** to open Layers, then select a layer name to change its signal. The [user guide](studio/README.md) covers the controls. The [architecture guide](docs/architecture.md) maps them to the Rust and WGSL source.

## Run the browser version

Run the remaining commands from `studio/`. Add the WebAssembly target with `rustup target add wasm32-unknown-unknown`.

- On Linux, run `bash build-web.sh`. The script installs the matching wasm-bindgen CLI locally when needed.
- On Windows, install the CLI with `cargo install wasm-bindgen-cli --version 0.2.114 --locked`, then run `./build-web.ps1` in PowerShell.

Serve `dist/` over localhost. If you have Python 3, run `python -m http.server 8000 --bind 127.0.0.1 --directory dist` and open [the local app](http://127.0.0.1:8000/) in a WebGPU-capable browser. Rebuild and reload after making changes.

## Check your work

```sh
cargo fmt --check
cargo clippy --release --locked --all-targets --no-deps -- -D warnings
cargo test --release --locked --lib
cargo clippy --locked --profile web --target wasm32-unknown-unknown --lib --no-deps -- -D warnings
```

Add a regression test for changed logic. For shader changes, check the scene with the demo and in silence. On a machine with a GPU adapter, `cargo test --release --locked --lib layer_pixels -- --ignored` renders each layer of the eight single-pass scenes in isolation and checks that muting everything clears the foreground.

For preset changes, use a test browser profile. Save two different mixes, load one during playback, then reload the page. Export and import a preset and compare the scene, background layers and routes. Keep earlier Studio saves readable when adding controls or live signals.

## Share a change

Work on a branch and describe the change in a pull request. Include how you tested it, which builds you tried, and how to reproduce any visible difference. Update the guide if controls or behavior change.

Keep the [project principles](PRINCIPLES.md) in mind. Please discuss changes to those principles or new dependencies in an issue first. Contributions use the project's [AGPL-3.0-or-later license](LICENSE). Everyone participating follows the [code of conduct](CODE_OF_CONDUCT.md).
