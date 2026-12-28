# RITMO-6

### Vintage spirit. Modern possibilities.

**A free and open-source six-voice drum machine by Geranium.**

**VST3 · CLAP · Standalone | Windows 64-bit · macOS (Apple Silicon + Intel) | GPL-3.0**

[Download Ritmo-6](https://github.com/CedricLawde/RITMO-6/releases/latest) · [Official website](https://www.geraniumproduction.be/ritmo6) · [User manual](https://cedriclawde.github.io/RITMO-6/)

![Ritmo-6 front panel](manual/panel.png)

## What is Ritmo-6?

Ritmo-6 is a virtual drum machine combining the character of vintage electronic rhythm machines with the creative possibilities of modern music production. Six independent percussion voices, four sound engines, an expressive step sequencer, a mixer and vintage-inspired effects make it both a rhythm instrument and a sound-design tool.

It can be used as a conventional drum machine, an electronic percussion synthesizer, a sample-based rhythm instrument or a tool for creating evolving rhythmic patterns.

## Why does Ritmo-6 exist?

While exploring instruments for an upcoming musical project, I wanted to revisit Ocet, a freeware drum machine released by Elektrostudio in 2009 and inspired by the pioneering EKO ComputeRhythm. It had a distinctive personality, but changes in music production software made it increasingly difficult to use in a modern environment.

What began as an attempt to rediscover the spirit of an old instrument gradually became something more ambitious. New musical needs emerged: greater control over sound, more expressive sequencing, subtle timing imperfections, independent sound engines, creative effects and sample playback.

Rather than simply recreating an existing instrument, Ritmo-6 developed its own identity. It was designed from a musician's perspective, with a particular interest in the imperfections and unexpected behaviours that make vintage electronic instruments inspiring.

## Four sound engines

Each of the six voices can independently use any of the four engines. Engines can be freely combined in the same kit, and each voice remembers its settings for every engine.

| Engine | Character |
| --- | --- |
| **MINI** | Punchy, Mini Pops-style electronic percussion |
| **ORIG** | The original Ritmo-6 synthesis engine, designed for versatile percussion and experimentation |
| **MP7** | Fifteen synthesized vintage rhythm-box instruments |
| **SAMPLE (SMPL)** | A WAV sample player with extensive sound-shaping controls |

![MP7 sound module](manual/module-mp7.png)

The MP7 engine includes Bass Drum, Snare 1, Snare 2, Rimshot, Claves, Cowbell, Small Bongo, Large Bongo, Conga, Hi-Hat, Cymbal 1, Cymbal 2, Tambourine, Guiro and Quijada. Its sounds are synthesized using Ritmo-6's own code, not recordings or code from other instruments.

![Sample playback module](manual/module-sample.png)

The SAMPLE engine accepts mono and stereo WAV files (stereo is mixed to mono), 8–32-bit integer or float, up to 10 seconds per voice. It supports drag-and-drop loading, pitch, decay, volume, attack, drive, reverse playback, draggable start/end points, pitch envelopes and resonant low-pass or high-pass filtering. Samples are embedded in projects, banks and module files.

Each voice has a dedicated module with randomization, reset, load and save functions. Sixteen factory kits plus dedicated MINI and MP7 kits provide starting points for sound design.

## An expressive step sequencer

The six-row, sixteen-step sequencer offers sixteen patterns per bank, with reset, copy, paste and randomization.

| Function | Description |
| --- | --- |
| NOTE | Traditional step programming, with drag-to-paint |
| MULTI | One to four triggers within a step |
| ACCENT | Dynamic emphasis on individual steps |
| PROB | Per-step triggering probability: 100, 75, 50 or 25% |
| LENGTH | Independent loop length of 1–16 steps per voice |
| SWING | Rhythmic groove adjustment |
| NUDGE | Per-voice timing offsets of up to half a step |
| TEMPO DRIFT | Subtle timing variations |
| SOUND DRIFT | Organic variations in sound |
| PAN RND | Random stereo positioning per hit |

Independent loop lengths allow polymetric patterns, while probability and repeated triggers introduce variation and complexity. A sixteen-slot pattern chain can play patterns sequentially or randomly, with a dedicated random chain generator.

## Designed to be imperfect

Electronic instruments do not always need to sound perfectly mechanical. Ritmo-6 embraces the subtle irregularities associated with vintage hardware: timing fluctuations, evolving sound parameters, random stereo positioning and dynamic saturation.

Its retrigger saturation system recreates progressive overload with closely spaced percussion hits. See [SATURATION.md](SATURATION.md) for technical details.

These features allow Ritmo-6 to be precise and predictable or organic and unstable, depending on the musical context.

## Vintage-inspired effects

![Effects panel](manual/fx.png)

Behind the front panel are four effects processors, with independent sends for each percussion voice.

| Effect | Description |
| --- | --- |
| Phaser | Vintage-style modulation |
| Distortion | Op-amp-inspired saturation and distortion |
| Delay | TAPE, BBD and MOD modes, with free or synchronized timing |
| Spring Reverb | Spring-inspired reverberation with kick control and low/high-cut filtering |

## Mixer, routing and synchronization

The six-channel mixer provides individual volume, pan, manual triggering, mute and solo (ONE / ALL). A stereo master mix and six separate dry outputs allow independent processing in compatible DAWs. See [ROUTING.md](ROUTING.md) for details.

Ritmo-6 supports internal clock and host tempo synchronization, with 1/8, 1/8 triplet, 1/16 and 1/32 divisions.

| MIDI notes | Function |
| --- | --- |
| 36–41 | Trigger voices A–F |
| 42–57 | Select patterns 1–16 |
| 58 and above | Play while held |

## Presets and file management

| Extension | Content |
| --- | --- |
| `.ritmoj` | Complete banks |
| `.ritmom` | Individual sound modules |
| `.r6p` | Individual patterns |
| `.r6s` | Pattern sets |

Legacy JSON banks and modules remain supported. Bank and module files can be opened directly in the standalone application, on Windows and macOS.

## Formats and compatibility

Ritmo-6 is available as VST3, CLAP and a standalone application for 64-bit Windows and for macOS 11 or later (Apple Silicon and Intel). The standalone supports WASAPI and ASIO audio drivers on Windows and CoreAudio on macOS, configurable audio settings and MIDI inputs.

The SETUP menu provides five interface scaling options (60, 80, 100, 130 and 160%) and an optional manual check for new releases.

## Installation
Download the latest files from the [Releases](https://github.com/CedricLawde/RITMO-6/releases/latest) page:
- `Ritmo-6.vst3` → copy to `C:\Program Files\Common Files\VST3`
- `Ritmo-6.clap` → copy to `C:\Program Files\Common Files\CLAP`
- `Ritmo-6.exe` → standalone app (space bar = start/stop). Start it once from where you keep it so that Windows
  links `.ritmoj` and `.ritmom` files to it.

On macOS (Apple Silicon and Intel, macOS 11 or later), unzip `Ritmo-6-macOS.zip`:
- `Ritmo-6.vst3` → copy to `~/Library/Audio/Plug-Ins/VST3`
- `Ritmo-6.clap` → copy to `~/Library/Audio/Plug-Ins/CLAP`
- `Ritmo-6.app` → copy to `Applications`. The Finder then shows `.ritmoj` and `.ritmom` files with their icons,
  and a double-click opens them in the app.

The macOS files are not notarized by Apple, so the first time macOS may say they can't be checked: open
**System Settings → Privacy & Security** and click **Open Anyway**, or run
`xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/Ritmo-6.vst3` (and the same for the `.clap` and the
`.app`). No Audio Unit yet, so Logic Pro and GarageBand can't load it (Ableton Live, Bitwig, Reaper, Cubase,
Studio One can).

Then rescan plugins in your DAW. The plugin appears under the vendor **Geranium**.

MIDI: notes 36–41 = voices A–F · 42–57 = programs 1–16 · 58+ = hold to play.

**Upgrading:** replace the old `Ritmo-6.vst3` (DAW closed). The plugin ID is unchanged, so your projects, banks
(`.json` or `.ritmoj`), patterns (`.r6p`) and pattern sets (`.r6s`) open as before.

## Build from source
Requires Rust (stable). On Windows:
```
cargo build --release
```
`target/release/ritmo6_vst3.dll` is the plugin (rename it to `Ritmo-6.vst3` or `Ritmo-6.clap`);
`target/release/ritmo6.exe` is the standalone app. `bundle.ps1` does both and fills `dist/`.

ASIO in the standalone app: `cargo build --release --features ritmo6/asio` with `CPAL_ASIO_DIR` set to
Steinberg's ASIO SDK (used under its GPL-3 option) and `LIBCLANG_PATH` to a folder holding `libclang.dll`.
`bundle.ps1` fetches both into `target/` by itself (the SDK from steinberg.net, libclang with pip) and falls back
to a WASAPI-only build if it can't. ASIO is a trademark of Steinberg Media Technologies GmbH.
On macOS, `./bundle.sh` builds and fills `dist/` with `Ritmo-6.app`, `Ritmo-6.vst3`, `Ritmo-6.clap` and
`Ritmo-6-macOS.zip` (universal Apple Silicon + Intel once `rustup target add x86_64-apple-darwin` is done);
`./bundle.sh --install` also copies them into place. They are signed ad hoc: they run on the Mac that built them,
but other Macs need a Developer ID signature and notarization (`SIGN_ID="Developer ID Application: …" ./bundle.sh`,
then `xcrun notarytool`).
`cargo test --release` runs the tests. Changes and how they were checked are listed in [AUDIT.md](AUDIT.md).

## Documentation

The illustrated user manual covers the sequencer, mixer, effects and all four sound engines.

- Online: [English](https://cedriclawde.github.io/RITMO-6/) · [Français](https://cedriclawde.github.io/RITMO-6/fr/)
- English, as images: [Page 1](manual/user-manual-ritmo6.png) · [Page 2](manual/user-manual-ritmo6-2.png)
- French, as images: [Page 1](manual/mode-emploi-ritmo6.png) · [Page 2](manual/mode-emploi-ritmo6-2.png)
- [Development history](CHANGELOG.md) · [Technical audit](AUDIT.md) · [Audio routing](ROUTING.md) · [Retrigger saturation](SATURATION.md)

## Project philosophy and development status

Ritmo-6 is an independent, non-commercial project developed primarily as a creative musical instrument. Its objective is not to compete with commercial drum machines or reproduce a particular piece of vintage hardware with absolute accuracy.

Ritmo-6 is considered **feature-complete**. No further major development is currently planned. The source code remains freely available to anyone interested in studying, modifying or extending the instrument under the terms of its open-source license.

### Next release

To do: publish the next maintenance release. A first fix is already in the source code (KEYB CTRL: the sequencer could stay running after the DAW reset the plugin while a start key was held, see the [changelog](CHANGELOG.md)). I am waiting for some user feedback, and any other fixes it may bring, before producing it. If you run into a problem, please [open an issue](https://github.com/CedricLawde/RITMO-6/issues).

## Credits and acknowledgements

**Concept, development and interface design:** Cédric Lawde / Geranium

- Inspired by the freeware **Ocet** rhythm machine by Elektrostudio (2009) and the vintage
  EKO ComputeRhythm. Ritmo-6 is an independent project, not affiliated with either.
- Built with [nih-plug](https://github.com/robbert-vdh/nih-plug), [egui](https://github.com/emilk/egui),
  cpal and midir. Panel chassis rendered with Blender. `vendor/nih_plug_egui` is nih-plug's egui adapter
  (ISC licence) with two small changes, see [vendor/README.md](vendor/README.md).

## License
GPL-3.0 — see [LICENSE](LICENSE). (The VST3 bindings used by nih-plug are GPL-3.0, so the
plugin is distributed under the same license.)

---

**RITMO-6 · GERANIUM**

*Made by a musician, for musicians. Enjoy the imperfections.*
