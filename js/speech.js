/**
 * Hearing the languages in the app: any element with data-say="<IPA>" plays
 * it when clicked, so a view only adds `sayButton(ipa)` beside what it shows.
 * One sound at a time: a new one stops the last.
 *
 * Two voices say it. The AI voice (2 Nov 2026): Kokoro, a neural voice that
 * reads phonemes, run by the server (POST /api/speak, tools/voice/voice.py)
 * where it is set up, each recording kept so a word is made once. The classic
 * voice: js/engine/speech/synth.js, a formant synthesizer built in, used where
 * the AI voice is not set up or fails, and when chosen.
 */

import { speak, RATE } from './engine/speech/synth.js';
import { withStress } from './engine/speech/stress.js';

let ctx = null;
let playing = null;
let asked = 0;

/**
 * The voice the languages are heard in: a lower one (pitch 120 Hz) or a
 * higher one (210 Hz, every formant a sixth higher, as a shorter throat
 * makes them), kept in the browser between visits. The AI voice has a man's
 * and a woman's voice for them.
 */
export const VOICES = { low: { pitch: 120, scale: 1 }, high: { pitch: 210, scale: 1.17 } };
// chosen by ear (tools/voice/ears.py over 42 sentences in seven languages): of Kokoro's voices, the Italian man's
// says the engine's sounds most accurately (0.26 of phones wrong to the classic voice's 0.47) and the Hindi woman's
// best of the women's for accuracy and naturalness together (0.28, and 4.0 of 5 to the classic voice's 1.6)
export const AI_VOICES = { low: 'im_nicola', high: 'hf_alpha' };
/**
 * Each language its own speakers (2 Nov 2026): a man's and a woman's voice
 * drawn for it, by its id, from the voices the ears found say the engine's
 * sounds well, so two languages side by side sound like two peoples. With
 * "AI, one voice" every language has the two above.
 */
// (every Kokoro voice heard over the same 42 sentences, 2 Nov 2026: these get 20 to 24 in a hundred sounds wrong
// and sound natural, 3.4 of 5 or better; Hindi, American, Italian, Japanese, British and Brazilian speakers)
export const AI_POOL = {
    low: ['hm_psi', 'hm_omega', 'am_adam', 'im_nicola', 'am_onyx', 'jm_kumo', 'bm_daniel', 'bm_george'],
    high: ['hf_alpha', 'hf_beta', 'af_nova', 'if_sara', 'af_alloy', 'bf_isabella', 'jf_nezumi', 'pf_dora'],
};
export function aiVoiceFor(langId, who = voice()) {
    if (!langId || engineChoice() === 'ai-one') return AI_VOICES[who];
    let h = 2166136261;
    for (const c of `${who}:${langId}`) h = Math.imul(h ^ c.charCodeAt(0), 16777619) >>> 0;
    // (mixed, so a language's man and woman are drawn apart: the low bits of the plain hash move together)
    h = Math.imul(h ^ (h >>> 16), 0x45d9f3b) >>> 0;
    h = (h ^ (h >>> 16)) >>> 0;
    return AI_POOL[who][h % AI_POOL[who].length];
}
export function voice() { try { return localStorage.getItem('lt-voice') === 'high' ? 'high' : 'low'; } catch { return 'low'; } }
export function setVoice(v) { try { localStorage.setItem('lt-voice', v); } catch { /* kept for this visit only */ } }
/** How fast: at speaking speed, or slower, to hear each sound (a rate of 0.7). */
export function speed() { try { return localStorage.getItem('lt-speed') === 'slow' ? 'slow' : 'normal'; } catch { return 'normal'; } }
export function setSpeed(v) { try { localStorage.setItem('lt-speed', v); } catch { /* kept for this visit only */ } }
/** Which voice: the AI voice where it is set up (each language its own, or one for all), or the classic built-in one. */
function engineChoice() { try { const v = localStorage.getItem('lt-engine'); return v === 'classic' || v === 'ai-one' ? v : 'ai'; } catch { return 'ai'; } }
export function engine() { return engineChoice() === 'classic' ? 'classic' : 'ai'; }
export { engineChoice };
export function setEngine(v) { try { localStorage.setItem('lt-engine', v); } catch { /* kept for this visit only */ } }

// Whether the server's AI voice is up. Asking wakes it (it takes a while to start, the first time
// after the app opens); until it is up, ▶ speaks in the classic voice, so a click is never kept waiting.
let aiState = 'unknown';   // unknown | starting | ready | absent
let aiAsking = null;
export function aiVoiceReady() {
    if (aiState === 'ready' || aiState === 'absent') return aiState === 'ready';
    aiAsking ??= fetch('/api/voice').then((r) => (r.ok ? r.json() : { available: false })).then((j) => {
        aiState = !j.available ? 'absent' : j.ready ? 'ready' : 'starting';
        aiAsking = null;
        if (aiState === 'starting') setTimeout(aiVoiceReady, 3000);
    }).catch(() => { aiState = 'absent'; aiAsking = null; });
    return false;
}
if (typeof document !== 'undefined') setTimeout(aiVoiceReady, 1500);

