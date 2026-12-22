/**
 * Writing on the map, for Through time (DJ, 21 Dec 2026, map ideas 5, 6 and
 * 15, language ideas 11 and 12): which way a people writes, on what, with what
 * kind of signs, and roughly how many can read. All of it read from the script
 * each language wrote that year (data/history/script-history.json); nothing
 * is stored and no script changes.
 *
 * READING is an estimate, and the map says so. No one knows Earth's shares
 * well either; these are the anchors: about one in ten at most in Greece and
 * Rome (Harris 1989, Ancient Literacy); a tenth to a fifth of western Europe
 * in 1500 and half by 1800, after three centuries of printing (Buringh & van
 * Zanden 2009, "Charting the Rise of the West", J. Econ. Hist. 69); about 12%
 * of the world in 1820, 21% in 1900, 36% in 1950 and 86% in 2015, with
 * schools for all (Our World in Data, after van Leeuwen & van Leeuwen-Li
 * 2014). Andah's year is Earth's less 250, so 1765 is 2015. Signs for whole
 * words take longer to learn and hold the share down before schools.
 */

export const WRITING = {
    direction: {
        label: 'Writing direction', values: ['left to right', 'right to left', 'top to bottom', 'each line turns back', 'unwritten'],
        rgb: { 'left to right': [58, 124, 189], 'right to left': [205, 104, 47], 'top to bottom': [70, 150, 92], 'each line turns back': [150, 90, 170] },
        note: 'Most scripts keep the direction of the one they came from; some turn, as Greek did, going both ways for a time.',
    },
    material: {
        label: 'What it is written on', values: ['painted', 'cut in bone or wood', 'pressed into clay', 'cut in stone', 'cast in bronze', 'brush and ink', 'reed or quill pen', 'palm leaf', 'printed', 'printed, modern faces', 'unwritten'],
        rgb: { painted: [176, 74, 58], 'cut in bone or wood': [150, 112, 72], 'pressed into clay': [196, 140, 84], 'cut in stone': [120, 124, 134], 'cast in bronze': [128, 122, 50], 'brush and ink': [52, 60, 110], 'reed or quill pen': [70, 130, 180], 'palm leaf': [86, 152, 78], printed: [168, 96, 160], 'printed, modern faces': [222, 150, 200] },
        note: 'What a people writes on shapes its letters: clay takes wedges, bone and wood take straight cuts, a palm leaf splits under a straight stroke and makes letters round, and print wears them down to the plainest form.',
    },
    kind: {
        label: 'Kind of script', values: ['pictures', 'a sign for each word', 'word signs and syllables', 'consonants only', 'consonants with vowel marks', 'alphabet', 'unwritten'],
        rgb: { pictures: [176, 74, 58], 'a sign for each word': [52, 78, 140], 'word signs and syllables': [96, 124, 190], 'consonants only': [214, 152, 62], 'consonants with vowel marks': [90, 156, 98], alphabet: [178, 88, 150] },
        note: 'As on Earth, pictures became word signs, then signs for syllables or consonants, and alphabets came from those by borrowing.',
    },
    reading: {
        label: 'How many can read (estimate)', values: ['over 80%', '60 to 80%', '40 to 60%', '20 to 40%', '10 to 20%', '5 to 10%', 'under 5%', 'unwritten'],
        rgb: { 'over 80%': [20, 66, 110], '60 to 80%': [34, 98, 148], '40 to 60%': [62, 134, 178], '20 to 40%': [106, 170, 200], '10 to 20%': [156, 202, 218], '5 to 10%': [200, 224, 230], 'under 5%': [228, 236, 236] },
        note: 'An estimate from how long a people has written, the kind of script, how long it has printed and when schools for all could come, set to Earth\u2019s shares. It knows nothing of single countries.',
    },
};
const DIRECTION = { ltr: 'left to right', rtl: 'right to left', ttb: 'top to bottom', boustrophedon: 'each line turns back' };
const MATERIAL = { painted: 'painted', incised: 'cut in bone or wood', stylus: 'pressed into clay', chisel: 'cut in stone', relief: 'cut in stone', cast: 'cast in bronze', brush: 'brush and ink', seal: 'brush and ink', pen: 'reed or quill pen', leaf: 'palm leaf', roman: 'printed', song: 'printed', type: 'printed, modern faces' };
const KIND = { pictographic: 'pictures', hieroglyphic: 'word signs and syllables', logographic: 'a sign for each word', logosyllabic: 'word signs and syllables', abjad: 'consonants only', abugida: 'consonants with vowel marks', alphabet: 'alphabet' };
const PRINTED = new Set(['roman', 'song', 'type']);
/** How much harder than an alphabet's few letters a kind of script is to learn, before schools. */
const EASE = { pictographic: 0.3, hieroglyphic: 0.4, logographic: 0.6, logosyllabic: 0.5, abjad: 1, abugida: 1, alphabet: 1.1 };

/** The share who can read: `since` the year the people began to write, `printed` the year it began to print (or null). */
export function readingShare(type, year, since, printed) {
    const old = 0.02 + 0.08 * (EASE[type] ?? 1) * (1 - Math.exp(-Math.max(0, year - since) / 600));
    const print = printed != null && year > printed ? 0.35 * Math.min(1, EASE[type] ?? 1) * (1 - Math.exp(-(year - printed) / 200)) : 0;
    // schools for all come sooner where books have been common for longer
    const schools = printed == null ? 1700 : Math.max(1560, Math.min(1700, printed + 250));
    return Math.min(0.99, old + print + (0.97 - old - print) / (1 + Math.exp(-(year - schools) / 28)));
}
export const readingBand = (x) => (x >= 0.8 ? 'over 80%' : x >= 0.6 ? '60 to 80%' : x >= 0.4 ? '40 to 60%' : x >= 0.2 ? '20 to 40%' : x >= 0.1 ? '10 to 20%' : x >= 0.05 ? '5 to 10%' : 'under 5%');

const began = new Map();
/** When a language's line began to write, and to print: found once per language by asking what it wrote every 25 years. */
function beginnings(scriptIn, langId) {
    if (!began.has(langId)) {
        let since = null, printed = null;
        for (let y = -6600; y <= 1765 && printed == null; y += 25) {
            const d = scriptIn(langId, y)?.stage.ductus;
            if (d && since == null) since = y;
            if (PRINTED.has(d)) printed = y;
        }
        began.set(langId, { since, printed });
    }
    return began.get(langId);
}
export const forgetBeginnings = () => began.clear();

/** What a language's writing was in a year, for one of the maps above. */
export function writingValue(which, scriptIn, langId, year) {
    const st = scriptIn(langId, year)?.stage;
    if (!st) return 'unwritten';
    if (which === 'direction') return DIRECTION[st.direction] ?? 'left to right';
    if (which === 'material') return MATERIAL[st.ductus] ?? 'reed or quill pen';
    if (which === 'kind') return KIND[st.type] ?? st.type;
    const b = beginnings(scriptIn, langId);
    return readingBand(readingShare(st.type, year, b.since ?? year, b.printed));
}
export const writingRgb = (which, value) => WRITING[which].rgb[value] || [92, 96, 104];
