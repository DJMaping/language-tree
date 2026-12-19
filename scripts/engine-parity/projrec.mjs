/**
 * A family project recorded for a parity export (engine/src/parity/projmock.rs): the modules that take a
 * `project` (lexicon/names, register, toponyms, placenames) call stateOf, nodeOf, changeSetOf and lineageAtYear on
 * it. `record(project)` wraps it in a recorder; `dump()` writes every answer it gave, the states in the shape
 * engine/src/lexicon/names.rs NameState reads (entries' forms as indices into one phoneme table, rules as
 * indices into one rule table). The Rust side answers the same calls from the dump; a call the JS never made
 * is an error there.
 */
import { plain } from './plain.mjs';
import { Phonemes } from './pack.mjs';

export class Recorder {
    constructor() {
        this.P = new Phonemes();
        this.ruleIndex = new Map();
        this.rules = [];
        this.stateKey = new Map();   // state object -> key
        this.states = [];            // key -> state object
        this.projects = [];
        this.formIds = new Map();    // form array -> id, by identity (placenames compares mod.form === hw.form)
    }
    /** An array's identity, the same number for the same array wherever it is met. */
    formId(f) { if (!this.formIds.has(f)) this.formIds.set(f, this.formIds.size); return this.formIds.get(f); }
    ruleAt(r) {
        const k = JSON.stringify(plain(r));
        if (!this.ruleIndex.has(k)) { this.ruleIndex.set(k, this.rules.length); this.rules.push(JSON.parse(k)); }
        return this.ruleIndex.get(k);
    }
    /** A state's key, registering it (and its founding state) the first time. */
    key(st) {
        if (!st) return null;
        if (!this.stateKey.has(st)) { this.stateKey.set(st, this.states.length); this.states.push(st); if (st.founding && st.founding !== st) this.key(st.founding); }
        return this.stateKey.get(st);
    }
    form(f) { return this.P.form(plain(f)); }
    /** A project wrapped so every answer it gives is kept. */
    record(project) {
        const pid = this.projects.length;
        const rec = { stateOf: new Map(), nodeOf: new Map(), changeSetOf: new Map(), lineage: new Map() };
        this.projects.push(rec);
        const self = this;
        const node = (n) => (n ? { id: n.id, parentId: n.parentId ?? null, born: n.born, name: n.name ?? null } : null);
        const wrapped = {
            pid,
            stateOf(id) { const st = project.stateOf(id); rec.stateOf.set(id, self.key(st)); return st; },
            nodeOf(id) { const n = project.nodeOf(id); rec.nodeOf.set(id, node(n)); return n; },
            changeSetOf(id) { const cs = project.changeSetOf(id); rec.changeSetOf.set(id, cs ? { childId: cs.childId, rules: cs.rules.map((r) => self.ruleAt(r)) } : null); return cs; },
            lineageAtYear(id, year) { const st = project.lineageAtYear(id, year); rec.lineage.set(`${id}@${year}`, self.key(st)); return st; },
        };
        return wrapped;
    }
    stateJson(st) {
        const P = this.P;
        return {
            langId: st.langId ?? null,
            nodeName: st.node?.name ?? null,
            entries: (st.entries || []).map((e) => { const p = plain(e); if (Array.isArray(e.form)) p.form = P.form(p.form); return p; }),
            phonotactics: plain(st.phonotactics),
            romanisation: plain(st.romanisation),
            spellings: st.spellings instanceof Map ? plain(st.spellings) : null,
            inventory: plain(st.inventory),
            syntax: plain(st.syntax ?? null),
            paradigmType: st.paradigm?.categories?.type ?? null,
            affixes: plain(st.affixes || []),
            changeSetRules: st.changeSet ? (st.changeSet.rules || []).map((r) => this.ruleAt(r)) : null,
            founding: st.founding ? this.key(st.founding) : null,
            formIds: (st.entries || []).map((e) => this.formId(e.form)),
        };
    }
    /** The `$tables` case: every state, every project's answers, the phoneme and rule tables. Call last. */
    dump() {
        const states = [];
        for (let i = 0; i < this.states.length; i++) states.push(this.stateJson(this.states[i])); // (may register more)
        const projects = this.projects.map((r) => ({
            stateOf: [...r.stateOf], nodeOf: [...r.nodeOf], changeSetOf: [...r.changeSetOf], lineage: [...r.lineage],
        }));
        return { fn: '$tables', args: [this.P.list, this.rules, states, projects], out: null };
    }
}
