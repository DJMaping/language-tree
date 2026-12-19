/**
 * Runs a fixed corpus of English through the JavaScript translator (js/engine/text/translate.js) and its Rust port
 * (translator/, binary andah-translate) in several languages, and reports how often the two agree exactly.
 *
 *   node --max-old-space-size=8192 scripts/translator-compare.mjs [--langs a,b,c] [--first 8] [--analysis rust|js] [--extra sentences.json]
 *
 * Steps: the corpus (the sentences of scripts/test-translate.js, and a larger list written here) is written to
 * data/sim/translator/corpus.json; the language-independent analysis is dumped from JS (and from Rust, with
 * --analysis-check); each language is built ONCE in a child process (scripts/translator-export.mjs), which writes
 * the tables Rust reads and the JS reference output; Rust translates the same corpus; the spelling, the IPA, the
 * gloss and the missing words of every sentence are compared; the Rust derive() is checked bit for bit against streams the exporter drew.
 * (--analysis js is a debugging aid only: it skips Rust's analysis, so the derived-word table stays empty and a few coined words show as <word>.) A sentence on which both sides throw counts as agreeing.
 * One language is built at a time (a build is memory-heavy).
 */
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const OUT = path.join(root, 'data/sim/translator');
const BIN = path.join(root, 'translator/target/release/andah-translate' + (process.platform === 'win32' ? '.exe' : ''));
const arg = (n, d = null) => { const k = process.argv.indexOf(n); return k >= 0 ? process.argv[k + 1] : d; };
const flag = (n) => process.argv.includes(n);

/** Six languages of six families (proto roots in brackets). */
const DEFAULT_LANGS = ['arten', 'casan', 'standard-dahen', 'verstian', 'alqiran', 'ocunese'];

/** The sentence lists of scripts/test-translate.js (they are not exported: read them out of its source). */
function testSentences() {
    const src = fs.readFileSync(path.join(root, 'scripts/test-translate.js'), 'utf8');
    const out = [];
    for (const m of src.matchAll(/^\s*const (SENTENCES|EVERYDAY|GRAMMAR|WAVE) = (\[[\s\S]*?\]);/gm)) out.push(...new Function('return ' + m[2])());
    return out;
}

