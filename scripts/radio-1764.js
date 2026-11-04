/**
 * The 1764 FLLA World Cup final on the radio (2 Nov 2026, an experiment: the
 * languages put to work outside the app). Emara 1-2 Easuhura at the Tirna
 * National Stadium, 11 July 1764, called in a feed's language: each line of
 * commentary translated (js/engine/text/translate.js), said by the app's
 * synthesizer (js/engine/speech/synth.js), over a crowd, whistles and chants
 * made from noise and the same voice, the commentator through a radio's band.
 *
 * Canon (the wiki's 1764 FLLA World Cup page): the teams, the ground, the crowd
 * of 85,720, the scorers and their minutes, and how each goal came (Mavari's
 * free kick, Ravar's penalty four minutes after the break, Karelis from the
 * bench). The passages of play between are colour, with only canon players.
 * The world feed (Lastnu) is even-handed; a home feed screams its own goals
 * and groans at the other side's.
 *
 * With --ai the commentator and the crowd's chants and cheers are the AI voice
 * (tools/voice): every line is listed on a first pass, said in one batch by the
 * voice's worker into data/cache/speech/radio, and mixed on a second.
 *
 *   node scripts/radio-1764.js lastnu|easuhuran|emaran [out.wav] [--ai]
 */
import fs from 'fs';
import os from 'os';
import path from 'path';
import crypto from 'crypto';
import { spawnSync } from 'child_process';
import { fileURLToPath } from 'url';
import { stateInWorld } from './world.js';
import { translate } from '../js/engine/text/translate.js';
import { speak, wav, RATE } from '../js/engine/speech/synth.js';
import { withStress } from '../js/engine/speech/stress.js';

const args = process.argv.slice(2).filter((a) => !a.startsWith('--'));
const AI = process.argv.includes('--ai');
const lang = args[0] || 'lastnu';
const outPath = args[1] || `final-1764-${lang}.wav`;

const st = stateInWorld(lang, 1764);
if (!st) throw new Error(`no language ${lang}`);

// who the feed is for: the world feed is even-handed, a home feed is not
const SIDE = { lastnu: null, easuhuran: 'Easuhura', emaran: 'Emara' }[lang] ?? null;
const VOICE = { lastnu: { pitch: 128, scale: 1.0 }, easuhuran: { pitch: 112, scale: 0.97 }, emaran: { pitch: 136, scale: 1.04 } }[lang] ?? { pitch: 125, scale: 1 };
// the AI voice's commentator for each feed, and the voices a crowd is made of
const AI_VOICE = { lastnu: 'hf_alpha', easuhuran: 'im_nicola', emaran: 'bm_george' }[lang] ?? 'im_nicola';
const AI_CROWD = ['am_adam', 'am_eric', 'am_liam', 'am_onyx', 'bm_daniel', 'bm_lewis', 'em_alex', 'im_nicola', 'pm_alex', 'jm_kumo', 'hm_omega', 'af_bella', 'af_nicole', 'bf_isabella', 'ef_dora', 'if_sara'];

