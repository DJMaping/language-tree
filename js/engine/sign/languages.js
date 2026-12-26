/**
 * Andah's sign languages and the school lineages that join them (DJ, 19 Dec
 * 2026: "one standard sign language in Lastnu, but some minor ones in like
 * Estijan and a few more nations").
 *
 * EVERY DATE AND EVERY LINK BELOW IS A PROPOSAL FOR DJ TO CHANGE. Nothing in
 * the chart or the wiki says when Andah's Deaf schools were founded; these
 * follow Earth's, moved by the lore's rule (Andah year = Earth year - 250):
 *
 *   Earth                                              Earth    Andah
 *   Abbe de l'Epee's school in Paris (LSF)             1760     1510
 *   Clerc and Gallaudet's school at Hartford (ASL)     1817     1567
 *   Congress of Milan, which banned signing            1880     1630
 *   World Federation of the Deaf founded               1951     1701
 *   Gestuno / International Sign codified              1975     1725
 *
 * so that the chart's own dates agree: Lastnu is born 1700 (the WFD's year),
 * its Sign Language is agreed in 1708 and codified in 1725 (Gestuno's year),
 * and the ex-colonies of Emara, Estijan, Easuhura and Lycroa (independent
 * 1695-1740, data/canon/colonial-ties.json) fall in Earth's decolonisation.
 *
 * Which nations: the largest states of the people atlas for which a school
 * history is believable and whose spoken languages the lexicon holds, chosen
 * also for their scripts, because the script decides the fingerspelling:
 *
 *   Estijan   (261M, 6th)   asked for by DJ; an abjad
 *   Emara     (91M)         largest colonial power of the 1690s; the oldest school;
 *                           an alphabet
 *   Dahe      (891M, 1st)   largest population; logographic, so no letters
 *   Areoix Lie (579M, 2nd)  Arten speakers, a different family from all the others;
 *                           hieroglyphic
 *   Pelugrotoa (348M, 4th)  an abugida, on a different continent
 *   Tvecoca   (5,200 people) a village sign language; the smallest state in the atlas
 *
 * Lastnu Sign Language is the standard and is used between nations like
 * Lastnu itself. No "developed" measure exists in the data; size, script and
 * independence of descent were the reasons.
 */

export const NATIONS = [
    { id: 'lastnu-sl', name: 'Lastnu Sign Language', kind: 'standard', nation: null, spoken: 'lastnu' },
    { id: 'emaran-sl', name: 'Emaran Sign Language', kind: 'national', nation: 'Emara', spoken: 'emaran' },
    { id: 'estijan-sl', name: 'Estijan Sign Language', kind: 'national', nation: 'Estijan', spoken: 'estijan' },
    { id: 'dahen-sl', name: 'Dahen Sign Language', kind: 'national', nation: 'Dahe', spoken: 'standard-dahen' },
    { id: 'arten-sl', name: 'Arten Sign Language', kind: 'national', nation: 'Areoix Lie', spoken: 'arten' },
    { id: 'pelugrotoan-sl', name: 'Pelugrotoan Sign Language', kind: 'national', nation: 'Pelugrotoa', spoken: 'pelugrotoan' },
    { id: 'lurvani-sign', name: 'Lurvani Sign', kind: 'village', nation: 'Tvecoca', spoken: null },
];

/**
 * Lineage nodes. `origin`: founded (its own start), descends (a daughter of
 * one language, `local` the share of its signs coined afresh at the split),
 * merges (a koine or contact language drawn from several). `schools` and
 * `events` are dated proposals. `dials` override change.js DEFAULT_DIALS.
 * `mouthing` is the share of signs that carry a mouthed spoken word;
 * `initialise` the share of eligible signs that take a fingerspelled
 * initial; `lastnuInfluence` the share of signs later taken from Lastnu SL.
 */
