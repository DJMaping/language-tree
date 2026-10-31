/**
 * Hearing the languages (DJ, 31 Oct 2026, "Hear the languages"): a small
 * formant synthesizer driven by the IPA, built in, no packages, as Klatt's
 * synthesizer (1980) works. A voice source (a pulse train at the speaking
 * pitch) and a noise source are shaped by resonators set to each sound's
 * formants, and the formants glide from one sound to the next, as the mouth
 * does:
 *
 *   vowels       the first three formants from height, backness and
 *                rounding (Peterson and Barney 1952's averages, smoothed);
 *                nasal vowels with a nasal resonance; long vowels longer;
 *   stops        a closure (silent, or a voice bar if voiced), a burst of
 *                noise coloured by the place, a puff of breath if aspirated;
 *   fricatives   noise through a band set by the place (s high and loud, ʃ
 *                lower, x low, f and θ faint), voiced ones over a voice;
 *   nasals       a quiet voice with a low resonance and the place's F2;
 *   liquids      vowel-like targets (l, the r as a quick tap or a trill
 *                beating at 25 a second), glides as their vowels;
 *   prosody      stress raises the pitch and lengthens the vowel, a tone
 *                (Chao's five levels) sets it, the pitch falls slowly over a
 *                sentence (each sentence afresh), a question ("?") rises at its
 *                end, and a pause comes between words and sentences;
 *   the voice    never quite steady, as a throat is not: the pitch wanders
 *                about one per cent and the loudness a few (jitter and
 *                shimmer), with a little breath in it, and a fourth and
 *                fifth formant for the voice's own colour (31 Oct 2026: a
 *                perfectly steady pulse is most of what sounds mechanical).
 *
 * It sounds like a 1980s speaking machine, which is the honest ceiling of a
 * formant synthesizer; it says every sound the engine makes, tones and
 * clicks of breath included, which no outside reader could.
 *
 *   speak('ˈkantur ʔa', { pitch: 120 }) -> Float32Array at RATE samples a second
 *   speak(text, { pitch: 210, scale: 1.17 })   a higher voice: a shorter vocal tract lifts every formant
 */

import { parseWord } from '../features.js';

export const RATE = 22050;
const FRAME = Math.round(RATE * 0.005);   // parameters are set every 5 ms

/** A vowel's first three formants (Hz) from its height (1 close..5 open), backness (1 front..3 back) and rounding. */
export function vowelFormants(f) {
    const h = Math.max(1, Math.min(5, f.height ?? 3)), b = Math.max(1, Math.min(3, f.back ?? 2));
    const F1 = 270 + (h - 1) * 125;                         // i, u 270 .. a 770
    const front = 2290 - (h - 1) * 120, back = 870 + (h - 1) * 65;
    let F2 = front + (back - front) * ((b - 1) / 2);        // i 2290, ɨ 1580, u 870
    let F3 = 2650 + (b === 1 ? 300 - (h - 1) * 60 : 0);
    if (f.round) { F2 -= b < 2 ? 380 : 110; F3 -= 280; }    // y, ø lower than i, e; o and u a little
    return [F1, F2, F3];
}

/** Where a consonant's F2 points (its locus), and the band its noise is heard in: [centre, width, loudness]. */
const PLACE = {
    bilabial: { locus: 850, noise: [1400, 2600, 0.12] },
    labiodental: { locus: 1100, noise: [6500, 3500, 0.18] },
    dental: { locus: 1550, noise: [5800, 3500, 0.16] },
    alveolar: { locus: 1750, noise: [6200, 1800, 0.9] },
    postalveolar: { locus: 2000, noise: [3300, 1600, 0.85] },
    retroflex: { locus: 1550, noise: [2900, 1300, 0.7] },
    alveolopalatal: { locus: 2250, noise: [4000, 1600, 0.75] },
    palatal: { locus: 2300, noise: [3700, 1600, 0.55] },
    velar: { locus: 1600, noise: [1800, 1000, 0.45] },
    labiovelar: { locus: 900, noise: [1500, 1200, 0.35] },
    uvular: { locus: 1200, noise: [1300, 900, 0.45] },
    pharyngeal: { locus: 1150, noise: [1100, 900, 0.35] },
    glottal: { locus: null, noise: null },
};

