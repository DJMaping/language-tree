/** The clickable maps' reckoning, kept apart from the page so scripts/test.js can check it. */

/** A town's name in a year (the last one given by then), or null before it had one. */
export function townName(town, year) {
    let now = null;
    for (const n of town.names || []) if (n.century <= year) now = n;
    return now;
}

/** Runs of centuries in which the same was spoken: [{ name, from, to }], oldest first. */
export function runsOf(list) {
    const out = [];
    for (const { year, name } of list) {
        const last = out.at(-1);
        if (last && last.name === name) last.to = year;
        else out.push({ name, from: year, to: year });
    }
    return out;
}
