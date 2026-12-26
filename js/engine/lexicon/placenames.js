/**
 * Place names in bulk, named the way Earth's towns are named (4 Nov 2026, DJ:
 * "start creating algorithm or whatever you need to work out how to make huge
 * amounts of city names", then "make sure you use real world cities and how
 * they're named for all of this").
 *
 * Everything here is measured from Earth's own maps (scripts/real-toponymy.py
 * reads 140,000 real towns in sixteen naming traditions into
 * data/real-toponymy.json). What the real towns showed, and what this does with it:
 *
 *   - Most names are one shape: a modifier and a head, fused (Ox-ford, Yeni-köy
 *     "new village", Bei-jing "north capital"). Beside it, by tradition: a
 *     possessive (Ivanov-o "Ivan's", Çam-lı "with pines"), a people's name
 *     (Hast-ings "Hæsta's people", Beni Suef), a saint (San Sebastián), a
 *     qualifier on an older town's name (Great Yarmouth, Nizhny Novgorod), a
 *     head alone (Bath, Wells). Each country takes the mix of the two
 *     traditions nearest its language in grammar (adjective and possessor
 *     before or after, how words are built), so a language that puts the
 *     possessor last and stacks endings names towns like Russian and Turkish
 *     do, and one that puts everything first like Arabic and Malay.
 *   - A few heads do most of the work: England's -ton alone is one town in
 *     six. Each stage of the language has its favourite heads, ranked on the
 *     real curve, so names coined in one age share an ending as -ton,
 *     -dorf and -abad do, and a newer age brings its own (-ville).
 *   - The modifier is mostly not a describing word at all: three in four are
 *     a person's name, a river's, or an old word (Brigh-ton is Beorhthelm's
 *     farm). The describing ones go with the heads they go with on Earth:
 *     oaks with clearings and hills, north and south with farmsteads, new
 *     with towns and forts, kings with farmsteads.
 *   - About half of real names are past reading, at every size: coined in an
 *     older language and worn since. Names are coined at stages of the
 *     language's past in that share, and carried down by its sound changes.
 *   - About one town in six shares its name with another in its country
 *     (Newton, Neustadt, Yeniköy); the repeats are let stand at the
 *     tradition's rate, a few told apart by their river, as Frankfurt (Oder) is.
 *   - Rivers are named first and oldest (the rivers keep the oldest names of
 *     any land): towns at their mouths, fords and bridges take their names.
 *
 * Everything is made of the language's own words; no name is borrowed from
 * Earth. Each says what it meant, when it was coined, and a real town named
 * the same way.
 */

import { wordToIpa } from '../features.js';
import { repairHiatus, repairClusters, syllabify } from '../phonology/phonotactics.js';
import { coiningState } from './names.js';
import { carryForward, lineageOf } from './toponyms.js';
import { dict } from '../own.js';

/** The words each kind of head is made of: the first the language has (Old English tūn, "fence", made farmsteads). */
const HEAD_WORDS = dict({
    farmstead: ['farm', 'yard', 'fence', 'courtyard'], village: ['village'], homestead: ['home', 'house'], house: ['house', 'hut', 'shelter', 'inn'],
    fort: ['fortress', 'castle', 'tower', 'wall'], town: ['town', 'city'], market: ['market', 'square (town)'], church: ['temple', 'church', 'shrine', 'chapel'],
    enclosure: ['fence', 'yard', 'wall'], place: ['place', 'land'], palace: ['palace'], mill: ['mill'], garden: ['garden', 'vineyard', 'orchard'],
    camp: ['camp', 'tent'], ruin: ['ruin', 'ruins', 'wall'], dwelling: ['house', 'home'], clearing: ['clearing', 'meadow', 'field'], field: ['field', 'meadow', 'pasture'],
    plain: ['plain', 'grassland', 'meadow'], ford: ['ford', 'crossing', 'cross'], bridge: ['bridge'], mouth: ['mouth', 'delta'], port: ['harbour', 'port'],
    dam: ['dam', 'wall'], hill: ['hill', 'mountain'], valley: ['valley', 'gorge'], stream: ['stream', 'river'], spring: ['spring (water)', 'well'],
    island: ['island'], bay: ['bay', 'lagoon'], wood: ['forest', 'grove', 'wood'], rock: ['rock', 'stone', 'cliff'], cape: ['point (place)', 'head', 'nose'],
    gate: ['gate', 'door'], pass: ['pass (mountain)', 'gate'], lake: ['lake', 'pond'], marsh: ['marsh', 'swamp'], shore: ['shore', 'beach', 'coast'],
    land: ['land', 'country'], end: ['end', 'head'], road: ['road'], fair: ['peace', 'fortune', 'happiness', 'joy'],
});
// real head kinds that are another shape here, or another kind
const HEAD_SAME = dict({ virtue: 'fair', holy: 'church', estate: 'farmstead', view: 'hill', small: null, of: null, having: null, people: null });
const WATERY = new Set(['mouth', 'ford', 'bridge', 'port', 'stream', 'valley', 'spring', 'dam', 'lake', 'bay', 'shore', 'island', 'marsh']);