/** One sound's targets: how long it lasts and what the voice, the noise and the formants do. */
function targets(ph, next, prev) {
    const f = ph.f || {};
    if (ph.type === 'V') {
        const [F1, F2, F3] = vowelFormants(f);
        const stressed = f.stress === 1;
        return { kind: 'V', ms: (stressed ? 140 : 95) * (f.long ? 1.7 : 1), F: [F1, F2, F3], av: stressed ? 1 : 0.85, nasal: !!f.nasal, tone: f.tone ?? null, stressed };
    }
    const place = PLACE[f.place] || PLACE.alveolar;
    // the vowel beside it, for the formants a consonant borrows (h, the glides) and those it points from
    const near = next?.type === 'V' ? next : prev?.type === 'V' ? prev : null;
    const nv = near ? vowelFormants(near.f) : [500, 1500, 2500];
    const locus = place.locus ?? nv[1];
    const F = [250, (locus + nv[1]) / 2, nv[2]];
    const voiced = !!f.voice;
    const asp = !!f.aspirated;
    if (f.place === 'glottal' && f.manner === 'stop') return { kind: 'gap', ms: 60 };   // ʔ: a catch
    if (f.place === 'glottal') return { kind: 'C', ms: 75, F: nv, av: voiced ? 0.35 : 0, ah: 0.55, af: 0 };   // h: breath through the vowel's own shape
    if (f.manner === 'stop' || f.manner === 'affricate') {
        const fr = f.manner === 'affricate' ? { ms: 75, band: place.noise, af: place.noise?.[2] ?? 0.5 } : null;
        return { kind: 'stop', ms: 60, F, voiced, burst: place.noise || [2000, 2000, 0.5], burstAmp: f.glottalised && !voiced ? 1.3 : 0.9, asp: asp ? 50 : (voiced ? 0 : 12), fric: fr };
    }
    if (f.manner === 'fricative') {
        const band = f.lateral ? [4600, 2200, 0.6] : place.noise || [3000, 2000, 0.5];
        return { kind: 'C', ms: voiced ? 85 : 105, F, av: voiced ? 0.45 : 0, af: band[2], band, ah: 0 };
    }
    if (f.manner === 'nasal') {
        const nf = { bilabial: 1100, labiodental: 1150, dental: 1500, alveolar: 1600, retroflex: 1450, postalveolar: 1800, alveolopalatal: 2000, palatal: 2100, velar: 2000, uvular: 1500 }[f.place] ?? 1600;
        return { kind: 'C', ms: 70, F: [260, nf, 2600], av: 0.55, nasal: true, af: 0, ah: 0 };
    }
    if (f.manner === 'trill') return { kind: 'C', ms: 95, F: [420, 1300, 1700], av: 0.65, trill: true, af: 0, ah: 0 };
    if (f.manner === 'tap') return { kind: 'C', ms: 28, F: [400, 1500, 1800], av: 0.45, af: 0, ah: 0 };
    // approximants: l, the glides j and w as their vowels, ɹ with its low F3
    if (f.lateral) return { kind: 'C', ms: 65, F: [360, f.place === 'velar' ? 900 : 1150, 2650], av: 0.7, af: 0, ah: 0 };
    if (f.place === 'palatal') return { kind: 'C', ms: 55, F: [280, 2200, 2950], av: 0.75, af: 0, ah: 0 };
    if (f.place === 'labiovelar' || f.place === 'bilabial' || f.place === 'labiodental') return { kind: 'C', ms: 55, F: [300, 760, 2300], av: 0.75, af: 0, ah: 0 };
    return { kind: 'C', ms: 60, F: [430, 1250, 1650], av: 0.7, af: 0, ah: 0 };
}

/** Klatt's digital resonator: coefficients for a centre frequency and bandwidth. */
function coeffs(F, BW) {
    const T = 1 / RATE;
    const C = -Math.exp(-2 * Math.PI * BW * T);
    const B = 2 * Math.exp(-Math.PI * BW * T) * Math.cos(2 * Math.PI * F * T);
    return [1 - B - C, B, C];
}
class Resonator {
    constructor() { this.y1 = 0; this.y2 = 0; this.k = [1, 0, 0]; }
    set(F, BW) { this.k = coeffs(Math.min(F, RATE / 2 - 200), BW); }
    step(x) { const [A, B, C] = this.k; const y = A * x + B * this.y1 + C * this.y2; this.y2 = this.y1; this.y1 = y; return y; }
}

/**
 * Speak an IPA text: words apart by spaces, a sentence break as ‖ or a full
 * stop. Returns the samples, at RATE a second, peaking at 0.8.
 */