// ---- the AI voice, in two passes ---------------------------------------------------------------------------
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const AI_DIR = path.join(ROOT, 'data', 'cache', 'speech', 'radio');
const VOICE_PY = process.env.LT_VOICE_PYTHON || path.join(os.homedir(), '.lt-voice', 'venv', 'Scripts', 'python.exe');
const aiMissing = [];
/** The samples of a 16-bit WAV, at this script's RATE. */
function readWav(file) {
  const b = fs.readFileSync(file);
  let o = 12, sr = RATE, data = null;
  while (o + 8 <= b.length) {
    const id = b.toString('ascii', o, o + 4), n = b.readUInt32LE(o + 4);
    if (id === 'fmt ') sr = b.readUInt32LE(o + 12);
    if (id === 'data') { data = b.subarray(o + 8, o + 8 + n); break; }
    o += 8 + n + (n & 1);
  }
  const x = new Float32Array(data.length / 2);
  for (let i = 0; i < x.length; i++) x[i] = data.readInt16LE(i * 2) / 32768;
  if (sr === RATE) return x;
  const y = new Float32Array(Math.floor(x.length * RATE / sr));
  for (let i = 0; i < y.length; i++) { const t = i * sr / RATE, k = Math.floor(t), f = t - k; y[i] = (x[k] ?? 0) * (1 - f) + (x[k + 1] ?? 0) * f; }
  return y;
}
/** The IPA said by the AI voice if it has been, or a placeholder (listed, to be said before the second pass). */
function aiSpeak(ipa, { voice = AI_VOICE, speed = 1, semitones = 0, hold = 0 } = {}) {
  const job = { ipa, voice, speed: +speed.toFixed(2), semitones: +semitones.toFixed(1), hold: +hold.toFixed(2) };
  const file = path.join(AI_DIR, `${crypto.createHash('sha1').update(JSON.stringify(job)).digest('hex')}.wav`);
  if (fs.existsSync(file)) return readWav(file);
  if (!aiMissing.some((j) => j.out === file)) aiMissing.push({ ...job, id: aiMissing.length, out: file });
  return new Float32Array(Math.round(RATE * 0.5));
}

// a seeded random, so a run is the same each time
let seed = 1764;
const rnd = () => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return seed / 0x7fffffff; };

// ---- the mix -------------------------------------------------------------------------------------------
const SECONDS = 200;
const crowd = new Float32Array(RATE * SECONDS);
const voice = new Float32Array(RATE * SECONDS);
const add = (into, buf, at, gain = 1) => { const o = Math.round(at * RATE); for (let i = 0; i < buf.length && o + i < into.length; i++) into[o + i] += buf[i] * gain; };

// a sound brought to a loudness (the root mean square of its voiced part), as a broadcast evens its voices
function levelTo(s, target) {
  let q = 0, n = 0;
  for (const v of s) if (Math.abs(v) > 0.02) { q += v * v; n++; }
  const k = n ? target / Math.sqrt(q / n) : 1;
  for (let i = 0; i < s.length; i++) s[i] *= k;
  return s;
}
// a two-pole filter (RBJ biquad)
function biquad(type, f, q = 0.707) {
  const w = 2 * Math.PI * f / RATE, c = Math.cos(w), s = Math.sin(w) / (2 * q);
  let b0, b1, b2; const a0 = 1 + s, a1 = -2 * c, a2 = 1 - s;
  if (type === 'lp') { b0 = (1 - c) / 2; b1 = 1 - c; b2 = (1 - c) / 2; }
  else if (type === 'hp') { b0 = (1 + c) / 2; b1 = -(1 + c); b2 = (1 + c) / 2; }
  else { b0 = s; b1 = 0; b2 = -s; }          // band-pass, peak gain 1
  let x1 = 0, x2 = 0, y1 = 0, y2 = 0;
  return (x) => { const y = (b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2) / a0; x2 = x1; x1 = x; y2 = y1; y1 = y; return y; };
}
// pink-ish noise (Paul Kellet's economy filter)
function pinkNoise() { let b0 = 0, b1 = 0, b2 = 0; return () => { const w = rnd() * 2 - 1; b0 = 0.99765 * b0 + w * 0.099046; b1 = 0.963 * b1 + w * 0.2965164; b2 = 0.57 * b2 + w * 1.0526913; return (b0 + b1 + b2 + w * 0.1848) * 0.2; }; }

