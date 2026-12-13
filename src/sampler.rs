//! SAMPLE engine: a sample player per voice.
//!
//! Each voice can hold one sound file (WAV: 8/16/24/32-bit integer or 32/64-bit float, any
//! number of channels, mixed to mono, at most `MAX_SECONDS`). The sound module's knobs read, on
//! this engine (same slot, SAMPLE meaning):
//! TUNE = pitch (5 V = as recorded, 1 V per octave), DECAY = fade after the attack (10 V = none),
//! VOLUME = level, P.DECAY = START, P.DEPTH = END (END before START plays backwards),
//! PM RATE = ATTACK, PM LEV = DRIVE, NOISE VOLUME = SWEEP (pitch starts up to 2 octaves higher),
//! NOISE DECAY = SWEEP TIME, FILTER FREQ = CUTOFF, RESO = RESO, F.DECAY = filter envelope
//! (cutoff opened by 3 V, closing over that time), LP/HP = LP / HP.
//! Everything around the engine (ACCENT, SOUND DRIFT, retrigger saturation, NUDGE, FX sends,
//! the mixer) applies as on the other engines.

use crate::dsp::VoiceSettings;
use crate::params::{env_seconds, volts_to_hz, FILTER_HP_THRESHOLD};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

/// Longest sample kept (longer files are cut), so projects stay a reasonable size.
pub const MAX_SECONDS: f32 = 10.0;
/// Number of bars in the waveform picture.
pub const PEAK_BINS: usize = 240;

/// A loaded sample (mono).
pub struct SampleData {
    /// File name shown on the panel.
    pub name: String,
    /// Where it was loaded from.
    pub path: String,
    pub rate: f32,
    pub data: Vec<f32>,
    /// Largest level in each of PEAK_BINS slices (the waveform picture).
    pub peaks: Vec<f32>,
    /// The file was longer than MAX_SECONDS and was cut.
    pub truncated: bool,
    /// The sample as stored in projects (16-bit, base64), made the first time it is saved.
    stored: OnceLock<String>,
}

/// How a sample is kept in projects and banks: the file's name and place, and the sound
/// itself (16-bit mono, base64), so a project opens with its samples on another computer.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SampleRef {
    pub name: String,
    #[serde(default)]
    pub path: String,
    pub rate: f32,
    #[serde(default)]
    pub pcm16: String,
}

impl SampleData {
    pub fn new(name: String, path: String, rate: f32, mut data: Vec<f32>) -> Self {
        let max = (MAX_SECONDS * rate.max(1.0)) as usize;
        let truncated = data.len() > max;
        data.truncate(max);
        for x in data.iter_mut() {
            if !x.is_finite() {
                *x = 0.0;
            }
            *x = x.clamp(-1.0, 1.0);
        }
        let n = data.len().max(1);
        let peaks = (0..PEAK_BINS)
            .map(|b| {
                let a = b * n / PEAK_BINS;
                let z = ((b + 1) * n / PEAK_BINS).max(a + 1).min(data.len());
                data.get(a..z).map(|s| s.iter().fold(0.0f32, |m, x| m.max(x.abs()))).unwrap_or(0.0)
            })
            .collect();
        SampleData { name, path, rate: rate.clamp(1000.0, 384_000.0), data, peaks, truncated, stored: OnceLock::new() }
    }

    pub fn seconds(&self) -> f32 {
        self.data.len() as f32 / self.rate
    }

    pub fn to_ref(&self) -> SampleRef {
        let pcm16 = self
            .stored
            .get_or_init(|| {
                let mut b = Vec::with_capacity(self.data.len() * 2);
                for x in &self.data {
                    b.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
                }
                base64_encode(&b)
            })
            .clone();
        SampleRef { name: self.name.clone(), path: self.path.clone(), rate: self.rate, pcm16 }
    }