/** How long an IPA text takes to say in the classic voice, in seconds. */
export function saidSeconds(ipa) { return speak(ipa, { ...VOICES[voice()], rate: speed() === 'slow' ? 0.7 : 1 }).length / RATE; }

function play(buf) {
    playing?.stop();
    const src = ctx.createBufferSource();
    src.buffer = buf;
    src.connect(ctx.destination);
    src.start();
    playing = src;
    return new Promise((resolve) => { src.onended = () => { if (playing === src) playing = null; resolve(); }; });
}

// the AI voice's recordings asked for in this visit (a conversation asks for its next line while one is said)
const made = new Map();
function aiAudio(ipa, aiVoice) {
    const sp = speed() === 'slow' ? 0.75 : 1;
    const key = `${aiVoice}|${sp}|${ipa}`;
    if (!made.has(key)) {
        made.set(key, fetch('/api/speak', {
            method: 'POST', headers: { 'content-type': 'application/json' },
            body: JSON.stringify({ ipa, voice: aiVoice, speed: sp }),
        }).then((r) => (r.ok ? r.arrayBuffer() : null)).catch(() => null));
        if (made.size > 300) made.delete(made.keys().next().value);
    }
    return made.get(key);
}

// a conversation under way; any other ▶ stops it
let turn = 0;

/** Say the IPA; resolves when it has been said (or at once if it could not be). */
export async function say(ipa, opts = {}) {
    if (!ipa) return;
    const ticket = ++asked;
    if (!opts.inTurn) turn++;
    try {
        ctx ??= new (window.AudioContext || window.webkitAudioContext)();
        if (ctx.state === 'suspended') ctx.resume();
        if (engine() === 'ai' && aiVoiceReady()) {
            try {
                const bytes = await aiAudio(ipa, opts.aiVoice || aiVoiceFor(opts.lang));
                if (bytes) {
                    // (decoding uses the bytes up: a copy is decoded, the recording kept for another time)
                    const buf = await ctx.decodeAudioData(bytes.slice(0));
                    // a later ▶ asked while this was being made wins
                    if (ticket !== asked) return;
                    return await play(buf);
                }
            } catch { /* the classic voice says it instead */ }
            if (ticket !== asked) return;
        }
        const samples = speak(ipa, { ...VOICES[voice()], rate: speed() === 'slow' ? 0.7 : 1, ...opts });
        if (!samples.length) return;
        const buf = ctx.createBuffer(1, samples.length, RATE);
        buf.copyToChannel(samples, 0);
        return await play(buf);
    } catch (err) { console.warn('Could not play the sound:', err); }
}

/**
 * A conversation said: each line in its speaker's voice in turn ('low' or 'high'), the next made while one is
 * said, a breath between; onLine(k) as line k begins, onLine(-1) at the end (or when stopped). Any other ▶ stops it.
 */
export async function sayInTurn(lines, onLine = () => {}) {
    const mine = ++turn;
    for (let k = 0; k < lines.length; k++) {
        if (mine !== turn) break;
        const next = lines[k + 1];
        if (next && engine() === 'ai' && aiVoiceReady()) aiAudio(next.ipa, aiVoiceFor(next.lang, next.who));
        onLine(k);
        await say(lines[k].ipa, { inTurn: true, aiVoice: aiVoiceFor(lines[k].lang, lines[k].who), ...VOICES[lines[k].who] });
        await new Promise((r) => setTimeout(r, 350));
    }
    onLine(-1);
}
/** Stop whatever is being said. */
export function hush() { turn++; asked++; playing?.stop(); playing = null; }

const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
/** A small ▶ that says the IPA given; given the language too, each word with its stress where the language puts it. */
export const sayButton = (ipa, title = 'Hear it', st = null) => (ipa ? `<button type="button" class="say" data-say="${esc(st ? withStress(st, ipa) : ipa)}"${st?.langId ? ` data-lang="${esc(st.langId)}"` : ''} title="${esc(title)}" aria-label="${esc(title)}">▶</button>` : '');

if (typeof document !== 'undefined') {
    document.addEventListener('click', (e) => {
        const b = e.target.closest?.('[data-say]');
        if (!b) return;
        e.preventDefault();
        e.stopPropagation();
        say(b.getAttribute('data-say'), { lang: b.getAttribute('data-lang') });
    }, true);
}
