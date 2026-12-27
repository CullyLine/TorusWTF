# Torus Studio

The standalone Rust visualizer builds as a Windows application and a static WebAssembly site. Both run the same egui controls, short-window FFT analysis and WGSL shader. No accounts, cloud processing, payments, Node.js or database setup is required. The original Next.js app lives separately in `apps/visualizer`.

## Play

Select **Play demo** or **Open audio**. Use **Mic** for live input. On Windows, **System** listens to the default output mix. In a supported browser, **Tab audio** opens the screen picker. Pick a tab and enable audio sharing. Capture audio is analyzed locally and never monitored through the speakers.

Switch between Helix, Bloom and Vortex. Adjust reactivity, speed, zoom, twist and glow. **Save look** stores one setting on the current device. **Restore** recalls it. The new settings are independent of classic Torus shows.

| Key | Action |
| --- | --- |
| Space | Start the demo, play or pause a file, or stop capture |
| Left and right arrows | Change scene |
| F | Full screen |
| H | Hide controls |
| Escape or click the clean view | Return to the editor |
| S | Save a PNG of the visual without controls |

## Build

Run commands in this directory with stable Rust and the native C++ build tools for your platform. Windows builds use the MSVC toolchain and Windows SDK.

```sh
cargo test --release --locked --lib
cargo run --release --locked --bin torus
```

The Windows build creates `target/release/torus.exe` with the demo embedded. Native decoding is capped at 512 MiB of decoded stereo audio per file (about 23 minutes at 48 kHz).

For the browser build, enable `wasm32-unknown-unknown` with rustup. Run `bash build-web.sh` on Linux, or run `./build-web.ps1` on Windows with wasm-bindgen CLI 0.2.114 installed. Serve `dist/` over HTTPS or localhost. The browser needs WebGPU. The only JavaScript is the loader and generated bindings. The bundled demo is the existing Torus demo.

## Beta deployment

The beta uses a separate Vercel project with `studio` as the root. The framework preset is Other. The build script sets up the Rust target, bundles Wasm and copies the static assets to `dist`. Keep the beta branch separate from the classic site's production branch.

## Scope

This build measures bass, mids, treble and bass transients using the latest 2,048 samples. It has no full song analysis, video encoding or separate Projector window yet. It exports stills. Device capture depends on browser and operating system support.