/** The words each kind of modifier is made of. */
const MOD_WORDS = dict({
    new: ['new'], old: ['old'], big: ['big', 'great'], small: ['small', 'little'], upper: ['upper', 'high'], lower: ['lower', 'low'], middle: ['middle'],
    high: ['high'], long: ['long'], broad: ['wide', 'broad'], deep: ['deep'], cold: ['cold'], warm: ['warm', 'hot'], dry: ['dry'], free: ['free', 'freedom'],
    fair: ['beautiful', 'good', 'bright', 'rich', 'sweet', 'peace', 'fortune'], north: ['north'], south: ['south'], east: ['east'], west: ['west'],
    white: ['white'], black: ['black'], red: ['red'], green: ['green'], blue: ['blue'], yellow: ['yellow'], grey: ['grey'],
    tree: ['oak', 'pine', 'birch', 'willow', 'cedar', 'apple', 'olive', 'palm (tree)', 'fig', 'bamboo', 'pear', 'nut'],
    plant: ['thorn', 'reed', 'broom', 'flower', 'rose', 'grass', 'moss', 'herb'], crop: ['wheat', 'barley', 'rice', 'flax', 'grape', 'cotton', 'tea', 'hemp', 'maize', 'honey'],
    animal: ['wolf', 'bear', 'deer', 'horse', 'bull', 'cow', 'sheep', 'goat', 'pig', 'fox', 'eagle', 'hawk', 'crow', 'swan', 'goose', 'fish', 'bee', 'boar',
        'lion', 'tiger', 'elephant', 'camel', 'buffalo', 'crocodile', 'parrot', 'owl', 'otter', 'duck'],
    stuff: ['salt', 'gold', 'silver', 'iron', 'copper', 'stone', 'sand', 'clay', 'amber', 'pearl', 'coal', 'limestone'],
    water: ['water', 'river', 'lake', 'sea', 'spring (water)'], hill: ['hill', 'mountain'], wood: ['forest', 'grove'], rock: ['rock', 'cliff', 'stone'],
    marsh: ['marsh', 'swamp'], title: ['king', 'queen', 'lord', 'prince', 'chief', 'emperor', 'priest', 'monk', 'knight'],
    people: ['farmer', 'peasant', 'shepherd', 'smith', 'fisherman', 'merchant', 'soldier', 'hunter', 'potter', 'settler', 'tribe'],
    holy: ['holy', 'god', 'saint'], church: ['temple', 'church', 'shrine'], mill: ['mill'], road: ['road'], bridge: ['bridge'], ford: ['cross'],
    fort: ['fortress', 'castle', 'tower'], farmstead: ['yard', 'fence'], market: ['market'], sun: ['sun', 'moon', 'star', 'sunshine'],
    number: ['two', 'three', 'seven', 'nine'], commemorative: ['victory', 'freedom', 'peace'], virtue: ['peace', 'fortune', 'happiness', 'hope (n)'],
    view: ['beautiful', 'bright'],
});
// a modifier the reader can't place (three in four on Earth): whose it was, which river, or an old word
const NAME_FROM = dict({ founder: 0.55, river: 0.25, word: 0.2 });
const OLD_WORDS = ['head', 'horn', 'tooth', 'stone', 'wall', 'gate', 'bridge', 'mill', 'well', 'fire', 'smoke', 'cloud', 'wind', 'snow', 'ice', 'sun', 'moon',
    'star', 'shadow', 'boat', 'bell', 'dog', 'cat', 'bird', 'snake', 'frog', 'mouse', 'spirit', 'giant', 'stranger', 'guest'];
const RIVER_QUALITY = ['white', 'black', 'red', 'green', 'yellow', 'blue', 'grey', 'big', 'long', 'wide', 'deep', 'cold', 'clear (sky)', 'bright', 'dark', 'swift', 'slow', 'quiet', 'sweet', 'bitter', 'muddy', 'little'];
const PEOPLE_WORDS = ['people', 'clan', 'tribe', 'family', 'son'];

/**
 * Real towns named the same way, the commonest readings of names that are
 * certain (no guesses): what each made name is shown beside.
 */
