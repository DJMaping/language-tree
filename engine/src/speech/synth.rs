//! js/engine/speech/synth.js: a Klatt-style formant synthesizer driven by the IPA. Bit for bit: the state is f64
//! as in JS, each sample is stored into an f32 (the JS Float32Array), and every product keeps the JS's
//! left-to-right order.
use crate::features::parse_word;
use crate::jsmath;
use crate::types::{PhType, Phoneme};
use crate::unicode::{is_letter, is_mark};

pub const RATE: f64 = 22050.0;
const PI: f64 = std::f64::consts::PI;

fn frame_len() -> usize { jsmath::round(RATE * 0.005) as usize }

/// `vowelFormants(f)`: F1..F3 from height (default 3), backness (default 2) and rounding.
pub fn vowel_formants(height: Option<f64>, back: Option<f64>, round: bool) -> [f64; 3] {
    let h = jsmath::max(1.0, jsmath::min(5.0, height.unwrap_or(3.0)));
    let b = jsmath::max(1.0, jsmath::min(3.0, back.unwrap_or(2.0)));
    let f1 = 270.0 + (h - 1.0) * 125.0;
    let front = 2290.0 - (h - 1.0) * 120.0;
    let backf = 870.0 + (h - 1.0) * 65.0;
    let mut f2 = front + (backf - front) * ((b - 1.0) / 2.0);
    let mut f3 = 2650.0 + if b == 1.0 { 300.0 - (h - 1.0) * 60.0 } else { 0.0 };
    if round { f2 -= if b < 2.0 { 380.0 } else { 110.0 }; f3 -= 280.0; }
    [f1, f2, f3]
}

fn formants_of(p: &Phoneme) -> [f64; 3] {
    match p.vow() { Some(v) => vowel_formants(Some(v.height), Some(v.back), v.round), None => vowel_formants(None, None, false) }
}

/// PLACE: [locus, noise centre, width, loudness]; glottal has neither.
pub const PLACE: [(&str, Option<f64>, Option<[f64; 3]>); 13] = [
    ("bilabial", Some(850.0), Some([1400.0, 2600.0, 0.12])),
    ("labiodental", Some(1100.0), Some([6500.0, 3500.0, 0.18])),
    ("dental", Some(1550.0), Some([5800.0, 3500.0, 0.16])),
    ("alveolar", Some(1750.0), Some([6200.0, 1800.0, 0.9])),
    ("postalveolar", Some(2000.0), Some([3300.0, 1600.0, 0.85])),
    ("retroflex", Some(1550.0), Some([2900.0, 1300.0, 0.7])),
    ("alveolopalatal", Some(2250.0), Some([4000.0, 1600.0, 0.75])),
    ("palatal", Some(2300.0), Some([3700.0, 1600.0, 0.55])),
    ("velar", Some(1600.0), Some([1800.0, 1000.0, 0.45])),
    ("labiovelar", Some(900.0), Some([1500.0, 1200.0, 0.35])),
    ("uvular", Some(1200.0), Some([1300.0, 900.0, 0.45])),
    ("pharyngeal", Some(1150.0), Some([1100.0, 900.0, 0.35])),
    ("glottal", None, None),
];
const NASAL_F2: [(&str, f64); 10] = [("bilabial", 1100.0), ("labiodental", 1150.0), ("dental", 1500.0), ("alveolar", 1600.0), ("retroflex", 1450.0),
    ("postalveolar", 1800.0), ("alveolopalatal", 2000.0), ("palatal", 2100.0), ("velar", 2000.0), ("uvular", 1500.0)];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind { V, C, Gap, Stop }

#[derive(Clone, Debug)]
struct Fric { ms: f64, band: Option<[f64; 3]>, af: f64 }

/// One sound's targets (the JS object, with JS's `|| 0` reads folded in).
#[derive(Clone, Debug)]
struct Unit {
    kind: Kind,
    ms: f64,
    f: Option<[f64; 3]>,
    av: f64,
    af: f64,
    ah: f64,
    band: Option<[f64; 3]>,
    nasal: bool,
    trill: bool,
    tone: Option<f64>,
    stressed: bool,
    voiced: bool,
    burst: [f64; 3],
    burst_amp: f64,
    asp: f64,
    fric: Option<Fric>,
    sentence: usize,
}

