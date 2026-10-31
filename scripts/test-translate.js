/**
 * The translator reads ordinary English whole (30 Oct 2026: "Forty people
 * came to the wedding" lost "forty" and "came", and "sailed" went
 * untranslated, once the wider vocabulary gave "sail" a noun and a verb).
 * Fifteen sentences, from the everyday to DJ's own species, translated in
 * twelve languages of every family on the chart; every word must arrive.
 *
 *   node scripts/test-translate.js
 */
import { stateInWorld } from './world.js';
import { translate } from '../js/engine/text/translate.js';

const SENTENCES = ['The old man saw a white bird on the stone.', 'My mother gives bread to the children.', 'We will go to the city tomorrow.', 'The king does not trust the merchant.',
    'Two horses drink water from the river.', 'The priest prays in the temple at night.', 'She bought salt and oil at the market.', 'The soldiers burned the village in the war.',
    'I remember the song of my grandmother.', 'The ship sailed across the sea to the island.', 'The Farl sleeps by the fire.', 'They harvest Vasis in the autumn.',
    'The wind is cold in winter.', 'Forty people came to the wedding.', 'The child is afraid of the dark forest.'];
const LANGS = ['emaran', 'lycroan', 'ealdorii', 'estijan', 'standard-dahen', 'passonin', 'casan', 'sakernlesi', 'arten', 'suenan', 'seljan', 'trian'];
let passed = 0, failed = 0;
console.log('── The translator reads ordinary English whole ──');
for (const id of LANGS) {
    const st = stateInWorld(id, 1765);
    const lost = [];
    for (const s of SENTENCES) {
        let r;
        try { r = translate(st, s); } catch (e) { lost.push(`${s} (${e.message})`); continue; }
        for (const m of r.missing || []) lost.push(`${m} in "${s}"`);
        for (const sen of r.sentences) for (const w of sen.words || []) if (w.missing) lost.push(`${w.gloss} in "${s}"`);
    }
    if (lost.length) { failed++; console.log(`  FAIL ${id}: ${lost.slice(0, 5).join('; ')}`); } else passed++;
}
// ── The longer texts and the English the full-size translator reads (31 Oct 2026) ──
console.log('── Longer texts, and everyday English, arrive whole ──');
{
    const { TEXTS, fillText } = await import('../js/engine/text/texts.js');
    const { analyseEnglish } = await import('../js/engine/text/translate.js');
    const EVERYDAY = ['Long ago a poor man lived near the forest.', 'One day he went into the forest.', 'There is a house in the forest.', 'Three days ago the king died.',
        'The man let the bird go.', 'Work together, and the land will be rich.', 'My dear mother, I am well.', 'They work in the fields every day.',
        'She sings well, and he walked quickly.', 'The leaders gathered in the golden hall.', 'Everyone was afraid, but nobody left.', 'Maybe the government will help the community.',
        'The older brother is bigger than the youngest sister.', 'Every family will have land and water.', 'You could help me with this problem.'];
    for (const id of ['ukhdari', 'standard-dahen', 'arten']) {
        const st = stateInWorld(id, 1765);
        const lost = [];
        const texts = TEXTS.flatMap((t) => { const f = fillText(t, { country: 'Ukhdari', city: 'Borshavi' }); return [f.title, ...f.paragraphs]; });
        for (const s of [...texts, ...EVERYDAY]) {
            let r;
            try { r = translate(st, s); } catch (e) { lost.push(`${s} (${e.message})`); continue; }
            for (const m of r.missing || []) lost.push(`${m} in "${s}"`);
        }
        if (lost.length) { failed++; console.log(`  FAIL ${id}: ${lost.slice(0, 6).join('; ')}`); } else passed++;
    }
    // the analyser's readings that went wrong before (31 Oct 2026)
    const clauses = (s) => analyseEnglish(s).sentences[0].clauses;
    const check = (name, cond) => { if (cond) passed++; else { failed++; console.log(`  FAIL ${name}`); } };
    check('"land and water" is two things, not "water" a command', clauses('Every family will have land and water.').length === 1 && clauses('Every family will have land and water.')[0].object?.and?.head === 'water');
    check('"salt and oil" stays two things', clauses('She bought salt and oil at the market.').length === 1);
    check('"I eat meat and drink water" is two verbs', clauses('I eat meat and drink water.').length === 2);
    check('"will have land" keeps "have" in the future', clauses('Every family will have land and water.')[0].verb === 'have' && clauses('Every family will have land and water.')[0].tense === 'FUT');
    check('"could" is "can" in the past', clauses('You could help me.')[0].modal === 'can' && clauses('You could help me.')[0].tense === 'PST');
    check('"three days ago" is before three days', clauses('Three days ago the king died.')[0].obliques.some((o) => o.prep === 'before'));
    check('"let the bird go" has its second verb', clauses('The man let the bird go.')[0].complement === 'go');
}

console.log(`${passed} passed, ${failed} ${failed === 1 ? 'FAILED' : 'failed'}.`);
process.exit(failed ? 1 : 0);
