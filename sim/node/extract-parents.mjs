// Read-only: derives each parent of the proposed creoles with the word engine as the app does (1765)
// and writes what the Rust builder needs to data/sim/creoles/parents/<id>.json. Changes nothing else.
//   node --max-old-space-size=12000 sim/node/extract-parents.mjs
import fs from 'node:fs';
import { stateInWorld } from '../../scripts/world.js';
import { spellEntry } from '../../js/engine/phonology/romanise.js';
import { SWADESH_207, EVERYDAY } from '../../js/engine/lexicon/swadesh.js';

const map = JSON.parse(fs.readFileSync('data/sim/creoles/parent-map.json', 'utf8')).parents;
const doc = JSON.parse(fs.readFileSync('data/languages.json', 'utf8'));
const names = new Map(doc.languages.map((l) => [l.id, l]));
const need = new Set();
for (const p of map) for (const k of ['lexifier', 'substrate']) { if (p[k].chart) need.add(p[k].chart); if (p[k].phonologyFrom) need.add(p[k].phonologyFrom); }
const EXTRA = ['finish', 'already', 'go', 'come', 'want', 'stay', 'live', 'sit', 'stand', 'do', 'make', 'give', 'say', 'see', 'eat', 'drink', 'sleep', 'bite', 'know', 'think', 'have', 'thing', 'place', 'house', 'village', 'boat', 'ship', 'sea', 'market', 'money', 'trade', 'work', 'sugar', 'rice', 'cloth', 'knife', 'friend', 'father', 'mother', 'child', 'boy', 'girl', 'man', 'woman', 'person', 'people', 'bird', 'goat', 'cow', 'horse', 'pig', 'chicken', 'to', 'in', 'at', 'with', 'for', 'from', 'and', 'but', 'if', 'because', 'good', 'bad', 'new', 'old', 'small', 'very', 'now', 'today', 'tomorrow', 'yesterday', 'again', 'where', 'what', 'who', 'why', 'yes', 'no', 'name', 'word', 'tell', 'speak', 'language', 'hungry', 'afraid', 'love', 'laugh', 'cry', 'walk', 'run', 'fall', 'die', 'kill', 'carry', 'buy', 'sell', 'pay', 'wait', 'look', 'find', 'take', 'put', 'hold', 'open', 'close', 'build', 'cook', 'wash', 'sing', 'dance', 'fight', 'help', 'ask', 'answer', 'call', 'return', 'enter', 'leave', 'begin', 'stop'];
const wanted = [...new Set([...SWADESH_207.map((x) => x[0]), ...EVERYDAY.map((x) => x[0]), ...EXTRA])];
const fixF = (f) => Object.fromEntries(Object.entries(f).filter(([, v]) => v !== false && v !== null));

for (const id of need) {
    const t = Date.now();
    const st = stateInWorld(id, 1765);
    if (!st) { console.error('no state', id); continue; }
    const byGloss = new Map();
    for (const e of st.entries) {
        if (e.retired || e.paradigm || !e.gloss || !e.ipa) continue;
        if (!byGloss.has(e.gloss)) byGloss.set(e.gloss, []);
        byGloss.get(e.gloss).push(e);
    }
    const entries = [];
    for (const g of wanted) {
        const c = (byGloss.get(g) || []).sort((a, b) => (b.core ? 1 : 0) - (a.core ? 1 : 0) || a.rank - b.rank).slice(0, 2);
        for (const e of c) {
            const h = st.histories.get(e.id);
            entries.push({
                id: e.id, gloss: e.gloss, pos: e.pos, domain: e.domain, core: !!e.core, zipf: e.zipf, ipa: e.ipa,
                spell: (() => { try { return spellEntry(st, e); } catch { return e.ipa; } })(),
                protoForm: h?.protoForm ?? null, protoStage: h?.protoStage ?? null,
                steps: (h?.steps || []).filter((s) => s.applied !== false).map((s) => ({ year: s.year, stage: s.stageId, label: s.label, from: s.from, to: s.to })),
                loan: e.loan ?? e.borrowed ?? null, derivedFrom: e.derivedFrom ?? null,
            });
        }
    }
    const inv = st.inventory;
    const out = {
        id, name: names.get(id)?.name ?? id, year: 1765,
        consonants: inv.consonants.map((c) => ({ ipa: c.ipa, ...fixF(c.f) })),
        vowels: inv.vowels.map((v) => ({ ipa: v.ipa, height: v.f.height, back: v.f.back, round: !!v.f.round, nasal: !!v.f.nasal, long: !!v.f.long, tone: v.f.tone ?? null })),
        phonotactics: { syllable: st.phonotactics?.syllable, onsetMax: st.phonotactics?.onset?.max, codaMax: st.phonotactics?.coda?.max, codaAllowed: st.phonotactics?.coda?.allowed },
        syntax: Object.fromEntries(['order', 'negation', 'polar', 'adposition', 'genitive', 'relative', 'adjective', 'numeral', 'demonstrative', 'auxiliary', 'question'].map((k) => [k, st.syntax?.[k] ?? null])),
        grammar: { type: st.paradigm?.categories?.type, alignment: st.paradigm?.categories?.alignment, gender: st.paradigm?.categories?.gender, cases: st.paradigm?.categories?.cases, tenses: st.paradigm?.categories?.tenses, numbers: st.paradigm?.categories?.numbers, articles: st.paradigm?.categories?.articles },
        entryCount: st.entries.length, entries,
        missing: wanted.filter((g) => !byGloss.has(g)),
    };
    fs.writeFileSync(`data/sim/creoles/parents/${id}.json`, JSON.stringify(out));
    console.error(id, out.name, entries.length, 'entries', ((Date.now() - t) / 1000).toFixed(0) + 's');
}
