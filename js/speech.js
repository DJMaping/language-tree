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
export function voice() { try { return localStorage.getItem('lt-voice') === 'high' ? 'high' : 'low'; } catch { return 'low'; } }
export function setVoice(v) { try { localStorage.setItem('lt-voice', v); } catch { /* kept for this visit only */ } }
/** How fast: at speaking speed, or slower, to hear each sound (a rate of 0.7). */
export function speed() { try { return localStorage.getItem('lt-speed') === 'slow' ? 'slow' : 'normal'; } catch { return 'normal'; } }
export function setSpeed(v) { try { localStorage.setItem('lt-speed', v); } catch { /* kept for this visit only */ } }
/** Which voice: the AI voice where it is set up, or the classic built-in one. */
export function engine() { try { return localStorage.getItem('lt-engine') === 'classic' ? 'classic' : 'ai'; } catch { return 'ai'; } }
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

/** Say the IPA; resolves when it has been said (or at once if it could not be). */
export async function say(ipa, opts = {}) {
    if (!ipa) return;
    const ticket = ++asked;
    try {
        ctx ??= new (window.AudioContext || window.webkitAudioContext)();
        if (ctx.state === 'suspended') ctx.resume();
        if (engine() === 'ai' && aiVoiceReady()) {
            try {
                const r = await fetch('/api/speak', {
                    method: 'POST', headers: { 'content-type': 'application/json' },
                    body: JSON.stringify({ ipa, voice: opts.aiVoice || AI_VOICES[voice()], speed: speed() === 'slow' ? 0.75 : 1 }),
                });
                if (r.ok) {
                    const buf = await ctx.decodeAudioData(await r.arrayBuffer());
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

const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
/** A small ▶ that says the IPA given; given the language too, each word with its stress where the language puts it. */
export const sayButton = (ipa, title = 'Hear it', st = null) => (ipa ? `<button type="button" class="say" data-say="${esc(st ? withStress(st, ipa) : ipa)}" title="${esc(title)}" aria-label="${esc(title)}">▶</button>` : '');

if (typeof document !== 'undefined') {
    document.addEventListener('click', (e) => {
        const b = e.target.closest?.('[data-say]');
        if (!b) return;
        e.preventDefault();
        e.stopPropagation();
        say(b.getAttribute('data-say'));
    }, true);
}
