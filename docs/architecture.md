# How Torus turns sound into motion

[Project overview](../README.md) · [User guide](../studio/README.md) · [Open Torus](https://torus.wtf/)

Torus Studio is a single [Rust crate](../studio/Cargo.toml). The desktop application and the browser run the same Rust code for the interface, audio analysis, modulation, camera and simulation. Rust also sets up the graphics pipelines through `wgpu`. The GPU runs shaders written in WGSL.

The browser build compiles the crate to WebAssembly. A small [HTML and CSS page](../studio/index.html) hosts the canvas. Its JavaScript module loads the generated `torus.js` bindings, initializes `torus_bg.wasm` and calls the Rust entry point. `wasm-bindgen` generates the bridge to browser APIs. The site serves static files, including the demo track. Playback and rendering run on the listener's device.

## One frame through the engine

The desktop [entry point](../studio/src/main.rs) starts an `eframe` window. The web entry point in [lib.rs](../studio/src/lib.rs) starts an `eframe` web runner on the canvas. Both create the same `Studio`. Its update loop requests the next frame continuously.

| Stage | What happens |
| --- | --- |
| Input | The platform audio adapter fills the latest 2,048 samples and reports the source, sample rate and playback state. |
| Analysis | [analysis.rs](../studio/src/analysis.rs) computes 24 live signals and 36 spectrum bars. |
| Modulation | [engine.rs](../studio/src/engine.rs) applies routes, handles scene changes and resolves the active layer amounts. |
| Simulation | [layers.rs](../studio/src/layers.rs) advances each envelope and its clock. The engine updates the camera, petal hinges or liquid bodies as needed. |
| Drawing | [ui.rs](../studio/src/ui.rs) lays out the stage and controls in `egui`. [render.rs](../studio/src/render.rs) draws the scene into a texture and applies the screen effect. |

## Where the two builds differ

The shared [audio interface](../studio/src/audio.rs) defines commands and playback status. Conditional compilation selects one host adapter.

- [Desktop audio](../studio/src/native_audio.rs) uses Symphonia to decode a local file or the embedded demo on a worker thread. CPAL plays the decoded stereo frames and handles microphone input. Windows system capture opens the default output device for loopback. Decoding stops at 2²⁶ stereo frames, or 512 MiB of sample data.
- [Browser audio](../studio/src/web_audio.rs) uses `web-sys` to drive an HTML audio element and Web Audio. A local file becomes a Blob URL. Two analyser nodes supply recent channel samples to Rust. Browser decoding determines codec support. Tab capture requests a display stream and immediately stops its video tracks. The remaining audio track feeds the analyser.

The analysis tap comes before playback volume. Muting a file leaves the input signal intact. Live capture has no monitoring path to the speakers. Audio chosen or captured by the user stays on the device.

## Reading the mix

The analyser removes the mean, applies a Hann window and uses RustFFT to transform the latest block. At 48 kHz, that block spans about 43 milliseconds. It compares band levels and spectral changes with recent history. The same input feeds several kinds of signal.

| Signals | Evidence used |
| --- | --- |
| Bass, Mids, Highs, Energy, Swell | Band power and loudness over different time spans |
| Kick, Snare, Hi-hat, Impact, Drums, Shimmer | Sudden spectral changes, frequency spread and decaying peaks |
| Bass Impact | Sudden low-frequency peaks that exceed the recent groove and carry enough of the overall mix |
| Voice, Bassline, Lead, Harmony | Harmonic structure, changing articulation and sustained tones |
| Section, Tension, Drop, Afterglow, Convergence, Silence | Changes relative to recent loudness, brightness and movement across bands |
| Gather, Echo | Timing predicted from repeated rhythmic attacks |

These estimates can overlap. For example, a sustained synth chord can activate both Lead and Harmony. A drop needs a sustained brightening with less bass followed by a strong bass return. The engine works with the latest audio window and history. Slow display updates can miss short transients. Changing sources, stopping playback or seeking across a large gap clears the history.

## From signals to independent layers

[The catalog](../studio/src/catalog.rs) defines ten scene names, link fragments, suggested palettes and the eight layer slots for each scene. Slot order matches the WGSL code. Each layer stores its signal, mode, amount, threshold, attack, release and enabled state. The [layer editor](../studio/src/ui/panel/layers_panel.rs) changes those settings.

A [look](../studio/src/look.rs) also holds up to twelve modulation routes. Each frame starts from the saved control values plus current edits. Routes add their contributions to a fresh working copy so they cannot accumulate drift. Actions such as a scene cut respond to threshold crossings and a cooldown. Layer amounts are resolved for the final scene after every route has run. This keeps a route tied to its chosen scene even when a later route switches visualizers.

Each layer compares its input with the threshold shown in the editor. A lower threshold for rearming prevents rapid toggling near the boundary. Continuous keeps a base presence, Reveal fades with the gate and Burst completes a timed event once per crossing. Solo suppresses the other outputs while their clocks advance. A scene change clears temporary audition state.

For example, set a layer to Continuous at 0% and route Snare to its amount using Pulse. Snare now controls when the layer appears. Its own signal still shapes the motion. The [control panel](../studio/src/ui/panel.rs) uses the same routing system for camera speed, screen effects, brightness and individual petals.

## Drawing a frame

Rust writes the `Frame` uniform buffer defined in [render.rs](../studio/src/render.rs). Its layout must match `Globals` in [globals.wgsl](../studio/src/globals.wgsl). Each layer contributes a four-component vector containing visibility, driven strength, burst progress and local motion time. The frame also carries camera data, colors, 128 waveform values and the spectrum bars.

- [The shared scene shader](../studio/src/scene.wgsl) dispatches eight layered scenes and the two Classic variants. Their shapes live in [orbit.wgsl](../studio/src/orbit.wgsl), [geometry.wgsl](../studio/src/geometry.wgsl) and [plasma.wgsl](../studio/src/plasma.wgsl).
- [Cosmic Mandala](../studio/src/render/mandala.rs) uses multisampled color and depth attachments. [Petal springs](../studio/src/folds.rs) drive 24 hinged petals. [The flight controller](../studio/src/flight.rs) moves the camera through the crowns.
- [Lava Choir](../studio/src/liquid.rs) advances four deformable bodies. [The liquid shader](../studio/src/liquid.wgsl) traces their combined surface along camera rays. [The scene shader](../studio/src/choir.wgsl) adds filaments, shockwaves and other accents.

Each of the twelve [backgrounds](../studio/src/background.wgsl) has a separate three-layer mix. Routes to Base, Detail or Particles apply to the corresponding slot of the active background. [The effects engine](../studio/src/engine/effects.rs) updates that mix, the glitch and shockwave pulses, and the scene transition. [Time warp](../studio/src/engine/rewind.rs) keeps a bounded history of scene uniforms. Replaying them leaves audio, live analysis and the effect clocks running.

All paths feed [post.wgsl](../studio/src/post.wgsl). Feedback, Datamosh and transitions use the previous image. The renderer alternates two textures and holds the outgoing image during a transition. [Echoes](../studio/src/render/echo.rs) samples six smaller captures from before the screen effects, so a delayed copy never contains its own reflection. [Snapshot capture](../studio/src/snapshot.rs) hides the controls for a frame, encodes a PNG in Rust and opens a desktop save dialog or a browser download.

[Paint Spill](../studio/src/render/paint.rs) allocates two small textures on its first visible frame. [The pigment shader](../studio/src/pigment.wgsl) samples bright regions of the stage and carries the previous pigment along a flow field. Its four channels store thickness, dye, fresh light and airborne drops. [The screen shader](../studio/src/paint.wgsl) draws the contours, shadows and highlights at display resolution. Setting the amount to zero skips the simulation and clears its history for the next hit. Only the final image enters feedback.

To compare the effect across all ten scenes, run `cargo test --release --locked --lib paint_pixels -- --ignored` in `studio/` with a GPU adapter. Set `TORUS_PAINT_SHEET=1` to write `target/paint-sheet.png` with the original image, quiet paint, a hit and the paint in motion.

## Local presets and compatibility

[look.rs](../studio/src/look.rs) validates scene indices, signal assignments, layers, routes and control ranges when it reads a look. Serde supplies defaults for missing fields in older Studio saves. Preserve existing scene and signal indices, layer order and serialized field names when changing the catalog.

The [preset library](../studio/src/ui/presets/library.rs) stores names, looks, optional stage thumbnails and the selected index. The browser uses `torus.studio.presets.v1` in local storage for the current origin. Desktop uses `presets.v1.json` in the application configuration directory. When a library is absent, the old `look.v1` entry appears as **Saved look**. An empty library stays empty after deletion.

Studio opens the last saved or loaded preset. A recognized scene fragment such as [#tunnel](https://torus.wtf/#tunnel) starts a fresh setup for that visit. Export serializes one preset without audio. Import validates the name, settings and thumbnail before adding it to the library.
