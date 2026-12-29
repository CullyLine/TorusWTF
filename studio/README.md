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

Use **Scene → Preset**, the picker at the top of **Layers**, or the arrow keys. Switching scenes keeps the music and palette. The links below start a fresh look with a suggested palette when the page loads. **Restore** still recalls any look you saved here.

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

In **Style**, adjust brightness and glow, choose a screen effect and set the camera motion. For a quieter backdrop, turn down **Background light** or choose **None**. Nebula, Starfield, Aurora and Glow share light and speed settings.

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

## Save and perform

**Save look** replaces the one saved setup, including all ten mixes and their routes. **Restore** reloads it. **Scene → Defaults** resets the working look to Cosmic Mandala and leaves the saved copy intact. Each browser profile and site has its own storage. A look saved on the beta stays there. The desktop app keeps its own copy.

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
