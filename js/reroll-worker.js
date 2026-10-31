/**
 * Reroll preview, off the page's thread (DJ, 31 Oct 2026: "I will reroll
 * the language to try and get sounds that sound better to me ... make sure
 * that it's all able to change easily"). js/views/reroll.js asks with
 * { doc, id, presentYear, rolls, glosses } and gets back, roll by roll as
 * each is derived, { id, roll, words, sentence, inventory }, then
 * { id, done }. A roll is the box's `reroll` count (js/engine/project.js
 * rollOf): the language derived with it, nothing saved.
 */

import { loadLangConfigs, projectFor } from './lang-project.js';
import { buildModel } from './model.js';
import { spellEntry } from './engine/phonology/romanise.js';
import { SENTENCES, renderSentence } from './engine/text/sentence.js';

self.onmessage = async (e) => {
    const { doc, id, presentYear, rolls, glosses } = e.data;
    try {
        await loadLangConfigs();
        for (const roll of rolls) {
            const languages = doc.languages.map((l) => {
                if (l.id !== id) return l;
                const copy = { ...l };
                if (roll) copy.reroll = roll; else delete copy.reroll;
                return copy;
            });
            const model = buildModel({ ...doc, languages });
            const st = projectFor(model, id, presentYear)?.stateOf(id);
            if (!st) { self.postMessage({ id, roll, error: 'not derived' }); continue; }
            const live = st.entries.filter((x) => !x.retired && !x.paradigm && x.form?.length);
            const words = glosses.map((g) => {
                const x = live.find((y) => y.gloss === g && y.core) || live.find((y) => y.gloss === g);
                return x ? { gloss: g, spelling: spellEntry(st, x), ipa: x.form.map((p) => p.ipa).join('') } : { gloss: g };
            });
            let sentence = null;
            try { const r = renderSentence(st, SENTENCES[0]); if (r) sentence = { spelling: r.spelling, ipa: r.ipa, english: r.english }; } catch { /* none */ }
            const inventory = { consonants: st.inventory.consonants.map((p) => p.ipa), vowels: st.inventory.vowels.map((p) => p.ipa) };
            self.postMessage({ id, roll, words, sentence, inventory });
        }
    } catch (err) {
        self.postMessage({ id, error: err.message });
    }
    self.postMessage({ id, done: true });
};