const LIKE = dict({
    'new+town': 'Newton, Neustadt, Yenişehir', 'new+village': 'Neudorf, Yeniköy, Nowa Wieś', 'new+fort': 'Newcastle, Newbury, Neuburg, Novgorod',
    'new+farmstead': 'Newton, Nyby', 'new+port': 'Newport, Neuhafen', 'new+house': 'Newhouse, Neuhaus', 'new+homestead': 'Newnham, Neuheim',
    'old+town': 'Altstadt, Eskişehir', 'old+fort': 'Aldborough, Altenburg, Starogard', 'old+village': 'Altdorf, Eskiköy',
    'north+farmstead': 'Norton, Northampton', 'south+farmstead': 'Sutton, Southampton', 'east+farmstead': 'Aston, Easton', 'west+farmstead': 'Weston',
    'north+town': 'Beijing (“northern capital”)', 'south+town': 'Nanjing (“southern capital”)', 'west+town': 'Westerstede', 'east+town': 'Dongcheng',
    'north+dwelling': 'Norwich', 'white+church': 'Whitchurch', 'white+town': 'Belgrade (“white city”), Akşehir', 'white+fort': 'Weißenburg, Akhisar',
    'white+house': 'Casablanca (“white house”)', 'black+lake': 'Blackpool, Karagöl', 'black+hill': 'Schwarzenberg, Montenegro, Karadağ', 'black+village': 'Karaköy',
    'red+hill': 'Redhill, Rothenberg, Kızıltepe', 'red+fort': 'Rothenburg', 'red+shore': 'Krasnoyarsk (“red bank”)', 'green+village': 'Yeşilköy',
    'green+hill': 'Grünberg, Zelena Hora', 'green+town': 'Zelenograd (“green town”)', 'tree+clearing': 'Oakley, Ashley', 'tree+hill': 'Eichenberg, Lindenberg, Matsuyama (“pine mountain”)',
    'tree+wood': 'Buchholz (“beech wood”)', 'tree+island': 'Lindau (“lime-tree isle”)', 'tree+field': 'Birkenfeld', 'tree+farmstead': 'Acton (“oak farm”), Thornton',
    'tree+ford': 'Ashford, Oakford', 'plant+clearing': 'Bromley (“broom clearing”)', 'plant+homestead': 'Farnham (“fern homestead”)',
    'crop+farmstead': 'Barton (“barley farm”)', 'animal+ford': 'Oxford, Swinford, Hertford, Schweinfurt', 'animal+hill': 'Swindon (“swine hill”), Wolfsberg',
    'animal+farmstead': 'Skipton (“sheep farm”), Swinton', 'animal+fort': 'Wolfsburg', 'animal+clearing': 'Hartley (“hart clearing”), Shipley',
    'animal+stream': 'Cranbrook', 'stuff+fort': 'Salzburg (“salt fort”)', 'stuff+stream': 'Saltburn', 'stuff+hill': 'Goldberg', 'stuff+rock': 'Kuroishi (“black stone”)',
    'title+farmstead': 'Kingston, Preston (“priests’ farm”)', 'title+hill': 'Königsberg, Montreal (“royal mount”)', 'title+town': 'Kaiserstadt, Ciudad Real',
    'people+farmstead': 'Charlton (“free peasants’ farm”), Bickerton (“beekeepers’ farm”)', 'people+homestead': 'Birmingham, Nottingham',
    'people+village': 'Shijiazhuang (“Shi family village”)', 'holy+well': 'Holywell', 'holy+town': 'Heiligenstadt', 'holy+ford': 'Tianjin (“heaven’s ford”)',
    'water+end': 'Gölbaşı (“lake head”), Subaşı', 'fair+town': 'Guangzhou (“broad prefecture”), Fuzhou (“fortune prefecture”)', 'fair+fair': 'Yongning (“lasting peace”), Sukamaju',
    'fair+hill': 'Fukuyama (“fortune mountain”), Beaumont (“fair hill”)', 'fair+field': 'Toyota (“rich field”), Belfeld', 'big+village': 'Büyükköy',
    'big+field': 'Ōta (“big field”)', 'small+village': 'Küçükköy', 'upper+farmstead': 'Upton', 'lower+town': 'Nizhnegorsk', 'high+farmstead': 'Higham',
    'broad+ford': 'Bradford (“broad ford”)', 'long+cape': 'Nagasaki (“long cape”)', 'broad+island': 'Hiroshima (“wide island”)', 'cold+spring': 'Caldwell',
    'middle+farmstead': 'Middleton', 'middle+town': 'Mittelstadt', 'church+village': 'Kirkby, Kirchdorf', 'mill+farmstead': 'Milton', 'mill+village': 'Mühldorf',
    'road+ford': 'Stratford (“street ford”)', 'name+ford': 'Chelmsford, Frankfurt (“Franks’ ford”)', 'name+mouth': 'Plymouth, Exmouth, Hankou (“mouth of the Han”)',
    'name+dam': 'Amsterdam, Rotterdam (dams on the Amstel and the Rotte)', 'name+bridge': 'Cambridge, Innsbruck (“Inn bridge”)', 'name+farmstead': 'Brighton (“Beorhthelm’s farm”)',
    'name+town': 'Ahmedabad (“Ahmad’s town”), Jamshedpur', 'name+fort': 'Peterborough, Edinburgh', 'name+homestead': 'Fulham, Mannheim',
    'name+village': 'Grimsby (“Grímr’s village”), Arnavutköy', 'name+field': 'Sheffield, Bielefeld', 'name+hill': 'Tekirdağ, Sancaktepe', 'name+spring': 'Aïn Témouchent',
    'name+cape': 'Ras al-Khaimah', 'name+church': 'Deir ez-Zor', 'name+market': 'Souk Ahras, Adapazarı', 'name+house': 'Dar Bouazza, Bayt Lahia',
    'name+valley': 'Wadi Musa (“Moses’ valley”)', 'name+shore': 'Luoyang (“north bank of the Luo”)', 'name+port': 'Portsmouth', 'name+island': 'Stockholm',
});
const LIKE_HEAD = dict({
    farmstead: 'Brighton, Luton', village: 'Derby, Düsseldorf, Kafr el-Sheikh', homestead: 'Birmingham, Mannheim', house: 'Mühlhausen, Bayt Lahia',
    fort: 'Salzburg, Gloucester, Akhisar', town: 'Hyderabad, Neustadt, Shahr-e Kord', market: 'Chipping Norton, Köping, Souk Ahras', church: 'Axminster, Kirkby, Deir ez-Zor',
    clearing: 'Oakley, Wernigerode', field: 'Sheffield, Bielefeld, Toyota', plain: 'Bornova, Narashino', ford: 'Oxford, Erfurt, Tianjin', bridge: 'Cambridge, Innsbruck, Brugge',
    mouth: 'Plymouth, Hankou, Ust-Kut', port: 'Newport, Bremerhaven, Marsa Alam', dam: 'Amsterdam, Rotterdam', hill: 'Lindenberg, Matsuyama, Tekirdağ',
    valley: 'Ljusdal, Wadi Musa', stream: 'Göksu, Hayakawa, Birkenbach', spring: 'Wells, Aïn Témouchent, Pınarbaşı', island: 'Hiroshima, Lindau, Stockholm',
    bay: 'Reykjavík, Narvik', wood: 'Buchholz, Lyndhurst', rock: 'Çankaya, Kuroishi', cape: 'Nagasaki, Ras Tanura', gate: 'Shimonoseki, Bab Ezzouar',
    lake: 'Windermere, Bingöl', marsh: 'Fujisawa, Moosburg', shore: 'Yokohama, Luoyang', land: 'Oosterland (“east land”)', end: 'Gölbaşı (“lake head”)',
    fair: 'Dar es Salaam (“abode of peace”), Xi’an (“western peace”)', camp: 'Daying (“big camp”)', place: 'Bristol (“bridge place”), Padstow',
    palace: 'Saray (“palace”), Ksar el-Kebir', garden: 'Baumgarten (“tree garden”), Weingarten', mill: 'Milton (“mill farm”), Mühlhausen', enclosure: 'Tamworth, Worthing',
    dwelling: 'Norwich, Ipswich', pass: 'Shimonoseki (“lower barrier”)', ruin: 'Ören (“ruin”)',
});
const LIKE_SIMPLEX = dict({
    spring: 'Wells, Çeşme (“fountain”)', fort: 'Bury, Kale (“fort”), Al Burj (“the tower”)', clearing: 'Leigh', place: 'Stoke', stream: 'El Oued (“the river”)',
    gate: 'Al Bab (“the gate”)', hill: 'At Tall (“the hill”)', port: 'La Marsa (“the harbour”)', house: 'Konak (“mansion”)', town: 'Medina (“the town”)',
    island: 'Shima (“island”), Holm (“islet”)',
});
const LIKE_SHAPE = dict({
    possessive: 'Ivanovo (“Ivan’s”), Petrovka', nature: 'Berezovka (“birch place”), Robledo (“oak grove”), Çamlı (“with pines”)', people: 'Hastings (“Hæsta’s people”), Reading, Beni Suef', saint: 'St Albans, San Sebastián, Sidi Bel Abbès',
    again: 'Great Yarmouth, Nizhny Novgorod, Aşağı Karaman', simplex: 'Bath, Wells, Kale (“fort”)', person: 'Lázaro Cárdenas, Emiliano Zapata',
});