    /// Back from a project: the stored sound, or the file again when the sound isn't stored.
    pub fn from_ref(r: &SampleRef) -> Option<SampleData> {
        if !r.pcm16.is_empty() {
            let b = base64_decode(&r.pcm16)?;
            let data = b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32767.0).collect();
            return Some(SampleData::new(r.name.clone(), r.path.clone(), r.rate, data));
        }
        load_file(std::path::Path::new(&r.path)).ok()
    }
}

/// Read a sound file (WAV).
pub fn load_file(path: &std::path::Path) -> Result<SampleData, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("could not read the file: {e}"))?;
    let (rate, data) = decode_wav(&bytes)?;
    if data.is_empty() {
        return Err("the file holds no sound".into());
    }
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "sample".into());
    Ok(SampleData::new(name, path.to_string_lossy().to_string(), rate, data))
}

/// Decode a WAV file to mono samples: (sample rate, samples).
pub fn decode_wav(b: &[u8]) -> Result<(f32, Vec<f32>), String> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("not a WAV file (only WAV is read)".into());
    }
    let u16_at = |p: usize| u16::from_le_bytes([b[p], b[p + 1]]);
    let u32_at = |p: usize| u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]);
    let mut p = 12;
    let mut fmt: Option<(u16, usize, u32, usize)> = None;
    let mut data: Option<&[u8]> = None;
    while p + 8 <= b.len() {
        let id = &b[p..p + 4];
        let len = u32_at(p + 4) as usize;
        let body = p + 8;
        let end = body.saturating_add(len).min(b.len());
        if id == b"fmt " && end >= body + 16 {
            let mut format = u16_at(body);
            let channels = u16_at(body + 2) as usize;
            let rate = u32_at(body + 4);
            let bits = u16_at(body + 14) as usize;
            if format == 0xFFFE && end >= body + 26 {
                format = u16_at(body + 24); // WAVE_FORMAT_EXTENSIBLE: the sub-format
            }
            fmt = Some((format, channels.max(1), rate, bits));
        } else if id == b"data" {
            data = Some(&b[body..end]);
        }
        p = body + len + (len & 1);
    }
    let (format, channels, rate, bits) = fmt.ok_or("WAV file without a format chunk")?;
    let data = data.ok_or("WAV file without sound data")?;
    let bytes = bits.div_ceil(8);
    if bytes == 0 || rate == 0 {
        return Err("unreadable WAV format".into());
    }
    let frame = bytes * channels;
    let read = |s: &[u8]| -> Option<f32> {
        Some(match (format, bits) {
            (1, 8) => (s[0] as f32 - 128.0) / 128.0,
            (1, 16) => i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0,
            (1, 24) => (i32::from_le_bytes([0, s[0], s[1], s[2]]) >> 8) as f32 / 8_388_608.0,
            (1, 32) => i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 2_147_483_648.0,
            (3, 32) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]),
            (3, 64) => f64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]) as f32,
            _ => return None,
        })
    };
    if read(&[0u8; 8][..bytes]).is_none() {
        return Err(format!("WAV format not supported ({bits}-bit, format {format})"));
    }
    let out = data
        .chunks_exact(frame)
        .map(|f| f.chunks_exact(bytes).map(|s| read(s).unwrap_or(0.0)).sum::<f32>() / channels as f32)
        .collect();
    Ok((rate as f32, out))
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(B64[(n >> 18) as usize & 63] as char);
        s.push(B64[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    s
}

pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let s: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    for q in s.chunks(4) {
        if q.len() < 4 {
            return None;
        }
        let pad = q.iter().filter(|&&c| c == b'=').count();
        let mut n = 0u32;
        for &c in q {
            n = n << 6 | if c == b'=' { 0 } else { val(c)? };
        }
        out.push((n >> 16) as u8);
        if pad < 2 {
            out.push((n >> 8) as u8);
        }
        if pad < 1 {
            out.push(n as u8);
        }
    }
    Some(out)
}

// ------------------------------------------------------------------ knobs

/// The SAMPLE engine's knob names, in the 13 sound-knob order.
pub const KNOB_LABELS: [&str; 13] = [
    "TUNE", "DECAY", "VOLUME", "START", "END", "ATTACK", "DRIVE", "SWEEP", "SWEEP TIME", "CUTOFF", "RESO", "F.ENV", "LP/HP",
];