fn unit(kind: Kind, ms: f64) -> Unit {
    Unit { kind, ms, f: None, av: 0.0, af: 0.0, ah: 0.0, band: None, nasal: false, trill: false, tone: None, stressed: false, voiced: false,
        burst: [0.0; 3], burst_amp: 0.0, asp: 0.0, fric: None, sentence: 0 }
}

fn targets(ph: &Phoneme, next: Option<&Phoneme>, prev: Option<&Phoneme>) -> Unit {
    if let Some(v) = ph.vow() {
        let fs = vowel_formants(Some(v.height), Some(v.back), v.round);
        let stressed = v.stress == 1.0;
        let mut u = unit(Kind::V, (if stressed { 140.0 } else { 95.0 }) * if v.long { 1.7 } else { 1.0 });
        u.f = Some(fs); u.av = if stressed { 1.0 } else { 0.85 }; u.nasal = v.nasal; u.tone = v.tone; u.stressed = stressed;
        return u;
    }
    let f = ph.cons().unwrap();
    let (_, locus0, noise) = PLACE.iter().find(|(p, _, _)| *p == f.place).copied().unwrap_or(PLACE[3]);
    let near = match (next, prev) {
        (Some(n), _) if n.kind == PhType::V => Some(n),
        (_, Some(p)) if p.kind == PhType::V => Some(p),
        _ => None,
    };
    let nv = near.map_or([500.0, 1500.0, 2500.0], formants_of);
    let locus = locus0.unwrap_or(nv[1]);
    let fv = [250.0, (locus + nv[1]) / 2.0, nv[2]];
    let voiced = f.voice;
    let asp = f.aspirated;
    let c = |ms: f64, fs: [f64; 3], av: f64| { let mut u = unit(Kind::C, ms); u.f = Some(fs); u.av = av; u };
    if f.place == "glottal" && f.manner == "stop" { return unit(Kind::Gap, 60.0); }
    if f.place == "glottal" { let mut u = c(75.0, nv, if voiced { 0.35 } else { 0.0 }); u.ah = 0.55; return u; }
    if f.manner == "stop" || f.manner == "affricate" {
        let fr = if f.manner == "affricate" { Some(Fric { ms: 75.0, band: noise, af: noise.map_or(0.5, |n| n[2]) }) } else { None };
        let mut u = unit(Kind::Stop, 60.0);
        u.f = Some(fv); u.voiced = voiced; u.burst = noise.unwrap_or([2000.0, 2000.0, 0.5]);
        u.burst_amp = if f.glottalised && !voiced { 1.3 } else { 0.9 };
        u.asp = if asp { 50.0 } else if voiced { 0.0 } else { 12.0 };
        u.fric = fr;
        return u;
    }
    if f.manner == "fricative" {
        let band = if f.lateral { [4600.0, 2200.0, 0.6] } else { noise.unwrap_or([3000.0, 2000.0, 0.5]) };
        let mut u = c(if voiced { 85.0 } else { 105.0 }, fv, if voiced { 0.45 } else { 0.0 });
        u.af = band[2]; u.band = Some(band);
        return u;
    }
    if f.manner == "nasal" {
        let nf = NASAL_F2.iter().find(|(p, _)| *p == f.place).map_or(1600.0, |(_, x)| *x);
        let mut u = c(70.0, [260.0, nf, 2600.0], 0.55); u.nasal = true; return u;
    }
    if f.manner == "trill" { let mut u = c(95.0, [420.0, 1300.0, 1700.0], 0.65); u.trill = true; return u; }
    if f.manner == "tap" { return c(28.0, [400.0, 1500.0, 1800.0], 0.45); }
    if f.lateral { return c(65.0, [360.0, if f.place == "velar" { 900.0 } else { 1150.0 }, 2650.0], 0.7); }
    if f.place == "palatal" { return c(55.0, [280.0, 2200.0, 2950.0], 0.75); }
    if f.place == "labiovelar" || f.place == "bilabial" || f.place == "labiodental" { return c(55.0, [300.0, 760.0, 2300.0], 0.75); }
    c(60.0, [430.0, 1250.0, 1650.0], 0.7)
}