/** The country's naming habit: the two Earth traditions nearest its language in grammar, mixed 70:30. */
export function namingHabit(real, state, rng, primary = null) {
    const syn = state.syntax || {};
    const adj = syn.adjective === 'NAdj' ? 'NAdj' : 'AdjN';
    const gen = syn.genitive === 'NGen' ? 'NGen' : 'GenN';
    const build = state.paradigm?.categories?.type || 'fusional';
    const ranked = Object.entries(real.traditions)
        .map(([name, t]) => ({ name, t, score: 2 * (t.adjective === adj) + 2 * (t.genitive === gen) + (t.build === build) + rng.float(0, 1.6) }))
        .sort((a, b) => b.score - a.score);
    // (a colony is named first as Earth's settler countries name theirs, the United States or Latin America, then by its grammar)
    const first = primary && real.traditions[primary] ? { name: primary, t: real.traditions[primary] } : ranked[0];
    const mix = [{ ...first, share: 0.7 }, { ...ranked.find((r) => r.name !== first.name), share: 0.3 }];
    const blend = (get) => {
        const out = {};
        for (const { t, share } of mix) {
            const d = get(t) || {};
            const tot = Object.values(d).reduce((s, v) => s + v, 0) || 1;
            for (const [k, v] of Object.entries(d)) out[k] = (out[k] || 0) + share * v / tot;
        }
        return out;
    };
    const bands = {};
    for (const b of ['largest', 'large', 'middle', 'small']) {
        bands[b] = { shapes: blend((t) => t.bands[b].shapes), twoWords: mix.reduce((s, m) => s + m.share * m.t.bands[b].twoWords, 0) };
    }
    // the head curve: how much of the map the commonest head takes, the second, ... (England: -ton one name in six)
    const curve = [];
    for (const { t, share } of mix) {
        const counts = Object.values(t.headForms);
        const tot = counts.reduce((s, v) => s + v, 0) || 1;
        counts.forEach((v, i) => { curve[i] = (curve[i] || 0) + share * v / tot; });
    }
    // (a tradition with few compounds, as Russian's are mostly possessives, is filled out from the whole world's)
    const own = blend((t) => t.pairs);
    const world = real.world?.pairs || {};
    const wTot = Object.values(world).reduce((s, v) => s + v, 0) || 1;
    const pairs = {};
    for (const k of new Set([...Object.keys(own), ...Object.keys(world)])) pairs[k] = 0.6 * (own[k] || 0) + 0.4 * (world[k] || 0) / wTot;
    const heads = {};
    for (const [k, v] of Object.entries(pairs)) {
        const h = k.split('+')[1];
        const kind = h in HEAD_SAME ? HEAD_SAME[h] : h;
        if (kind && HEAD_WORDS[kind]) heads[kind] = (heads[kind] || 0) + v;
    }
    const modsOf = {};
    for (const [k, v] of Object.entries(pairs)) {
        const [m, h] = k.split('+');
        const kind = h in HEAD_SAME ? HEAD_SAME[h] : h;
        if (!kind || !HEAD_WORDS[kind]) continue;
        (modsOf[kind] ||= {})[m] = (modsOf[kind][m] || 0) + v;
    }
    return {
        traditions: mix.map((m) => ({ name: m.name, share: m.share })), bands, curve, heads, modsOf,
        quals: blend((t) => t.quals), repeats: mix.reduce((s, m) => s + m.share * m.t.repeats, 0),
    };
}

const capital = (s) => s.replace(/\p{L}/u, (c) => c.toUpperCase());

/**
 * A name in English letters only, as an English map prints a name written in
 * another Latin alphabet (São Paulo as Sao Paulo, Malmö as Malmo): the marks
 * taken off, the letters English lacks given their nearest (ŋ ng, ð th, ʃ sh),
 * the apostrophes and glottal stops dropped, a letter never three times running.
 */
const ENGLISH_LETTERS = dict({ 'ŋ': 'ng', 'ð': 'th', 'þ': 'th', 'θ': 'th', 'ʃ': 'sh', 'ʒ': 'zh', 'æ': 'ae', 'ø': 'o', 'œ': 'oe', 'ß': 'ss', 'ł': 'l', 'đ': 'd',
    'ħ': 'h', 'ı': 'i', 'ɛ': 'e', 'ɔ': 'o', 'ə': 'e', 'ɨ': 'i', 'ʉ': 'u', 'ɯ': 'u', 'ɑ': 'a', 'ɐ': 'a', 'χ': 'kh', 'ɣ': 'gh', 'ʁ': 'r', 'ɾ': 'r', 'ɹ': 'r',
    'ʎ': 'ly', 'ɲ': 'ny', 'ʋ': 'v', 'β': 'v', 'ɸ': 'f', 'ç': 'h', 'ɟ': 'j', 'ɡ': 'g', 'ɫ': 'l', 'ɬ': 'hl', 'ʂ': 'sh', 'ʐ': 'zh', 'ɕ': 'sh', 'ʑ': 'zh' });