// the crowd's level over time: a murmur, swelling when told to; points [t, level] eased between
const level = [[0, 0.35]];
const swell = (t, peak, rise, hold, fall) => { level.push([t, null, peak, rise, hold, fall]); };
function crowdBed() {
  const pn = pinkNoise(), lo = biquad('bp', 700, 0.5), hi = biquad('bp', 1900, 0.9);
  const swells = level.filter((x) => x[1] === null);
  let slow = 0;
  for (let i = 0; i < crowd.length; i++) {
    const t = i / RATE;
    // the murmur moves of itself: a slow wander
    if (i % 2205 === 0) slow += ((rnd() - 0.5) * 0.25 - slow) * 0.2;
    let g = 0.3 + slow * 0.4;
    for (const [at, , peak, rise, hold, fall] of swells) {
      if (t < at || t > at + rise + hold + fall) continue;
      const k = t < at + rise ? (t - at) / rise : t < at + rise + hold ? 1 : 1 - (t - at - rise - hold) / fall;
      g = Math.max(g, peak * Math.sin(k * Math.PI / 2));
    }
    const n = pn();
    // louder is brighter: a roar has more of the upper band
    crowd[i] += (lo(n) * 0.9 + hi(n) * (0.25 + g * 0.6)) * g * 0.9;
  }
}

// many voices at once: a cheer, a groan, a gasp, a chant of a name
function chorus(ipa, at, { voices = 14, lo = 105, hi = 270, spread = 0.12, gain = 0.06, rate = 1, hold = 0, lift = 0 } = {}) {
  for (let v = 0; v < voices; v++) {
    const pitch = lo + (hi - lo) * rnd();
    // with the AI voice, each of the crowd one of its many voices, a little higher or lower than the next
    const s = AI ? aiSpeak(ipa, { voice: AI_CROWD[v % AI_CROWD.length], speed: rate, semitones: lift + Math.round((rnd() - 0.5) * 4), hold: hold ? hold * (0.8 + rnd() * 0.4) : 0 })
      : speak(ipa, { pitch, rate: rate * (0.9 + rnd() * 0.2), scale: pitch > 180 ? 1.15 : 1 });
    add(crowd, levelTo(s, 0.25), at + rnd() * spread, gain * (0.6 + rnd() * 0.8));
  }
}
const cheer = (at, big = 1) => { swell(at, 0.7 + 0.3 * big, 0.25, 2.5 + 3 * big, 3 + 2 * big); chorus(AI ? 'ˈjɛː' : 'ˈɛːɛːɛːɛːɛːɛː', at, { voices: 18, gain: 0.09 * big, hold: 2.2, lift: 5 }); chorus(AI ? 'ˈhɛː' : 'ˈaːaːaːaːaː', at + 0.3, { voices: 14, gain: 0.07 * big, hold: 1.8, lift: 4 }); };
const groan = (at) => { swell(at, 0.5, 0.3, 1.2, 2); chorus(AI ? 'ˈɔː' : 'ˈɔːɔːɔːɔː', at, { voices: 16, lo: 95, hi: 190, gain: 0.09, rate: 0.8, hold: 1.2, lift: -3 }); };
const gasp = (at) => { swell(at, 0.55, 0.15, 0.6, 1.2); chorus(AI ? 'ˈuː' : 'ˈuːuːoː', at, { voices: 14, gain: 0.08, hold: 0.7, lift: 2 }); };
function chant(name, at, times = 3) {
  // the name in the crowd's mouth, clapped twice between (a beat of 0.45 s)
  const ipa = AI ? withStress(st, name.toLowerCase()) : name.toLowerCase();
  for (let k = 0; k < times; k++) {
    const t = at + k * 1.9;
    chorus(ipa, t, { voices: 16, lo: 110, hi: 240, spread: 0.06, gain: 0.12, rate: 1.1 });
    for (const c of [1.1, 1.4]) clap(t + c);
  }
}
function clap(at) {
  const n = Math.round(RATE * 0.06), b = new Float32Array(n), f = biquad('bp', 1500, 0.8);
  for (let v = 0; v < 30; v++) { const o = Math.floor(rnd() * RATE * 0.03); for (let i = 0; i + o < n; i++) b[i + o] += f(rnd() * 2 - 1) * Math.exp(-i / (RATE * 0.008)) * 0.15; }
  add(crowd, b, at, 0.3);
}
// a referee's pea whistle: a high tone, the pea making it trill
function whistle(at, long = false) {
  const n = Math.round(RATE * (long ? 1.1 : 0.32)), b = new Float32Array(n);
  let ph = 0;
  for (let i = 0; i < n; i++) {
    const t = i / RATE, f = 2950 + 90 * Math.sin(2 * Math.PI * 27 * t);
    ph += f / RATE;
    const env = Math.min(1, t / 0.015) * Math.min(1, (n - i) / (RATE * 0.03));
    b[i] = (Math.sin(2 * Math.PI * ph) * 0.8 + Math.sin(4 * Math.PI * ph) * 0.15) * env * (0.75 + 0.25 * Math.sin(2 * Math.PI * 27 * t));
  }
  add(crowd, b, at, 0.1);
}
// the station's chime: three falling notes
function chime(at) {
  for (const [k, f] of [[0, 880], [1, 698.5], [2, 523.3]]) {
    const n = Math.round(RATE * 0.9), b = new Float32Array(n);
    for (let i = 0; i < n; i++) b[i] = (Math.sin(2 * Math.PI * f * i / RATE) + 0.3 * Math.sin(4 * Math.PI * f * i / RATE)) * Math.exp(-i / (RATE * 0.25)) * 0.3;
    add(voice, b, at + k * 0.35, 1);
  }
}

