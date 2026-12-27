# Torus Studio

The standalone Rust visualizer builds as a Windows application and a static WebAssembly site. Both run the same egui controls, audio analysis, modulation, camera and two-pass WGSL renderer. No accounts, cloud processing, payments, Node.js or database setup is required. The original Next.js app lives separately in `apps/visualizer`.

## Play

Select **Play demo** or **Open audio**. Use **Mic** for live input. On Windows, **System** listens to the default output mix. In a supported browser, **Tab audio** opens the screen picker. Pick a tab and enable audio sharing. Capture audio is analyzed locally and never monitored through the speakers.

## Mix individual layers

Select **Layers** or press **L**. Choose a scene at the top of the mixer or use the arrow keys. Each of the ten scenes keeps eight independent settings. For Cosmic Mandala and Lava Choir, select **3D** on the Scene tab to use Layers. The Classic versions keep their original responses.

The links below open fresh performances with a suggested palette. Your saved look remains available under **Restore**. Switching scenes inside a performance keeps the palette and the music playing.

| Scene | Try listening for |
| --- | --- |
| [Helix](https://beta.torus.wtf/#helix) | Harmony connects the strands with ladder bonds. Kicks send charge packets through the weave. |
| [Bloom](https://beta.torus.wtf/#bloom) | Voice reveals leaf veins. Hi-hats scatter pollen. Louder sections send petals drifting away. |
| [Vortex](https://beta.torus.wtf/#vortex) | A lead brings out the photon ring. Kicks pull the spiral inward, and snares send plasma forks across it. |
| [Cosmic Mandala](https://beta.torus.wtf/#cosmic-mandala) | Voice reveals sacred geometry. Kicks launch energy rings and a drop unfolds fractal blooms. |
| [Flow Field](https://beta.torus.wtf/#flow-field) | Hi-hats stir fireflies. A snare skips stones across the current, and tension raises aurora folds. |
| [Torus Field](https://beta.torus.wtf/#torus-field) | Mids reveal braided bands over liquid metal. When the bands of sound move together, prism shards fly out. |
| [Volumetric Waveform](https://beta.torus.wtf/#volumetric-waveform) | The ribbon traces the audio waveform. Highs reveal spectrum fins, and harmony draws interlaced threads. |
| [Tunnel](https://beta.torus.wtf/#tunnel) | Snares chase lights through the gates. A lead draws ribbon rails, and tension opens the warp iris. |
| [Lava Choir](https://beta.torus.wtf/#lava-choir) | Kicks pull satellite droplets away. Voice lights filaments inside the core and a drop triggers a supernova. |
| [Plasma Globe](https://beta.torus.wtf/#plasma-globe) | Snares fork the lightning. Voice brings up magnetic loops and Harmony reveals the aurora veil. |

Use the eye to mute a layer, drag its percentage to mix it, or double-click to type up to 200%. Click the triangle to preview a hit even in silence. Select a name to open that layer. **Solo** isolates it until you leave its editor. The background, camera and screen effects remain active. **Reset** restores that layer’s settings. **Reset layers** restores all eight for the current scene.

Choose a **Signal** and watch the input marker on **Threshold**. Move the threshold just above the quieter sounds you want to ignore. Use **Attack** to soften the start and **Release** to set how long the response lasts.

- **Continuous** keeps the layer visible. The signal drives its movement.
- **Reveal** brings it into view while the signal is strong and fades it out when the signal falls.
- **Burst** plays a single event when the signal crosses the threshold. A held note won't repeat it. Let the event finish and the signal fall before triggering another.

For a second signal, select **+ Modulate amount** in a layer. For example, set **Fractal blooms** to **Continuous** with **Amount** at 0%. Add a route, choose **Snare** and **Pulse**, then raise depth to 100%. The blooms appear on snare hits while the original signal controls their movement. You can also select **Modulation → Layer amount**, then choose the scene and the layer. The route affects only that scene. Save your look to keep all ten mixes and the extra routes.

## Fly through Cosmic Mandala

Select **Scene → Cosmic Mandala → 3D**. Drag across the scene to orbit, then release to ease back to the camera path. Press **D** or click **Fly through** for one continuous pass through all three openings. The camera arrives at a second instance of the same flower. **Classic** recalls the previous flat Mandala.

**Auto flight** is on by default. Cinematic holds a wider view between passes. Dive launches more often. Turn Auto flight off to cue each pass yourself or add a **Drop → Fly through** route. A new cue during a flight is ignored. Camera speed affects timing within a bounded range so a slowdown can’t strand the camera between rings.

Each of the 24 petals has a spring at the hinge and a flexible tip. **Primary petals** moves the inner and outer crowns in opposing directions. **Secondary petals** controls the middle crown. **Layer spacing** changes the distance between crowns.

In **Modulation**, select **Inner fold**, **Middle fold** or **Outer fold** as the target. Choose **All eight** or a single numbered petal. A pale edge marks the selected petal while editing. Its number stays with it as the crown rotates. Positive depth curls the petal toward the camera. Negative depth opens it. For example, try Voice on middle petal 2 at +35% and Snare on middle petal 6 at −45% with Pulse. A single-petal route adds to the crown’s current setting.

## Play Lava Choir in 3D

Choose **Scene → Lava Choir → 3D** and drag across the scene to orbit. Try the **Ember** palette with **Cinematic** motion. The camera leaves room for the droplets to separate at the default zoom. **Classic** returns to the earlier spring animation.

Four soft bodies share a smooth surface wherever they touch. **Molten core** controls the main mass, **Tendrils** stretches its necks and **Satellite droplets** pulls the bodies apart. Each droplet keeps moving after the attack, then rejoins the core. With Satellite droplets enabled and above 0%, tap a body meter to split that body or press **B** to cue all four, even in silence.

**Stretch** lengthens the necks. **Split force** sets how hard the music pulls droplets away. **Cohesion** increases the pull back toward the center. All three accept modulation. To cue a split from a different signal, choose **Modulation → Split choir** and set **Body** to one voice or **All four**. A cue gives that body about one second of motion to split and return before another cue can fire. Speed affects this interval.

## Shape a performance

- **Scene** opens on Cosmic Mandala. Eightfold crowns counter-rotate over the nebula. Open Layers to edit individual elements. Try Flow Field, Torus Field, Volumetric Waveform, Tunnel, Lava Choir, Plasma Globe, Helix, Bloom or Vortex. Wave height appears on the waveform scene.
- **Style** controls the screen effect, brightness, glow, hue, camera, background and accents. Choose Still, Drift, Orbit, Dive, Cinematic or Flow for the camera. Nebula, Starfield, Aurora and Glow each have their own light and speed controls. Select None for a black backdrop.
- **Modulation** supports twelve independent routes. Choose a route, then pick a signal from the menu or click a live meter. Hover over a meter for its meaning. A checked route is active. Click the cross to remove it.
- **Double-click a number** to type beyond its slider range, then press Enter. For example, type 325 for 325% Reactivity. Numeric limits are shown on hover. Positive or negative depth adds to the base value. A depth of 50% adds up to 0.5× on a speed control or 50 percentage points on a percent control. Routed controls show a live value and a moving marker.
- **Save look** stores one setup on the current device, including the routes. **Restore** recalls it. Older looks retain their saved settings and routes. Missing controls use defaults. **Defaults** loads the new Mandala setup without overwriting the saved look. Classic Torus shows use a separate format.

### Try these routes

| Signal | Target | Response | Result |
| --- | --- | --- | --- |
| Impact | Style amount | Sharp | The default Octagram Bloom starts at 0%, peaks at up to 74% on a strong attack and fades quickly. |
| Swell | Camera speed | Linear | The default Cinematic camera builds from 0.62× toward 1.97×. Changing speed keeps the current position. |
| Kick | Zoom | Pulse | Set depth to 12%, threshold to 60% and release to 0.18 s for a short camera punch. |
| Snare | Emitter burst | Pulse | A 100% depth with a 0.3 s release sends particles out on snare accents. |
| Tension | Brightness | Soft | Try −20% depth to dim a build-up. |
| Drop | Split choir | Threshold crossing | Choose All four to scatter the droplets. Try Snare with Body 3 for a smaller accent. |
| Drop | Next shot | Threshold crossing | A crossing cuts to a new camera position. Cooldown limits repeat cuts. |

Linear follows the input, Soft lifts quiet sounds, and Sharp favors peaks. Gate stays open while the signal is high. Pulse fires once on the rising edge. Release is the time for the envelope to fall to about 37% without new input. The scene, palette, style and shot actions use threshold and cooldown directly.

| Key | Action |
| --- | --- |
| Space | Start the demo, play or pause a file, or stop capture |
| Left and right arrows | Change scene |
| L | Toggle Layers for the current scene |
| D | Fly through the 3D Mandala |
| B | Split all four bodies in 3D Lava Choir |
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

To check the 64 layers in the shared single-pass renderer on a GPU, run `cargo test --release --locked --lib layer_pixels -- --ignored`. Set `TORUS_LAYER_SHEET=1` to also write `target/layer-sheet.png`. The rows follow scene order, skipping the two dedicated 3D renderers. Columns follow the layer list, followed by the combined preview.

The Windows build creates `target/release/torus.exe` with the demo embedded. Native decoding is capped at 512 MiB of decoded stereo audio per file (about 23 minutes at 48 kHz).

For the browser build, enable `wasm32-unknown-unknown` with rustup. Run `bash build-web.sh` on Linux, or run `./build-web.ps1` on Windows with wasm-bindgen CLI 0.2.114 installed. Serve `dist/` over HTTPS or localhost. The browser needs WebGPU. The only JavaScript is the loader and generated bindings. The bundled demo is the existing Torus demo.

## Beta deployment

The beta uses a separate Vercel project with `studio` as the root. The framework preset is Other. The build script sets up the Rust target, bundles Wasm and copies the static assets to `dist`. Pushes to `codex/torus-studio` update [beta.torus.wtf](https://beta.torus.wtf) via the Git integration. Keep the beta branch separate from the classic site’s production branch.

## Scope

The analyzer combines a 2,048-sample FFT with recent level, onset and rhythm history for 23 signals. Voice, instrument, Harmony and phrase labels are acoustic estimates from the mix. Sounds with overlapping frequencies can activate the same signal. Gather and Echo need a regular beat, and Drop needs a preceding build. Low display frame rates can miss very short hits. It has no full song analysis, video encoding or separate Projector window yet. It exports stills. Device capture depends on browser and operating system support.
