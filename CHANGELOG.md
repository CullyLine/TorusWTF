# Torus Studio release notes

## Beta — Local presets, screen accents and backgrounds

- [**Paint Spill**](https://beta.torus.wtf/#paint-spill) adds music-driven drips and splashes to all ten visualizers. Choose it in **Style → Screen → Effect**.
- **Scene → Visualizer** picks the scene. **+ Save** stores a named preset with a stage thumbnail. Open **My Presets** to load, edit, export or import a preset. The previous single save appears as **Saved look**.
- Try **Geometry Heaven II** for a Cosmic Mandala mix with Octagram Bloom, bass-triggered RGB Fracture and a shockwave on drops.
- **Bass Impact**, the 24th live signal, detects unusually strong bass hits. Use it to trigger one of five glitch effects independently of the screen style.
- **Style** adds feedback trails, shockwaves, time warp and transitions between scenes. The twelve backgrounds each have three independent layers.

## 0.1.0 — Rust Studio

The first live Studio release shares one Rust engine across the desktop application and the WebAssembly website.

- Ten scenes have independent eight-layer mixes. Assign signals, preview a hit, solo a layer, or adjust the threshold, attack and release.
- Twelve modulation routes can change visual controls or cue an action.
- Cosmic Mandala has hinged petals and camera flights. Lava Choir has four soft bodies that split and rejoin.
- Play local files, the bundled demo, a microphone, supported browser tab audio or Windows system audio.
- Save a look locally and export a PNG without the controls.

### Moving to Studio

Studio focuses on live visuals. It cannot import show files from the app that preceded Studio. Recreate the mix and choose **+ Save**. Each site stores its own library.

The new app omits accounts, payments, Conductor, Transcriber, the separate Projector window and video export. For help with earlier account records, see [privacy and support](https://torus.wtf/privacy/).

Earlier changes remain in the [release history before Studio](https://github.com/CullyLine/TorusWTF/blob/6b0633ea21d86003731e5bf89c0ab4f7d9c0a61e/CHANGELOG.md).
