# Working on Torus Studio

The app lives in `studio/`. Run Cargo and the web build scripts from there. See [CONTRIBUTING.md](CONTRIBUTING.md) for setup and [the architecture guide](docs/architecture.md) for the path from audio to pixels.

## Find the change

- `src/lib.rs` runs the shared app. The desktop entry point is `src/main.rs`. The browser loader in `index.html` starts the WebAssembly build.
- `src/native_audio.rs` and `src/web_audio.rs` handle input and playback. Signal extraction lives in `src/analysis.rs`. Keep audio processing on the device.
- `src/catalog.rs` defines the eight layers for each scene. Their order matches the indices in the WGSL shaders. Keep saved mix keys and signal indices stable when extending the catalog.
- `src/layers.rs` handles timing for the eight foreground layers and the three layers per background. `src/engine.rs` applies modulation. Check `src/engine/effects.rs` for screen accents and background motion, and `src/engine/rewind.rs` for time warp.
- `src/look.rs` validates settings. `src/ui/presets/library.rs` manages named presets, imported JSON and migration from the original single save.
- `src/render.rs` assembles the shaders. Keep the Rust `Frame` layout in sync with `Globals` in `src/globals.wgsl`.

## Check a change

```sh
cargo fmt --check
cargo clippy --release --locked --all-targets --no-deps -- -D warnings
cargo test --release --locked --lib
cargo clippy --locked --profile web --target wasm32-unknown-unknown --lib --no-deps -- -D warnings
```

The library tests validate WGSL and the uniform layout. On a machine with a GPU adapter, run `cargo test --release --locked --lib layer_pixels -- --ignored` for the eight scenes that share the single-pass renderer. Check the dedicated 3D Mandala and Lava Choir renderers in the app.

Use **Play demo** and press **L** to check a layer in context. Try **Solo** and **Preview** with playback paused. Switch visualizers and backgrounds and confirm that each mix survives. After changes to saved settings, test **+ Save**, reload, export and import using a test browser profile.

## Web builds

Build with `bash build-web.sh` on Linux or `./build-web.ps1` in PowerShell. Keep the wasm-bindgen CLI version aligned with `Cargo.toml` in both scripts. Cargo and the scripts generate `target/`, `tools/` and `dist/`.

Vercel builds from `studio/`. The `main` branch publishes to [torus.wtf](https://torus.wtf). The `codex/torus-studio` branch publishes to [beta.torus.wtf](https://beta.torus.wtf).