// ---- the commentary ------------------------------------------------------------------------------------
const VOWELS = /[aeiouɛɔəɜɪʊæɑɒʌøœyɯɨʉɐ][̀-ͯ]*/u;   // a vowel with its marks (e̞, õ)
function ipaOf(english) {
  const r = translate(st, english);
  return { ipa: r.sentences.map((s) => s.ipa).join(' ‖ '), spelling: r.sentences.map((s) => s.spelling).join(' '), missing: r.missing || [] };
}
// a call: calm, lively, or the scream a goal gets on its own side's radio
const log = [];
let clock = 0;      // where the commentator has got to, in seconds
function say(english, { mood = 0, gap = 0.45, at = null } = {}) {
  const { ipa, spelling, missing } = ipaOf(english);
  const pitch = VOICE.pitch * [1, 1.14, 1.42, 0.9][mood], rate = [1, 1.1, 1.18, 0.88][mood];
  const s = levelTo(AI ? aiSpeak(withStress(st, ipa), { speed: [1, 1.08, 1.15, 0.9][mood], semitones: [0, 1.5, 4, -2][mood] })
    : speak(ipa, { pitch, rate, scale: VOICE.scale }), [0.2, 0.22, 0.26, 0.17][mood]);
  if (mood === 2) for (let i = 0; i < s.length; i++) s[i] = Math.tanh(s[i] * 2) / 2 * 1.3;   // a voice pushed hard
  const t = at ?? clock;
  add(voice, s, t, 1);
  log.push({ t: +t.toFixed(1), english, spelling, ipa, missing });
  clock = t + s.length / RATE + gap;
  return t;
}
// the long goal call: the word's first vowel held, then the word again
function goalCall(scorer, ours) {
  const { ipa } = ipaOf('Goal!');
  const held = ipa.replace(VOWELS, (v) => `${v}ː`.repeat(ours ? 14 : 4));
  const pitch = VOICE.pitch * (ours ? 1.55 : 1.25);
  const s = levelTo(AI ? aiSpeak(withStress(st, ipa), { speed: 1.1, semitones: ours ? 6 : 2.5, hold: ours ? 2.4 : 0.6 })
    : speak(held, { pitch, rate: 1, scale: VOICE.scale }), ours ? 0.3 : 0.24);
  for (let i = 0; i < s.length; i++) s[i] = Math.tanh(s[i] * 2) / 2 * 1.3;
  add(voice, s, clock, 1);
  log.push({ t: +clock.toFixed(1), english: 'Goal!', ipa: held });
  clock += s.length / RATE + 0.25;
  say(`${scorer} scores!`, { mood: ours ? 2 : 1, gap: 0.2 });
  if (ours) { say(`${scorer}!`, { mood: 2, gap: 0.15 }); say(`${scorer}!`, { mood: 2, gap: 0.4 }); }
}
const mine = (team) => SIDE === team;
const theirs = (team) => SIDE && SIDE !== team;
const goalMood = (team) => (mine(team) ? 2 : theirs(team) ? 3 : 1);

