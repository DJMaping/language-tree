/**
 * Sign-language tests (DJ, 19 Dec 2026), on what the build writes: the lineage (unrelated languages share no
 * coinage, daughters about three signs in five), fingerspelling from each
 * script type, the village language, determinism, and the view's registration.
 *
 * The inventories, Battison's constraints and Frishberg's erosion are tested in
 * engine/tests/sign.rs (cargo test).
 *
 *   node scripts/test-signs.js
 */

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { signSvg, SIGN } from '../js/rust.js';

const { NATIONS, SPEC } = SIGN;
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const dir = path.join(root, 'data/sim/signs');
let passed = 0, failed = 0;
function ok(name, cond, detail = '') {
    if (cond) { passed += 1; return; }
    failed += 1;
    console.log(`  FAIL ${name}${detail ? `: ${detail}` : ''}`);
}
const J = (f) => JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'));
const hashDir = () => crypto.createHash('sha1').update(fs.readdirSync(dir).sort().map((f) => fs.readFileSync(path.join(dir, f), 'utf8')).join('\u0000')).digest('hex');

// ── the built languages ────────────────────────────────────────────────────
ok('data/sim/signs exists (npm run signs)', fs.existsSync(path.join(dir, 'index.json')));
const before1 = hashDir();
execFileSync(process.execPath, [path.join(root, 'scripts/build-signs.js')], { cwd: root, stdio: 'ignore' });
ok('the build is deterministic', hashDir() === before1);

const index = J('index.json'), C = J('comparison.json'), T = J('lineage.json');
const L = Object.fromEntries(index.languages.map((l) => [l.id, J(`${l.id}.json`)]));
ok('seven sign languages: the standard, five national, one village', index.languages.length === 7 && index.languages.filter((l) => l.kind === 'standard').length === 1 && index.languages.filter((l) => l.kind === 'national').length === 5 && index.languages.filter((l) => l.kind === 'village').length === 1);
ok('Estijan Sign is among them (DJ)', !!L['estijan-sl']);
ok('forty meanings in each, with notation and a description', Object.values(L).every((l) => Object.keys(l.lexicon).length === 40 && Object.values(l.lexicon).every((s) => s.ham && s.stokoe && s.description && s.motive && typeof s.iconicity === 'number')));
ok('no sign breaks Battison\u2019s conditions', Object.values(L).every((l) => l.stats.battisonFaults === 0), JSON.stringify(Object.values(L).map((l) => l.stats.battisonFaults)));
ok('every sign draws', Object.values(L).every((l) => Object.values(l.lexicon).every((s) => signSvg(s.form).includes('<svg'))));
ok('sources are cited in every file', Object.values(L).every((l) => l._sources?.length > 10) && C._sources?.length > 10);

// lineage and cognacy
const cog = C.cognate;
ok('Emaran and Estijan Sign are daughters of one line: 35-70% cognate (Woodward 1978: ASL and LSF about 61%)', cog['emaran-sl']['estijan-sl'] >= 0.35 && cog['emaran-sl']['estijan-sl'] <= 0.7, cog['emaran-sl']['estijan-sl']);
ok('Arten Sign descends from Emaran Sign though the spoken Arten does not', cog['emaran-sl']['arten-sl'] >= 0.3);
const sharedOnlyByLoan = (a, b) => Object.keys(L[a].lexicon).every((k) => L[a].lexicon[k].cog !== L[b].lexicon[k].cog || L[a].lexicon[k].origin === 'borrowed' || L[b].lexicon[k].origin === 'borrowed' || L['lastnu-sl'].lexicon[k].cog === L[a].lexicon[k].cog);
ok('Dahen Sign shares no coinage with the Emaran line but through Lastnu Sign', ['emaran-sl', 'estijan-sl', 'arten-sl'].every((b) => cog['dahen-sl'][b] <= 0.15 && sharedOnlyByLoan('dahen-sl', b)), JSON.stringify(['emaran-sl', 'estijan-sl', 'arten-sl'].map((b) => cog['dahen-sl'][b])));
ok('the village language shares no coinage with any other', Object.keys(cog['lurvani-sign']).filter((k) => k !== 'lurvani-sign').every((k) => cog['lurvani-sign'][k] === 0));
ok('Lastnu Sign draws from every national language', ['emaran-sl', 'estijan-sl', 'dahen-sl', 'arten-sl', 'pelugrotoan-sl'].every((k) => cog['lastnu-sl'][k] > 0.05));
const lastnuMean = L['lastnu-sl'].stats.iconicity;
const srcMean = ['emaran-sl', 'estijan-sl', 'dahen-sl', 'arten-sl', 'pelugrotoan-sl'].reduce((a, k) => a + L[k].stats.iconicity, 0) / 5;
ok('Lastnu Sign, picking the transparent sign, is more iconic than its sources', lastnuMean >= srcMean, `${lastnuMean} vs ${srcMean.toFixed(3)}`);
ok('Lastnu signs record which language they came from', Object.values(L['lastnu-sl'].lexicon).filter((s) => s.from).length >= 30);
const ages = C.byAge.filter((b) => b.n >= 10);
ok('older signs are less iconic (Frishberg 1975)', ages.length >= 3 && ages[0].iconicity > ages[ages.length - 1].iconicity, JSON.stringify(ages.map((a) => a.iconicity)));
ok('the cognate matrix is symmetric', C.ids.every((a) => C.ids.every((b) => cog[a][b] === cog[b][a])));

