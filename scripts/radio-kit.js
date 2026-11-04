/**
 * A radio studio for the languages (2 Nov 2026, DJ: "expand the radio for the
 * big language"): what scripts/radio-1764.js did for one final, made reusable,
 * so a programme can be put together from parts: a presenter in the studio, a
 * match called from the ground (any canon match, from its scoreline), music.
 *
 * Every line is English translated into the programme's language and said by
 * the AI voice (tools/voice), raised and quickened as the commentator gets
 * excited, a goal's vowel held; the crowd is noise shaped by the match and the
 * voices of many of the voice's speakers chanting and cheering; the whistle, the
 * chime and the time signal are made here. Lines are listed on a first pass,
 * said in one batch by the voice's worker into data/cache/speech/radio, and
 * mixed on a second (studio.finish re-runs the script once they are said).
 *
 *   const s = studio({ lang: 'lastnu', voice: 'hf_alpha', seconds: 900 });
 *   s.say('Good evening.'); callMatch(s, MATCH); s.music('song.wav'); s.finish('out.wav');
 */

import fs from 'fs';
import os from 'os';
import path from 'path';
import crypto from 'crypto';
import { spawnSync } from 'child_process';
import { fileURLToPath } from 'url';
import { stateInWorld } from './world.js';
import { translate } from '../js/engine/text/translate.js';
import { wav, RATE } from '../js/engine/speech/synth.js';
import { withStress } from '../js/engine/speech/stress.js';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const AI_DIR = path.join(ROOT, 'data', 'cache', 'speech', 'radio');
const VOICE_PY = process.env.LT_VOICE_PYTHON || path.join(os.homedir(), '.lt-voice', 'venv', 'Scripts', 'python.exe');
const CROWD_VOICES = ['am_adam', 'am_eric', 'am_liam', 'am_onyx', 'bm_daniel', 'bm_lewis', 'em_alex', 'im_nicola', 'pm_alex', 'jm_kumo', 'hm_omega', 'af_bella', 'af_nicole', 'bf_isabella', 'ef_dora', 'if_sara'];

/** The samples of a 16-bit WAV (mono, or its channels mixed), at RATE. */
export function readWav(file) {
    const b = fs.readFileSync(file);
    let o = 12, sr = RATE, ch = 1, data = null;
    while (o + 8 <= b.length) {
        const id = b.toString('ascii', o, o + 4), n = b.readUInt32LE(o + 4);
        if (id === 'fmt ') { ch = b.readUInt16LE(o + 10); sr = b.readUInt32LE(o + 12); }
        if (id === 'data') { data = b.subarray(o + 8, o + 8 + n); break; }
        o += 8 + n + (n & 1);
    }
    const frames = Math.floor(data.length / 2 / ch), x = new Float32Array(frames);
    for (let i = 0; i < frames; i++) { let v = 0; for (let c = 0; c < ch; c++) v += data.readInt16LE((i * ch + c) * 2); x[i] = v / ch / 32768; }
    if (sr === RATE) return x;
    const y = new Float32Array(Math.floor(frames * RATE / sr));
    for (let i = 0; i < y.length; i++) { const t = i * sr / RATE, k = Math.floor(t), f = t - k; y[i] = (x[k] ?? 0) * (1 - f) + (x[k + 1] ?? 0) * f; }
    return y;
}

function biquad(type, f, q = 0.707) {
    const w = 2 * Math.PI * f / RATE, c = Math.cos(w), s = Math.sin(w) / (2 * q);
    let b0, b1, b2; const a0 = 1 + s, a1 = -2 * c, a2 = 1 - s;
    if (type === 'lp') { b0 = (1 - c) / 2; b1 = 1 - c; b2 = (1 - c) / 2; } else if (type === 'hp') { b0 = (1 + c) / 2; b1 = -(1 + c); b2 = (1 + c) / 2; } else { b0 = s; b1 = 0; b2 = -s; }
    let x1 = 0, x2 = 0, y1 = 0, y2 = 0;
    return (x) => { const y = (b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2) / a0; x2 = x1; x1 = x; y2 = y1; y1 = y; return y; };
}
function levelTo(s, target) {
    let q = 0, n = 0;
    for (const v of s) if (Math.abs(v) > 0.02) { q += v * v; n++; }
    const k = n ? target / Math.sqrt(q / n) : 1;
    for (let i = 0; i < s.length; i++) s[i] *= k;
    return s;
}