export const SPEC = {
    'emaran-sl': {
        origin: { type: 'founded', year: 1470, note: 'the signs of the Deaf of Rivostan, gathered in the guilds and the market, before any school' },
        handed: 'one', mouthing: 0.5, initialise: 0.35, lastnuInfluence: 0.1,
        dials: { erosion: 0.11, replace: 0.03 },
        schools: [
            { year: 1510, place: 'Rivostan', note: 'the first school for the Deaf in Andah, teaching in signs and the manual alphabet (the l\u2019Epee year)' },
            { year: 1630, place: 'Rivostan', note: 'a council of hearing educators urges speech teaching and discourages signing (the Milan year); the Deaf keep signing in the clubs and the dormitories' },
        ],
        events: [{ year: 1701, text: 'the Emaran Deaf union joins the world federation, the year Lastnu is born' }],
    },
    'estijan-sl': {
        origin: { type: 'merges', year: 1567, local: 0.03, from: [{ id: 'old-shabiran-sign', weight: 0.2 }, { id: 'emaran-sl', weight: 0.8 }], note: 'an Emaran-trained teacher opens a school at Shabiran and the city\u2019s own Deaf signing meets the school sign (the Hartford year)' },
        handed: 'one', mouthing: 0.5, initialise: 0.2, lastnuInfluence: 0.08,
        dials: { erosion: 0.1, replace: 0.03 },
        schools: [{ year: 1567, place: 'Shabiran', note: 'first Estijan school for the Deaf, founded by a teacher trained at Rivostan' }],
        events: [{ year: 1740, text: 'the Estijan empire\u2019s colonies become independent; their Deaf schools, taught in Estijan Sign, keep it as a minority language (15 states, colonial-ties.json)' }],
    },
    'old-shabiran-sign': {
        hidden: true,
        origin: { type: 'founded', year: 1380, note: 'the signing of the Deaf of the capital\u2019s craft quarters, with no school' },
        handed: 'one', mouthing: 0, initialise: 0, dials: { erosion: 0.1, replace: 0.03 },
    },
    'arten-sl': {
        origin: { type: 'descends', from: 'emaran-sl', year: 1590, local: 0.3, note: 'a Deaf teacher from Rivostan opens the first school in Areoix Lie; his signs meet the Arten Deaf\u2019s own' },
        handed: 'one', mouthing: 0.3, initialise: 0.1, lastnuInfluence: 0.06,
        dials: { erosion: 0.1, replace: 0.035 },
        schools: [{ year: 1590, place: 'the capital of Areoix Lie', note: 'founded with an Emaran teacher: a sign language descending from Emaran Sign though the spoken Arten is of another family (as ASL descends from LSF, not from English)' }],
        events: [],
    },
    'dahen-sl': {
        origin: { type: 'founded', year: 1440, note: 'the Deaf of the Dahen cities and their court signing, wholly independent of Rivostan' },
        handed: 'two', mouthing: 0.35, initialise: 0, lastnuInfluence: 0.04,
        dials: { erosion: 0.09, replace: 0.03 },
        schools: [{ year: 1555, place: 'Fekunza', note: 'a school for Deaf craftsmen founded by a guild, teaching in the community\u2019s own signs and tracing characters on the palm' }],
        events: [],
    },
    'pelugrotoan-sl': {
        origin: { type: 'founded', year: 1490, note: 'the Deaf of Thavrin, unconnected with Rivostan or Shabiran' },
        handed: 'two', mouthing: 0.4, initialise: 0.15, lastnuInfluence: 0.05,
        dials: { erosion: 0.1, replace: 0.03 },
        schools: [{ year: 1580, place: 'Thavrin', note: 'a school founded by a Deaf teacher, with a two-handed manual alphabet (the Gallaudet-and-Clerc-like year for a land with no contact with the west)' }],
        events: [],
    },
    'lastnu-sl': {
        origin: { type: 'merges', year: 1708, local: 0.04, koine: true, from: [{ id: 'emaran-sl', weight: 0.34 }, { id: 'estijan-sl', weight: 0.22 }, { id: 'arten-sl', weight: 0.12 }, { id: 'dahen-sl', weight: 0.18 }, { id: 'pelugrotoan-sl', weight: 0.14 }], note: 'a congress of Deaf delegates from the five national communities, the more transparent of two signs for a meaning being preferred (as Gestuno and International Sign were assembled)' },
        handed: 'one', mouthing: 0.15, initialise: 0.1, lastnuInfluence: 0,
        dials: { erosion: 0.07, replace: 0.02 },
        schools: [
            { year: 1708, place: 'the first Lastnu congress of the Deaf', note: 'delegates from Emara, Estijan, Areoix Lie, Dahe and Pelugrotoa agree a common sign vocabulary' },
            { year: 1725, place: 'the Lastnu Sign dictionary', note: 'a codified dictionary and a manual alphabet from Lastnu\u2019s own script (the Gestuno year)' },
        ],
        events: [],
    },
    'lurvani-sign': {
        origin: { type: 'founded', year: 1590, note: 'a recessive deafness comes with a founding family; about one villager in forty is born deaf and every hearing villager signs' },
        handed: 'one', mouthing: 0, initialise: 0, lastnuInfluence: 0,
        dials: { erosion: 0.07, replace: 0.04 },
        village: { deafShare: 0.025, inventory: ['A', 'B', '5', '1', 'C', 'O', 'V', 'Ag'], gen: 'about seven generations' },
        schools: [],
        events: [{ year: 1590, text: 'proposed: DJ to approve that Tvecoca has a village with hereditary deafness at all' }],
    },
};
