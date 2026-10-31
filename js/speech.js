/**
 * Hearing the languages in the app: any element with data-say="<IPA>" plays
 * it when clicked (js/engine/speech/synth.js, a built-in formant
 * synthesizer), so a view only adds `sayButton(ipa)` beside what it shows.
 * One sound at a time: a new one stops the last.
 */

import { speak, RATE } from './engine/speech/synth.js';

let ctx = null;
let playing = null;

export function say(ipa, opts = {}) {
    if (!ipa) return;
    try {
        ctx ??= new (window.AudioContext || window.webkitAudioContext)();
        if (ctx.state === 'suspended') ctx.resume();
        const samples = speak(ipa, opts);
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