fn coeffs(f: f64, bw: f64) -> [f64; 3] {
    let t = 1.0 / RATE;
    let cc = -jsmath::exp(-2.0 * PI * bw * t);
    let b = 2.0 * jsmath::exp(-PI * bw * t) * jsmath::cos(2.0 * PI * f * t);
    [1.0 - b - cc, b, cc]
}

struct Resonator { y1: f64, y2: f64, k: [f64; 3] }
impl Resonator {
    fn new() -> Resonator { Resonator { y1: 0.0, y2: 0.0, k: [1.0, 0.0, 0.0] } }
    fn set(&mut self, f: f64, bw: f64) { self.k = coeffs(jsmath::min(f, RATE / 2.0 - 200.0), bw); }
    fn step(&mut self, x: f64) -> f64 {
        let [a, b, c] = self.k;
        let y = a * x + b * self.y1 + c * self.y2;
        self.y2 = self.y1; self.y1 = y;
        y
    }
}

#[derive(Clone, Debug)]
struct Frame { f: [f64; 3], f0: f64, av: f64, af: f64, ah: f64, band: Option<[f64; 3]>, burst: f64, nasal: bool }

fn is_break(c: char) -> bool { matches!(c, '\u{2016}' | '|' | '.' | '!' | '?') }
fn keep_char(c: char) -> bool {
    is_letter(c) || is_mark(c) || matches!(c, '\u{2c8}' | '\u{2cc}' | '\u{2d0}' | '\u{2b0}' | '\u{2bc}' | '\u{2b2}' | '\u{2b7}'
        | '\u{2e5}' | '\u{2e6}' | '\u{2e7}' | '\u{2e8}' | '\u{2e9}' | '\u{303}' | '\u{361}')
}

/// The sentences of a text: `text.match(/[^‖|.!?]+[‖|.!?]*/g)`, each trimmed of its breaks, and whether it asks.
fn sentences_of(text: &str) -> Vec<(String, bool)> {
    let cs: Vec<char> = text.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < cs.len() {
        if is_break(cs[i]) { i += 1; continue; }
        let s = i;
        while i < cs.len() && !is_break(cs[i]) { i += 1; }
        let body_end = i;
        while i < cs.len() && is_break(cs[i]) { i += 1; }
        let whole: String = cs[s..i].iter().collect();
        let body: String = cs[s..body_end].iter().collect();
        let t = crate::js::trim(&body).to_string();
        if !t.is_empty() { out.push((t, whole.contains('?'))); }
    }
    out
}