/** Varied English of the kinds the translator reads: questions, commands, relatives, numbers, tenses, negation, names, wiki prose. */
const OWN = [
    // questions
    'Where is the king?', 'Who saw the bird?', 'What do you want?', 'Why did the soldiers leave the city?', 'How many children do you have?', 'When will they come?',
    'Is the river cold?', 'Do you know the old woman?', 'Did the merchant sell the horse?', 'Whose house is on the hill?', 'Which man is your brother?',
    'Can you help me?', 'Will the ship arrive tomorrow?', 'Are they afraid of the dark?', 'How old is your mother?', 'Where did the child go?',
    'What is the name of this town?', 'Who gave the bread to the poor man?', 'Have you seen my father?', 'Why is the water so cold?',
    // commands
    'Come here.', 'Go to the river.', 'Eat the bread.', 'Do not touch the fire.', 'Give me the water.', 'Tell the king the truth.', 'Bring your brother to the house.',
    'Sit by the fire and listen.', 'Do not be afraid.', 'Let us go to the market.', 'Open the door!', 'Wash your hands before you eat.', 'Look at the stars.',
    'Please help the old man.', 'Never lie to your mother.', 'Take the horse to the river.',
    // statements, tenses
    'The man sleeps.', 'The man slept.', 'The man will sleep.', 'The man is sleeping.', 'The man has slept.', 'The women sing in the field.', 'The women sang in the field.',
    'The women will sing in the field.', 'I eat bread every day.', 'I ate bread yesterday.', 'I will eat bread tomorrow.', 'She walks to the market.', 'She walked to the market.',
    'He builds a house for his son.', 'He built a house for his son.', 'They carry the stones to the river.', 'We saw the mountain from the boat.', 'You are a good friend.',
    'The dog is big.', 'The dogs are big.', 'The sun is hot in summer.', 'The children play in the snow.', 'My brother lives near the sea.', 'The queen loves her people.',
    'A bird sits on the tree.', 'The river flows to the sea.', 'The mother holds the baby.', 'The fire burns the wood.', 'The wind broke the old tree.',
    'The farmer plants wheat in spring.', 'The merchant sells salt and oil.', 'The priest prays to the gods.', 'The soldiers fight for the king.', 'The teacher teaches the boys.',
    'The girl found a small stone.', 'The hunter killed a deer in the forest.', 'The boy gave his sister a gift.', 'She showed him the way.', 'He told us a story.',
    // negation
    'The man does not sleep.', 'I did not see the bird.', 'They will not come.', 'She is not my sister.', 'We do not know the way.', 'The king never lies.', 'Nobody saw the thief.',
    'There is no water in the well.', 'The horse did not drink.', 'You cannot enter the temple.',
    // relatives
    'The man who sold the horse died.', 'The book that I read was old.', 'The woman whose son died wept.', 'I saw the man who stole the horse.', 'The city where he lived is far.',
    'The house that my father built is old.', 'The king, who was old, gave the land to his son.', 'The children who play in the snow are happy.', 'This is the river that we crossed.',
    'The boy whom everyone called a fool left the village.',
    // numbers and quantities
    'I have three horses.', 'Ten men came to the village.', 'There are twelve months in a year.', 'She is twenty years old.', 'The city has more than 5,000 people.',
    'He bought forty sheep.', 'Many birds fly south in winter.', 'Some people do not like the cold.', 'All the children are asleep.', 'Each man has a name.',
    'The first king ruled for thirty years.', 'It happened in 1765.', 'The war ended in 1740.', 'Two hundred soldiers crossed the river.', 'He gave me half the bread.',
    'The tournament was held every four years.', 'The team scored 3 goals.', 'The match ended 2-1.', 'In the 15th century the city grew.', 'A population of about 3,000 lived there.',
    // adjectives, comparison
    'The old man is wiser than the young man.', 'This river is longer than that river.', 'The tallest tree is in the forest.', 'She has a very beautiful voice.',
    'The cold winter was long and dark.', 'A big white horse stood by the gate.', 'The red sun sets behind the hills.', 'He is the best hunter in the village.',
    // names
    'Halric lives in Borshavi.', 'The king of Emara died in the spring.', 'Verusa and Lycroa fought a long war.', 'Areoix Lie wrote the book.', 'The Lurimah Field is in the north.',
    'Arten borders Emara to the south.', 'The capital of Ukhdari is Borshavi.', 'Port Kahina is a city on the coast.', 'She was born in Siana in 1730.',
    // prepositions, places, time
    'The bird flew over the house.', 'The boat is under the bridge.', 'We walked through the forest to the lake.', 'He stayed with his uncle for a month.', 'They came from the north.',
    'After the war the city was rebuilt.', 'Before the sun rose, the men left.', 'She waited until night.', 'He lives far from the sea.', 'The dog is behind the door.',
    // conjunctions and clauses
    'The man was tired, but he walked on.', 'If the rain comes, the fields will be green.', 'He left because the water was cold.', 'When the king died, his son ruled.',
    'She sang while he worked.', 'I think the war is over.', 'He said that the king was dead.', 'They know where the treasure is.', 'She wants to go home.', 'We went to the river to wash.',
    'I can see the mountain.', 'He asked me to help him.', 'The old woman told the child that the wolf was gone.',
    // wiki-style prose
    'Atirha is a country in the east of the continent.', 'The country is bordered by Emara to the north and Lycroa to the south.', 'The capital and largest city is Borshavi.',
    'The population was estimated at 11 million in 1765.', 'The language is spoken by most of the people in the north.', 'The tournament was hosted by Lycroa in 1760.',
    'It is the largest city in the country, with a population of over 2 million.', 'The river is known as the Demeeri.', 'The kingdom was founded in the 12th century.',
    'Its economy depends on farming and trade.', 'The government built roads, schools and hospitals.', 'The team won the cup for the first time.',
    // greetings, addressing
    'Hello, my friend.', 'Thank you.', 'Goodbye, mother.', 'Yes, I know.', 'Children, eat!', 'My lord, the ships have come.', 'Good morning, father.',
    // evidentials, hedges, misc
    'Reportedly the king is dead.', 'The road is apparently closed.', 'It seems that the river is high.', 'Maybe the rain will stop.', 'Perhaps he is at home.',
    'There was a house in the forest.', 'There are many fish in the lake.', 'It is cold.', 'It rained all night.', 'The days grow short in autumn.',
    'My heart is heavy.', 'Your hands are cold.', 'Her eyes are green.', 'The moon rises late.', 'The stars are bright tonight.', 'Fire and water cannot live together.',
    'The boy and the girl ran home.', 'Bread or fish, I do not care.', 'He ate and drank and slept.', 'The world is old, and the people are young.',
];