export function englishName(name) {
    const words = String(name).replace(/[()]/g, ' ').split(/\s+/).map((w) => {
        let x = [...w.toLowerCase()].map((c) => ENGLISH_LETTERS[c] ?? c).join('');
        x = x.normalize('NFKD').replace(/[\u0300-\u036f]/g, '').replace(/[^a-z]/g, '').replace(/(.)\1\1+/g, '$1$1');
        return x ? x[0].toUpperCase() + x.slice(1) : '';
    }).filter(Boolean);
    return words.join(' ');
}
// a meaning as a map's reader would say it: "spring (water)" is a spring
const plain = (gloss) => String(gloss).replace(/\s*\([^)]*\)/g, '');
const draw = (rng, weights) => {
    const es = Object.entries(weights).filter(([, w]) => w > 0);
    let r = rng.float(0, es.reduce((s, [, w]) => s + w, 0));
    for (const [k, w] of es) if ((r -= w) < 0) return k;
    return es.length ? es[es.length - 1][0] : null;
};

/** A stage's words by meaning, the commoner where a meaning has two. */
function wordsOf(state) {
    const by = new Map();
    for (const e of state.entries) {
        if (e.retired || e.paradigm || e.restricted || !e.form?.length) continue;
        if (!['n', 'adj', 'num', 'v'].includes(e.pos)) continue;
        const had = by.get(e.gloss);
        if (!had || (e.rank ?? 999) < (had.rank ?? 999)) by.set(e.gloss, e);
    }
    return by;
}

/**
 * A stage of the language as a namer: its words, its favourite heads (ranked
 * on the real curve, each stage partly re-ranking the last, so each age has
 * its own commonest endings), and its founders.
 */
function namerAt(state, habit, rng, prevNoise, founders) {
    const words = wordsOf(state);
    const noise = {};
    const ranked = Object.entries(habit.heads)
        .map(([kind, w]) => {
            noise[kind] = 0.6 * (prevNoise?.[kind] ?? rng.gaussian(0, 1)) + 0.8 * rng.gaussian(0, 1);
            return { kind, key: Math.log(w) + 0.9 * noise[kind], word: (HEAD_WORDS[kind] || []).map((g) => words.get(g)).find(Boolean) };
        })
        .filter((h) => h.word)
        .sort((a, b) => b.key - a.key);
    const headWeights = {};
    ranked.forEach((h, i) => { headWeights[h.kind] = habit.curve[i] ?? habit.curve[habit.curve.length - 1] ?? 0.01; });
    const headWord = Object.fromEntries(ranked.map((h) => [h.kind, h.word]));
    const affix = (key) => (state.affixes || []).find((a) => a.key === key && a.form?.length) || null;
    return { state, words, headWeights, headWord, noise, founders, adjz: affix('ADJZ'), placeAffix: affix('PLACE'), coll: affix('COLL') };
}

/**
 * `count` place names for a language, biggest place first.
 *
 *   project     the language's family project (scripts/world.js projectInWorld)
 *   langId      the language the places speak now
 *   rng         a seeded stream
 *   real        data/real-toponymy.json: how Earth names its towns
 *   taken       Map of spellings already used (lower case) to where: 'canon' for DJ's canon towns (never repeated), else the
 *               country that made it (repeated only as Earth repeats names across a border, within the rate); added to
 *   country     this country's name, for that map
 *   foundersAt  (state) -> people of that stage to found towns: [{ form, spelling, family }] (lexicon/people.js makePeople)
 *
 * Returns { habit, rivers, names: [{ rank, name, ipa, meaning, shape, head, mod, like, coinedIn, coinedDepth, coinedSpelling,
 * worn, readable, founder, river, sameAs }] }.
 */