export function speak(text, { pitch = 120, rate = 1, scale = 1 } = {}) {
    // the sounds in order, with the pauses between words and sentences
    const units = [];
    // each sentence with what ends it: a question rises at its end
    const parts = (String(text).match(/[^‖|.!?]+[‖|.!?]*/g) || []).map((x) => ({ text: x.replace(/[‖|.!?]+$/, '').trim(), question: /\?/.test(x) })).filter((x) => x.text);
    const sentences = parts.map((x) => x.text);
    sentences.forEach((sen, si) => {
        const words = sen.split(/\s+/).filter(Boolean);
        words.forEach((w, wi) => {
            let segs = [];
            try { segs = parseWord(w.replace(/[^\p{L}\p{M}ˈˌːʰʼʲʷ˥˦˧˨˩̃͡]/gu, '')); } catch { segs = []; }
            // a word with no marked stress takes it on its first vowel, so it is never flat
            if (segs.length && !segs.some((p) => p.type === 'V' && p.f.stress === 1)) {
                const v = segs.findIndex((p) => p.type === 'V');
                if (v >= 0) segs[v] = { ...segs[v], f: { ...segs[v].f, stress: 1 } };
            }
            segs.forEach((p, i) => units.push({ ...targets(p, segs[i + 1], segs[i - 1]), sentence: si, of: sentences.length }));
            if (wi < words.length - 1) units.push({ kind: 'gap', ms: 70, sentence: si });
        });
        if (si < sentences.length - 1) units.push({ kind: 'gap', ms: 320, sentence: si });
    });
    // how long each sentence lasts, for its own fall (and a question's rise)
    const lasts = sentences.map((_, si) => units.filter((u) => u.sentence === si).reduce((n, u) => n + u.ms / rate, 0));
    const began = lasts.map((_, si) => lasts.slice(0, si).reduce((a, b) => a + b, 0));
    if (!units.length) return new Float32Array(0);

    // the frames: every 5 ms, each parameter moving toward the unit it is in, gliding over the first 30 ms
    const frames = [];
    let F = [500, 1500, 2500];
    const total = units.reduce((n, u) => n + u.ms / rate, 0);
    let t = 0;
    for (const u of units) {
        const n = Math.max(1, Math.round(u.ms / rate / 5));
        const from = [...F];
        const to = u.F ? u.F.map((x) => x * scale) : F;
        for (let i = 0; i < n; i++) {
            const glide = Math.min(1, (i + 1) / 6);
            const cur = from.map((x, k) => x + (to[k] - x) * glide);
            const si = u.sentence ?? 0;
            const progress = Math.max(0, Math.min(1, (t + i * 5 - began[si]) / (lasts[si] || total)));
            // the pitch: the speaker's, falling over the sentence, raised on a stressed vowel, set by a tone; a question rises over its last fifth
            let f0 = pitch * (1.08 - 0.2 * progress);
            if (parts[si]?.question && progress > 0.8) f0 = pitch * (0.92 + 1.6 * (progress - 0.8));
            if (u.stressed) f0 *= 1.12;
            if (u.tone) f0 = pitch * (0.72 + 0.14 * (u.tone - 1));
            let av = 0, af = 0, ah = 0, band = null, burst = 0;
            if (u.kind === 'V') av = u.av;
            else if (u.kind === 'C') {
                av = u.av || 0; af = u.af || 0; ah = u.ah || 0; band = u.band || null;
                if (u.trill) av *= 0.55 + 0.45 * Math.cos(2 * Math.PI * 25 * (i * 0.005));
            } else if (u.kind === 'stop') {
                const closure = Math.round(60 / rate / 5);
                const burstAt = closure, burstEnd = closure + 2;
                if (i < closure) { av = u.voiced ? 0.18 : 0; }
                else if (i < burstEnd) { burst = u.burstAmp; band = u.burst; }
                else if (u.fric && i < burstEnd + Math.round(u.fric.ms / rate / 5)) { af = u.fric.af; band = u.fric.band; }
                else { ah = u.asp ? 0.5 : 0; av = u.voiced ? 0.4 : 0; }
            }
            frames.push({ F: cur, f0, av, af, ah, band, burst, nasal: !!u.nasal });
        }
        // a stop's frames ran past its closure for the burst and breath
        if (u.kind === 'stop') {
            const extra = 2 + Math.round((u.fric ? u.fric.ms : 0) / rate / 5) + Math.round((u.asp || 0) / rate / 5);
            const base = frames[frames.length - 1];
            for (let i = 0; i < extra; i++) {
                const k = i < 2 ? { burst: u.burstAmp, band: u.burst, af: 0, ah: 0, av: 0 } : u.fric && i < 2 + Math.round(u.fric.ms / rate / 5) ? { af: u.fric.af, band: u.fric.band, ah: 0, av: 0, burst: 0 } : { ah: 0.5, av: u.voiced ? 0.4 : 0, af: 0, band: null, burst: 0 };
                frames.push({ ...base, ...k });
            }
        }
        F = to;
        t += n * 5;
    }

    // the sound: a pulse train and noise through the resonators, frame by frame
    const out = new Float32Array(frames.length * FRAME + RATE / 10);
    const r1 = new Resonator(), r2 = new Resonator(), r3 = new Resonator(), r4 = new Resonator(), r5 = new Resonator(), rn = new Resonator(), rf = new Resonator();
    r4.set(3500, 250);
    r5.set(4500, 300);
    let phase = 0, lp = 0, seed = 12345, idx = 0;
    const noise = () => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return (seed / 0x3fffffff) - 1; };
    let av = 0, af = 0, ah = 0, burst = 0;
    // the throat's unsteadiness: a slow wander in pitch and loudness, new each frame, eased
    let jitter = 0, shimmer = 0;
    for (const fr of frames) {
        jitter += (noise() * 0.012 - jitter) * 0.3;
        shimmer += (noise() * 0.05 - shimmer) * 0.3;
        r1.set(fr.F[0], fr.nasal ? 140 : 70); r2.set(fr.F[1], 90); r3.set(fr.F[2], 150);
        rn.set(270, 100);
        if (fr.band) rf.set(fr.band[0], fr.band[1]);
        for (let i = 0; i < FRAME; i++) {
            // amplitudes eased, so nothing clicks
            av += (fr.av - av) * 0.02; af += (fr.af - af) * 0.05; ah += (fr.ah - ah) * 0.05; burst += (fr.burst - burst) * 0.3;
            phase += (fr.f0 * (1 + jitter)) / RATE;
            if (phase >= 1) phase -= 1;
            // a glottal pulse: a rise and a sharp close, smoothed (Rosenberg 1971)
            const g = phase < 0.6 ? 0.5 - 0.5 * Math.cos(Math.PI * phase / 0.6) : Math.cos(Math.PI * (phase - 0.6) / 0.8);
            lp += (g - lp) * 0.25;
            const voice = (g - lp) * av * 2.2 * (1 + shimmer);
            const n = noise();
            // breath through the voice, as through any throat
            let x = voice + n * (ah * 0.35 + av * 0.012);
            x = r3.step(r2.step(r1.step(x)));
            if (fr.nasal) x = 0.6 * x + 0.5 * rn.step(voice);
            x = r4.step(x) * 0.4 + r5.step(x) * 0.15 + x * 0.45;
            const fric = (af > 0.001 || burst > 0.001) ? rf.step(n) * (af + burst * 2.5) : 0;
            out[idx++] = x + fric * 0.6;
        }
    }
    // the loudest point at 0.8, a short fade at either end
    let peak = 0;
    for (const v of out) peak = Math.max(peak, Math.abs(v));
    const k = peak > 0 ? 0.8 / peak : 0;
    const fade = Math.round(RATE * 0.01);
    for (let i = 0; i < out.length; i++) out[i] *= k * Math.min(1, i / fade, (out.length - 1 - i) / fade);
    return out;
}

/** The samples as a WAV file (16-bit, mono), to save or to play where Web Audio is not to hand. */
export function wav(samples) {
    const buf = new ArrayBuffer(44 + samples.length * 2);
    const v = new DataView(buf);
    const str = (o, s) => { for (let i = 0; i < s.length; i++) v.setUint8(o + i, s.charCodeAt(i)); };
    str(0, 'RIFF'); v.setUint32(4, 36 + samples.length * 2, true); str(8, 'WAVE'); str(12, 'fmt ');
    v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 1, true); v.setUint32(24, RATE, true); v.setUint32(28, RATE * 2, true);
    v.setUint16(32, 2, true); v.setUint16(34, 16, true); str(36, 'data'); v.setUint32(40, samples.length * 2, true);
    for (let i = 0; i < samples.length; i++) v.setInt16(44 + i * 2, Math.max(-1, Math.min(1, samples[i])) * 32767, true);
    return new Uint8Array(buf);
}
