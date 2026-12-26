/**
 * The English corpus of the translate/readback parity export (export-translate.mjs), the same on every run:
 *   - the sentence lists of scripts/test-translate.js (SENTENCES, EVERYDAY, GRAMMAR, WAVE, TURNS; read out of its source, as
 *     importing it runs its tests), its longer texts (texts.js TEXTS filled) and the phrasebook's phrases;
 *   - scripts/translator-compare.mjs's OWN list (read out of its source);
 *   - sentences and whole paragraphs of prose from DJ's wiki copy (Documents/miraheze-local/Andah-Wiki/Articles), a
 *     fixed sample, the markup taken off as a reader sees it (links to their text, bold and italics to plain);
 *   - generated sentences (rng.js derive streams) over the concept list: subjects, tenses, objects, relative clauses,
 *     questions, negation, numbers, dates and names.
 * `corpus()` -> { sentences: [...], words: [...] } (words: for englishPast/englishPlural/englishWord/shortGloss).
 */
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { fileURLToPath } from 'node:url';
import { derive } from '../../js/engine/rng.js';
import { conceptList } from '../../js/engine/lexicon/swadesh.js';
import { englishPast, englishPlural } from '../../js/engine/text/translate.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const WIKI = path.join(os.homedir(), 'Documents/miraheze-local/Andah-Wiki/Articles');

function testSentences() {
    const src = fs.readFileSync(path.join(root, 'scripts/test-translate.js'), 'utf8');
    const out = [];
    for (const m of src.matchAll(/^\s*const (SENTENCES|EVERYDAY|GRAMMAR|WAVE|TURNS) = (\[[\s\S]*?\]);/gm)) out.push(...new Function('return ' + m[2])());
    return out;
}
function ownList() {
    const src = fs.readFileSync(path.join(root, 'scripts/translator-compare.mjs'), 'utf8');
    const m = /^const OWN = (\[[\s\S]*?\n\]);/m.exec(src);
    return m ? new Function('return ' + m[1])() : [];
}
async function textsAndPhrases() {
    const { TEXTS, fillText } = await import('../../js/engine/text/texts.js');
    const { PHRASEBOOK } = await import('../../js/engine/text/phrasebook.js');
    const texts = TEXTS.flatMap((t) => { const f = fillText(t, { country: 'Ukhdari', city: 'Borshavi' }); return [f.title, ...f.paragraphs]; });
    const phrases = PHRASEBOOK.flatMap((sec) => sec.phrases.map((p) => p.replace('{country}', 'Ukhdari').replace('{city}', 'Borshavi')));
    return [...texts, ...phrases];
}