function buildCorpus() {
    const seen = new Set();
    const extra = arg('--extra') ? JSON.parse(fs.readFileSync(arg('--extra'), 'utf8')) : [];
    const all = [...testSentences(), ...OWN, ...extra].filter((s) => (seen.has(s) ? false : seen.add(s)));
    return all;
}

function run(cmd, args, opts = {}) {
    const r = spawnSync(cmd, args, { cwd: root, encoding: 'utf8', maxBuffer: 1 << 30, ...opts });
    if (r.status !== 0) throw new Error(`${cmd} ${args.join(' ')} failed (${r.status}): ${(r.stderr || '').slice(-600)}`);
    return r;
}
const node = (args) => run(process.execPath, ['--max-old-space-size=8192', ...args]);

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

function compareOne(js, rs) {
    if (js.error && rs.error) return null;
    if (js.error || rs.error) return { field: 'error', js: js.error ?? '(ok)', rust: rs.error ?? '(ok)' };
    for (const f of ['spelling', 'ipa', 'gloss', 'missing']) if (!same(js[f], rs[f])) return { field: f, js: js[f], rust: rs[f] };
    return null;
}

fs.mkdirSync(OUT, { recursive: true });
const corpus = buildCorpus();
const corpusFile = path.join(OUT, 'corpus.json');
fs.writeFileSync(corpusFile, JSON.stringify(corpus));
console.log(`corpus: ${corpus.length} sentences`);
if (!fs.existsSync(BIN)) { console.error(`build the Rust binary first: (cd translator && cargo build --release)`); process.exit(1); }

const engFile = path.join(OUT, 'english.json');
node(['scripts/translator-export.mjs', '--english']);
const analysisFile = path.join(OUT, 'analysis-js.json');
node(['scripts/translator-export.mjs', '--analysis', '--corpus', corpusFile, '--analysis-out', analysisFile]);
const jsAnalysisMs = JSON.parse(fs.readFileSync(analysisFile, 'utf8')).ms;

const mode = arg('--analysis', 'rust');
const langs = (arg('--langs') || DEFAULT_LANGS.join(',')).split(',');
const showFirst = +(arg('--first') || 8);
const rows = [];
let analysisReport = null;

// the analysis, JS against Rust (language independent)
if (mode === 'rust') {
    const r = run(BIN, ['--english', engFile, '--corpus', corpusFile, '--dump-analysis', path.join(OUT, 'analysis-rust.json')]);
    const js = JSON.parse(fs.readFileSync(analysisFile, 'utf8'));
    const rs = JSON.parse(fs.readFileSync(path.join(OUT, 'analysis-rust.json'), 'utf8'));
    let ok = 0; const bad = [];
    corpus.forEach((s, k) => {
        const DROP = new Set(['verbForm', 'finite', 'isWh']);
        const canon = (v) => {
            if (Array.isArray(v)) return v.map(canon);
            if (v && typeof v === 'object') {
                const o = {};
                for (const key of Object.keys(v).sort()) {
                    if (DROP.has(key)) continue;
                    let x = v[key];
                    if (key === 'whNP') x = x ? true : null;
                    x = canon(x);
                    if (x === null || x === false || x === '' || x === undefined || (Array.isArray(x) && x.length === 0)) continue;
                    o[key] = x;
                }
                return o;
            }
            return v;
        };
        const norm = (o) => JSON.stringify(canon(o));
        const a = norm(js.out[k]);
        const b = norm(rs.out[k]);
        if (a === b || (js.out[k].error && rs.out[k].error)) ok++; else bad.push({ s, js: a.slice(0, 400), rust: (b || '').slice(0, 400) });
    });
    analysisReport = { ok, total: corpus.length, jsMs: jsAnalysisMs, rustMs: rs.ms, bad };
}