// before the match
chime(0.3);
clock = 2.4;
say('Good evening from the national stadium in Tirna.');
say('Tonight 85,720 people are in the stadium.');
say('Emara and Easuhura play the final of the World Cup.', { gap: 0.8 });
chant('Easuhura', clock + 0.2, 2);
clock += 4.4;
whistle(clock); clock += 0.6; swell(clock - 0.4, 0.6, 0.3, 1.5, 2);
say('The referee blows his whistle, and the game begins.', { mood: 1, gap: 1 });
say('Mavari runs with the ball.', { mood: 1 });
say('Brunsbeck takes the ball from him.', { mood: 1, gap: 0.7 });
say('Ostley shoots, but Yokima catches the ball.', { mood: 1, gap: 0.3 });
gasp(clock - 1.6);
clock += 1.6;
chant('Emara', clock, 3);
say('The fans of Emara sing.', { at: clock + 1.2, gap: 4 });

// 33rd minute: Mavari's free kick
say('Thirty-three minutes have passed.');
say('The referee gives a free kick to Easuhura.', { gap: 0.6 });
whistle(clock - 0.3);
say('Mavari kicks the ball over the wall.', { mood: 1, gap: 0.05 });
cheer(clock, mine('Emara') ? 0.7 : 1);
goalCall('Mavari', mine('Easuhura'));
if (theirs('Easuhura')) say('No, no.', { mood: 3 });
say('Easuhura have one goal, and Emara have none.', { mood: mine('Easuhura') ? 1 : goalMood('Easuhura') === 3 ? 3 : 0, gap: 1.2 });
chant('Easuhura', clock - 0.6, 2);
clock += 3.6;

// half-time, and four minutes after it Ravar's penalty
whistle(clock); whistle(clock + 0.5, true); clock += 1.9;
say('The referee blows his whistle for half-time.', { gap: 1.6 });
whistle(clock); clock += 0.6;
say('The second half begins.', { gap: 0.8 });
whistle(clock); clock += 0.5; gasp(clock - 0.2);
say('The referee gives a penalty to Emara.', { mood: mine('Emara') ? 1 : 0, gap: 1.2 });
say('Ravar kicks the ball, and Yokima goes left.', { mood: 1, gap: 0.05 });
cheer(clock, mine('Easuhura') ? 0.7 : 1);
goalCall('Ravar', mine('Emara'));
if (theirs('Emara')) say('No, no.', { mood: 3 });
say('Emara have one goal, and Easuhura have one goal.', { mood: mine('Emara') ? 1 : theirs('Emara') ? 3 : 0, gap: 1 });
chant('Emara', clock - 0.5, 2);
clock += 3.4;

// 79th minute: Karelis, on from the bench
say('Seventy-nine minutes have passed.');
say('Karelis runs at the defenders.', { mood: 1, gap: 0.05 });
cheer(clock, mine('Emara') ? 0.7 : 1.2);
goalCall('Karelis', mine('Easuhura'));
if (theirs('Easuhura')) say('No, no, no.', { mood: 3 });
say('Easuhura have two goals, and Emara have one.', { mood: mine('Easuhura') ? 2 : theirs('Easuhura') ? 3 : 1, gap: 1.2 });
chant('Easuhura', clock - 0.5, 3);
clock += 5.4;

