/**
 * Place-name tests: Earth's naming, as measured (data/real-toponymy.json from
 * scripts/real-toponymy.py), and the made names that follow it
 * (js/engine/lexicon/placenames.js). Checks the measurement reads what every
 * reference says (England's commonest head is -ton, Germany's -dorf), that a
 * country is named like the Earth traditions nearest its grammar, and that its
 * made names come out within Earth's range: as many past reading, as many
 * repeats, as many modifiers that are someone's name.
 *
 *   node scripts/test-placenames.js
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { projectInWorld, stateInWorld } from './world.js';
import { makePlaceNames, namingHabit } from '../js/engine/lexicon/placenames.js';
import { derive } from '../js/engine/rng.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
let passed = 0, failed = 0;
function ok(name, cond, detail = '') {
    if (cond) { passed += 1; return; }
    failed += 1;
    console.log(`  FAIL ${name}${detail ? `: ${detail}` : ''}`);
}

// ── Earth, as measured ──────────────────────────────────────────────────────
const real = JSON.parse(fs.readFileSync(path.join(root, 'data/real-toponymy.json'), 'utf8'));
const T = real.traditions;
ok('sixteen traditions measured', Object.keys(T).length === 16, Object.keys(T).join(', '));
ok('every tradition has its grammar', Object.values(T).every((t) => t.adjective && t.genitive && t.build));
ok("England's commonest head is -ton", Object.keys(T.English.headForms)[0] === 'ton', Object.keys(T.English.headForms)[0]);
ok("Germany's commonest head is -dorf", Object.keys(T.German.headForms)[0] === 'dorf', Object.keys(T.German.headForms)[0]);
ok("Iran's commonest head is -abad", Object.keys(T.Persian.headForms)[0] === 'abad', Object.keys(T.Persian.headForms)[0]);
ok('Russian names are mostly possessive', (T.Russian.shapes.possessive || 0) > (T.Russian.shapes.compound || 0));
ok('French and Spanish have saints', T.French.shapes.saint > 1000 && T.Spanish.shapes.saint > 1000);
const ws = Object.values(real.world.shapes).reduce((s, v) => s + v, 0);
ok('world shapes sum to one', Math.abs(ws - 1) < 0.01, ws);
ok('most modifiers are names on Earth', real.world.mods.name > 0.6, real.world.mods.name);

// ── A country named like the traditions nearest its grammar ───────────────────
for (const id of ['lycroan', 'standard-dahen', 'pelugrotoan']) {
    const st = stateInWorld(id, 1765);
    const habit = namingHabit(real, st, derive('test-habit', id));
    const first = T[habit.traditions[0].name];
    const adj = st.syntax.adjective === 'NAdj' ? 'NAdj' : 'AdjN', gen = st.syntax.genitive === 'NGen' ? 'NGen' : 'GenN';
    ok(`${id}: named like a tradition of its grammar`, first.adjective === adj || first.genitive === gen, `${habit.traditions[0].name} for ${adj}/${gen}`);
    ok(`${id}: two traditions, 70:30`, habit.traditions.length === 2 && habit.traditions[0].share === 0.7);
}

// ── The made names ────────────────────────────────────────────────────────────
const SHAPES = new Set(['compound', 'simplex', 'possessive', 'people', 'saint', 'again', 'person']);
for (const id of ['lycroan', 'standard-dahen']) {
    const taken = new Map([['canonopolis', 'canon']]);
    const made = makePlaceNames(projectInWorld(id), id, derive('test-placenames', id), { count: 300, real, taken, country: `test-${id}` });
    const ns = made.names;
    ok(`${id}: 300 names`, ns.length === 300, ns.length);
    ok(`${id}: every name has a meaning and a shape`, ns.every((r) => r.meaning && SHAPES.has(r.shape)), ns.find((r) => !r.meaning || !SHAPES.has(r.shape))?.shape);
    ok(`${id}: no canon name used`, !ns.some((r) => r.name.toLowerCase() === 'canonopolis'));
    ok(`${id}: no letter three times running`, !ns.some((r) => /(\p{L})\1\1/u.test(r.name.toLowerCase())));
    ok(`${id}: rivers named first`, made.rivers.length >= 6, made.rivers.length);
    const opaque = ns.filter((r) => !r.readable).length / ns.length;
    ok(`${id}: names past reading within Earth's range`, opaque >= 0.15 && opaque <= 0.85, opaque.toFixed(2));
    const repeats = ns.filter((r) => r.sameAs).length / ns.length;
    ok(`${id}: repeats within Earth's range`, repeats <= 0.3, repeats.toFixed(2));
    const comp = ns.filter((r) => r.shape === 'compound');
    const named = comp.filter((r) => r.mod === 'name').length / Math.max(1, comp.length);
    ok(`${id}: most modifiers someone's or something's name`, comp.length < 10 || (named > 0.45 && named < 0.95), named.toFixed(2));
    ok(`${id}: a real town beside most names`, ns.filter((r) => r.like).length / ns.length > 0.8);
    ok(`${id}: the biggest places never repeat`, !ns.slice(0, 6).some((r) => r.sameAs || r.alsoIn));
}

console.log(`\n${passed} passed, ${failed} failed`);
process.exit(failed ? 1 : 0);