/// `speak(text, {pitch, rate, scale})`: the samples (the JS Float32Array), at RATE a second, peaking at 0.8.
pub fn speak(text: &str, pitch: f64, rate: f64, scale: f64) -> Vec<f32> {
    let parts = sentences_of(text);
    let mut units: Vec<Unit> = vec![];
    let ns = parts.len();
    for (si, (sen, _)) in parts.iter().enumerate() {
        let words: Vec<&str> = sen.split(crate::js::is_js_space).filter(|w| !w.is_empty()).collect();
        for (wi, w) in words.iter().enumerate() {
            let kept: String = w.chars().filter(|c| keep_char(*c)).collect();
            let mut segs: Vec<Phoneme> = parse_word(&kept).unwrap_or_default();
            if !segs.is_empty() && !segs.iter().any(|p| p.vow().map_or(false, |v| v.stress == 1.0)) {
                if let Some(v) = segs.iter().position(|p| p.kind == PhType::V) {
                    if let crate::types::Features::V(f) = &mut segs[v].f { f.stress = 1.0; }
                }
            }
            for i in 0..segs.len() {
                let mut u = targets(&segs[i], segs.get(i + 1), if i > 0 { segs.get(i - 1) } else { None });
                u.sentence = si;
                units.push(u);
            }
            if wi + 1 < words.len() { let mut g = unit(Kind::Gap, 70.0); g.sentence = si; units.push(g); }
        }
        if si + 1 < ns { let mut g = unit(Kind::Gap, 320.0); g.sentence = si; units.push(g); }
    }
    let lasts: Vec<f64> = (0..ns).map(|si| units.iter().filter(|u| u.sentence == si).fold(0.0, |n, u| n + u.ms / rate)).collect();
    let began: Vec<f64> = (0..ns).map(|si| lasts[..si].iter().fold(0.0, |a, b| a + b)).collect();
    if units.is_empty() { return vec![]; }

    let mut frames: Vec<Frame> = vec![];
    let mut fcur = [500.0, 1500.0, 2500.0];
    let total = units.iter().fold(0.0, |n, u| n + u.ms / rate);
    let mut t = 0.0;
    for u in &units {
        let n = jsmath::max(1.0, jsmath::round(u.ms / rate / 5.0)) as usize;
        let from = fcur;
        let to = match u.f { Some(fs) => [fs[0] * scale, fs[1] * scale, fs[2] * scale], None => fcur };
        for i in 0..n {
            let fi = i as f64;
            let glide = jsmath::min(1.0, (fi + 1.0) / 6.0);
            let cur = [from[0] + (to[0] - from[0]) * glide, from[1] + (to[1] - from[1]) * glide, from[2] + (to[2] - from[2]) * glide];
            let si = u.sentence;
            let span = if lasts[si] != 0.0 && !lasts[si].is_nan() { lasts[si] } else { total };
            let progress = jsmath::max(0.0, jsmath::min(1.0, (t + fi * 5.0 - began[si]) / span));
            let mut f0 = pitch * (1.08 - 0.2 * progress);
            if parts[si].1 && progress > 0.8 { f0 = pitch * (0.92 + 1.6 * (progress - 0.8)); }
            if u.stressed { f0 *= 1.12; }
            if let Some(tone) = u.tone.filter(|t| *t != 0.0 && !t.is_nan()) { f0 = pitch * (0.72 + 0.14 * (tone - 1.0)); }
            let (mut av, mut af, mut ah, mut band, mut burst) = (0.0, 0.0, 0.0, None, 0.0);
            match u.kind {
                Kind::V => av = u.av,
                Kind::C => {
                    av = u.av; af = u.af; ah = u.ah; band = u.band;
                    if u.trill { av *= 0.55 + 0.45 * jsmath::cos(2.0 * PI * 25.0 * (fi * 0.005)); }
                }
                Kind::Stop => {
                    let closure = jsmath::round(60.0 / rate / 5.0);
                    let burst_end = closure + 2.0;
                    if fi < closure { av = if u.voiced { 0.18 } else { 0.0 }; }
                    else if fi < burst_end { burst = u.burst_amp; band = Some(u.burst); }
                    else if u.fric.as_ref().map_or(false, |fr| fi < burst_end + jsmath::round(fr.ms / rate / 5.0)) { let fr = u.fric.as_ref().unwrap(); af = fr.af; band = fr.band; }
                    else { ah = if u.asp != 0.0 { 0.5 } else { 0.0 }; av = if u.voiced { 0.4 } else { 0.0 }; }
                }
                Kind::Gap => {}
            }
            frames.push(Frame { f: cur, f0, av, af, ah, band, burst, nasal: u.nasal });
        }
        if u.kind == Kind::Stop {
            let fr_ms = u.fric.as_ref().map_or(0.0, |f| f.ms);
            let extra = 2.0 + jsmath::round(fr_ms / rate / 5.0) + jsmath::round(u.asp / rate / 5.0);
            let base = frames.last().unwrap().clone();
            let mut i = 0.0;
            while i < extra {
                let mut k = base.clone();
                if i < 2.0 { k.burst = u.burst_amp; k.band = Some(u.burst); k.af = 0.0; k.ah = 0.0; k.av = 0.0; }
                else if u.fric.as_ref().map_or(false, |f| i < 2.0 + jsmath::round(f.ms / rate / 5.0)) { let f = u.fric.as_ref().unwrap(); k.af = f.af; k.band = f.band; k.ah = 0.0; k.av = 0.0; k.burst = 0.0; }
                else { k.ah = 0.5; k.av = if u.voiced { 0.4 } else { 0.0 }; k.af = 0.0; k.band = None; k.burst = 0.0; }
                frames.push(k);
                i += 1.0;
            }
        }
        fcur = to;
        t += n as f64 * 5.0;
    }

    let frame = frame_len();
    let mut out = vec![0f32; frames.len() * frame + (RATE / 10.0) as usize];
    let (mut r1, mut r2, mut r3, mut r4, mut r5, mut rn, mut rf) = (Resonator::new(), Resonator::new(), Resonator::new(), Resonator::new(), Resonator::new(), Resonator::new(), Resonator::new());
    r4.set(3500.0, 250.0);
    r5.set(4500.0, 300.0);
    let (mut phase, mut lp, mut seed, mut idx) = (0.0f64, 0.0f64, 12345.0f64, 0usize);
    let mut noise = || {
        let p = seed * 1103515245.0 + 12345.0;
        seed = ((p as u64) & 0x7fffffff) as f64; // ToInt32(p) & 0x7fffffff: p is a positive integer below 2^63
        (seed / 1073741823.0) - 1.0
    };
    let (mut av, mut af, mut ah, mut burst) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut jitter, mut shimmer) = (0.0f64, 0.0f64);
    for fr in &frames {
        jitter += (noise() * 0.012 - jitter) * 0.3;
        shimmer += (noise() * 0.05 - shimmer) * 0.3;
        r1.set(fr.f[0], if fr.nasal { 140.0 } else { 70.0 }); r2.set(fr.f[1], 90.0); r3.set(fr.f[2], 150.0);
        rn.set(270.0, 100.0);
        if let Some(b) = fr.band { rf.set(b[0], b[1]); }
        for _ in 0..frame {
            av += (fr.av - av) * 0.02; af += (fr.af - af) * 0.05; ah += (fr.ah - ah) * 0.05; burst += (fr.burst - burst) * 0.3;
            phase += (fr.f0 * (1.0 + jitter)) / RATE;
            if phase >= 1.0 { phase -= 1.0; }
            let g = if phase < 0.6 { 0.5 - 0.5 * jsmath::cos(PI * phase / 0.6) } else { jsmath::cos(PI * (phase - 0.6) / 0.8) };
            lp += (g - lp) * 0.25;
            let voice = (g - lp) * av * 2.2 * (1.0 + shimmer);
            let n = noise();
            let mut x = voice + n * (ah * 0.35 + av * 0.012);
            x = r3.step(r2.step(r1.step(x)));
            if fr.nasal { x = 0.6 * x + 0.5 * rn.step(voice); }
            x = r4.step(x) * 0.4 + r5.step(x) * 0.15 + x * 0.45;
            let fric = if af > 0.001 || burst > 0.001 { rf.step(n) * (af + burst * 2.5) } else { 0.0 };
            out[idx] = (x + fric * 0.6) as f32;
            idx += 1;
        }
    }
    let mut peak = 0.0f64;
    for v in &out { peak = jsmath::max(peak, jsmath::abs(*v as f64)); }
    let k = if peak > 0.0 { 0.8 / peak } else { 0.0 };
    let fade = jsmath::round(RATE * 0.01);
    let len = out.len() as f64;
    for (i, v) in out.iter_mut().enumerate() {
        let fi = i as f64;
        *v = (*v as f64 * (k * jsmath::min(jsmath::min(1.0, fi / fade), (len - 1.0 - fi) / fade))) as f32;
    }
    out
}

/// `wav(samples)`: a 16-bit mono WAV file.
pub fn wav(samples: &[f32]) -> Vec<u8> {
    let n = samples.len() as u32;
    let mut v: Vec<u8> = Vec::with_capacity(44 + samples.len() * 2);
    v.extend_from_slice(b"RIFF"); v.extend_from_slice(&(36 + n * 2).to_le_bytes()); v.extend_from_slice(b"WAVE"); v.extend_from_slice(b"fmt ");
    v.extend_from_slice(&16u32.to_le_bytes()); v.extend_from_slice(&1u16.to_le_bytes()); v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&(RATE as u32).to_le_bytes()); v.extend_from_slice(&((RATE * 2.0) as u32).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes()); v.extend_from_slice(&16u16.to_le_bytes()); v.extend_from_slice(b"data"); v.extend_from_slice(&(n * 2).to_le_bytes());
    for s in samples {
        let x = jsmath::max(-1.0, jsmath::min(1.0, *s as f64)) * 32767.0;
        // ToInt16: truncate toward zero (NaN is 0), then wrap
        let i = if x.is_nan() { 0i64 } else { x.trunc() as i64 } as i16;
        v.extend_from_slice(&i.to_le_bytes());
    }
    v
}