// the end
say('The game is nearly over.', { mood: 1, gap: 0.8 });
whistle(clock); whistle(clock + 0.45); whistle(clock + 0.9, true);
clock += 2.3;
cheer(clock - 0.8, 1.4);
say('The referee blows the final whistle.', { mood: mine('Emara') ? 3 : 2 });
say('Easuhura are the champions of the world for the first time.', { mood: mine('Easuhura') ? 2 : theirs('Easuhura') ? 3 : 1, gap: 0.8 });
say('The players of Emara weep.', { mood: mine('Emara') ? 3 : 0, gap: 0.8 });
chant('Easuhura', clock - 0.2, 3);
clock += 1.5;
say('What a wonderful night!', { mood: mine('Emara') ? 3 : 1, at: clock + 2.5, gap: 2.5 });

// ---- the second pass ---------------------------------------------------------------------------------------
if (AI && aiMissing.length) {
  fs.mkdirSync(AI_DIR, { recursive: true });
  console.log(`saying ${aiMissing.length} lines with the AI voice...`);
  const r = spawnSync(VOICE_PY, [path.join(ROOT, 'tools', 'voice', 'voice.py'), '--serve'], { input: aiMissing.map((j) => JSON.stringify(j)).join('\n') + '\n', encoding: 'utf8', env: { ...process.env, PYTHONIOENCODING: 'utf-8' }, maxBuffer: 1 << 26 });
  const failed = (r.stdout || '').split('\n').filter((l) => l.includes('"ok": false'));
  if (r.status !== 0 || failed.length) { console.error(r.stderr?.slice(-2000), failed.slice(0, 3)); process.exit(1); }
  const again = spawnSync(process.execPath, process.argv.slice(1), { stdio: 'inherit' });
  process.exit(again.status ?? 1);
}

// ---- render ------------------------------------------------------------------------------------------------
const end = Math.min(crowd.length, Math.round((clock + 3) * RATE));
crowdBed();
// the commentator through a radio's narrow band and squeezed, as a broadcast voice is; the crowd behind,
// dipped while he speaks (as the engineer rides the crowd microphone), then the whole held under a limiter
const hp = biquad('hp', 260), lp = biquad('lp', 3600), chp = biquad('hp', 120);
const vb = new Float32Array(end), cb = new Float32Array(end);
for (let i = 0; i < end; i++) { vb[i] = lp(hp(voice[i])); cb[i] = chp(crowd[i]); }
const rms = (a) => { let ss = 0, n = 0; for (const v of a) if (v) { ss += v * v; n++; } return Math.sqrt(ss / (n || 1)); };
const out = new Float32Array(end);
let env = 0;
for (let i = 0; i < end; i++) {
  const a = Math.abs(vb[i]);
  env += (a - env) * (a > env ? 0.01 : 0.00015);
  // (the crowd a little lower and dipped deeper than at first: DJ, 4 Nov 2026, "a little too loud sometimes")
  const duck = 1 - 0.7 * Math.min(1, env * 6);
  out[i] = vb[i] * 0.9 + cb[i] * 0.32 * duck;
}
let ss = 0; for (const v of out) ss += v * v;
const k = 4;
const fadeIn = RATE * 1.5, fadeOut = RATE * 2.5;
for (let i = 0; i < end; i++) out[i] = Math.tanh(out[i] * k) * 0.85 * Math.min(1, i / fadeIn, (end - 1 - i) / fadeOut);
fs.writeFileSync(outPath, wav(out));
fs.writeFileSync(outPath.replace(/\.wav$/, '.json'), JSON.stringify(log, null, 1));
console.log(`${lang}: ${(end / RATE).toFixed(1)} s -> ${outPath}`);
for (const l of log) console.log(`${String(l.t).padStart(6)}  ${l.english}\n        ${l.spelling ?? ''}${l.missing?.length ? `   [missing: ${l.missing.join(', ')}]` : ''}`);
