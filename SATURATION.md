# Ritmo-6 — saturation of close hits

## What the real TR-808 and TR-909 do

Nothing is "sampled" on these machines: each voice is a small analog circuit that receives a trigger pulse (about
1 ms) and answers with a sound that slowly dies away. When it is triggered again **before it has finished
sounding**, three things happen:

1. **The energy adds up.** The heart of the 808 bass drum is a resonant filter (a "bridged T") that rings like a
   struck bell. A new hit adds its energy to what is still ringing; depending on when it lands, the ringing is
   reinforced (most often) or partly cancelled. The capacitor envelopes (snare, toms, the 909's hi-hat, the 808's
   cymbal VCA) restart from the level they were at: the sound never goes back to zero between two quick hits, it
   gets denser.
2. **The output stage saturates.** The growing signal reaches the limit of the output transistors and op-amps: the
   peaks round off, the sound thickens and gains odd harmonics. It is gentle, not hard clipping.
3. **It depends on time.** A lone hit, or hits spaced far enough for the voice to die away, are always clean. The
   closer the hits and the longer the sound (a long bass drum more than a short hi-hat), the stronger the effect.
   It is therefore **gradual**.

*Sources: the TR-808 and TR-909 circuit descriptions (Roland service notes and the published analyses of the 808
bass drum circuit, notably the model by K. J. Werner, J. S. Abel and J. O. Smith, DAFx 2014). The figures below
are a model, not a measurement of a real machine.*

## What Ritmo-6 did before (1.1 to 1.3.3)

- Only **MULTIPLY** hits charged the "capacitor"; a normal step reset it to 1, even when steps followed quickly.
- From the 2nd hit of a MULTIPLY step, the charge went from 1 to about 2 and the saturation was **full at once**
  (100 % mix): hence the feeling that "it saturates as soon as there is a MULTIPLY step".

## What Ritmo-6 does now (since 1.3.4)

- **Every hit** (normal step or MULTIPLY) adds one unit of charge to what is left from the previous hits.
- The charge **leaks** away with a time constant of a fifth of the voice's length (from 15 ms for a very short
  sound to 300 ms for a long one).
- A lone hit leaves a charge of 1: **no effect**. Only the excess over 1 ("the heat") acts, and it comes in
  smoothly: `weight = 1 − e^(−2 × heat)`, `drive = 1 + 0.6 × heat`.
- The output stage is modelled as a soft ceiling: untouched up to 0.9, then rounding off towards 1.6. The level
  therefore never drops: it rises, then squashes gently.

### Measured (MINI kit bass drum, peak of the 4th hit relative to a lone hit)

| Gap between hits | Example | Peak |
|---|---|---|
| 1 s | lone hits | ×1.00 (clean) |
| 250 ms | eighth notes at 120 BPM | ×1.00 (clean) |
| 125 ms | sixteenth notes at 120 BPM | ×1.08 (+0.7 dB, just warmer) |
| 60 ms | MULTIPLY ×2 at 120 BPM | ×1.23 (+1.8 dB) |
| 30 ms | MULTIPLY ×4 at 120 BPM | ×1.57 (+3.9 dB, it crunches) |
| 15 ms | very tight roll | ×1.63 (+4.2 dB) |

A short sound (hi-hat, claves) recovers much faster: it hardly saturates except on MULTIPLY ×3 or ×4.

Checked by the test `multiply_hits_saturate`: clean at 1 s, a steady rise as hits get closer, and 2 hits in a
step saturate less than 4.
