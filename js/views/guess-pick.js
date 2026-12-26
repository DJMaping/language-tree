/** Guess the language: choosing the questions and marking the answers, kept apart from the page so scripts/test.js can check it. */

/** Everyday meanings a question may show, from the 207 of data/views.json. */
export const ASKED = ['water', 'fire', 'sun', 'moon', 'star', 'mountain', 'mother', 'father', 'name', 'bird', 'fish', 'dog', 'tree', 'eye', 'hand', 'mouth', 'tooth', 'heart', 'night', 'day', 'rain', 'stone', 'earth', 'sea', 'road', 'one', 'two', 'three', 'big', 'good', 'new', 'red', 'black', 'white', 'eat', 'drink', 'sleep', 'see', 'come', 'child'];

const pickOut = (list, rnd) => list.splice(Math.floor(rnd() * list.length), 1)[0];

/**
 * A question: { id, options, glosses }. `pool` is [{ id, family }]; `hard` takes the wrong answers from the same family
 * where it has enough, and otherwise each from a family of its own. A language asked lately (`recent`) waits its turn.
 */
export function question(pool, { hard = false, recent = [], glosses, count = 6, rnd = Math.random }) {
    const fresh = pool.filter((p) => !recent.includes(p.id));
    const right = pickOut([...(fresh.length ? fresh : pool)], rnd);
    const others = pool.filter((p) => p.id !== right.id);
    const kin = others.filter((p) => p.family === right.family), strangers = others.filter((p) => p.family !== right.family);
    const wrong = [];
    while (wrong.length < 3 && (kin.length || strangers.length)) {
        const from = hard && kin.length ? kin : strangers.length ? strangers : kin;
        const p = pickOut(from, rnd);
        wrong.push(p);
        // easy: no two answers of one family, while there are families left
        if (!hard) for (let i = strangers.length - 1; i >= 0; i--) if (strangers[i].family === p.family && strangers.some((s) => s.family !== p.family)) strangers.splice(i, 1);
    }
    const options = [right.id];
    for (const w of wrong) options.splice(Math.floor(rnd() * (options.length + 1)), 0, w.id);
    const left = [...glosses], shown = [];
    while (shown.length < count && left.length) shown.push(pickOut(left, rnd));
    return { id: right.id, options, glosses: shown };
}

/** Kilometres between two points in degrees. */
export function kmBetween([lon1, lat1], [lon2, lat2]) {
    const r = Math.PI / 180;
    const h = Math.sin(((lat2 - lat1) * r) / 2) ** 2 + Math.cos(lat1 * r) * Math.cos(lat2 * r) * Math.sin(((lon2 - lon1) * r) / 2) ** 2;
    return 2 * 6371 * Math.asin(Math.min(1, Math.sqrt(h)));
}

/** Points for a place on the map: 100 in a country that speaks it, falling to about half 1,700 km off. */
export const placePoints = (km) => (km <= 0 ? 100 : Math.round(95 * Math.exp(-km / 2500)));
