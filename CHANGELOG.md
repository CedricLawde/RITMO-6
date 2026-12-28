# RITMO-6 changelog

Historical release notes, preserved from the original README.

## What's new in version 3

- **Four sound engines, and one per voice if you like.** The SOUND switch has four positions — **MINI** (punchy,
  Minipops-style), **ORIG** (the original model), **MP7** (15 vintage rhythm-box instruments) and **SMPL** (a sample
  player). Each voice can also have its own engine: open its module and use the ◀ ▶ arrows beside its name (its name
  turns orange). Each engine keeps its own sound for every voice, so switching back and forth never leaves a voice
  with settings made for another engine.
- **SAMPLE engine**: a WAV player per voice. Load a file with **LOAD WAV** in the module, or **drag a WAV file onto the
  window** — in Ableton Live and other hosts too. TUNE (semitones), DECAY, VOLUME, **START**, **END** (END before
  START plays backwards), ATTACK, DRIVE, SWEEP, SWEEP TIME, CUTOFF, RESO, F.ENV and LP / HP; the waveform shows START
  and END, which can be dragged. Every front-panel function applies: grid, MULTI, ACCENT, PROB, LENGTH, NUDGE, DRIFT,
  SWING, PAN RND, saturation, FX sends, mixer. Samples are kept inside projects, banks and module files.
- **RESET** in every sound module: back to the engine's base sound in one click.
- **Ritmo-6 files**: banks are **`.ritmoj`** and module sounds **`.ritmom`**, each with its own icon in Windows. A
  double-click opens them in the standalone app (a module sound asks which voice gets it). Older `.json` files
  still open.
- **A two-page user manual**: page 1 the front panel and the FX panel, page 2 the four engines and their modules.

## Version details

### Unreleased
- **KEYB CTRL**: the sequencer no longer stays running when the DAW resets the plugin while a start key (note 58 and
  up) is held, for example when an export ends in the middle of a long note: the next export or playback could then
  play where there was no note. A sequencer started from the STOP / START switch keeps running, as before.

### 3.3.0
- **KEYB CTRL** has its LED, lit when it is on.
- With KEYB CTRL on, the DAW's play no longer starts the sequencer: Ritmo-6 waits for a start key (note 58 and up),
  plays from the first step at the DAW's tempo while it is held, and stops when it is released.
- In the plugin, KEYB CTRL is now off by default, and projects saved with earlier versions open with it off, so they
  still start with the DAW. Switch it on to pick programs and play from MIDI keys.

### macOS (3.2.2)
Version 3 on macOS: `Ritmo-6-macOS.zip` with the standalone app, the VST3 and the CLAP (universal: Apple Silicon and
Intel, macOS 11 or later). `.ritmoj` banks and `.ritmom` module sounds have their icons in the Finder and open in
the app on a double-click, also while it is already running. WAV files can be dragged onto the plugin window in the
DAW (from its browser or the Finder), as on Windows. Nothing changes on Windows.

### 3.2.2
Bank files (`.ritmoj`) get their own icon: Ritmo-6's with a "BANK" badge (lit pads on a cream frame), told apart
from the program's own icon and from module files.

