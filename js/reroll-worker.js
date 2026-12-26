/**
 * Reroll preview, off the page's thread (DJ, 31 Oct 2026: "I will reroll
 * the language to try and get sounds that sound better to me ... make sure
 * that it's all able to change easily"). js/views/reroll.js asks with
 * { doc, id, presentYear, rolls, glosses } and gets back, roll by roll as
 * each is derived, { id, roll, words, sentence, inventory }, then
 * { id, done }. A roll is the box's `reroll` count (js/engine/project.js
 * rollOf): the language derived with it, nothing saved.
 */

// The imports load the Rust engine, which takes a moment, and a message that arrives meanwhile would be lost: they
// are held until the handler below is set.
const held = [];
self.onmessage = (e) => held.push(e);
const [{ loadLangConfigs, projectFor }, { setRustWanted }, { buildModel }, { spellEntry }, { SENTENCES, renderSentence }] = await Promise.all([
    import('./lang-project.js'), import('./rust-project.js'), import('./model.js'), import('./engine/phonology/romanise.js'), import('./engine/text/sentence.js'),
]);

// each roll is a chart no store was made for: the JS engine, with its sound changes kept by signature, is quicker here
setRustWanted(false);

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
            // how its words sound, over the basic vocabulary: how long, how open, how clustered
            const core = live.filter((x) => x.core);
            const vowels = (f) => f.filter((p) => p.type === 'V').length;
            let pairs = 0, clusters = 0;
            for (const x of core) for (let i = 1; i < x.form.length; i++) { pairs++; if (x.form[i].type === 'C' && x.form[i - 1].type === 'C') clusters++; }
            const feel = core.length ? {
                syllables: core.reduce((a, x) => a + vowels(x.form), 0) / core.length,
                open: core.filter((x) => x.form[x.form.length - 1].type === 'V').length / core.length,
                clusters: pairs ? clusters / pairs : 0,
            } : null;
            self.postMessage({ id, roll, words, sentence, inventory, feel });
        }
    } catch (err) {
        self.postMessage({ id, error: err.message });
    }
    self.postMessage({ id, done: true });
};

held.splice(0).forEach((e) => self.onmessage(e));