/** A wiki line as a reader sees it. */
function unmark(line) {
    return line.replace(/<ref[^>]*\/>/g, '').replace(/<ref[^>]*>[\s\S]*?<\/ref>/g, '').replace(/<[^>]+>/g, '')
        .replace(/\[\[([^\]|]+)\|([^\]]+)\]\]/g, '$2').replace(/\[\[([^\]]+)\]\]/g, (m, a) => a.replace(/#.*$/, ''))
        .replace(/\*\*([^*]+)\*\*/g, '$1').replace(/\*([^*]+)\*/g, '$1').replace(/\{\{[^}]*\}\}/g, '').replace(/\s+/g, ' ').trim();
}
function wikiProse() {
    if (!fs.existsSync(WIKI)) return { sentences: [], paragraphs: [], files: 0 };
    const files = fs.readdirSync(WIKI).filter((f) => f.endsWith('.md')).sort();
    const sentences = [], paragraphs = [];
    files.forEach((f, fi) => {
        const lines = fs.readFileSync(path.join(WIKI, f), 'utf8').replace(/^---[\s\S]*?\n---\n/, '').split(/\r?\n/);
        const prose = lines.filter((l) => /^[A-Z"'(]/.test(l.trim()) && !/^\s*(\||#|-|\*|>|\{|!|<)/.test(l) && l.trim().length > 40).map(unmark).filter((l) => l.length > 40);
        prose.forEach((p, pi) => {
            if ((fi * 7 + pi) % 23 === 0 && p.length < 900) paragraphs.push(p);
            const ss = p.split(/(?<=[.!?])\s+(?=[A-Z"'])/);
            ss.forEach((s, si) => { if (s.length >= 15 && s.length <= 320 && (fi * 13 + pi * 5 + si) % 9 === 0) sentences.push(s); });
        });
    });
    return { sentences, paragraphs, files: files.length };
}

/** Sentences built from templates over the concept list, on fixed streams. */
function generated(n) {
    const concepts = conceptList(5000);
    const plainOf = (pos) => [...new Set(concepts.filter((c) => c.pos === pos && /^[a-z]+$/.test(c.gloss)).map((c) => c.gloss))];
    const nouns = plainOf('n'), verbs = plainOf('v'), adjs = plainOf('adj');
    const names = ['Halric', 'Borshavi', 'Emara', 'Lycroa', 'Siana', 'Ukhdari', 'Areoix Lie', 'Port Kahina', 'Estijan', 'Tomas Brody'];
    const months = ['January', 'March', 'May', 'June', 'October', 'December'];
    const out = [];
    const third = (v) => (v === 'have' ? 'has' : v === 'be' ? 'is' : /(s|x|z|ch|sh|o)$/.test(v) ? `${v}es` : /[^aeiou]y$/.test(v) ? `${v.slice(0, -1)}ies` : `${v}s`);
    const ing = (v) => (/[^aeiou]e$/.test(v) ? `${v.slice(0, -1)}ing` : `${v}ing`);
    for (let i = 0; i < n; i++) {
        const r = derive('translate-parity', 'generated', String(i));
        const np = (cap) => {
            const k = r.int(0, 6);
            const noun = r.pick(nouns), adj = r.pick(adjs);
            const s = k === 0 ? r.pick(['he', 'she', 'they', 'we', 'I', 'you', 'it'])
                : k === 1 ? r.pick(names)
                    : k === 2 ? `the ${adj} ${noun}` : k === 3 ? `${r.pick(['two', 'three', 'forty', 'many', 'some', 'all the', '1765', '12'])} ${englishPlural(noun)}`
                        : k === 4 ? `my ${noun}` : k === 5 ? `the ${noun} of the ${r.pick(nouns)}` : `a ${noun}`;
            return cap ? s.charAt(0).toUpperCase() + s.slice(1) : s;
        };
        const objOf = (s) => (s === 'he' ? 'him' : s === 'she' ? 'her' : s === 'they' ? 'them' : s === 'we' ? 'us' : s === 'I' ? 'me' : s);
        const subj = np(true), v = r.pick(verbs), obj = objOf(np(false));
        const sg = !/^(They|We|I|You|Two|Three|Forty|Many|Some|All|1765|12)/.test(subj);
        const tense = r.int(0, 6);
        const vp = tense === 0 ? (sg ? third(v) : v) : tense === 1 ? englishPast(v) : tense === 2 ? `will ${v}` : tense === 3 ? `${sg ? 'is' : 'are'} ${ing(v)}`
            : tense === 4 ? `${sg ? 'has' : 'have'} ${englishPast(v)}` : tense === 5 ? `did not ${v}` : `can ${v}`;
        const pp = r.bool(0.4) ? ` ${r.pick(['in', 'on', 'from', 'with', 'to', 'near', 'after', 'before'])} ${r.pick(['the', 'a', 'his', 'their'])} ${r.pick(nouns)}` : '';
        const when = r.bool(0.15) ? ` in ${r.pick(months)} ${r.int(1600, 1776)}` : r.bool(0.1) ? ` on ${r.int(1, 28)} ${r.pick(months)}` : '';
        const shape = r.int(0, 9);
        let s;
        if (shape === 0) s = `${r.pick(['Did', 'Does', 'Will'])} ${np(false)} ${v} ${obj}${pp}?`;
        else if (shape === 1) s = `${r.pick(['Who', 'What', 'Where', 'Why', 'When', 'How'])} ${r.pick(['did', 'will', 'can'])} ${np(false)} ${v}?`;
        else if (shape === 2) s = `${subj}, who ${englishPast(r.pick(verbs))} ${objOf(np(false))}, ${vp} ${obj}${pp}.`;
        else if (shape === 3) s = `${subj} ${vp} the ${r.pick(nouns)} that ${np(false)} ${englishPast(r.pick(verbs))}${when}.`;
        else if (shape === 4) s = `${v.charAt(0).toUpperCase()}${v.slice(1)} ${obj}${pp}!`;
        else if (shape === 5) s = `${subj} ${vp} ${obj}, but ${np(false)} ${englishPast(r.pick(verbs))}${pp}.`;
        else if (shape === 6) s = `${r.pick(['I think', 'He said that', 'They know that', 'She hoped that'])} ${np(false)} ${vp} ${obj}.`;
        else if (shape === 7) s = `There ${r.pick(['is', 'was', 'were', 'are'])} ${r.pick(['no', 'a', 'many', 'three'])} ${r.pick(nouns)}${pp}.`;
        else if (shape === 8) s = `${subj} ${sg ? 'is' : 'are'} ${r.pick(['very ', 'not ', '', 'more '])}${r.pick(adjs)}${r.bool(0.3) ? ` than ${np(false)}` : ''}.`;
        else s = `${subj} ${vp} ${obj}${pp}${when}.`;
        out.push(s);
    }
    return out;
}

let CACHE = null;
export async function corpus() {
    if (CACHE) return CACHE;
    const wiki = wikiProse();
    const seen = new Set();
    const add = (list) => list.filter((s) => typeof s === 'string' && s.trim() && (seen.has(s) ? false : seen.add(s)));
    const sources = {
        test: add(testSentences()), own: add(ownList()), textsAndPhrases: add(await textsAndPhrases()),
        wikiSentences: add(wiki.sentences), wikiParagraphs: add(wiki.paragraphs), generated: add(generated(500)),
        // odd input: nothing, punctuation, nonsense, capitals, foreign letters, the prototype's words
        odd: add(['', '.', '?!', 'Zzyzx blorf quang.', 'ÉCOLE NORMALE!', 'Ça va?', 'Dürer painted.', '1765', '3–2', 'The constructor built a toString.', 'hello hello hello',
            'The the the.', 'A, B, and C.', '   spaced   out   words   ', 'It\u2019s the king\u2019s horse.', 'Don\u2019t go.']),
    };
    const sentences = Object.values(sources).flat();
    const words = new Set();
    for (const s of sentences) for (const w of s.match(/[A-Za-z\u00C0-\u024F'-]+/g) || []) words.add(w), words.add(w.toLowerCase());
    for (const c of conceptList(5000)) words.add(c.gloss);
    for (const w of ['xyzzy', 'blorf', 'Arten', 'quickly', 'leader', 'rebuilt', 'colour', 'color', 'favorite', 'oxen', 'sheep', 'constructor', 'valueOf', '__proto__', 'hasOwnProperty']) words.add(w);
    CACHE = { sentences, words: [...words], sizes: Object.fromEntries(Object.entries(sources).map(([k, v]) => [k, v.length])), wikiFiles: wiki.files };
    return CACHE;
}