export function makePlaceNames(project, langId, rng, { count = 500, real, taken = new Map(), country = langId, foundersAt = null, transfers = null, namedLike = null } = {}) {
    const chain = lineageOf(project, langId);
    const target = project.stateOf(langId);
    if (!chain.length || !target || !real) return { habit: null, rivers: [], names: [] };
    const last = chain.length - 1;
    const habit = namingHabit(real, target, rng, namedLike);
    const nowWords = wordsOf(target);
    const pt = target.phonotactics;
    const spell = (form) => capital(target.romanisation.spell(form));
    const qualityFirst = target.syntax?.adjective !== 'NAdj';
    const ownerFirst = target.syntax?.genitive !== 'NGen';

    // each stage a namer, the oldest first so each age re-ranks the one before
    const namers = new Map();
    let prevNoise = null;
    for (let idx = 0; idx <= last; idx++) {
        const st = idx === last ? target : coiningState(project, chain[idx].id, langId);
        if (!st) continue;
        const n = namerAt(st, habit, rng, prevNoise, foundersAt ? foundersAt(st) : []);
        prevNoise = n.noise;
        namers.set(idx, n);
    }
    const stageIdx = (age) => {
        let idx = chain.length > 1 ? Math.round((1 - age) * last) : last;
        while (idx < last && !namers.has(idx)) idx++;
        return idx;
    };

    const clipAt = (st, form, n) => { const syl = syllabify(form, st.phonotactics); return syl.length <= n ? form : syl.slice(0, n).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]); };
    const joinAt = (st, ...forms) => repairClusters(repairHiatus(forms.flat(), st.phonotactics), st.phonotactics);
    const withAffix = (st, form, a) => (a.position === 'prefix' ? joinAt(st, a.form, form) : joinAt(st, form, a.form));
    // a name coined at a stage, carried down to now and worn by every sound change since
    const carry = (idx, form, namer) => {
        if (idx === last) return { form, steps: [] };
        return carryForward(project, form, chain[idx].id, langId, { rootId: `place:${wordToIpa(form)}`, phonotactics: namer.state.phonotactics, wear: true });
    };

    // --- the rivers first: the oldest names in any land --------------------------------------------
    const rivers = [];
    const nRivers = Math.max(6, Math.round(count / 35));
    for (let i = 0, tries = 0; rivers.length < nRivers && tries < nRivers * 15; tries++, i++) {
        const idx = stageIdx(Math.min(1, 0.8 + rng.float(0, 0.2)));
        const nm = namers.get(idx);
        const water = ['river', 'water', 'stream'].map((g) => nm.words.get(g)).find(Boolean);
        if (!water) continue;
        const kind = rng.float(0, 1);
        let form, meaning;
        if (kind < 0.3) { form = clipAt(nm.state, water.form, 2); meaning = `the ${plain(water.gloss)}`; }
        else {
            const pool = kind < 0.85 ? RIVER_QUALITY : [...MOD_WORDS.animal, ...MOD_WORDS.tree];
            const q = rng.pick(pool.map((g) => nm.words.get(g)).filter(Boolean));
            if (!q) continue;
            const qFirst = q.pos === 'adj' ? nm.state.syntax?.adjective !== 'NAdj' : nm.state.syntax?.genitive !== 'NGen';
            form = qFirst ? joinAt(nm.state, clipAt(nm.state, q.form, 1), clipAt(nm.state, water.form, 1)) : joinAt(nm.state, clipAt(nm.state, water.form, 1), clipAt(nm.state, q.form, 1));
            meaning = `${plain(q.gloss)} ${plain(water.gloss)}`;
        }
        const carried = carry(idx, form, nm);
        if (!carried.form?.length || carried.form.length < 2) continue;
        const name = spell(carried.form);
        if (rivers.some((r) => r.name === name) || taken.has(name.toLowerCase())) continue;
        rivers.push({ name, english: englishName(name), ipa: wordToIpa(carried.form), form: carried.form, coined: form, idx, meaning, coinedIn: chain[idx].name ?? chain[idx].id, coinedSpelling: capital(nm.state.romanisation.spell(form)) });
    }
    // a river's name as it was said at a stage (a town on it named then took it in that shape)
    const riverForms = new Map();
    const riverAt = (r, idx) => {
        if (idx <= r.idx) return r.coined;
        const k = `${r.name}@${idx}`;
        if (!riverForms.has(k)) riverForms.set(k, carryForward(project, r.coined, chain[r.idx].id, chain[idx].id, { rootId: `river:${r.name}`, phonotactics: namers.get(r.idx).state.phonotactics, wear: true }).form);
        return riverForms.get(k);
    };

    // --- the towns ------------------------------------------------------------------------------------
    const out = [];
    const byName = new Map();
    let repeats = 0, abroad = 0;
    const band = (rank) => { const f = rank / count; return f <= 0.02 ? 'largest' : f <= 0.10 ? 'large' : f <= 0.40 ? 'middle' : 'small'; };
    const wordFor = (nm, kind) => {
        const list = (MOD_WORDS[kind] || []).map((g) => nm.words.get(g)).filter(Boolean);
        return list.length ? rng.pick(list) : null;
    };
    // a modifier the reader can't place: someone's name, the river's, or an old word
    const nameMod = (nm, head, idx) => {
        const from = draw(rng, { ...NAME_FROM, river: WATERY.has(head) && rivers.length ? NAME_FROM.river : 0, word: head === 'fair' ? 0 : NAME_FROM.word });
        if (from === 'founder' && nm.founders.length) { const f = rng.pick(nm.founders); return { form: f.form, gloss: f.spelling, founder: f.spelling, noun: true }; }
        if (from === 'river' && rivers.length) { const r = rng.pick(rivers); return { form: riverAt(r, idx), gloss: `the ${r.name}`, river: r.name, noun: true }; }
        const e = rng.pick(OLD_WORDS.map((g) => nm.words.get(g)).filter(Boolean));
        return e ? { form: e.form, gloss: plain(e.gloss), noun: e.pos !== 'adj' } : null;
    };
    // modifier and head in the stage's order: a describing word where its adjectives go, a possessor where its possessors go
    const pairUp = (nm, mod, head, two) => {
        const st = nm.state;
        const first = mod.noun ? st.syntax?.genitive !== 'NGen' : st.syntax?.adjective !== 'NAdj';
        if (two) { const m = clipAt(st, mod.form, 3), h = clipAt(st, head.form, 3); return { words: first ? [m, h] : [h, m] }; }
        // fused: a head said short, as heads are (-ton, -köy, -pur), the name kept to three syllables or so
        const m = clipAt(st, mod.form, 2);
        const h = clipAt(st, head.form, syllabify(m, st.phonotactics).length >= 2 && rng.bool(0.5) ? 1 : 2);
        return { form: first ? joinAt(st, m, h) : joinAt(st, h, m) };
    };

    // a town's shape is drawn once and tried until it comes out (a shape that is hard to make is not made rarer for it)
    let want = null, attempts = 0;
    for (let tries = 0; out.length < count && tries < count * 100; tries++) {
        const rank = out.length + 1;
        const b = band(rank);
        const hb = habit.bands[b];
        if (!want || attempts >= 16) {
            // a colony's town named after one at home, as often as Earth's settler countries do (Boston, Perth, Córdoba)
            if (transfers?.sources?.length && rng.bool(transfers.bands[b] || 0)) { want = { shape: 'transfer', opaque: false }; attempts = 0; }
        }
        if (want?.shape === 'transfer') {
            attempts++;
            if (attempts > 16) { want = null; continue; }
            const src = transfers.sources[Number(draw(rng, Object.fromEntries(transfers.sources.map((x, i) => [i, x.weight]))))];
            // mostly from the homeland's smaller towns; its biggest (DJ's canon lists) about two times in five
            const fromCanon = !src.made?.length || rng.bool(transfers.fromTop10 ?? 0.4);
            const list = fromCanon ? src.canon : src.made;
            const cand = list?.length ? rng.pick(list) : null;
            if (!cand?.name) continue;
            let name = cand.name, ipa = cand.ipa || '', english = cand.english || englishName(cand.name);
            const newWord = nowWords.get('new');
            const made = newWord && rng.bool(transfers.newShare ?? 0.03);
            if (made) {
                const nw = spell(clipAt(target, newWord.form, 2));
                name = qualityFirst ? `${nw} ${name}` : `${name} ${nw}`;
                ipa = qualityFirst ? `${wordToIpa(newWord.form)} ${ipa}` : `${ipa} ${wordToIpa(newWord.form)}`;
                english = englishName(qualityFirst ? `${nw} ${english}` : `${english} ${nw}`);
            }
            const key = name.toLowerCase();
            if (byName.has(key) || transfers.ownCanon?.has(key)) continue;
            byName.set(key, rank);
            if (!taken.has(key)) taken.set(key, country);
            out.push({ rank, name, english, ipa: ipa.trim(), coinedIn: `${src.nation} (copied)`, coinedDepth: 0, coinedSpelling: cand.name, worn: false, readable: true,
                meaning: fromCanon ? `${made ? 'new ' : ''}${cand.name}, after the city in ${src.nation}`
                    : `${made ? 'new ' : ''}${cand.name}, after the made town in ${src.nation} (no. ${cand.rank}${cand.meaning ? `, “${cand.meaning}”` : ''})`,
                shape: 'transfer', head: null, mod: made ? 'new' : null, like: made ? 'New Plymouth, New Glasgow, New Braunfels' : 'Boston, Perth, London (Ontario), Córdoba (Argentina)',
                from: { nation: src.nation, name: cand.name, canon: fromCanon } });
            want = null;
            continue;
        }
        if (!want || attempts >= 16) {
            let s = draw(rng, hb.shapes);
            // past reading: coined long ago and worn since (about half of Earth's names, at every size); readable: coined lately
            const opaque = s === 'opaque';
            if (opaque) s = draw(rng, { compound: 0.7, simplex: 0.12, people: 0.1, possessive: 0.08 });
            if ((s === 'again' && out.length < 8) || (s === 'person' && !foundersAt)) s = 'compound';
            want = { shape: s, opaque };
            attempts = 0;
        }
        attempts++;
        const { shape, opaque } = want;
        const age = opaque ? 0.5 + rng.float(0, 0.5) : rng.bool(0.6) ? 0 : rng.float(0, 0.3);
        const idx = stageIdx(age);
        const nm = namers.get(idx);
        if (!nm) continue;
        const st = nm.state;
        let coined = null;
        if (shape === 'compound') {
            const head = draw(rng, nm.headWeights);
            const hw = head && nm.headWord[head];
            if (!hw) continue;
            const modKind = draw(rng, habit.modsOf[head] || { name: 1 }) || 'name';
            let mod;
            if (modKind === 'name' || modKind === 'person') mod = nameMod(nm, head, idx);
            else { const e = wordFor(nm, modKind); mod = e && { form: e.form, gloss: plain(e.gloss), noun: e.pos !== 'adj' }; }
            if (!mod || mod.form === hw.form) continue;
            const fixed = (hb.shapes.again || 0) + (hb.shapes.saint || 0) + (hb.shapes.person || 0);
            const two = rng.bool(Math.max(0, Math.min(0.8, (hb.twoWords - fixed) / Math.max(0.2, 1 - fixed))));
            const made = pairUp(nm, mod, hw, two);
            const hg = head === 'ford' ? 'ford' : plain(hw.gloss);
            const meaning = mod.founder ? `${mod.gloss}’s ${hg}` : mod.river ? `${hg} of ${mod.gloss}` : `${mod.gloss} ${hg}`;
            coined = { ...made, meaning, head, mod: modKind === 'person' ? 'name' : modKind, founder: mod.founder, river: mod.river, headWord: hw };
        } else if (shape === 'simplex') {
            const head = draw(rng, nm.headWeights);
            const hw = head && nm.headWord[head];
            if (!hw) continue;
            coined = { form: clipAt(st, hw.form, 3), meaning: `the ${plain(hw.gloss)}`, head, headWord: hw };
        } else if (shape === 'possessive') {
            // someone's (Ivanovo), or with a thing (Çamlı "with pines", Berezovka "birch place")
            const own = nm.founders.length && rng.bool(0.65);
            const a = own ? nm.adjz : (nm.placeAffix || nm.coll || nm.adjz);
            if (!a) continue;
            if (own) { const f = rng.pick(nm.founders); coined = { form: withAffix(st, clipAt(st, f.form, 3), a), meaning: `${f.spelling}’s`, founder: f.spelling, head: 'place', affix: a }; }
            else {
                const e = wordFor(nm, rng.pick(['tree', 'tree', 'plant', 'animal', 'stuff', 'crop']));
                if (!e) continue;
                coined = { form: withAffix(st, clipAt(st, e.form, 2), a), meaning: a.key === 'ADJZ' ? `of the ${plain(e.gloss)}s` : `${plain(e.gloss)} place`, head: 'place', mod: 'nature', affix: a };
            }
        } else if (shape === 'people') {
            // someone's people (Hastings, Beni Suef)
            const pw = PEOPLE_WORDS.map((g) => nm.words.get(g)).find(Boolean);
            if (!pw || !nm.founders.length) continue;
            const f = rng.pick(nm.founders);
            const made = pairUp(nm, { form: f.form, noun: true }, pw, rng.bool(Math.max(0, Math.min(0.8, hb.twoWords))));
            coined = { ...made, meaning: `${f.spelling}’s ${plain(pw.gloss)}`, founder: f.spelling, head: 'people', headWord: pw };
        } else if (shape === 'saint') {
            const sw = ['saint', 'holy'].map((g) => nowWords.get(g)).find(Boolean);
            if (!sw || !nm.founders.length) continue;
            const f = rng.pick(nm.founders);
            // (a saint's name is said as it is now, the word for saint before it: San Sebastián, Sidi Bel Abbès)
            const nameNow = `${spell(clipAt(target, sw.form, 2))} ${f.spelling}`;
            coined = { now: nameNow, ipa: `${wordToIpa(clipAt(target, sw.form, 2))} ${wordToIpa(f.form)}`, meaning: `${plain(sw.gloss)} ${f.spelling}`, founder: f.spelling, head: 'church' };
        } else if (shape === 'person') {
            const fams = (namers.get(last)?.founders || []).filter((p) => p.family);
            if (!fams.length) continue;
            const f = rng.pick(fams);
            coined = { now: `${f.spelling} ${f.family.spelling}`, ipa: `${wordToIpa(f.form)} ${f.family.ipa}`, meaning: `after ${f.spelling} ${f.family.spelling}`, founder: f.spelling, head: 'person' };
        } else if (shape === 'again') {
            // a qualifier on a bigger town's name, said as it is now (Great Yarmouth, Nizhny Novgorod)
            const base = out.filter((r) => !['again', 'saint', 'person'].includes(r.shape))[Math.floor(rng.float(0, Math.min(out.length, Math.max(8, out.length * 0.6))))];
            const qk = draw(rng, habit.quals);
            const qw = base && qk && (qk === 'spring' ? nowWords.get('spring (water)') : (MOD_WORDS[qk] || []).map((g) => nowWords.get(g)).find(Boolean));
            if (!qw) continue;
            const q = spell(clipAt(target, qw.form, 2));
            const qFirst = qw.pos === 'adj' ? qualityFirst : ownerFirst;
            coined = { now: qFirst ? `${q} ${base.name}` : `${base.name} ${q}`, ipa: qFirst ? `${wordToIpa(qw.form)} ${base.ipa}` : `${base.ipa} ${wordToIpa(qw.form)}`,
                meaning: `${plain(qw.gloss)} ${base.name}`, head: base.head, mod: qk, of: base.rank };
        }
        if (!coined) continue;

        let row;
        if (coined.now) {
            row = { name: coined.now, ipa: coined.ipa, coinedIn: target.node?.name ?? langId, coinedDepth: 0, coinedSpelling: coined.now, worn: false, readable: true };
        } else {
            const parts = coined.words || [coined.form];
            const carried = parts.map((f) => carry(idx, f, nm));
            if (carried.some((c) => !c.form?.length || c.form.length < 2) || carried.reduce((s, c) => s + c.form.length, 0) > 14) continue;
            const name = carried.map((c) => spell(c.form)).join(' ');
            // readable: the head's word as it is now still shows in the name (Newton, where Eoforwic is York)
            const hNow = coined.headWord && nowWords.get(coined.headWord.gloss);
            const shows = (form) => { const t = target.romanisation.spell(form).toLowerCase(); return t.length >= 2 && name.toLowerCase().includes(t); };
            // (a possessive reads while its ending does: Ivanov-o, Petrov-ka)
            const aNow = coined.affix && (target.affixes || []).find((x) => x.key === coined.affix.key && x.form?.length);
            const readable = idx === last || (!!hNow && shows(clipAt(target, hNow.form, 1))) || (!!aNow && aNow.form.length >= 2 && shows(aNow.form));
            row = { name, ipa: carried.map((c) => wordToIpa(c.form)).join(' '), coinedIn: chain[idx].name ?? chain[idx].id, coinedDepth: +(1 - idx / Math.max(1, last)).toFixed(2),
                coinedSpelling: parts.map((f) => capital(st.romanisation.spell(f))).join(' '), worn: carried.some((c) => c.steps.length >= 2), readable };
        }
        // past reading where Earth's would be, readable where Earth's are (after enough tries, whichever comes)
        if (attempts < 12 && row.readable === opaque) continue;
        const key = row.name.toLowerCase();
        if (row.name.length < 3 || row.name.length > 22 || /(\p{L})\1\1/u.test(key)) continue;
        // the same name twice in a country, at Earth's rate (Newton, Neustadt), and never one used elsewhere or by a canon town
        let sameAs = null;
        if (byName.has(key)) {
            if (b === 'largest' || repeats >= habit.repeats * count * 0.5 || ['again', 'saint', 'person'].includes(shape)) continue;
            sameAs = byName.get(key);
            repeats++;
        } else if (taken.has(key)) {
            // (a neighbour's name: Earth repeats names across borders where a language is shared, Frankfurt, Novoselivka)
            if (taken.get(key) === 'canon' || b === 'largest' || abroad >= habit.repeats * count * 0.5 || ['again', 'saint', 'person'].includes(shape)) continue;
            abroad++;
            row.alsoIn = taken.get(key);
        }
        row.english = englishName(row.name);
        if (sameAs && rivers.length && rng.bool(0.3)) { const rv = rng.pick(rivers); row.name = `${row.name} (${rv.name})`; row.english = `${row.english} (${englishName(rv.name)})`; }
        if (!sameAs) { byName.set(key, rank); if (!taken.has(key)) taken.set(key, country); }
        const like = shape === 'compound' ? LIKE[`${coined.mod || 'name'}+${coined.head}`] || LIKE_HEAD[coined.head] || ''
            : shape === 'simplex' ? LIKE_SIMPLEX[coined.head] || 'Bath (“baths”), Wells (“springs”), Kale (“fort”)'
                : shape === 'possessive' && coined.mod === 'nature' ? LIKE_SHAPE.nature : LIKE_SHAPE[shape] || '';
        out.push({ rank, ...row, meaning: coined.meaning, shape, head: coined.head, mod: coined.mod || (shape === 'compound' ? 'name' : null), like,
            ...(coined.founder ? { founder: coined.founder } : {}), ...(coined.river ? { river: coined.river } : {}), ...(sameAs ? { sameAs } : {}), ...(coined.of ? { of: coined.of } : {}) });
        want = null;
    }
    return { habit: { traditions: habit.traditions, repeats: +habit.repeats.toFixed(3) }, rivers: rivers.map(({ form, coined, idx, ...r }) => r), names: out };
}