for (const id of langs) {
    const jsOut = path.join(OUT, `js-${id}.json`);
    try {
        node(['scripts/translator-export.mjs', id, '--js-out', jsOut, '--corpus', corpusFile]);
    } catch (e) { console.error(`${id}: ${e.message}`); rows.push({ id, error: e.message }); continue; }
    const jsRes = JSON.parse(fs.readFileSync(jsOut, 'utf8'));
    const args = ['--english', engFile, '--lang', path.join(OUT, `${id}.json`), '--corpus', corpusFile];
    if (mode === 'js') args.push('--analysis-json', analysisFile);
    // the generator: every stream the exporter drew must come out bit-identical from the Rust derive()
    const rngRun = spawnSync(BIN, ['--english', engFile, '--check-rng', path.join(OUT, `${id}.json`)], { encoding: 'utf8' });
    const rngOk = rngRun.status === 0;
    const t0 = Date.now();
    const r = run(BIN, args);
    const wall = Date.now() - t0;
    const rsRes = JSON.parse(r.stdout);
    let ok = 0; const bad = [];
    corpus.forEach((s, k) => {
        const d = compareOne(jsRes.out[k], rsRes.out[k]);
        if (!d) ok++; else bad.push({ s, ...d });
    });
    rows.push({ id, ok, total: corpus.length, rngOk, bad, jsMs: jsRes.perSentenceMs, rustMs: rsRes.perSentenceMs, wall });
    fs.writeFileSync(path.join(OUT, `mismatch-${id}.json`), JSON.stringify(bad, null, 1));
    console.log(`${id}: ${ok}/${corpus.length} exact (${((100 * ok) / corpus.length).toFixed(1)}%)  rng ${rngOk ? 'bit-exact' : 'MISMATCH ' + (rngRun.stdout || rngRun.stderr)}  JS ${jsRes.perSentenceMs.toFixed(2)} ms/sentence, Rust ${rsRes.perSentenceMs.toFixed(3)} ms/sentence`);
    for (const b of bad.slice(0, showFirst)) {
        console.log(`   [${b.field}] ${b.s}`);
        console.log(`      js:   ${JSON.stringify(b.js).slice(0, 220)}`);
        console.log(`      rust: ${JSON.stringify(b.rust).slice(0, 220)}`);
    }
}

if (analysisReport) {
    console.log(`\nanalysis (language independent): ${analysisReport.ok}/${analysisReport.total} identical; JS ${(analysisReport.jsMs / analysisReport.total).toFixed(3)} ms/sentence, Rust ${(analysisReport.rustMs / analysisReport.total).toFixed(3)} ms/sentence`);
    for (const b of analysisReport.bad.slice(0, showFirst)) { console.log(`   ${b.s}`); console.log(`      js:   ${b.js}`); console.log(`      rust: ${b.rust}`); }
    fs.writeFileSync(path.join(OUT, 'analysis-mismatch.json'), JSON.stringify(analysisReport.bad, null, 1));
}
const good = rows.filter((r) => !r.error);
console.log('\nlanguage            exact     rate   JS ms/sent  Rust ms/sent (analysis + render)  rng');
for (const r of rows) console.log(r.error ? `${r.id.padEnd(18)} ERROR` : `${r.id.padEnd(18)} ${String(r.ok).padStart(3)}/${r.total}  ${((100 * r.ok) / r.total).toFixed(1).padStart(5)}%  ${r.jsMs.toFixed(2).padStart(9)}  ${r.rustMs.toFixed(3).padStart(11)}   ${r.rngOk ? 'ok' : 'FAIL'}   (process wall ${r.wall} ms for ${r.total} sentences)`);
if (good.length) console.log(`mean exact-match rate: ${(good.reduce((a, r) => a + r.ok / r.total, 0) * 100 / good.length).toFixed(1)}%`);
