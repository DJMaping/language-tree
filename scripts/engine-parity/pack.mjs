/**
 * Entries packed for a parity export (engine/src/parity/pack.rs): a word's form is most of an entry's JSON, so each
 * distinct phoneme is written once, in `phonemes`, and forms are lists of indices into it. The Rust side puts the
 * phonemes back before reading the entries. Takes plain entries (plain.mjs).
 */
export class Phonemes {
    constructor() { this.index = new Map(); this.list = []; }
    /** A phoneme's index, adding it the first time. */
    at(p) {
        const k = JSON.stringify(p);
        if (!this.index.has(k)) { this.index.set(k, this.list.length); this.list.push(p); }
        return this.index.get(k);
    }
    /** A form as indices. */
    form(f) { return f.map((p) => this.at(p)); }
}

export function pack(entries, table = new Phonemes()) {
    return { phonemes: table.list, entries: entries.map((e) => (Array.isArray(e.form) ? { ...e, form: table.form(e.form) } : e)) };
}
