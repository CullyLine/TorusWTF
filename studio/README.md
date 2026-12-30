# Torus Studio user guide

[Open Torus](https://torus.wtf/) · [Project overview and builds](../README.md) · [How the Rust engine works](../docs/architecture.md)

Choose **Play demo** at the bottom of the screen. Press **L** to open **Layers**, then click the triangle beside a layer to see what it adds. Try **Cosmic Mandala → Fractal blooms** to see a burst that normally waits for a musical drop.

## Choose audio

| Input | How to use it |
| --- | --- |
| **Open audio** | Pick a local file. Drag the playhead to revisit a passage. Muting the player keeps the visuals moving. |
| **Mic** | Allow microphone access to follow live music in the room. |
| **Tab audio** on the web | Choose a playing tab in the sharing dialog and enable **Share tab audio**. Availability depends on the browser and operating system. |
| **System** on Windows | Capture the mix from your default playback device. |

Torus analyzes audio on your device. It leaves live inputs out of its speaker output to avoid feedback. Press **Space** to stop a live input.

The web app needs WebGPU and graphics acceleration. If a file won't play, try a WAV or MP3. Browser codecs vary. On desktop, the file picker also lists FLAC, OGG, M4A, AAC and AIFF. The desktop player decodes up to 512 MiB of stereo audio per file, about 23 minutes at 48 kHz.

## Choose a scene

Use **Scene → Visualizer**, the picker at the top of **Layers**, or the arrow keys. Switching visualizers keeps the music and palette. The links below start a fresh setup with a suggested palette when the page loads. **My Presets** still holds any setups you saved here.

| Scene | Try listening for |
| --- | --- |
| [Helix](https://torus.wtf/#helix) | Harmony connects the strands with ladder bonds. Kicks send charge packets through the weave. |
| [Bloom](https://torus.wtf/#bloom) | Voice reveals leaf veins. Hi-hats scatter pollen. Louder sections send petals drifting away. |
| [Vortex](https://torus.wtf/#vortex) | A lead brings out the photon ring. Kicks pull the spiral inward, and snares send plasma forks across it. |
| [Cosmic Mandala](https://torus.wtf/#cosmic-mandala) | Voice reveals sacred geometry. Kicks launch energy rings and a drop unfolds fractal blooms. |
| [Flow Field](https://torus.wtf/#flow-field) | Hi-hats stir fireflies. A snare skips stones across the current, and tension raises aurora folds. |
| [Torus Field](https://torus.wtf/#torus-field) | Mids reveal braided bands over liquid metal. When the bands of sound move together, prism shards fly out. |
| [Volumetric Waveform](https://torus.wtf/#volumetric-waveform) | The ribbon traces the audio waveform. Highs reveal spectrum fins, and harmony draws interlaced threads. |
| [Tunnel](https://torus.wtf/#tunnel) | Snares chase lights through the gates. A lead draws ribbon rails, and tension opens the warp iris. |
| [Lava Choir](https://torus.wtf/#lava-choir) | Kicks pull satellite droplets away. Voice lights filaments inside the core and a drop triggers a supernova. |
| [Plasma Globe](https://torus.wtf/#plasma-globe) | Snares fork the lightning. Voice brings up magnetic loops and Harmony reveals the aurora veil. |

## Mix eight layers

Every scene has its own eight layers. In Cosmic Mandala and Lava Choir, choose **3D** on the **Scene** tab for layer controls. **Classic** uses the original animation.

- Click the eye to mute a layer. Drag its percentage to mix it or double-click to enter up to 200%.
- Select a name to edit the layer. **Solo** isolates it until you leave the editor. **Preview** plays a hit even in silence. Keep the layer enabled with its amount above zero to preview it.
- Choose a **Signal** and watch the input marker on **Threshold**. Place the threshold just above the quieter sounds you want to ignore. **Attack** softens the start. **Release** sets the fade.
- **Reset** restores the selected layer. **Reset layers** restores the current scene's eight settings. Extra modulation routes remain in **Modulation**.

| Mode | What happens |
| --- | --- |
| **Continuous** | The layer stays visible at its current amount. The signal drives its motion. |
| **Reveal** | The layer appears above the threshold and fades away as the signal falls. |
| **Burst** | One crossing starts one animation. It must finish and the signal must fall before another crossing can trigger it. |

If an accent rarely appears, open **Modulation** and check **Live signals** during the passage. Voice, Harmony and the instrument signals are estimates from the full mix. **Drop** needs a build followed by a strong bass return. Try **Kick** or **Snare** for more frequent hits.

## Shape the whole scene

In **Scene**, try raising **Punch** for stronger hits or **Intensity** for more movement on sustained sounds. Lower **Zoom** to leave room around the subject. In Volumetric Waveform, use **Wave height** to reduce the peaks. Double-click a slider value to type past its usual range, then press **Enter**. For example, type 325 for 325% Reactivity.

### Layer screen effects in Style

In **Style → Screen**, choose **Octagram Bloom** and set **Style amount** to 0%. For a kaleidoscope that opens on a hit, edit the **Impact → Style amount** route in **Modulation** to use **Soft**, 150% depth and a 0.46 second release.

For running color, choose **Paint Spill** in the same **Effect** menu. Bright shapes pick up glossy mint, pink and violet paint. Bass and kicks stretch the drips, mids bend their edges, and strong impacts and snares throw off small gold droplets. **Hue shift** rotates the colors.

- [Preview Paint Spill on Cosmic Mandala](https://beta.torus.wtf/#paint-spill). The mix starts at 87% with **Impact** adding up to 55 percentage points. Press **Play demo** or open a track. Use **+ Save** to keep the mix.
- For splashes that appear only on hits, start at 0% and try the **Soft** route above. For a thinner coat between beats, start around 40%.

Under **Accents**, choose a **Glitch** and press **Preview**. Try **Digital Tear** for sideways jolts, **RGB Fracture** for split colors, **Signal Loss** for interference, **Datamosh** for lingering fragments or **Reality Break** for fractured geometry. Glitches work alongside the screen style.

Leave **Glitch amount** at 0% and select **+ Bass Impact** for brief bursts. This adds a Pulse route for low hits that stand out from the recent groove. Choose **Edit Bass Impact** to adjust it. For more frequent hits, change the signal to **Kick**. For attacks across the spectrum, use **Impact**.

| Control | Try this |
| --- | --- |
| Feedback | Route Afterglow here to leave trails after a loud passage. |
| Shockwave | Select **Preview shockwave** to send a ripple across the screen. Route Drop here with Pulse to time it to the music. |
| Time warp | Move from live at 0% through slow motion to a freeze at 100%. At 200%, the scene rewinds up to two seconds and holds. Return to 0% to catch up. Audio keeps playing. |
| Flash, Emitter burst, Focus blur | Add a flash, release particles or soften the image for a moment. |

Back in **Style → Screen**, choose the camera motion. Under **Scene changes**, choose a **Transition** and switch visualizers with the arrow keys. Try **Dissolve**, **Singularity** or **Portal**. Choose **Cut** to switch immediately.

### Mix the background

In **Style → Background**, set **World** to **Infinite Mandala**. Select **Sacred lace**, set **Signal** to **Harmony** and choose **Reveal**. Adjust **Threshold** until the pattern appears on chords. Use the eye, percentage and preview triangle to mute, mix and test each layer.

Each world remembers its three layers, including their modes, signals and timing. **+ Modulate amount** adds a route to the same layer position in whichever world is active. For example, a route to **Sky • Detail** changes the second layer when you switch worlds.

Try **Liquid Cosmos**, **Neural Universe**, **Fractal Cathedral**, **Event Horizon**, **Bioluminescence**, **Digital Rain** or **Echoes**. **Nebula**, **Starfield**, **Aurora** and **Glow** also have independent layers. Choose **None** for a dark stage.

Adjust **Background light** and **Background speed** first. For more detail, increase **Density** or change **Background scale**. **Depth** controls parallax as the camera moves. Use negative **Rotation** to turn the other way. Raise **Gravity** to push particles outward on a kick and watch them settle back.

### Fly through Cosmic Mandala

Drag the scene to orbit and release to ease back to the camera path. Press **D** to fly through all three crowns. **Auto flight** schedules passes in Cinematic and Dive. Turn it off to cue each pass yourself or use a **Drop → Fly through** route. Cues during a flight are ignored.

**Primary petals** controls the inner and outer crowns. **Secondary petals** controls the middle crown. Set **Layer spacing** to change the distance between them. In **Modulation**, target **Inner fold**, **Middle fold** or **Outer fold**, then choose **All eight** or a numbered petal. Try Voice on middle petal 2 at +35% and Snare on middle petal 6 at −45% with Pulse. A pale edge marks the selected petal.

### Split Lava Choir

Try the **Ember** palette with **Cinematic** motion. Enable **Satellite droplets** and raise its amount above zero. Tap a body meter to split that body or press **B** to split all four. Each needs time to rejoin before another cue can fire.

**Stretch** lengthens the necks, **Split force** pulls droplets farther away and **Cohesion** draws them back. To cue just one body on a snare hit, choose **Snare → Split choir → Body 3** in Modulation.

## Route a second signal

A modulation route uses a signal to change a control or trigger an action. The twelve slots are shared across the look. To make flowers appear on snare hits while another signal drives their movement, try this in 3D Cosmic Mandala.

1. Open **Layers → Fractal blooms**. Choose **Bass** and **Continuous**. Set **Amount** to 0%.
2. Select **+ Modulate amount**. Torus fills in the scene and layer.
3. Set the route's signal to **Snare**, response to **Pulse** and depth to 100%. Try a release of 0.3 seconds.
4. Adjust the threshold while watching the snare meter. Uncheck the route to compare.

**Linear** follows the input. **Soft** lifts quieter sounds and **Sharp** favors peaks. **Gate** stays open above the threshold. **Pulse** fires on a rising edge. Positive depth adds to the base value and negative depth subtracts. Actions such as **Next shot** use a threshold and cooldown.

| Signal → target | Try this |
| --- | --- |
| Impact → Style amount | The default Octagram Bloom starts at 0%. Sharp adds up to 74 percentage points on strong attacks. |
| Swell → Camera speed | The default Cinematic camera builds from 0.62× toward 1.97×. |
| Kick → Zoom | Use Pulse at 12% depth, 60% threshold and a 0.18 second release for a short push forward. |
| Tension → Brightness | Use Soft at −20% depth to dim a build. |

## Save a preset

Select **+ Save** at the bottom of the panel, enter a name and press **Enter**. Studio captures a thumbnail of the stage without the controls. The preset keeps the visual settings, all ten scene mixes, background layers and modulation routes. Audio stays out of the preset.

- Open **My Presets** and select a thumbnail or **Load**. Music keeps playing. Studio opens your last saved or loaded preset on the next visit unless you follow a scene link.
- Choose **Try Geometry Heaven II** or [open the mix on beta](https://beta.torus.wtf/#geometry-heaven-ii) to preview Cosmic Mandala with the kaleidoscope, bass glitches and shockwaves. Use **+ Save** if you want to keep it.
- Open **•••** to **Rename**, **Duplicate**, **Update**, **Export** or **Delete**. Confirm an update to replace the preset with your current settings. Deleting also requires confirmation.
- **Export** saves one preset as JSON. **Import** checks a JSON file and adds the preset to your library. Export favorites before clearing site data.

Each browser profile, site and desktop installation keeps its own library. Your earlier Studio setup appears as **Saved look**. **Scene → Defaults** resets the current controls without changing your library.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| Space | Start the demo, play or pause a file, or stop capture |
| Left or right arrow | Change scene |
| L | Toggle Layers |
| D | Fly through 3D Cosmic Mandala |
| B | Split all four bodies in 3D Lava Choir |
| F | Toggle full screen |
| H | Hide or show controls |
| Escape | Return to the editor |
| S | Save a PNG without controls |

On a narrow screen, tap the sliders icon in the top corner to open the panel. Tap the clean view to bring the controls back. Torus exports still images.