/// A fresh sample voice (the person's choice): TUNE 0, DECAY max (no fade), VOLUME 100 %,
/// START 0 %, END 100 %, no ATTACK, DRIVE 0 %, SWEEP 0 octave, SWEEP TIME 9.8 ms (its lowest),
/// CUTOFF 14 kHz (open), RESO 0 %, F.ENV 9.8 ms (its lowest: no envelope), LP. PAN RANDOM 0 %
/// goes with it (see params::move_voice).
pub const DEFAULT_KNOBS: [f32; 13] = [5.0, 10.0, 10.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0];

/// ATTACK: 0 V = none, up to 0.5 s at 10 V.
pub fn attack_seconds(v: f32) -> f32 {
    if v <= 0.05 {
        0.0
    } else {
        0.0005 * (1000.0f32).powf(v.clamp(0.0, 10.0) / 10.0)
    }
}

/// DECAY: 10 V (and up from 9.95) = no fade, the whole sample plays.
pub fn decays(v: f32) -> bool {
    v < 9.95
}

/// What a knob is set to, in its own units (hover text).
pub fn describe(slot: usize, v: f32) -> String {
    let ms = |s: f32| if s >= 1.0 { format!("{s:.2} s") } else { format!("{:.1} ms", s * 1000.0) };
    match slot {
        0 => {
            let st = (v - 5.0) * 12.0;
            format!("{st:+.1} semitones")
        }
        1 => if decays(v) { format!("fades over {}", ms(env_seconds(v))) } else { "no fade (whole sample)".into() },
        3 => format!("starts at {:.1}%", v * 10.0),
        4 => format!("ends at {:.1}%", v * 10.0),
        5 => if attack_seconds(v) <= 0.0 { "none".into() } else { ms(attack_seconds(v)) },
        7 => format!("starts {:.2} octave(s) higher", v.clamp(0.0, 10.0) * 0.2),
        8 | 11 => ms(env_seconds(v)),
        9 => {
            let h = volts_to_hz(v);
            if h >= 1000.0 { format!("{:.2} kHz", h / 1000.0) } else { format!("{h:.0} Hz") }
        }
        12 => (if v >= FILTER_HP_THRESHOLD { "High-pass" } else { "Low-pass" }).to_string(),
        _ => format!("{:.0}%", v * 10.0),
    }
}

// ------------------------------------------------------------------ the voice

#[derive(Default)]
pub struct Sampler {
    data: Option<Arc<SampleData>>,
    pos: f64,
    fresh: bool,
    active: bool,
    t: u32,
    amp: f32,
    ic1: f32,
    ic2: f32,
    held: f32,
    declick: f32,
    last: f32,
}

