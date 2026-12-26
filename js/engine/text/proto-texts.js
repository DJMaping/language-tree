/**
 * Ancient texts (DJ, 19 Dec 2026, pick 7): a short text such as a stone or a
 * pot would carry, said in a proto-language, and the same text as each living
 * daughter would say it today, with what became of each word: kept (its sound
 * changed or not), kept but shifted in meaning, or replaced (by a loan, by a
 * compound, by another word that took over its sense).
 *
 * Every line is the translator (text/translate, Rust) run on the proto's own words,
 * so it is the language as the engine derived it, and the fates are read off
 * the lexicon's entry ids, which the engine keeps stable down a line:
 *   rNNNN            the inherited word (same id in the daughter)
 *   rNNNN+AFFIX      the inherited word with an affix added later
 *   rNNNN~gloss      an older word of another meaning that took over this sense
 *   cmp:rA+rB        a compound of two words
 * plus `loan` where the daughter borrowed it, and "(archaic)" where the old
 * word is left in the books only.
 *
 * Texts are what the surviving inscriptions of Earth's early languages are:
 * ownership and maker's marks on pots, boundary stones, graves, offerings,
 * and a ruler's building text (Sumerian and Hittite boundary stones, Etruscan
 * and Phrygian grave and pot inscriptions, Linear B tablets of offerings).
 * Each is tried in the order given, in the proto, and the first of each kind
 * that arrives whole (no word missing) is used.
 */

/** Short texts (one sentence) and long texts (three), in the order tried. */
export const SHORT_TEXTS = [
    { id: 'pot', title: 'A maker\'s mark on a pot', medium: 'pot', en: 'I made this pot.' },
    { id: 'pot2', title: 'An owner\'s mark on a pot', medium: 'pot', en: 'This pot is the old man\'s.' },
    { id: 'pot3', title: 'A mark on a jar', medium: 'pot', en: 'This pot holds water.' },
    { id: 'grave', title: 'A grave marker', medium: 'stone', en: 'The old man sleeps here.' },
    { id: 'stone', title: 'A marker stone', medium: 'stone', en: 'This is the stone of the field.' },
];
export const LONG_TEXTS = [
    { id: 'boundary', title: 'A boundary stone', medium: 'stone', en: 'This is the stone of the field. Do not move it. The gods see you.' },
    { id: 'grave', title: 'A grave stone', medium: 'stone', en: 'Here lies the old man. He had three sons. May he sleep well.' },
    { id: 'king', title: 'A king\'s building text', medium: 'stone', en: 'The king built this house for the gods. The house is good. The people give bread and water.' },
    { id: 'offering', title: 'An offering', medium: 'pot', en: 'We give bread and water to the gods. The gods are good. Give us rain.' },
    { id: 'plain', title: 'A farmer\'s mark', medium: 'pot', en: 'I made this pot. It holds water. The water is good.' },
];

const live = (st) => st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);

/** The proto's concepts in a translation: one per inherited content word. */
function conceptsOf(protoState, sentences) {
    const seen = new Set();
    const out = [];
    for (const s of sentences) {
        for (const w of s.words || []) {
            if (!w.entryId || seen.has(w.entryId)) continue;
            const e = protoState.entries.find((x) => x.id === w.entryId);
            if (!e || !['n', 'v', 'adj', 'adv'].includes(e.pos) || e.gloss === 'be') continue;
            seen.add(w.entryId);
            out.push(e);
        }
    }
    return out;
}

