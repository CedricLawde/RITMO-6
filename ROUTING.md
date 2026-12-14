# Ritmo-6 — audio routing (Mix output + 6 separate outputs)

*Valid for the VST3 and CLAP plugins; the standalone app only has the Mix output.*

## The plugin's 7 outputs

| Output | Channels | What it carries |
|---|---|---|
| **Mix** (main) | stereo | the voices **not muted**, with PAN and PAN RND, **plus the effect returns**, all × MASTER VOL |
| **Voice A** … **Voice F** | stereo (the same signal left and right) | one voice only, **dry**: after its volume slider, **without** PAN, **without** effects, **without** MASTER VOL, and **MUTE does not act on it** |

## The simple rule

> **MUTE on = the voice leaves the Mix, but keeps playing on its separate output.**

To send a voice to its own track without hearing it twice: route the track from its output ("Voice A"…) and
switch that voice's **MUTE** on in Ritmo-6. It is no longer in the Mix, nor are its effects. To silence the voice
everywhere, also mute its track in your DAW.

## A voice's path

```
              the voice's sound (module A01…F06, TUNE, DRIFT…)
                         │
                 × the voice's volume slider
                         │
         ┌───────────────┴──────────────────────────────┐
         │                                              │
         ▼                                              ▼
  "Voice A" output                              MUTE on? ── yes ──▶ (nothing in the Mix)
  (mono, dry; MUTE and                                   │ no
   MASTER VOL don't act)                                 ▼
                                                  PAN + PAN RND
                                                         │
                                          ┌──────────────┴───────────────┐
                                          ▼                              ▼
                                   stereo sum of the            sends PH · DS · DL · SP
                                     Mix voices                 (after volume and pan)
                                          │                              │
                                          │                  PHASER · DISTORTION · DELAY
                                          │                      · SPRING REVERB
                                          └──────────────┬───────────────┘
                                                         ▼
                                                  × MASTER VOL
                                                         ▼
                                                   "Mix" output
```

What acts on **both** outputs: the module's sound, the volume slider, **ONE / ALL** (a row left out of the solo
doesn't play at all), NUDGE, SWING and the DRIFTs.

What acts **on the Mix only**: **MUTE**, PAN, PAN RND, the sends and the 4 effects, MASTER VOL.

## Examples in Ableton Live

**1. Everything in the Mix (simplest)**
No track for the separate outputs. MUTE silences the voice as usual.

**2. One or two voices on their own track, the rest in the Mix**
- Create an audio track: *Audio From* = the Ritmo-6 track, then *Voice A*; *Monitor* = **In**.
- In Ritmo-6, switch **MUTE** on for voice A.
- Result: voice A is only on its own track (process it separately); the other voices and the effects stay in the Mix.

**3. The 6 voices on 6 tracks**
- Create 6 audio tracks receiving *Voice A* … *Voice F*.
- Switch the 6 **MUTE**s on in Ritmo-6 (or set the Ritmo-6 track to −∞: its volume only acts on the Mix).
- The FX panel's effects are then no longer heard: use your DAW's effects on each track.

## Checking the routing yourself

- Play one voice (or a single row with **ONE**) and create a track that receives its output.
- **MUTE off**: you hear the voice in the Mix **and** on its track (the level goes up).
- **MUTE on**: the voice's track still plays; the Mix no longer contains it.
- Mute the track in the DAW: silence.

## In numbers

- Voice volume: linear, 10 V = gain 1 (0 dB).
- PAN: constant-power law (−3 dB per side at the centre); the separate outputs have no pan, so a centred voice is
  about 3 dB louder on its separate output than in the Mix.
- MASTER VOL: linear, 10 V = gain 1, applied to the Mix only; the Mix is limited to ±4 (+12 dB).
- Before version 1.3.1, MUTE also silenced the separate output.