#[inline]
fn hermite(d: &[f32], pos: f64) -> f32 {
    let n = d.len() as isize;
    let i = pos.floor() as isize;
    let f = (pos - i as f64) as f32;
    let at = |k: isize| if k >= 0 && k < n { d[k as usize] } else { 0.0 };
    let (y0, y1, y2, y3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
    let c1 = 0.5 * (y2 - y0);
    let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
    ((c3 * f + c2) * f + c1) * f + y1
}

impl Sampler {
    /// Give the voice a sample (None = silent).
    pub fn set_sample(&mut self, data: Option<Arc<SampleData>>) {
        self.data = data;
        self.active = false;
    }

    pub fn trigger(&mut self) {
        self.held = self.last;
        self.declick = 1.0;
        self.fresh = true;
        self.t = 0;
        self.amp = 1.0;
        self.active = self.data.is_some();
    }

    pub fn render(&mut self, s: &VoiceSettings, sr: f32) -> f32 {
        let mut out = 0.0;
        if self.active {
            if let Some(d) = self.data.clone() {
                out = self.play(&d, s, sr);
            } else {
                self.active = false;
            }
        }
        if self.declick > 0.0 {
            out += self.held * self.declick;
            self.declick = (self.declick - 1.0 / (0.002 * sr)).max(0.0);
        }
        self.last = out;
        out
    }

    fn play(&mut self, d: &SampleData, s: &VoiceSettings, sr: f32) -> f32 {
        let len = d.data.len();
        if len < 2 {
            self.active = false;
            return 0.0;
        }
        let last = (len - 1) as f64;
        let start = (s.pitch_decay / 10.0).clamp(0.0, 1.0) as f64 * last;
        let end = (s.pitch_decay_vol / 10.0).clamp(0.0, 1.0) as f64 * last;
        if self.fresh {
            self.pos = start;
            self.fresh = false;
        }
        let dir = if end >= start { 1.0 } else { -1.0 };
        let left = (end - self.pos) * dir;
        if left <= 0.0 {
            self.active = false;
            return 0.0;
        }
        let secs = self.t as f32 / sr;
        self.t = self.t.saturating_add(1);

        // pitch: TUNE plus the SWEEP, which falls back in a straight line over SWEEP TIME
        let sweep_t = env_seconds(s.noise_decay).max(0.001);
        let sweep = s.noise_volume.clamp(0.0, 10.0) * 0.2 * (1.0 - secs / sweep_t).max(0.0);
        let rate = d.rate as f64 / sr as f64 * (2.0f64).powf((s.tone_tune - 5.0 + sweep) as f64);
        let x = hermite(&d.data, self.pos);
        self.pos += dir * rate.min(64.0);

        // amplitude: ATTACK, then DECAY (unless 10 V), and a 2 ms fade before END
        let att = attack_seconds(s.pm_rate);
        let a = if secs < att { secs / att } else { 1.0 };
        if secs >= att && decays(s.tone_decay) {
            self.amp *= (-6.907_755 / (env_seconds(s.tone_decay).max(0.0005) * sr)).exp();
        }
        let tail = ((left / d.rate as f64) as f32 / 0.002).min(1.0);
        let mut y = x * a * self.amp * tail;

        // filter: CUTOFF (+3 V filter envelope closing over F.ENV), LP or HP
        let fenv = if s.filter_decay > 0.05 { (1.0 - secs / env_seconds(s.filter_decay)).max(0.0) } else { 0.0 };
        let cutoff_v = s.filter_freq + 3.0 * fenv;
        let hp = s.filter_hp >= FILTER_HP_THRESHOLD;
        let bypass = if hp { cutoff_v <= 0.05 } else { cutoff_v >= 9.95 } && s.filter_reso <= 0.05;
        let fc = volts_to_hz(cutoff_v).clamp(20.0, sr * 0.45);
        let g = (std::f32::consts::PI * fc / sr).tan();
        let k = 2.0 - 1.94 * (s.filter_reso / 10.0).clamp(0.0, 1.0);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = y - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        if !bypass {
            y = if hp { y - k * v1 - v2 } else { v2 };
        }

        // DRIVE into a soft ceiling
        let drive = (s.pm_level / 10.0).clamp(0.0, 1.0);
        if drive > 0.0 {
            let g = 1.0 + 6.0 * drive;
            y = (g * y).tanh() / g.tanh();
        }
        if self.amp < 1e-4 {
            self.active = false;
        }
        y * (s.tone_volume / 10.0).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(k: [f32; 13]) -> VoiceSettings {
        let mut a = [0.0f32; 16];
        a[..13].copy_from_slice(&k);
        VoiceSettings::from_array(&a)
    }

    /// A 100 ms 1 kHz sine at 48 kHz.
    fn sine() -> Arc<SampleData> {
        let data = (0..4800).map(|i| (i as f32 / 48.0 * std::f32::consts::TAU).sin() * 0.8).collect();
        Arc::new(SampleData::new("sine.wav".into(), String::new(), 48000.0, data))
    }

    fn render(k: [f32; 13], n: usize) -> Vec<f32> {
        let mut v = Sampler::default();
        v.set_sample(Some(sine()));
        v.trigger();
        let s = settings(k);
        (0..n).map(|_| v.render(&s, 48000.0)).collect()
    }

    fn crossings(x: &[f32]) -> usize {
        x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count()
    }

    #[test]
    fn plays_as_recorded_then_stops() {
        let out = render(DEFAULT_KNOBS, 9600);
        let peak = out.iter().fold(0.0f32, |m, y| m.max(y.abs()));
        assert!((peak - 0.8).abs() < 0.05, "volume 100 % of a 0.8 sine: {peak}");
        assert!((95..=101).contains(&crossings(&out[..4800])), "1 kHz over 100 ms: {}", crossings(&out[..4800]));
        assert!(out[5000..].iter().all(|y| y.abs() < 1e-6), "silent after the end");
    }

    #[test]
    fn tune_start_end_and_reverse() {
        let mut k = DEFAULT_KNOBS;
        k[0] = 6.0; // an octave up: twice as fast, half as long
        let out = render(k, 4800);
        assert!(out[2500..].iter().all(|y| y.abs() < 1e-6));
        assert!((95..=101).contains(&crossings(&out[..2400])));
        let mut k = DEFAULT_KNOBS;
        k[3] = 5.0; // START half way
        let out = render(k, 4800);
        assert!(out[2500..].iter().all(|y| y.abs() < 1e-6), "only the second half plays");
        let mut k = DEFAULT_KNOBS;
        k[3] = 10.0;
        k[4] = 0.0; // END before START: backwards
        let out = render(k, 6000);
        assert!(out[200..4700].iter().any(|y| y.abs() > 0.3) && out[4900..].iter().all(|y| y.abs() < 1e-6));
    }

    #[test]
    fn decay_fades_and_filter_cuts() {
        let mut k = DEFAULT_KNOBS;
        k[1] = 20.0 / 3.0 + (0.02f32).log2(); // fade to -60 dB over 20 ms
        let out = render(k, 4800);
        let late = out[2000..2400].iter().fold(0.0f32, |m, y| m.max(y.abs()));
        assert!(late < 0.01, "faded: {late}");
        let mut k = DEFAULT_KNOBS;
        k[9] = 2.0; // low-pass at 55 Hz: a 1 kHz sine is almost gone
        let out = render(k, 4000);
        let peak = out[1000..].iter().fold(0.0f32, |m, y| m.max(y.abs()));
        assert!(peak < 0.05, "filtered: {peak}");
    }

    #[test]
    fn wav_files_and_storage_round_trip() {
        // 16-bit stereo WAV
        let frames: Vec<(i16, i16)> = (0..100).map(|i| (i * 100, -(i * 100))).collect();
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + 400u32).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        for v in [16u32] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for v in [1u16, 2] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&44100u32.to_le_bytes());
        b.extend_from_slice(&(44100u32 * 4).to_le_bytes());
        for v in [4u16, 16] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(b"data");
        b.extend_from_slice(&400u32.to_le_bytes());
        for (l, r) in &frames {
            b.extend_from_slice(&l.to_le_bytes());
            b.extend_from_slice(&r.to_le_bytes());
        }
        let (rate, data) = decode_wav(&b).unwrap();
        assert_eq!(rate, 44100.0);
        assert_eq!(data.len(), 100);
        assert!(data.iter().all(|x| x.abs() < 1e-6), "left and right cancel in mono");
        assert!(decode_wav(b"not a wav").is_err());
        // a sample through a project and back
        let s = sine();
        let r: SampleRef = serde_json::from_str(&serde_json::to_string(&s.to_ref()).unwrap()).unwrap();
        let back = SampleData::from_ref(&r).unwrap();
        assert_eq!(back.data.len(), s.data.len());
        assert!(back.data.iter().zip(&s.data).all(|(a, b)| (a - b).abs() < 1e-4));
        for n in 0..5 {
            let v: Vec<u8> = (0..n).map(|i| i as u8 * 77).collect();
            assert_eq!(base64_decode(&base64_encode(&v)).unwrap(), v);
        }
    }
}
