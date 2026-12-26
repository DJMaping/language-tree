/**
 * Longer texts (DJ, 31 Oct 2026): a news report, a letter home, the north wind and the sun, a folk tale,
 * a proclamation, a treaty, a match report and a law of the market, in plain English the translator reads (one clause or
 * two to a sentence, as text/translate.js takes them), to be set in any
 * language and script as a printed page.
 *
 * The only names in them are canon ones filled in when a text is set: the
 * country that speaks the language and its largest city (from the
 * gazetteer), so nothing here invents a place. A text with a name it cannot
 * fill leaves the sentence out.
 */

import { own } from '../own.js';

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
        // the fable every language's sound is shown by in the IPA's own Handbook, retold in plain English (Aesop's)
        id: 'northwind', name: 'The north wind and the sun (the phoneticians’ sample)', title: 'The north wind and the sun',
        paragraphs: [
            'The north wind and the sun were arguing. Each of them said: I am stronger than you.',
            'Then a traveller came along the road. He wore a warm coat. They agreed that the stronger one would take the coat from the traveller.',
            'First the north wind blew very hard. But when the wind blew harder, the traveller held his coat with both hands. At last the north wind stopped.',
            'Then the sun shone warmly, and the traveller took his coat off at once. So the north wind said: the sun is stronger than me.',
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
    // the translator reads relative clauses, purposes and the passive since the morning of 31 Oct 2026
    {
        id: 'treaty', name: 'A treaty of peace', title: 'A treaty of peace',
        paragraphs: [
            'The people of {country} and their neighbours make this treaty.',
            'The war, which lasted seven years, is over. Neither side will attack the other.',
            'The prisoners will go home, and merchants may travel between the two lands.',
            'The river will be the border. A king who breaks this treaty will pay in gold.',
            'This treaty was signed in {city} in the spring.',
        ],
    },
    {
        id: 'match', name: 'A match report', title: 'A great victory for {country}',
        paragraphs: [
            '{country} won the match 2–1 before forty thousand people in {city}.',
            'The visitors scored first, but our team did not stop.',
            'In the second half our captain scored two goals.',
            'After the match, the players thanked the people who had come to watch them.',
            'The next match will be played in a month.',
        ],
    },
    {
        id: 'law', name: 'A law of the market', title: 'The laws of the market of {city}',
        paragraphs: [
            'Every merchant who sells in the market must pay a tax to the city.',
            'Bread and salt must be sold at a fair price.',
            'A merchant who cheats his buyers will lose his place in the market.',
            'Nobody may sell meat after the sun sets.',
            'These laws were made by the council of {city}.',
        ],
    },
    {
        id: 'market', name: 'At the market', title: 'At the market of {city}',
        paragraphs: [
            'Good morning, friend. How much is this fish?',
            'Three coins. It came from the sea this morning.',
            'That is too expensive. I will give you two coins.',
            'Then take the small fish. It is good too.',
            'Thank you, and goodbye!',
        ],
    },
];

/** A text with its names filled: { title, paragraphs } or null where a name it needs is missing. */
export function fillText(text, names) {
    const fill = (s) => s.replace(/\{(\w+)\}/g, (m, k) => own(names, k) ?? m);
    const title = fill(text.title);
    const paragraphs = text.paragraphs.map(fill).filter((p) => !/\{\w+\}/.test(p));
    if (/\{\w+\}/.test(title)) return { title: text.name, paragraphs };
    return { title, paragraphs };
}
