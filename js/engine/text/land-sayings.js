/**
 * Set phrases of the land (DJ, 21 Dec 2026, language idea 16: "local idioms"):
 * the same thought, said with what a people sees around it.
 *
 * Idioms for pointless work, for "never", for old news and for trouble turn up
 * in language after language with the local scenery changed: the Romans carried
 * wood to the forest, Germans carry owls to Athens and water to the Rhine,
 * Finns water to the well, the English coals to Newcastle (Piirainen 2012,
 * Widespread Idioms in Europe and Beyond, who maps some 200 of them; Taylor
 * 1931, The Proverb). So each thought below has a few attested pictures, some
 * of which need a land: only a people with ice walks on it.
 *
 * A language takes for each thought a picture its own land gives it
 * (data/canon/environment.json), else one that needs no land, by a draw of its
 * own stream; the translator then says it in the language's words and order.
 * Character and feeling said through the body are lexicon/idioms.js; whole
 * proverbs, text/proverbs.js.
 */

import { derive } from '../rng.js';

/** [what it means, [land or null, the picture in English, its Earth kin]...] */
export const THOUGHTS = [
    ['to do something pointless',
        ['coast', 'He carries water to the sea.', 'Spanish llevar agua al mar'], ['dry', 'He sells sand in the desert.', 'the same picture is told of the Sahara'],
        ['tropical', 'He carries wood to the forest.', 'Latin in silvam ligna ferre (Horace)'], ['cold', 'He sells snow in the winter.', 'a cousin of English coals to Newcastle'], [null, 'He carries water to the well.', 'Finnish kantaa vett\u00e4 kaivoon']],
    ['to work hard for nothing',
        ['coast', 'He catches the wind in a net.', 'Latin reti ventos venari, in Erasmus\u2019s Adages'], ['dry', 'He ploughs the sand.', 'English plough the sands, Latin arare litus'], [null, 'He ploughs the water.', 'Greek and Latin: to plough the sea']],
    ['never',
        ['coast', 'When the fish climbs the tree.', 'Turkish bal\u0131k kava\u011fa \u00e7\u0131k\u0131nca, "when the fish climbs the poplar"'], ['tropical', 'When the cat has horns.', 'Malay menunggu kucing bertanduk'], [null, 'When the frog has hair.', 'Spanish cuando las ranas cr\u00eden pelo']],
    ['to be in real trouble',
        ['coast', 'The water is at his neck.', 'German das Wasser steht ihm bis zum Hals'], ['tropical', 'The water is at his neck.', 'German das Wasser steht ihm bis zum Hals'], ['cold', 'He walks on thin ice.', 'English and Russian'], ['dry', 'His well is dry.', 'English until the well runs dry']],
    ['old news',
        ['cold', 'It is the snow of yesterday.', 'German Schnee von gestern'], [null, 'The water went past the bridge.', 'English water under the bridge']],
    ['to make a first friendly move', ['cold', 'She broke the ice.', 'Latin scindere glaciem, in Erasmus; English, German, Russian']],
    ['to refuse to see a danger', ['dry', 'He hides his head in the sand.', 'told of the ostrich from Rome to China']],
    ['to pay critics no heed', ['dry', 'The dog barks but the camel walks.', 'Arabic, Turkish and Persian: the dogs bark, the caravan passes']],
    ['the work is safely done', ['coast', 'The ship is in the harbour.', 'Norwegian i havn, "in harbour"']],
    ['false grief', ['tropical', 'The crocodile cries.', 'crocodile tears, from Greek and Latin into most of Europe, and Arabic and Swahili']],
    ['everything is going well', ['coast', 'The wind is behind him.', 'French avoir le vent en poupe']],
    ['more than anyone can count',
        ['dry', 'They are like the sand.', 'Hebrew, "as the sand of the sea"'], ['coast', 'They are like the sand.', 'Hebrew, "as the sand of the sea"'], ['tropical', 'They are like the leaves of the forest.', 'Homer, "as many as the leaves"'], [null, 'They are like the stars.', 'Hebrew and Greek']],
    ['a complete surprise', [null, 'The thunder came from the blue sky.', 'Latin (Horace), German, Russian and Italian']],
    ['it is raining hard', ['tropical', 'The river falls from the sky.', 'a cousin of French il tombe des cordes'], [null, 'The frogs fall from the sky.', 'Polish leje \u017cabami']],
];

export const SOURCES = [
    'Piirainen, E. (2012), Widespread Idioms in Europe and Beyond.',
    'Taylor, A. (1931), The Proverb.',
    'Erasmus, Adagia (1500 to 1536), for the Greek and Latin ones.',
];

/** A language's set phrases: those of its land first. `say(english)` is the translator; a phrase it lacks a word for is left out. */
export function landSayings(say, seed, lands, count = 8) {
    const here = (n) => n && (lands?.[n] || (n === 'cold' && lands?.polar));
    const out = [];
    for (const [meaning, ...pictures] of THOUGHTS) {
        const local = pictures.filter((p) => here(p[0])), general = pictures.filter((p) => !p[0]);
        const pool = local.length ? local : general;
        if (!pool.length) continue;
        const [land, english, earth] = pool[derive(seed, 'land-sayings', meaning).int(0, pool.length - 1)];
        let r;
        try { r = say(english); } catch { continue; }
        if (!r?.sentences?.length || r.missing?.size || r.missing?.length) continue;
        out.push({ meaning, english, earth, land, sentences: r.sentences, spelling: r.sentences.map((x) => x.spelling).join(' '), ipa: r.sentences.map((x) => x.ipa).join(' \u2016 '), gloss: r.sentences.map((x) => x.gloss).filter(Boolean).join(' | ') });
    }
    return out.sort((a, b) => (b.land ? 1 : 0) - (a.land ? 1 : 0)).slice(0, count);
}
