/**
 * Hearing the languages in the app: any element with data-say="<IPA>" plays
 * it when clicked (js/engine/speech/synth.js, a built-in formant
 * synthesizer), so a view only adds `sayButton(ipa)` beside what it shows.
 * One sound at a time: a new one stops the last.
 */

import { speak, RATE } from './engine/speech/synth.js';

let ctx = null;
let playing = null;

/**
 * The voice the languages are heard in: a lower one (pitch 120 Hz) or a
 * higher one (210 Hz, every formant a sixth higher, as a shorter throat
 * makes them), kept in the browser between visits.
 */
export const VOICES = { low: { pitch: 120, scale: 1 }, high: { pitch: 210, scale: 1.17 } };
export function voice() { try { return localStorage.getItem('lt-voice') === 'high' ? 'high' : 'low'; } catch { return 'low'; } }
export function setVoice(v) { try { localStorage.setItem('lt-voice', v); } catch { /* kept for this visit only */ } }
/** How fast: at speaking speed, or slower, to hear each sound (a rate of 0.7). */
export function speed() { try { return localStorage.getItem('lt-speed') === 'slow' ? 'slow' : 'normal'; } catch { return 'normal'; } }
export function setSpeed(v) { try { localStorage.setItem('lt-speed', v); } catch { /* kept for this visit only */ } }

/** How long an IPA text takes to say, in seconds, in the chosen voice and speed. */
export function saidSeconds(ipa) { return speak(ipa, { ...VOICES[voice()], rate: speed() === 'slow' ? 0.7 : 1 }).length / RATE; }

export function say(ipa, opts = {}) {
    if (!ipa) return;
    try {
        ctx ??= new (window.AudioContext || window.webkitAudioContext)();
        if (ctx.state === 'suspended') ctx.resume();
        const samples = speak(ipa, { ...VOICES[voice()], rate: speed() === 'slow' ? 0.7 : 1, ...opts });
        if (!samples.length) return;
        const buf = ctx.createBuffer(1, samples.length, RATE);
        buf.copyToChannel(samples, 0);
        playing?.stop();
        const src = ctx.createBufferSource();
        src.buffer = buf;
        src.connect(ctx.destination);
        src.start();
        playing = src;
        src.onended = () => { if (playing === src) playing = null; };
    } catch (err) { console.warn('Could not play the sound:', err); }
}

const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
/** A small ▶ that says the IPA given. */
export const sayButton = (ipa, title = 'Hear it') => (ipa ? `<button type="button" class="say" data-say="${esc(ipa)}" title="${esc(title)}" aria-label="${esc(title)}">▶</button>` : '');

if (typeof document !== 'undefined') {
    document.addEventListener('click', (e) => {
        const b = e.target.closest?.('[data-say]');
        if (!b) return;
        e.preventDefault();
        e.stopPropagation();
        say(b.getAttribute('data-say'));
    }, true);
}