export function studio({ lang = 'lastnu', voice = 'hf_alpha', seconds = 600, year = 1765, seed = 1764 } = {}) {
    const st = stateInWorld(lang, year);
    if (!st) throw new Error(`no language ${lang}`);
    let rs = seed;
    const rnd = () => { rs = (rs * 1103515245 + 12345) & 0x7fffffff; return rs / 0x7fffffff; };
    const n = Math.round(RATE * seconds);
    const voiceT = new Float32Array(n), crowd = new Float32Array(n), music = new Float32Array(n);
    const add = (into, buf, at, gain = 1) => { const o = Math.round(at * RATE); for (let i = 0; i < buf.length && o + i < into.length; i++) if (o + i >= 0) into[o + i] += buf[i] * gain; };
    const missing = [];
    const log = [];
    const grounds = [];     // [from, to]: a crowd is heard (at a ground)
    const swells = [];
    const s = { st, lang, clock: 0, log, rnd };

    /** The IPA said by the AI voice if it has been, else a placeholder (listed, to be said before the second pass). */
    function ai(ipa, { v = voice, speed = 1, semitones = 0, hold = 0 } = {}) {
        const job = { ipa, voice: v, speed: +speed.toFixed(2), semitones: +semitones.toFixed(1), hold: +hold.toFixed(2) };
        const file = path.join(AI_DIR, `${crypto.createHash('sha1').update(JSON.stringify(job)).digest('hex')}.wav`);
        if (fs.existsSync(file)) return readWav(file);
        if (!missing.some((j) => j.out === file)) missing.push({ ...job, id: missing.length, out: file });
        return new Float32Array(Math.round(RATE * 0.6));
    }
    const ipaOf = (english) => {
        const r = translate(st, english);
        return { ipa: withStress(st, r.sentences.map((x) => x.ipa).join(' ‖ ')), spelling: r.sentences.map((x) => x.spelling).join(' '), missing: r.missing || [] };
    };

    /** A line in the programme's language: calm (0), lively (1), excited (2), downcast (3). */
    s.say = (english, { mood = 0, gap = 0.45, at = null, v = voice } = {}) => {
        const { ipa, spelling, missing: lost } = ipaOf(english);
        const x = levelTo(ai(ipa, { v, speed: [1, 1.08, 1.15, 0.9][mood], semitones: [0, 1.5, 4, -2][mood] }), [0.2, 0.22, 0.26, 0.17][mood]);
        if (mood === 2) for (let i = 0; i < x.length; i++) x[i] = Math.tanh(x[i] * 2) / 2 * 1.3;
        const t = at ?? s.clock;
        add(voiceT, x, t);
        log.push({ t: +t.toFixed(1), english, spelling, missing: lost });
        s.clock = t + x.length / RATE + gap;
        return t;
    };
    /** "Goal!", its vowel held, then the scorer's name (three times when it is the commentator's side). */
    s.goal = (scorer, { ours = false } = {}) => {
        const { ipa } = ipaOf('Goal!');
        const x = levelTo(ai(ipa, { speed: 1.1, semitones: ours ? 6 : 3, hold: ours ? 2.4 : 1.4 }), ours ? 0.3 : 0.26);
        for (let i = 0; i < x.length; i++) x[i] = Math.tanh(x[i] * 2) / 2 * 1.3;
        add(voiceT, x, s.clock);
        log.push({ t: +s.clock.toFixed(1), english: 'Goal!' });
        s.clock += x.length / RATE + 0.2;
        s.say(`${scorer} scores!`, { mood: 2, gap: 0.2 });
        if (ours) { s.say(`${scorer}!`, { mood: 2, gap: 0.15 }); s.say(`${scorer}!`, { mood: 2, gap: 0.4 }); }
    };
    s.pause = (sec) => { s.clock += sec; };

    // the ground: a crowd heard from `from` to `to`, swelling when told to
    s.ground = (from, to) => grounds.push([from, to]);
    const swell = (t, peak, rise, hold, fall) => swells.push([t, peak, rise, hold, fall]);
    function chorus(ipa, at, { voices = 14, spread = 0.12, gain = 0.06, rate = 1, hold = 0, lift = 0 } = {}) {
        for (let k = 0; k < voices; k++) {
            const x = ai(ipa, { v: CROWD_VOICES[k % CROWD_VOICES.length], speed: rate, semitones: lift + Math.round((rnd() - 0.5) * 4), hold: hold ? hold * (0.8 + rnd() * 0.4) : 0 });
            add(crowd, levelTo(x, 0.25), at + rnd() * spread, gain * (0.6 + rnd() * 0.8));
        }
    }
    s.cheer = (at = s.clock, big = 1) => { swell(at, 0.7 + 0.3 * big, 0.25, 2.5 + 3 * big, 3 + 2 * big); chorus('ˈjɛː', at, { voices: 18, gain: 0.09 * big, hold: 2.2, lift: 5 }); chorus('ˈhɛː', at + 0.3, { voices: 14, gain: 0.07 * big, hold: 1.8, lift: 4 }); };
    s.groan = (at = s.clock) => { swell(at, 0.5, 0.3, 1.2, 2); chorus('ˈɔː', at, { voices: 16, gain: 0.09, rate: 0.8, hold: 1.2, lift: -3 }); };
    s.gasp = (at = s.clock) => { swell(at, 0.55, 0.15, 0.6, 1.2); chorus('ˈuː', at, { voices: 14, gain: 0.08, hold: 0.7, lift: 2 }); };
    s.chant = (name, at = s.clock, times = 3) => {
        const ipa = withStress(st, name.toLowerCase());
        for (let k = 0; k < times; k++) {
            const t = at + k * 1.9;
            chorus(ipa, t, { voices: 16, spread: 0.06, gain: 0.12, rate: 1.1 });
            for (const c of [1.1, 1.4]) clap(t + c);
        }
    };
    function clap(at) {
        const m = Math.round(RATE * 0.06), b = new Float32Array(m), f = biquad('bp', 1500, 0.8);
        for (let v = 0; v < 30; v++) { const o = Math.floor(rnd() * RATE * 0.03); for (let i = 0; i + o < m; i++) b[i + o] += f(rnd() * 2 - 1) * Math.exp(-i / (RATE * 0.008)) * 0.15; }
        add(crowd, b, at, 0.3);
    }
    /** A referee's pea whistle. */
    s.whistle = (at = s.clock, long = false) => {
        const m = Math.round(RATE * (long ? 1.1 : 0.32)), b = new Float32Array(m);
        let ph = 0;
        for (let i = 0; i < m; i++) {
            const t = i / RATE, f = 2950 + 90 * Math.sin(2 * Math.PI * 27 * t);
            ph += f / RATE;
            const env = Math.min(1, t / 0.015) * Math.min(1, (m - i) / (RATE * 0.03));
            b[i] = (Math.sin(2 * Math.PI * ph) * 0.8 + Math.sin(4 * Math.PI * ph) * 0.15) * env * (0.75 + 0.25 * Math.sin(2 * Math.PI * 27 * t));
        }
        add(crowd, b, at, 0.1);
    };
    /** The station's chime: three falling notes. */
    s.chime = (at = s.clock) => {
        for (const [k, f] of [[0, 880], [1, 698.5], [2, 523.3]]) {
            const m = Math.round(RATE * 0.9), b = new Float32Array(m);
            for (let i = 0; i < m; i++) b[i] = (Math.sin(2 * Math.PI * f * i / RATE) + 0.3 * Math.sin(4 * Math.PI * f * i / RATE)) * Math.exp(-i / (RATE * 0.25)) * 0.3;
            add(music, b, at + k * 0.35, 1);
        }
        s.clock = Math.max(s.clock, at + 1.9);
    };
    /** The time signal: five short pips and a long one, a second apart. */
    s.pips = (at = s.clock) => {
        for (let k = 0; k < 6; k++) {
            const m = Math.round(RATE * (k === 5 ? 0.5 : 0.1)), b = new Float32Array(m);
            for (let i = 0; i < m; i++) b[i] = Math.sin(2 * Math.PI * 1000 * i / RATE) * 0.35 * Math.min(1, i / 60, (m - i) / 60);
            add(music, b, at + k, 1);
        }
        s.clock = Math.max(s.clock, at + 6.2);
    };
    /** A recording played in the studio (a song, a jingle), faded in and out. */
    s.music = (file, { at = s.clock, gain = 0.8, upTo = Infinity } = {}) => {
        let x = readWav(file);
        if (x.length > upTo * RATE) x = x.subarray(0, Math.round(upTo * RATE));
        const fade = Math.round(RATE * 1.5);
        const y = Float32Array.from(x, (v, i) => v * Math.min(1, i / (RATE * 0.05), (x.length - 1 - i) / fade));
        add(music, y, at, gain);
        s.clock = at + y.length / RATE + 0.6;
    };

    /** Say what was listed (once), then run the script again; else mix and write the programme. */
    s.finish = (outPath) => {
        if (missing.length) {
            fs.mkdirSync(AI_DIR, { recursive: true });
            console.log(`saying ${missing.length} lines with the AI voice...`);
            const r = spawnSync(VOICE_PY, [path.join(ROOT, 'tools', 'voice', 'voice.py'), '--serve'], { input: `${missing.map((j) => JSON.stringify(j)).join('\n')}\n`, encoding: 'utf8', env: { ...process.env, PYTHONIOENCODING: 'utf-8' }, maxBuffer: 1 << 26 });
            const failed = (r.stdout || '').split('\n').filter((l) => l.includes('"ok": false'));
            if (r.status !== 0 || failed.length) { console.error(r.stderr?.slice(-2000), failed.slice(0, 3)); process.exit(1); }
            const again = spawnSync(process.execPath, process.argv.slice(1), { stdio: 'inherit' });
            process.exit(again.status ?? 1);
        }
        const end = Math.min(n, Math.round((s.clock + 2) * RATE));
        // the crowd at the grounds: a murmur that wanders, louder and brighter when it swells
        let rs2 = seed + 7;
        const r2 = () => { rs2 = (rs2 * 1103515245 + 12345) & 0x7fffffff; return rs2 / 0x7fffffff; };
        let b0 = 0, b1 = 0, b2 = 0, slow = 0;
        const lo = biquad('bp', 700, 0.5), hi = biquad('bp', 1900, 0.9);
        for (let i = 0; i < end; i++) {
            const t = i / RATE;
            const g0 = grounds.reduce((g, [a, b]) => Math.max(g, Math.min(1, (t - a) / 2, (b - t) / 2)), 0);
            const w = r2() * 2 - 1;
            b0 = 0.99765 * b0 + w * 0.099046; b1 = 0.963 * b1 + w * 0.2965164; b2 = 0.57 * b2 + w * 1.0526913;
            if (g0 <= 0) continue;
            if (i % 2205 === 0) slow += ((r2() - 0.5) * 0.25 - slow) * 0.2;
            let g = 0.3 + slow * 0.4;
            for (const [at, peak, rise, hold, fall] of swells) {
                if (t < at || t > at + rise + hold + fall) continue;
                const k = t < at + rise ? (t - at) / rise : t < at + rise + hold ? 1 : 1 - (t - at - rise - hold) / fall;
                g = Math.max(g, peak * Math.sin(k * Math.PI / 2));
            }
            const nz = (b0 + b1 + b2 + w * 0.1848) * 0.2;
            crowd[i] += (lo(nz) * 0.9 + hi(nz) * (0.25 + g * 0.6)) * g * 0.9 * g0;
        }
        // the voice through a radio's band, the crowd dipped under it, the music a little narrower than it was made
        // (the crowd a little lower and dipped deeper than at first: DJ, 4 Nov 2026, "a little too loud sometimes")
        const hp = biquad('hp', 260), lp = biquad('lp', 3600), chp = biquad('hp', 120), mlp = biquad('lp', 9000);
        const out = new Float32Array(end);
        let env = 0;
        for (let i = 0; i < end; i++) {
            const v = lp(hp(voiceT[i]));
            const a = Math.abs(v);
            env += (a - env) * (a > env ? 0.01 : 0.00015);
            out[i] = v * 0.9 + chp(crowd[i]) * 0.32 * (1 - 0.7 * Math.min(1, env * 6)) + mlp(music[i]) * 0.55;
        }
        const fadeIn = RATE * 1.0, fadeOut = RATE * 2.0;
        for (let i = 0; i < end; i++) out[i] = Math.tanh(out[i] * 4) * 0.85 * Math.min(1, i / fadeIn, (end - 1 - i) / fadeOut);
        fs.writeFileSync(outPath, wav(out));
        fs.writeFileSync(outPath.replace(/\.wav$/, '.json'), JSON.stringify(log, null, 1));
        console.log(`${lang}: ${(end / RATE).toFixed(1)} s -> ${outPath}`);
        const lost = log.filter((l) => l.missing?.length);
        if (lost.length) console.log('words the translator had no word for:', [...new Set(lost.flatMap((l) => l.missing))].join(', '));
    };
    return s;
}

