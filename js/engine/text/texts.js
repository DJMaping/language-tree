/**
 * Longer texts (DJ, 31 Oct 2026): a news report, a letter home, a folk tale
 * and a proclamation, in plain English the translator reads (one clause or
 * two to a sentence, as text/translate.js takes them), to be set in any
 * language and script as a printed page.
 *
 * The only names in them are canon ones filled in when a text is set: the
 * country that speaks the language and its largest city (from the
 * gazetteer), so nothing here invents a place. A text with a name it cannot
 * fill leaves the sentence out.
 */

export const TEXTS = [
    {
        id: 'news', name: 'A news report', title: 'Great rain in {city}',
        paragraphs: [
            'Heavy rain fell on {city} for three days. The river rose and the water came into the old town.',
            'Many people left their homes. The soldiers helped the old and the children, and the farmers gave them bread.',
            'Two bridges fell, but nobody died. The leaders of {country} said: we will build new bridges this year.',
            'The rain will stop tomorrow, and the sun will come back.',
        ],
    },
    {
        id: 'letter', name: 'A letter home', title: 'My dear mother',
        paragraphs: [
            'My dear mother, I am well. {city} is big and the people are kind to me.',
            'I work in the market every day. I sell fish and I buy bread. In the evening I sleep in a small house near the river.',
            'I miss you and my father. Is the old dog still alive? Does my sister still sing?',
            'I will come home in the summer, and I will bring gifts for you. Your son loves you.',
        ],
    },
    {
        id: 'story', name: 'A folk tale', title: 'The golden bird',
        paragraphs: [
            'Long ago a poor man lived near the forest with his three daughters.',
            'One day he went into the forest, and he found a golden bird in a tree. The bird spoke to him. It said: do not kill me, and I will give you a gift.',
            'The man let the bird go. The bird flew away over the mountains.',
            'The man went home, and his house was full of gold. His daughters were never hungry again.',
        ],
    },
    {
        id: 'proclamation', name: 'A proclamation', title: 'To the people of {country}',
        paragraphs: [
            'To the people of {country}. The war is over, and the soldiers will come home.',
            'Every child will learn to read and write. Every family will have land and water.',
            'We will build roads and schools, and the ships of {city} will carry our goods across the sea.',
            'Work together, and the land will be rich. May {country} live forever!',
        ],
    },
];

/** A text with its names filled: { title, paragraphs } or null where a name it needs is missing. */
export function fillText(text, names) {
    const fill = (s) => s.replace(/\{(\w+)\}/g, (m, k) => names[k] ?? m);
    const title = fill(text.title);
    const paragraphs = text.paragraphs.map(fill).filter((p) => !/\{\w+\}/.test(p));
    if (/\{\w+\}/.test(title)) return { title: text.name, paragraphs };
    return { title, paragraphs };
}