### 3.2.1
Module sounds are saved as **`.ritmom`** files with their own icon (Ritmo-6's with an orange "MOD" badge). A
double-click opens the standalone app, which asks which voice (A to F) gets the sound, then opens its module. The
module's LOAD still opens older `.json` module files.

### 3.2.0
Banks are saved as **`.ritmoj`** files. The standalone app links them to itself for your user account each time it
starts (no administrator rights; a moved program re-links on its next start), so a double-click opens a bank in it.
LOAD still opens older `.json` banks. The plugins save `.ritmoj` banks too.

### 3.1.0
**RESET** in every sound module (between PAN RND and TRIG): the voice's sound goes back to its engine's base
sound — the MINI kit, the factory kit last loaded (ORIG), the MP7 instrument's own sound, or SAMPLE's base settings
(the sample stays loaded). PAN RND goes back to 0 %.

### 3.0.0
- The **SAMPLE** engine (see above). WAV files 8 to 32-bit, integer or float, mono or stereo (mixed to mono), up to
  10 s per voice. Choosing SAMPLE for a voice gives it base settings — TUNE 0, DECAY max, VOLUME 100 %, START 0 %,
  END 100 %, no ATTACK, DRIVE 0 %, SWEEP 0, CUTOFF 14 kHz, RESO 0 %, LP, PAN RND 0 % — unless the voice still holds
  a sample you had worked on.
- **An engine per voice**, and the four-position SOUND switch.
- **Drag and drop** of WAV files onto the window: a file goes to the voice whose module is open, otherwise to the
  voice row or module strip it is dropped on (several files fill the next voices). The plugin window takes the drop
  itself, so it works in hosts such as Ableton Live.
- **Each engine keeps its own sounds** (from 2.4.2): the engine you leave keeps the voice's settings and gives them
  back when you return; an engine not played yet starts from its own sounds.
- The user manual on two pages.

## Earlier versions

### 2.4.2
Each sound engine keeps its own sounds: switching MINI · ORIG · MP7 no longer leaves a voice with knobs made for
another engine. Kept with projects and banks.

### 2.4 and 2.4.1
A third sound engine, **MP7**: very analog 1960s rhythm-box instruments in the spirit of the Mini Pops 7 — swept
sine drums under straight-line envelopes, filtered transistor noise, ringing resonators and click trains. Each
voice's module chooses one of 15 instruments with the arrows under its display: Bass Drum, Snare 1, Snare 2,
Rimshot, Claves, Cowbell, Small Bongo, Large Bongo, Conga, Hihat, Cymbal 1, Cymbal 2, Tambourine, Guiro and
**Quijada** (the rattling jawbone). The knobs then read FREQ, DECAY / LENGTH, LEVEL, ATTACK, FREQ 2 / SWEEP, RATE,
DENSITY, LEVEL 2, DECAY 2 / SWEEP TIME / RING, TICK, HIGHPASS, RESO / DRIVE and NORM / DARK (unused ones are
dimmed). A new **MP7** kit follows KIT 16: bass drum, snare, conga, claves, hihat and quijada. **2.4.1** retuned
every instrument on a vintage rhythm machine of that family (the quijada rattles at 25 clicks a second for about
1.5 s, the guiro scrapes at 20 a second). The MP7 engine is Ritmo-6's own code: it contains no code and no
recordings from any other software.

### 2.3
SETUP ▸ **About**: a link to the website ([geraniumproduction.be/ritmo6](https://www.geraniumproduction.be/ritmo6)) and a
**Check for a new version** button. It asks GitHub for the latest release (only when pressed) and, when there is a
newer one, downloads its files straight into your Downloads folder (`Ritmo-6 <version>`), then opens it.

### 2.2
- **CHAIN**: the button above FX turns the RITMO·6 plate over. Behind it, a **pattern chain** of 16 slots (click or
  mouse wheel to put a program in a slot, right-click to empty it). With **ON / OFF** lit, the chained programs play
  one after another, from the first slot up to the first empty one, then again. **RANDOM** plays them in random
  order (never the same twice in a row); **TAKE YOUR PICK** fills the chain with 2 to 16 patterns drawn at random,
  with no gap. In host sync the chain keeps its place after a loop or a jump. Saved with projects and banks.
- **ASIO** in the standalone app (SETUP ▸ Audio ▸ Driver), besides WASAPI; 16- and 32-bit cards are supported.

### 2.1
The small **SETUP** gear at the top right of the name plate opens a settings window:
- **Window size**: 60, 80, 100, 130 or 160 %. In a plugin the host is asked once for the new size (the free
  resize corner is gone: Cubase and some CLAP hosts handled the continuous drag badly).
- Standalone app only: **Audio** (driver, output device, output pair, sample rate, buffer size, status and
  measured latency) and **MIDI** (switch each MIDI input on or off). Kept for the next start.

### 2.0
The red **PAD MODE** display under the grid sets what a click on a step does:

| Mode | A click on a step… |
|---|---|
| **NOTE** | switches it on or off (drag to paint) |
| **MULTI** | gives 1, 2, 3 or 4 hits inside the step (ratchets), lit green |
| **ACCENT** | accents it (red bar): louder, up to +4 dB, and a little hotter — one automatable **ACCENT** knob |
| **PROB** | sets its chance to play: 100, 75, 50 or 25 %, drawn on every pass; the pad is lit up to its chance |
| **LENGTH** | ends that voice's own loop (polymetry): every voice can loop over 1–16 steps, shown at the end of its row |

The STEPS row still sets one length for every voice. In host sync, each voice keeps its place after a loop or a jump.


See also [GitHub Releases](../../releases) and [technical audit](AUDIT.md).
