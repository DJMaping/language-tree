/**
 * Writes the Rust copies of the data tables of js/engine/sign/*.js, js/engine/lexicon/slang.js and
 * js/engine/text/proto-texts.js as JSON (engine/README.md), from the JS modules themselves, so the port reads the
 * JS's own values in the JS's own key order (HANDSHAPES' integer-like keys "1", "3", "4", "5", "8" come first, as
 * Object.keys gives them). Private tables are read out of the source. Rerun after editing a table:
 *   node scripts/engine-parity/gen-sign-data.mjs
 *     -> engine/src/sign/data.json, engine/src/lexicon/slang_data.json, engine/src/text/proto_texts_data.json
 */
import fs from 'node:fs';
import * as PARAMS from '../../js/engine/sign/params.js';
import * as CONCEPTS from '../../js/engine/sign/concepts.js';
import * as CHANGE from '../../js/engine/sign/change.js';
import * as GRAMMAR from '../../js/engine/sign/grammar.js';
import * as GEN from '../../js/engine/sign/generate.js';
import * as LANGS from '../../js/engine/sign/languages.js';
import * as SLANG from '../../js/engine/lexicon/slang.js';
import * as PROTO from '../../js/engine/text/proto-texts.js';

/** The value of `const NAME = <expr>;` in a source file (strings skipped while matching brackets). */
export function privateTable(file, name) {
    const src = fs.readFileSync(file, 'utf8');
    const at = src.indexOf(`const ${name} = `);
    if (at < 0) throw new Error(`${name} not in ${file}`);
    let i = at + `const ${name} = `.length;
    const start = i;
    let depth = 0;
    for (; i < src.length; i++) {
        const c = src[i];
        if (c === "'" || c === '"' || c === '`') { const q = c; i++; while (src[i] !== q) { if (src[i] === '\\') i++; i++; } continue; }
        if ('([{'.includes(c)) depth++;
        else if (')]}'.includes(c)) depth--;
        else if (c === ';' && depth === 0) break;
    }
    const v = new Function('dict', `return ${src.slice(start, i)};`)((o) => o);
    return v instanceof Set ? [...v] : v;
}

const sign = {
    HANDSHAPES: PARAMS.HANDSHAPES, UNMARKED: PARAMS.UNMARKED, FSTATE: privateTable('js/engine/sign/params.js', 'FSTATE'),
    LOCATIONS: PARAMS.LOCATIONS, CENTRALISE: PARAMS.CENTRALISE, MOVEMENTS: PARAMS.MOVEMENTS, CONTACTS: PARAMS.CONTACTS,
    DIRS: PARAMS.DIRS, SIZES: PARAMS.SIZES, BROWS: PARAMS.BROWS, HEADS: PARAMS.HEADS, MOUTHS: PARAMS.MOUTHS,
    MOTIVATION: CONCEPTS.MOTIVATION, CONCEPTS: CONCEPTS.CONCEPTS,
    GENERATION: CHANGE.GENERATION, DEFAULT_DIALS: CHANGE.DEFAULT_DIALS,
    ROUNDS: privateTable('js/engine/sign/fingerspell.js', 'ROUNDS'), VOWEL_MOD_DIRS: privateTable('js/engine/sign/fingerspell.js', 'VOWEL_MOD_DIRS'),
    OPTIONS: GRAMMAR.OPTIONS, CLASSES: privateTable('js/engine/sign/grammar.js', 'CLASSES'),
    SIGN_SOURCES: GEN.SIGN_SOURCES, LOC_FACE_OR_NEUTRAL: privateTable('js/engine/sign/generate.js', 'LOC_FACE_OR_NEUTRAL'),
    NATIONS: LANGS.NATIONS, SPEC: LANGS.SPEC,
    FINGER_LEN: privateTable('js/engine/sign/draw.js', 'FINGER_LEN'),
};
const slang = {
    DOMAINS: { ...SLANG.DOMAINS }, ARCHETYPES: SLANG.ARCHETYPES, SOURCES: SLANG.SOURCES, USES: SLANG.USES,
    TABOO_DOMAIN: privateTable('js/engine/lexicon/slang.js', 'TABOO_DOMAIN'), TEMPLATES: privateTable('js/engine/lexicon/slang.js', 'TEMPLATES'),
    COMPOUNDS: privateTable('js/engine/lexicon/slang.js', 'COMPOUNDS'), HEADWORDS: privateTable('js/engine/lexicon/slang.js', 'HEADWORDS'),
    METAPHORS: privateTable('js/engine/lexicon/slang.js', 'METAPHORS'),
};
const proto = { SHORT_TEXTS: PROTO.SHORT_TEXTS, LONG_TEXTS: PROTO.LONG_TEXTS };

if (process.argv[1] && import.meta.url.endsWith(process.argv[1].replace(/\\/g, '/').split('/').pop())) {
    fs.writeFileSync('engine/src/sign/data.json', JSON.stringify(sign, null, 1) + '\n');
    fs.writeFileSync('engine/src/lexicon/slang_data.json', JSON.stringify(slang, null, 1) + '\n');
    fs.writeFileSync('engine/src/text/proto_texts_data.json', JSON.stringify(proto, null, 1) + '\n');
    console.log('sign', Object.keys(sign).length, 'tables, slang', Object.keys(slang).length, ', proto-texts', Object.keys(proto).length);
}
