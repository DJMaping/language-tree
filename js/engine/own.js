// Lookups in plain-object tables must see only the table's own keys: an English word
// such as "constructor", "toString" or "__proto__" is a word, not a member of
// Object.prototype. Tables keyed by words are made with dict(), and a table of
// unknown origin (names passed in, a map built at run time) is read with own().

/** T[k] when k is one of T's own keys, else undefined. */
export const own = (T, k) => (T != null && Object.hasOwn(T, k) ? T[k] : undefined);

/** A table with no prototype, so no word finds a built-in on it. */
export const dict = (o) => Object.assign(Object.create(null), o);
