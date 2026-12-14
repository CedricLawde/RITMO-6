# Ritmo-6 v3.2.2 (2026-12-14) — own icon for bank files

| Change | Behaviour | Verified by |
|---|---|---|
| Bank icon | Asked by the person: `.ritmoj` no longer shows the program's own icon. `assets/icon-bank.ico` (the program's icon smaller, with a cream-framed badge: 2 x 4 lit pads and "BANK") is icon resource 3; `Ritmo6.Bank\DefaultIcon` = `"exe",-3` (rewritten at the next start of the app). | icon groups 1, 2, 3 read back from the built exe |

Versions: 3.2.2 in both Cargo.toml, README, manuals, dist/LISEZ-MOI.

---

# Ritmo-6 v3.2.1 (2026-12-14) — .ritmom module files

| Change | Behaviour | Verified by |
|---|---|---|
| Module files | Module SAVE writes `.ritmom`; module LOAD offers `.ritmom` and older `.json`. | test `banks_are_saved_as_ritmoj_and_old_json_banks_still_open` (extended) |
| Own icon | `assets/icon-module.ico` (made from icon-256.png: the program's icon smaller, with an orange-framed "MOD" module badge with two knobs), embedded as icon resource 2; `.ritmom` → `Ritmo6.Module`, DefaultIcon `"exe",-2` (banks `"exe",-1`). | build |
| Double-click | A `.ritmom` (or a `.json` whose `format` is a module) given on the command line opens a window over the panel: "Into which voice?" A–F, or CANCEL / Escape; the voice gets the sound (with its engine and sample) and its module opens. Files are told apart by their content, so older `.json` banks and modules both open right. | test (read_opened_file), screenshot shots/v3/module-picker.png |

Versions: 3.2.1 in both Cargo.toml, README, manuals, dist/LISEZ-MOI.

---

# Ritmo-6 v3.2.0 (2026-12-14) — .ritmoj bank files

| Change | Behaviour | Verified by |
|---|---|---|
| Bank files | SAVE (plugin and app) writes `.ritmoj` (extension added or replaced when another is typed); LOAD offers `.ritmoj` and older `.json` banks (same content, JSON). Module files stay `.json`. | test `banks_are_saved_as_ritmoj_and_old_json_banks_still_open` |
| Windows link | `src/assoc.rs`: each start of the standalone app (not in `--screenshot` mode) writes, only when different, HKCU\Software\Classes `.ritmoj` → `Ritmo6.Bank` (DefaultIcon = the exe's icon, shell\open\command = `"exe" "%1"`), then SHChangeNotify(SHCNE_ASSOCCHANGED) so Explorer shows the icon at once. No admin rights; a moved program re-links on its next start. A bank file (`.ritmoj` or `.json`) given on the command line is opened at start and named on the panel. The plugins can't link files (no program of their own). Opening a file while the app already runs starts a second copy. | build; **not run here** (running the app would link the files to the build folder on this computer) |

Versions: 3.2.0 in both Cargo.toml, README, manuals, dist/LISEZ-MOI.

---

# Ritmo-6 v3.1.0 (2026-12-13) — RESET in every module

| Change | Behaviour | Verified by |
|---|---|---|
| RESET | Asked by the person (the SAMPLE module kept a worked sample's settings and there was no way back to its base settings but removing the sample). Round blue button between PAN RND and TRIG in every module: `params::reset_voice_sound` gives the voice the base sound of the engine it plays — MINI kit, factory kit last loaded (kit 1 otherwise), the MP7 instrument's preset, SAMPLE's base settings (sample kept) — and PAN RND 0 %; the voice plays once. | test `reset_gives_each_engine_its_base_sound` |

Versions: 3.1.0 in both Cargo.toml, README, manuals, dist/LISEZ-MOI. (From now on every delivered build gets its own
number: 3.0.0 had taken several later fixes without one.)

---

# Ritmo-6 v3.0.0 (2026-12-13) — SAMPLE engine, an engine per voice

| Change | Behaviour | Verified by |
|---|---|---|
| SAMPLE engine (`src/sampler.rs`) | One sample per voice (WAV PCM 8/16/24/32-bit, float 32/64, any channels mixed to mono, cut at 10 s). Playback with cubic interpolation at file rate x 2^(TUNE-5 + SWEEP); START / END (0-100 % of the sample, END before START = backwards, 2 ms fade before END); ATTACK 0 / 0.5 ms-0.5 s; DECAY exponential (10 V = no fade); SWEEP 0-2 octaves falling over SWEEP TIME; TPT filter CUTOFF + 3 V envelope (F.ENV), RESO, LP / HP (open at 10 V LP); DRIVE tanh; 2 ms declick on retrigger. ACCENT, SOUND DRIFT (pitch, decay, cutoff, level), retrigger saturation, NUDGE, PAN RND, FX sends and mixer act around it as for the other engines. | tests `plays_as_recorded_then_stops`, `tune_start_end_and_reverse`, `decay_fades_and_filter_cuts`, `wav_files_and_storage_round_trip`, `a_sample_plays_with_the_panel_functions_and_stays_with_the_project` |
| Engine per voice | New parameters after everything else: `smpl` (SOUND on SAMPLE) and `veng_a..f` (0 = as SOUND, 1-4 MINI .. SAMPLE). SOUND is a 4-position lever. In the module, ◀ ▶ beside the voice's name choose its engine; its strip name turns orange. Engine memory is now per voice and per engine (`engine_sounds` [engine][voice], file format unchanged: empty entries = never set). Kits put every voice back on SOUND. | tests `each_voice_can_have_its_own_engine`, `each_engine_keeps_its_own_sounds` |
| Samples in files | `samples` in the pattern data (host project, banks): name, path, rate and the sound as 16-bit base64; module files carry their engine and sample. The audio thread takes a new sample at the voice's next hit (version counter + try_lock, never waits). Older files: no samples, every voice on SOUND. | tests (save / restore, module file to another voice, old file) |
| Module panel on SAMPLE | Sample display (name; click / LOAD WAV = file window, right-click = remove), semitone display, waveform with draggable START / END, dropped WAV files go to the open module's voice. | screenshots shots/v3 |
| Manual | Two pages: page 1 as before (item 9 updated), page 2 = the four engines (module pictures MINI/ORIG, MP7, SAMPLE; knob tables). | rendered PNGs |
| Standalone | `--sample <A..F> <file.wav>` loads a sample at start (pictures). | screenshots |

| Drag-and-drop in hosts | Reported by the person: a sample couldn't be dropped on the plugin in Ableton Live. Cause: baseview registers an OLE drop target on its window, but egui-baseview never accepts drag events, so every drag got "no drop". `plugin/src/drop.rs` replaces it (RevokeDragDrop, then its own `IDropTarget` built with the `windows` crate) on the plugin's own window (the "Baseview-…" child of the host window, which `vendor/nih_plug_egui` now remembers), accepts CF_HDROP file lists with COPY, and hands each file with its drop point to the panel. A file goes to the open module's voice, else to the voice row or module strip it lands on (several files fill the next voices); the voice gets the SAMPLE engine. Same rule for drops in the standalone app. | build; **not yet tried in Ableton Live (the builder can't run a host)** |

| SAMPLE base settings | The person's choice: choosing SAMPLE for a voice gives TUNE 0, DECAY max, VOLUME 100 %, START 0 %, END 100 %, no ATTACK, DRIVE 0 %, SWEEP 0, SWEEP TIME 9.8 ms, F.ENV 9.8 ms (both at their lowest; F.ENV then does nothing), CUTOFF 14 kHz, RESO 0 %, LP and PAN RANDOM 0 % — unless the voice still holds a sample whose settings were kept (then they come back). Loading a first sample in a SAMPLE voice also starts from them; another sample on a worked voice keeps its settings. | test `sample_engine_starts_from_its_base_settings_unless_a_worked_sample_is_there` |

**Not yet heard or tried by the person.** LOAD WAV always works.

Versions: 3.0.0 in both Cargo.toml, README, manuals, dist/LISEZ-MOI.

---

# Ritmo-6 v2.4.2 (2026-12-13) — each engine keeps its own sounds

| Change | Behaviour | Verified by |
|---|---|---|
| Engine switch | Reported by the person: after heavy knob edits, switching engine made every voice sound like nothing (the 13 knobs mean different things on MINI, ORIGINAL and MP7, and were carried over). Now `set_sound_engine` keeps the 6 x 13 knobs of the engine left (`SharedState::engine_sounds`) and loads those of the engine chosen; an engine never played starts from its own sounds (MINI kit; factory kit last loaded, else kit 1; each voice's MP7 instrument preset). Changing KIT first keeps the current engine's sounds. Automating the SOUND / MP7 switches from a host only changes the engine (no knob change), as before. | tests `each_engine_keeps_its_own_sounds`, `switching_to_mp7_gives_each_voice_its_instrument_sound` |
| Files | `engine_sounds` added to the pattern data (host projects, banks), optional: older files open with every engine on its own default sounds. | same test (save / restore, old file) |

Versions: 2.4.2 in both Cargo.toml, README, manuals, dist/LISEZ-MOI.

---

# Ritmo-6 v2.4.1 (2026-11-27) — MP7 retuned on a vintage rhythm machine

The 2.4.0 MP7 sounds were too far from the real thing: every instrument was retuned on a vintage rhythm
machine of the Mini Pops family (its voice settings and measurements of its sounds). Ritmo-6 contains none of
its code or recordings.

| Change | Behaviour | Verified by |
|---|---|---|
| New voice builds | Bass drum, congas, bongos: sine whose pitch starts SWEEP octaves up and falls back in a straight line over SWEEP TIME, under a straight-line envelope (rise over ATTACK, fall to silence over DECAY, full sweep 2^(V-20/3) s, as the reference's envelope generators). Rimshot: the same with a narrow pulse swept 5 octaves down in ~10 ms. Hihat: band-passed noise, straight-line envelope heard squared (exponential amplifier). Tambourine: noise low-passed at NOISE BAND x FREQ times a square at FREQ (ring modulation), squared straight-line envelope. Guiro: steady scrape (no swell). Quijada: noise clicks (band at FREQ, each ringing for RING) instead of a resonator. Noise voices get a two-pole top cut half an octave above their band. Tambourine shakes removed (the reference plays one hit). | build, tests |
| Values | From the reference's patch: bass 2.25 V (65 Hz) +0.6 oct sweep, 5 V envelope (decay inferred); low conga 4.987 V / 1.39 V / +0.313 oct over 0 V; high conga 5.018 V / 1.50 V / +0.42 oct over 5.43 V; bongo 3.739 V / 4.71 V / +0.313 oct; rim 1.981 V, +5 oct over ~0 V, 0 V envelope; hihat 8.534 V band, resonance 0.54, 2.47 V; tambourine square 8.53 V, noise LP 5.45 V res 0.78, 4.18 V. Measured on its recordings: claves 2153 Hz / 45 ms; cowbell 851 Hz + 4.7 kHz click, ~40 ms; snares noise 2.7-7 kHz, 0.38 / 0.43 s; cymbal 1 like its long snare (5-9 kHz, 1 s); guiro 4.1 kHz clicks at 20.4 Hz for 0.45 s; quijada 2.6 kHz clicks at 25 Hz over 1.5 s. Cymbal 2 has no counterpart (2.4.0 estimate kept). Mapping: Small Bongo = its high conga, Large Bongo = its low conga, Conga = its bongo (the lowest, longest). | same analysis run on the rebuilt WAVs (`mp7_wavs`): claves 2156 Hz -40 dB at 30 ms (reference 2153 Hz, 30 ms); cowbell 851-855 Hz; guiro ends at 0.46 s (0.44 s), peaks 3.5-4.6 kHz; quijada peaks 2.3-3.0 kHz (2.2-2.9 kHz), -40 dB at 1.1 s (1.24 s); snares peaks 2.7-5.7 kHz, -40 dB at 265 / 290 ms (254 / 289 ms). Rebuilt snares keep some content above 11 kHz the 22 kHz references can't have. **Not yet heard by the person.** |
| Panel | Oscillator instruments show SWEEP and SWEEP TIME (in octaves and ms); the tambourine shows NOISE BAND; hover texts follow. Nothing else changed (the person asked to keep the panel as it is). | build |
| MP7 kit | Same instruments, new presets (test `mp7_kit_matches_the_instrument_presets`). | 46 tests pass |
| Not resolved | The bass drum's decay and pitch-sweep amount come from the reference's outer container, whose wiring wasn't fully decoded (5 V and 0.6 octave used); whether the conga / rim pitch envelopes add to the oscillator pitch was inferred. | — |

Versions: 2.4.1 in both Cargo.toml, README, manuals, dist/LISEZ-MOI.

---

# Ritmo-6 v2.4.0 (2026-11-27) — third sound engine: MP7

| Change | Behaviour | Verified by |
|---|---|---|
| MP7 engine (`src/mp7.rs`) | Written from scratch, in the spirit of the Mini Pops 7 instruments. 15 instruments built from: a bridged-T style resonator (damped sine excited by a unit-area half-sine trigger pulse of ATTACK length, pitch bent up a little on strong hits), transistor noise through a TPT band filter with its own envelope, a second resonator (FREQ 2), a 1.5 ms tick, a transistor stage (tanh, DRIVE), two-pole HIGHPASS and a DARK low-pass. Guiro (scrape that swells and fades over LENGTH), Tambourine (1-6 shakes) and Quijada (a strong hit then a rattle of clicks at RATE dying over LENGTH, each tooth ringing for RING; DENSITY loosens the timing and adds a second click per period) use a pulse train. Each hit varies slightly (pitch ±0.2 %, level ±3 %). Presets are estimates by ear (retuned in 2.4.1). | tests `every_instrument_sounds_and_stays_in_range`, `bass_drum_rings_at_its_frequency` (50-80 Hz), `quijada_rattles` (≥ 8 bursts, last quarter < 20 % of the first), `guiro_scrapes_for_its_length`, `presets_fit_the_knobs`; WAV renders (`mp7_wavs`, ignored test) peaks 0.46-0.85. **Not yet heard by the person.** |
| SOUND switch | Three positions MINI · ORIG · MP7 (click a position). Choosing MP7 gives each voice the preset of its MP7 instrument (the knobs mean other things on MP7); the mixer and patterns are kept. Leaving MP7 keeps the knobs, as MINI ↔ ORIG always did. | test `switching_to_mp7_gives_each_voice_its_instrument_sound`; screenshot |
| Parameters | New, after everything else: `mp7` (switch, MP7 on = it takes the place of MINI / ORIG; the old `sound` switch is unchanged) and `mp7i_a..f` (each voice's instrument 0-14, stepped). Existing ids, VST3 class id and CLAP id unchanged; internal parameter numbers of 2.3 unchanged (MP7 after ACCENT). | tests `every_parameter_has_its_own_slot` |
| Module panel on MP7 | Title "MODULE - x0n · MP7"; instrument display with ◀ ▶ (choosing loads its sound; clicking the display brings the instrument's own sound back); knobs labelled with their MP7 meaning and hover text in Hz / ms / %; knobs an instrument doesn't use are dimmed; LP/HP becomes NORM / DARK; RAND moves the used knobs a little around the instrument's preset. The strips' TUNE label reads FREQ. | screenshot (module F, Quijada) |
| MP7 kit | KIT selector after KIT 16: A bass drum, B snare 1, C conga, D claves, E hihat, F quijada (the MINI kit's roles, so the demo rhythms fit), MINI mixer and tempo. | tests `mp7_kit_matches_the_instrument_presets`, `mp7_kit_turns_the_mp7_engine_on_and_other_kits_turn_it_off`, `mp7_sound_plays_through_the_engine` |
| Files | Banks save `mp7` and `x_mp7_instrument`; module files save `mp7_instrument`. Banks and modules from 2.3 and older open with MP7 off and sound as before; 2.3 ignores the new keys. | test `banks_from_2_3_open_without_mp7` |
| Standalone | `--kit <0..17 or mp7>` loads a kit at start (for pictures). | screenshots |

Versions: 2.4.0 in both Cargo.toml (the panel shows it), README, manuals, dist/LISEZ-MOI.
Manuals: panel.png retaken from the v2.4.0 app (three-way SOUND switch); items 9 (SOUND) and 10 (KIT) describe
MP7; both PNG manuals re-rendered (legend line height 17.5 → 17 px so item 16 stays above the module section).
dist/ rebuilt by bundle.ps1 (with ASIO). publish/ (the GitHub copy) not updated yet.

---

# Ritmo-6 v2.3.0 (2026-11-27) — About page: website and update check

| Change | Behaviour | Verified by |
|---|---|---|
| SETUP ▸ About | New tab, in the plugin and the standalone: version, a link to https://www.geraniumproduction.be/ritmo6 and to the GitHub releases (opened in the browser). | screenshot |
| Check for a new version | Only when the button is pressed: asks `api.github.com/repos/CedricLawde/RITMO-6/releases/latest` on its own thread (the panel never waits) through the system's `curl` (Windows 10+, macOS, Linux), so no web library is linked into the plugin. Versions compared by number (2.10 > 2.9). Up to date, newer (tag and date), or the reason it failed. | tests `versions_compare_by_number`, `a_github_release_is_read`; live run: "Up to date: the latest release is v2.2.0" |
| Direct download | A newer release offers "Download": every file of the release into `Downloads\Ritmo-6 <tag>` (file names reduced to their last part), progress shown, then the folder opens; the panel says how to install (host or app closed, replace the files). A failure points to the release page. | ignored network test `a_release_file_really_downloads` run: user-manual-ritmo6.png from v2.2.0, 1 217 554 bytes |

---

# Ritmo-6 v2.2.0 (2026-11-26) — pattern chain, ASIO

| Change | Behaviour | Verified by |
|---|---|---|
| Pattern chain | From the person's mock-ups. CHAIN button above FX (lamp = chain ON) turns the name plate over around its middle (0.65 s, same easing and perspective as the FX flip; nothing on it can be clicked while it turns). On its back: 16 slots in 4 rows joined by an orange line, ON / OFF, RANDOM, TAKE YOUR PICK. A slot holds a program 1-16 or nothing (click / wheel up = next, wheel down = previous, right-click = empty); slots after the first empty one are dimmed and not played. | screenshots: plate, panel, flip frozen at 30 % and 55 % |
| Chain playback | With ON and a program in slot 1: START plays slot 1 (a random slot in RANDOM), each program to its own length (STEPS row), then the next slot; after the last filled slot (or at an empty slot) back to slot 1. Voices restart at each chained pattern. RANDOM: any chained slot but the one just played, drawn when a pattern starts (an early-NUDGE voice reads the first step of the pattern that really comes next). Host sync: the place in the chain is computed from the song position (steps mod the chain's total length), so it holds after loops and jumps; in RANDOM a jump draws a new slot. Switching ON while playing takes effect at the end of the current pattern. The program shown on the panel follows the chain. | tests `chain_plays_its_patterns_in_order_and_an_empty_slot_starts_it_again`, `chain_off_keeps_one_pattern`, `random_chain_mixes_the_chosen_patterns_without_playing_one_twice_in_a_row`, `host_sync_finds_its_place_in_the_chain` |
| TAKE YOUR PICK | 2 to 16 slots from slot 1, each a program drawn among the programs that have notes (all 16 if none has), never the same twice side by side when there is a choice; the following slots are emptied (no gap). | code review |
| Files | `chain`, `chain_on`, `chain_random` added to the pattern data (host project and bank files), optional: older files open with an empty chain, off. | test `chain_is_kept_in_files_and_old_files_have_none` |
| ASIO (standalone) | cpal's ASIO host, feature `asio`. Steinberg's ASIO SDK 2.3 is dual-licensed (proprietary or **GPL-3**): used under GPL-3, like Ritmo-6. bundle.ps1 fetches it from steinberg.net into target/ (CPAL_ASIO_DIR) with libclang from pip (LIBCLANG_PATH), nothing installed; without them it builds WASAPI only and warns. The audio driver stays open (ASIO allows one driver per program); ASIO drivers are listed from the registry without loading them; 32- and 16-bit integer cards are written (clipped at full scale); with no device chosen, the first device that starts is used (an unplugged ASIO card is skipped); a device that opens but asks for no sound for 2 s is reported. | live run: drivers listed (Elektron Analog Four, Virus USB...); Analog Four (not connected) skipped, Virus USB ASIO opened 32-bit 44.1 kHz. **Sound through ASIO not yet heard by the person.** |

Versions: 2.2.0 in both Cargo.toml (the panel shows it), README, manuals, dist/LISEZ-MOI.

---

# Ritmo-6 v2.1.0 (2026-11-26) — SETUP window: fixed window sizes, audio and MIDI devices

| Change | Behaviour | Verified by |
|---|---|---|
| Free resize corner removed (plugin) | The plugin window no longer has a drag corner: a continuous resize negotiation with the host (VST3 in Cubase, CLAP in Bitwig) was unreliable. The SETUP window offers **60 / 80 / 100 / 130 / 160 %** of 840 x 490; the choice asks the host once for the new size (the same request the corner made, in a single step). The host keeps the size with the project; a size set by hand with an older version is kept and shown as "Now: xx %". Opens at 160 % as before. | build; test `fixed_sizes_are_recognised`. **Not yet checked in Cubase / Bitwig** (the builder can't run a host). |
| `vendor/nih_plug_egui` | Local copy of nih-plug's egui adapter at the same revision (de421011, ISC), used through `[patch]`, with `EguiState::set_requested_size` made public (it was private: only the drag corner could ask for a size). See vendor/README.md. | build |
| SETUP window | Small gear at the top right of the name plate. Layout of a sampler's options window: tabs on the left (Interface, and in the standalone Audio and MIDI), Close at the bottom right; Escape also closes it. The panel under it is dimmed and can't be clicked. Fonts and spacing follow the panel size. | screenshots at 160 % (each page) and 60 % |
| Standalone: audio | Driver (cpal hosts: WASAPI on Windows), output device, output pair the Mix goes to (1-2, 3-4... on multichannel cards), sample rate and buffer size the device accepts (or its defaults), status and the measured block latency. A refused buffer size or rate falls back to the device's own, saying so. A missing device (unplugged) falls back to the default one; "Look for devices again" rescans and restarts a stopped stream. | live run: WASAPI, Realtek speakers, "Running", 480 samples = 10.0 ms at 48 kHz. **Confirmed by the person (2026-11-26): works in WASAPI.** |
| Standalone: MIDI | Every MIDI input listed with On / Off (click to switch); several can be on at once. Until a choice is made, the first input is on, as before. | screenshot (list of the person's ports); not yet played from a keyboard |
| LP/HP switch stuck in Cubase (VST3) | Reported by the person: after loading a module (voice preset), each voice's LP/HP switch could no longer be moved in Cubase VST3 (fine in Bitwig CLAP and the standalone). The switch was declared to hosts as a 0-10 knob. Now: (1) it is a two-position switch for the host (`BoolParam`, same id `flphp_1..6`, so automation stays attached; shown "Low-pass" / "High-pass"); projects saved before 2.1 are converted on load (`filter_state`: 5 and up = high-pass, as before); banks and module files keep 0 / 10 and load as before. (2) A click sends, in one gesture, the value the panel shows and then the new one, so a host that had fallen out of step with the plugin is put back in step and always sees a change. | tests `old_projects_keep_their_lp_hp_setting`, `lp_hp_is_a_switch_for_the_host`. **Not yet checked in Cubase** (cause inferred, not reproduced). |
| Settings kept | Window size, driver, device, pair, rate, buffer and MIDI inputs saved in `%APPDATA%\Ritmo-6\settings.json`, read at start. Plugin projects, banks and patterns are unchanged. | code review |

ASIO: added in 2.2.0.

Manuals: panel, FX and module pictures retaken from the v2.1.0 app; HTML manuals gain the SETUP item (⚙ marker
next to the gear) and the install box says "Window size: SETUP menu" instead of the resize corner; both PNG manuals
re-rendered at 1920 x 1080 with headless Chrome and copied to dist/.

---

# Ritmo-6 v2.0.0 (2026-11-23) — probability, accent, per-voice length

| Change | Behaviour | Verified by |
|---|---|---|
| PAD MODE replaces the MULTIPLY switch | Red display with arrows under the grid: NOTE, MULTI, ACCENT, PROB, LENGTH. A click on the display steps to the next mode. v1 banks saved with MULTIPLY on open in MULTI. | test `v1_files_still_load`; screenshot |
| ACCENT | One bit per step (red bar on the pad). An accented hit plays x(1 + 0.6 x ACCENT) (up to +4 dB) and adds up to 0.5 extra unit of retrigger charge, so it warms a little on its own and pushes rolls further into the saturation of v1.3.4. New automatable parameter `accent` (default 50 %), placed last so v1 parameter numbering is kept. | test `accent_plays_louder` |
| PROB | 2 bits per step: 100 / 75 / 50 / 25 %. Drawn once per step and voice when the step is reached (when it is queued, for an early-NUDGE voice); a lost draw silences the whole step, MULTIPLY hits included. Clearing a step resets its chance and accent. The pad is lit only up to its chance. | test `probability_thins_out_a_step` (800 steps: 100 % -> 800, 50 % -> 330-470, 25 % -> 140-260) |
| Per-voice length (polymetry) | Each voice has its own loop of 1-16 steps and its own cursor; LENGTH mode sets one voice, the STEPS row sets all of them. The program length (step numbers, STEPS row) follows the longest voice. Internal clock: each voice advances by one step; host sync: each voice's step is the host step modulo its length, so it stays in place after a jump or loop. | tests `each_voice_loops_over_its_own_length`, `host_sync_places_each_voice_in_its_own_loop` |
| Files | Banks and pattern files gain `accent`, `prob`, `voice_lengths`, `pad_mode` (all optional). v1 files load with no accent, 100 % and one length per program. COPY / PASTE PRG carry the new data. | tests `v1_files_still_load`, `v2_fields_round_trip` |
| Factory program 1 demo | Accent on A1, steps E7 (50 %) and E11 (75 %), row D on a 12-step loop (steps 1, 4, 7, 10). | screenshot |

Confirmed by the person (2026-11-23): v2.0.0 tested in their host, everything works; published on GitHub
(https://github.com/CedricLawde/RITMO-6, release v2.0.0). Manuals (HTML and PNG, FR and EN) redrawn with the v2 panel.

---

# Ritmo-6 v1.3.5 (2026-11-23) — crash on LOAD / SAVE in the plugin

| Finding | Fix | Verified by |
|---|---|---|
| Clicking LOAD or SAVE (bank or module) in the plugin crashed the host with 0xc0000409 (fail-fast) in Reaper, Cubase, VSTHost and Ableton Live. The Windows file dialog was opened from inside the plugin window's frame; its modal message loop called back into the window code that was still drawing, which stopped the process. Ableton's log of the reported crash shows v1.3.1 loaded, before this fix. | File dialogs now run on their own thread; the bank or module text is prepared before (SAVE) or applied after (LOAD) on the GUI thread, picked up on a later frame. Only one file window at a time. The plugin's panel drawing is also wrapped so a panic skips a frame instead of aborting the host. | test `file_jobs_finish_off_the_gui_thread`; build. Confirmed in a host by the person (2026-11-23): LOAD and SAVE no longer crash. |

---

# Ritmo-6 v1.3.4 (2026-11-23) — retrigger saturation

| Finding | Fix | Verified by |
|---|---|---|
| Saturation came only from MULTIPLY hits and switched fully on at the 2nd hit of a step (charge 1 -> ~2, blend 100 %); normal steps reset the charge, however fast. | Every hit adds one unit of charge to what is left; it leaks with a fifth of the voice's decay (15-300 ms); only the excess over 1 drives a faded-in soft overload into a knee-based ceiling (clean to 0.9, rounding to 1.6), so the level only rises. Documented in SATURATION.md. | test `multiply_hits_saturate`: kick, 4th-hit peak / lone hit = 1.00 (1 s, 250 ms), 1.08 (125 ms), 1.23 (60 ms), 1.57 (30 ms), 1.63 (15 ms) |

---

# Ritmo-6 v1.3.3 (2026-11-23)

| Change | Behaviour | Verified by |
|---|---|---|
| No console window | The standalone is built as a Windows GUI program (`windows_subsystem = "windows"`), so no black console window opens behind the panel. The plugin is unaffected. | PE header subsystem = 2 (Windows GUI); screenshot run |

---

# Ritmo-6 v1.3.2 (2026-11-23) — phaser analysis

| Finding | Fix | Verified by |
|---|---|---|
| The phaser is a send effect, but its return held 50 % dry + 50 % phase-shifted signal, scaled by MIX (default 50 %). Added to the dry voice already in the Mix, that is 1.75 x dry + 0.25 x shifted at full send: the notches were only about 2.5 dB deep, hence the "timid" sound. | The return now carries only the phase-shifted signal (x MIX x LEVEL). Dry in the Mix + return at send 100 %, MIX 100 %, LEVEL 0 dB are equal, so the notches cancel completely. MIX default 100 %. | test `phaser_notches_cut_deep_against_the_dry_mix` (notch deeper than -20 dB on a 1 kHz tone) |
| The sweep stopped at 1.6 kHz at the default DEPTH (4.5 kHz at maximum), below hats and cymbals. | Corner now 160 Hz to 10 kHz at full DEPTH (default 75 % reaches 3.6 kHz, notches up to about 9 kHz). | code review, same test |
| Both channels moved almost together (11 degrees apart). | Right channel 36 degrees behind: the sweep moves across the stereo image. COLOR feedback up to 0.92 (was 0.8), default 45 %. | listening still to be done by the person |

---

# Ritmo-6 v1.3.1 (2026-11-23)

| Change | Behaviour | Verified by |
|---|---|---|
| MUTE acts on the Mix only | A muted voice still plays (and lights its lamp); it is left out of the stereo Mix together with its FX sends, while its separate output keeps playing. A voice routed to its own DAW track is therefore never doubled in the Mix. The standalone app (Mix only) behaves as before. | test `mute_leaves_the_mix_but_keeps_the_voice_output` |

---

# Ritmo-6 v1.3.0 (2026-11-23)

| Change | Behaviour | Verified by |
|---|---|---|
| Spring LOW CUT / HIGH CUT | 12 dB/octave high-pass (20 Hz = off .. 1 kHz) and low-pass (1 kHz .. 20 kHz = off) on the reverb return only. New host parameters `sp_lowcut`, `sp_highcut`; defaults are off, so older projects and banks sound the same. | build; 18 tests pass; FX panel screenshot |
| Window size | Standalone and plugin open at 1.6x (1344 x 784); the standalone shrinks once to fit a smaller screen. | screenshot 1344 x 784 |
| Routing | Documented in ROUTAGE.md (each voice is in the Mix and on its own output; the separate outputs are dry, pre-pan, unaffected by MASTER VOL). | code review of `Engine::next_frame` and the plugin's output ports |

---

# Ritmo-6 v1.2.0 — FX expansion audit (2026-11-22)

## New in 1.2.0
| Feature | Behaviour | Verified by |
|---|---|---|
| Four shared FX buses | PHASER (4 all-pass stages, LFO 0.03–12 Hz, COLOR = feedback), DISTORTION (op-amp style: pre-emphasis, gain-dependent bandwidth, 4× oversampled clipping, FILTER low-pass, FAT keeps the lows), DELAY (TAPE / BBD / MOD, SYNC in 13 note values or FREE 20 ms–2 s, feedback with per-mode colour), SPRING REVERB (3 springs of 24 dispersive all-pass stages, DECAY, DAMPING, TENSION, DRIVE, KICK). Each has MIX, LEVEL and BYPASS. Buses never feed each other. | tests `silent_buses_stay_silent`, `every_processor_is_stable_at_extremes` (every knob at maximum, all 3 delay modes, 4 s, finite and bounded), `delay_repeats_at_the_set_time` (1/4 at 120 BPM lands at 500 ms ± 1.25 ms), `a_sleeping_spring_still_answers_the_kick` |
| Sends | 4 sends per voice (PH DS DL SP), taken after the voice's fader and pan, into the four buses; the returns are added to the stereo mix only. The 6 separate outputs stay dry. | code review of `Engine::next_frame` |
| Idle effects | A processor with no input and a silent tail for 0.5 s sleeps until something is sent to it (or the spring is kicked), so FX cost no CPU when unused. | `a_sleeping_spring_still_answers_the_kick`, `delay_repeats_at_the_set_time` (wakes after 2 s of silence) |
| NUDGE (column A) | Moves one voice up to half a step early or late. Early hits are queued from the previous step, so they really sound before the grid (disco claps before the snare). | `nudge_moves_a_voice_early_or_late` |
| DRIFT (column B) | This voice's share of SOUND DRIFT (0–100 %, default 100 % = the 1.1 behaviour). | code review |
| SWING | 50 % (straight) to 75 %: every second 16th is pushed late. Applied on the grid, so it combines with TEMPO DRIFT and NUDGE. | `swing_delays_every_second_step` |
| FX panel | The FX button turns the main plate over around a horizontal hinge (0.65 s, slow start, quick swing, small settle), showing the circuit board inside, then the effects on its back. Drawn in perspective; nothing on the turning plate can be clicked while it moves; no effect on the sound. | screenshots at 30 %, 47 % and 62 % of the turn |
| Program icon | The person's RITMO·6 icon in the window title bar, the task bar and on `Ritmo-6.exe`. | build (Windows resource) |

| Delay noise fix | The simulated tape/BBD hiss was injected inside the repeat loop, and the tape saturation and the 8-bit MOD loop had a gain at or above 1, so at full FEEDBACK/AGE a noise wash or buzz kept going on its own. Hiss now rides on the repeats only, proportional to their level; the loop gain stays under 1. | test `delay_at_full_feedback_dies_away_without_leftover_noise` (all 3 modes, FEEDBACK and AGE at max: below 5 % after 40 s) |

## Compatibility
- Existing parameter IDs unchanged; new: `nudge`, `drshare`, `sph`, `sds`, `sdl`, `ssp` (per voice), `swing`, and the `ph_*`, `ds_*`, `dl_*`, `sp_*` FX parameters. VST3 class ID and CLAP ID unchanged.
- Projects and banks saved with 1.0–1.1 open with every send at 0 and NUDGE/SWING at 0, DRIFT at 100 %: they sound exactly as before.
- The panel is 840 × 490 (was 760 × 490); it scales to any window size.

## Checks (1.2.0)
| Area | Result |
|---|---|
| Tests | 16 pass (engine, bank, effects). |
| Audio thread | Effect buffers are allocated when the plugin starts or the sample rate changes, never in `process`. Parameter changes are smoothed (15 ms). |
| Build | Release VST3/CLAP and standalone build; only warnings come from the nih-plug export macro. |

---

# Ritmo-6 v1.1.0 — pre-production audit (2026-11-21)

## New in 1.1.0
| Feature | Behaviour | Verified by |
|---|---|---|
| MULTIPLY saturation | Each voice has a "capacitor": a normal hit sets it to 1, every extra MULTIPLY hit in the same step adds 1. It discharges with a time constant of 40 % of the voice's decay (20–400 ms). The excess above 1 pushes the voice into a tanh saturation (more level and drive), like an 808/909 retriggered faster than it can recover. Single hits are untouched. | test `multiply_hits_saturate` (4-hit roll carries >15 % more energy than the same hits without stacking, output stays finite and below 1.5) |
| TEMPO DRIFT (0–100 %) | *Revised in 1.1.2:* two-sided knob, 50 % = no drift (default); towards 0 % steps can only fall late (up to 0.4 step), towards 100 % only early (up to 0.4 step); how far each step goes is set by the random structure below. Tested by `tempo_drift_knob_is_two_sided`. *1.1.1:* The grid keeps the exact tempo; each step plays slightly early or late around its own grid position (up to about ±0.3 step at 100 %): an in-bar pattern (which of the 16 positions lean early/late, 12 %), a slow wave (1–3 cycles per 8 bars, 15 %) and per-step looseness (4 %), all faded by a window that is 0 at every 8-bar boundary. Nothing accumulates, so there is no catch-up step and no audible tempo change. Same in host-sync mode (steps can also play early). New pattern and wave every 8 bars. | tests `tempo_drift_realigns_every_128_steps` (steps leave the grid; every gap 0.4–1.6 steps; gaps around each 8-bar boundary within 10 % of normal; steps 128/256 on the grid) and `host_sync_drift_keeps_every_step_once` |
| SOUND DRIFT (0–100 %) | Each hit draws its own pitch (±1.4 semitones), decay (±0.5 V ≈ x/÷1.4), cutoff (±0.6 V) and level (±25 %) at full setting. Works with both MINI and ORIG engines. | code review; covered by `every_voice_makes_a_finite_sound` |

## Checks
| Area | Result |
|---|---|
| Build | `cargo build --release`: VST3/CLAP + standalone, no warnings from project code. C runtime linked statically (no VC++ redistributable needed). |
| Exports | VST3 `GetPluginFactory`, `InitDll`, `ExitDll`; CLAP `clap_entry`. Vendor "Geranium". |
| Tests | 7 engine tests pass (voices, clock, host sync, MIDI keys, MULTIPLY split, saturation, drift realignment). |
| Audio thread | No allocation, locks or file access in `process`: parameters read into a stack struct per block, pattern memory is atomics. File dialogs only run on the GUI thread. |
| Output safety | Mix clamped to ±4; **fixed**: a non-finite sample now outputs silence and resets the voices instead of reaching the host. |
| MIDI | **Fixed**: releasing a start key (58+) always counts, so switching KEYB CTRL off while holding a key can't leave the sequencer stuck. |
| Host transport | **Fixed**: a drift-delayed hit is cancelled when the host stops, so it can't fire on the next start. |
| Sample rate | Set in `initialize`, voices reset in `reset`; all times are computed from the current rate. |
| State | Patterns, MULTIPLY counts, mode and kit are saved with the host project; all parameters (incl. SOUND, T.DRIFT, S.DRIFT) are host parameters and in bank files. Projects saved with 1.0 open (new parameters take their defaults: 0 %). |
| Parameter IDs | Existing IDs unchanged; new: `tdrift`, `sdrift`. VST3 class ID and CLAP ID unchanged, so hosts see 1.1 as the same plugin. |

## Known limits (not blocking)
- Envelope and pitch conversions call `powf` per sample (about 30 per voice per sample): fine on any recent CPU, could be cached if needed.
- Not tested inside a DAW by the builder; the person tested 1.0 in their DAW.
- Windows SmartScreen will warn about the unsigned `Ritmo-6.exe`.