const NUMBER = ['none', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten'];
// the score as the translator says it best (2 Nov 2026: "Easuhura beat Emara two goals to one" read as two of Emara's goals)
const goals = (n) => (n === 0 ? 'none' : `${NUMBER[n]} goal${n === 1 ? '' : 's'}`);
export const scoreLine = (a, na, b, nb, verb = 'have') => `${a} ${verb} ${goals(na)}, and ${b} ${verb} ${nb === na ? 'the same' : NUMBER[nb]}.`;

/**
 * A canon match called from the ground, from its scoreline: the teams, the
 * ground, the crowd and the goals (scorer, minute, how) are the wiki's; the
 * play between is colour, with only the match's own scorers. `side` is the
 * team the commentator is for (a home feed), or none (the world feed).
 *
 *   { home, away, ground, city, crowd, round, goals: [{ minute, team, scorer, how }] }
 */
export function callMatch(s, m, { side = null } = {}) {
    const start = s.clock;
    const players = (team) => [...new Set(m.goals.filter((g) => g.team === team).map((g) => g.scorer))];
    const anyOf = (team) => players(team)[Math.floor(s.rnd() * Math.max(1, players(team).length))] || null;
    const count = { [m.home]: 0, [m.away]: 0 };
    s.say(`We are at the ${m.ground} in ${m.city}.`);
    s.say(`Tonight ${m.crowd} people are in the stadium.`);
    s.say(`${m.home} play ${m.away} in the ${m.round}.`, { gap: 0.8 });
    s.chant(m.home, s.clock, 2);
    s.pause(4.2);
    s.whistle(s.clock); s.pause(0.8);
    s.say('The game begins.', { mood: 1, gap: 0.9 });
    let half = false;
    for (const g of m.goals) {
        if (!half && g.minute > 45) {
            s.whistle(s.clock); s.whistle(s.clock + 0.5, true); s.pause(1.9);
            s.say('The referee blows his whistle for half-time.', { gap: 0.6 });
            s.say(scoreLine(m.home, count[m.home], m.away, count[m.away]), { gap: 1.4 });
            s.whistle(s.clock); s.pause(0.6);
            s.say('The second half begins.', { gap: 1 });
            half = true;
        }
        const other = g.team === m.home ? m.away : m.home;
        const mate = anyOf(g.team) || g.scorer, rival = anyOf(other);
        // a little play before the goal
        if (rival && s.rnd() < 0.6) { s.say(`${rival} runs with the ball.`, { mood: 1, gap: 0.5 }); s.gasp(s.clock - 0.4); s.say(`${rival} shoots, but the ball goes wide.`, { mood: 1, gap: 0.9 }); }
        s.say(`${g.minute} minutes have passed.`);
        if (g.how === 'penalty') { s.whistle(s.clock - 0.2); s.say(`The referee gives a penalty to ${g.team}.`, { gap: 1.2 }); s.say(`${g.scorer} kicks the ball.`, { mood: 1, gap: 0.05 }); }
        else if (g.how === 'free kick') { s.whistle(s.clock - 0.2); s.say(`The referee gives a free kick to ${g.team}.`, { gap: 0.6 }); s.say(`${g.scorer} kicks the ball over the wall.`, { mood: 1, gap: 0.05 }); }
        else if (mate !== g.scorer) { s.say(`${mate} gives the ball to ${g.scorer}.`, { mood: 1, gap: 0.05 }); }
        else { s.say(`${g.scorer} runs at the defenders.`, { mood: 1, gap: 0.05 }); }
        const ours = side === g.team, theirs = side && side !== g.team;
        s.cheer(s.clock, theirs ? 0.7 : 1);
        s.goal(g.scorer, { ours });
        count[g.team] += 1;
        if (theirs) s.say('No, no.', { mood: 3 });
        const [a, b] = [count[m.home], count[m.away]];
        s.say(scoreLine(g.team, count[g.team], other, count[other]), { mood: ours ? 2 : theirs ? 3 : 1, gap: 1.2 });
        s.chant(g.team, s.clock - 0.5, 2);
        s.pause(3.6);
    }
    if (!half) { s.whistle(s.clock); s.whistle(s.clock + 0.5, true); s.pause(1.9); s.say('The referee blows his whistle for half-time.', { gap: 1.2 }); s.whistle(s.clock); s.pause(0.6); s.say('The second half begins.', { gap: 1 }); }
    s.say('The game is nearly over.', { mood: 1, gap: 0.8 });
    s.whistle(s.clock); s.whistle(s.clock + 0.45); s.whistle(s.clock + 0.9, true);
    s.pause(2.3);
    const [a, b] = [count[m.home], count[m.away]];
    const winner = a > b ? m.home : m.away, loser = a > b ? m.away : m.home;
    s.cheer(s.clock - 0.8, 1.2);
    s.say('The referee blows the final whistle.', { mood: 2 });
    s.say(`${winner} beat ${loser}.`, { mood: side === winner ? 2 : side === loser ? 3 : 1, gap: 0.4 });
    s.say(scoreLine(winner, Math.max(a, b), loser, Math.min(a, b), 'scored'), { mood: side === winner ? 2 : side === loser ? 3 : 1, gap: 2 });
    s.chant(winner, s.clock - 1, 2);
    s.pause(3);
    // the crowd is heard from the kick-off to the end of the match
    s.ground(start, s.clock);
}