// fingerspelling by script
const fs_ = (id) => L[id].fingerspelling;
ok('Emaran: an alphabet, a manual letter per sign', fs_('emaran-sl').type === 'alphabet' && fs_('emaran-sl').letters.length === 24);
ok('Lastnu Sign spells the Emaran script (Lastnu is written in it)', fs_('lastnu-sl').type === 'alphabet' && fs_('lastnu-sl').letters.length === 24);
ok('Estijan: an abjad, consonants only', fs_('estijan-sl').type === 'abjad' && fs_('estijan-sl').letters.every((l) => l.kind === 'C') && fs_('estijan-sl').letters.length === 18);
ok('Arten: the uniliteral consonant signs', fs_('arten-sl').type === 'hieroglyphic' && fs_('arten-sl').letters.length >= 10);
ok('Dahen: no letters, characters are traced', fs_('dahen-sl').type === 'logographic' && fs_('dahen-sl').tracing === true);
ok('Pelugrotoan: an abugida with vowel modifiers', fs_('pelugrotoan-sl').type === 'abugida' && fs_('pelugrotoan-sl').vowelMods?.length > 0);
ok('no two letters of one alphabet share a hand shape and orientation', Object.values(L).every((l) => { if (!l.fingerspelling) return true; const seen = new Set(l.fingerspelling.letters.map((x) => `${x.form.hs}|${x.form.pr}|${x.form.fg}|${x.form.loc}|${x.form.con}|${x.form.mov}|${x.form.ndhs}`)); return seen.size === l.fingerspelling.letters.length; }));
ok('the village language has no manual alphabet', L['lurvani-sign'].fingerspelling === null);
ok('hands: one-handed lineage and two-handed independents', fs_('emaran-sl').handed === 'one' && fs_('estijan-sl').handed === 'one' && fs_('dahen-sl').handed === 'one' /* logographic traces with one hand */ && fs_('pelugrotoan-sl').handed === 'two');

// the village language
const V = L['lurvani-sign'];
ok('village: handshapes only from its small inventory, with free variants', Object.values(V.lexicon).every((s) => V.village.inventory.includes(s.form.hs)) && Object.values(V.lexicon).some((s) => s.variants?.length));
ok('village: no mouthing, no spatial agreement, SOV', V.stats.mouthed === 0 && V.grammar.agreement === 'none' && V.grammar.order === 'SOV');
ok('village: more iconic than the older national languages', V.stats.iconicity > L['emaran-sl'].stats.iconicity);
ok('village: hereditary deafness flagged for approval', V.village.deafShare > 0.01 && V.events.some((e) => /proposed/.test(e.text)));

// not derived from speech: signs do not track spoken forms
ok('mouthings come from the spoken word and are partial', Object.values(L['emaran-sl'].lexicon).filter((s) => s.form.nm.mouthing).length > 5 && Object.values(L['emaran-sl'].lexicon).filter((s) => s.form.nm.mouthing).length < 30);
ok('initialised signs only where the script is an alphabet-like one with letters', L['dahen-sl'].stats.initialised === 0 && L['emaran-sl'].stats.initialised > 0);

// lineage file: every date a proposal
ok('every lineage node and edge is marked proposed', T.nodes.every((n) => n.proposed) && T.edges.every((e) => e.proposed) && T.proposed === true);
ok('dates follow Earth minus 250 (Hartford 1567, school at Rivostan 1510)', SPEC['emaran-sl'].schools[0].year === 1510 && SPEC['estijan-sl'].origin.year === 1567 && SPEC['lastnu-sl'].schools[1].year === 1725);
ok('every national language names its capital and a script', NATIONS.filter((n) => n.kind === 'national').every((n) => L[n.id].capital && L[n.id].fingerspelling));

// repo rules
const srcDir = path.join(root, 'engine/src/sign');
const src = fs.readdirSync(srcDir).filter((f) => f.endsWith('.rs')).map((f) => fs.readFileSync(path.join(srcDir, f), 'utf8')).join('\n');
ok('no unseeded draws in the sign engine', !/thread_rng|rand::random/.test(src));
ok('the view is registered with an about line', /id: 'signs'.*about: '/.test(fs.readFileSync(path.join(root, 'js/views.js'), 'utf8')));
ok('no colours hard-coded in the diagrams', !/#[0-9a-f]{6}\b/i.test(fs.readFileSync(path.join(srcDir, 'draw.rs'), 'utf8').replace(/var\(--[a-z-]+, #[0-9a-f]{6}\)/gi, '')));

console.log(`${passed} passed, ${failed} failed`);
process.exit(failed ? 1 : 0);