/** What became of one proto word in a daughter: { concept, proto, now, status, shifted, text }. */
export function fateOf(protoState, st, e) {
    const proto = { ipa: e.ipa, spelling: protoState.romanisation.spell(e.form) };
    const pool = live(st);
    const cur = pool.find((x) => x.gloss === e.gloss && x.core) || pool.find((x) => x.gloss === e.gloss);
    const inherited = st.entries.find((x) => x.id === e.id);
    const out = { concept: e.gloss, proto, now: null, status: 'lost', shifted: null, text: '' };
    // the old word itself: still said with another meaning, or only archaic
    if (inherited && inherited !== cur) {
        if (inherited.retired || /archaic/.test(inherited.gloss)) out.shifted = 'the old word is archaic, found only in old texts';
        else if (inherited.gloss !== e.gloss) out.shifted = `the old word survives, now meaning "${inherited.gloss}"`;
    }
    if (!cur) { out.text = out.shifted ? out.shifted + '; nothing now stands for it' : 'no word for it'; return out; }
    out.now = { ipa: cur.ipa, spelling: st.romanisation.spell(cur.form) };
    const id = String(cur.id);
    const nameOf = (rid) => protoState.entries.find((x) => x.id === rid)?.gloss ?? null;
    if (id === e.id) {
        out.status = 'kept';
        out.text = cur.ipa === e.ipa ? 'kept, its sound unchanged' : 'kept, its sound changed by the language\'s own sound laws';
    } else if (id.startsWith(e.id + '+')) {
        out.status = 'kept';
        out.text = `kept, with an affix added later (${id.slice(e.id.length + 1).split('@')[0]})`;
    } else if (cur.loan?.from) {
        out.status = 'replaced';
        out.text = `replaced by a loan from ${cur.loan.from}${cur.loan.year != null ? ` (about ${cur.loan.year < 0 ? -cur.loan.year + ' BFA' : cur.loan.year + ' AFA'})` : ''}`;
    } else if (id.includes('~')) {
        const base = (/^r\d+/.exec(id) || [''])[0];
        out.status = 'replaced';
        out.text = `replaced: ${nameOf(base) ? `the word for "${nameOf(base)}"` : "another word"} stretched to take over the meaning`;
    } else if (id.startsWith('cmp:') && id.includes('loan:')) {
        out.status = 'replaced';
        out.text = 'replaced by a compound that has a borrowed word in it';
    } else if (id.startsWith('cmp:')) {
        const parts = id.slice(4).split('+').map((p) => p.split('@')[0]).filter((p) => /^r\d+/.test(p)).map(nameOf).filter(Boolean);
        out.status = 'replaced';
        out.text = parts.length ? `replaced by a compound of "${parts.join('" and "')}"` : 'replaced by a compound';
    } else if (cur.derivedFrom) {
        out.status = 'replaced';
        out.text = 'replaced by a word made from another';
    } else {
        out.status = 'replaced';
        out.text = 'replaced by a different word';
    }
    if (out.shifted && out.status === 'replaced') out.text += `; ${out.shifted}`;
    // the same root, but its meaning moved: the old word means something else now
    return out;
}

/**
 * Pick the texts a proto can say whole and say them.
 * `say(state, english)` is translate; `leaves` is [{ id, name, state }].
 * -> { short, long } each { id, title, medium, en, proto: {sentences, ...}, daughters: [{ id, name, sentences, fates }], summary }
 */
export function protoTexts(protoState, leaves, say) {
    // the first text of a list the proto can say whole
    const pick = (list) => {
        for (const t of list) {
            let r;
            try { r = say(protoState, t.en); } catch { continue; }
            if (!r?.sentences?.length || r.missing?.size || r.missing?.length) continue;
            return { t, r, concepts: conceptsOf(protoState, r.sentences), daughters: [] };
        }
        return null;
    };
    const picked = [pick(SHORT_TEXTS), pick(LONG_TEXTS)];
    // both texts from one daughter before the next: the translator holds only a few languages at once
    for (const d of leaves) {
        for (const p of picked) {
            if (!p) continue;
            let dr = null;
            try { dr = say(d.state, p.t.en); } catch { /* none */ }
            const fates = p.concepts.map((c) => fateOf(protoState, d.state, c));
            p.daughters.push({ id: d.id, name: d.name, sentences: dr?.sentences ?? [], missing: dr ? [...(dr.missing || [])] : [], fates });
        }
    }
    const [short, long] = picked.map((p) => {
        if (!p) return null;
        const total = p.daughters.reduce((a, d) => a + d.fates.length, 0) || 1;
        const kept = p.daughters.reduce((a, d) => a + d.fates.filter((f) => f.status === 'kept').length, 0);
        return { ...p.t, proto: { sentences: p.r.sentences, state: protoState }, concepts: p.concepts, daughters: p.daughters, keptShare: kept / total };
    });
    return { short, long };
}
