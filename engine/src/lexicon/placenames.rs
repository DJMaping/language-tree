//! js/engine/lexicon/placenames.js: place names in bulk, named the way Earth's towns are named (the mix of shapes,
//! the head curve, modifiers, opaque names coined at older stages and carried down, repeats, rivers first).
//!
//! One JS quirk is kept on purpose: a modifier is refused when it is the very same array as the head's form
//! (`mod.form === hw.form`, identity, not equality). Forms carry a `FormId` for that: an entry's form is
//! `state.form_ids[i]` where the state was recorded with them (scripts/engine-parity/projrec.mjs, which numbers JS
//! arrays by identity, so two stages sharing an unchanged word's array share its id), else its own (state, index);
//! anything built here is `Fresh`, equal to nothing.
use crate::features::word_to_ipa;
use crate::js::{len16, to_fixed, JsStr};
use crate::jsmath;
use crate::lexicon::names::{coining_state, NameState, Node, Project};
use crate::lexicon::toponyms::{carry_forward, lineage_of};
use crate::phonology::phonotactics::{repair_clusters, repair_hiatus, syllabify, PtView};
use crate::rng::Rng;
use crate::types::{Entry, Ph, Phoneme};
use crate::unicode::{is_letter, nfkd};
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use crate::fx::HashMap;
use std::rc::Rc;
use std::sync::Arc;

type Table = &'static [(&'static str, &'static [&'static str])];

/// The words each kind of head is made of: the first the language has.
pub const HEAD_WORDS: Table = &[
    ("farmstead", &["farm", "yard", "fence", "courtyard"]), ("village", &["village"]), ("homestead", &["home", "house"]), ("house", &["house", "hut", "shelter", "inn"]),
    ("fort", &["fortress", "castle", "tower", "wall"]), ("town", &["town", "city"]), ("market", &["market", "square (town)"]), ("church", &["temple", "church", "shrine", "chapel"]),
    ("enclosure", &["fence", "yard", "wall"]), ("place", &["place", "land"]), ("palace", &["palace"]), ("mill", &["mill"]), ("garden", &["garden", "vineyard", "orchard"]),
    ("camp", &["camp", "tent"]), ("ruin", &["ruin", "ruins", "wall"]), ("dwelling", &["house", "home"]), ("clearing", &["clearing", "meadow", "field"]), ("field", &["field", "meadow", "pasture"]),
    ("plain", &["plain", "grassland", "meadow"]), ("ford", &["ford", "crossing", "cross"]), ("bridge", &["bridge"]), ("mouth", &["mouth", "delta"]), ("port", &["harbour", "port"]),
    ("dam", &["dam", "wall"]), ("hill", &["hill", "mountain"]), ("valley", &["valley", "gorge"]), ("stream", &["stream", "river"]), ("spring", &["spring (water)", "well"]),
    ("island", &["island"]), ("bay", &["bay", "lagoon"]), ("wood", &["forest", "grove", "wood"]), ("rock", &["rock", "stone", "cliff"]), ("cape", &["point (place)", "head", "nose"]),
    ("gate", &["gate", "door"]), ("pass", &["pass (mountain)", "gate"]), ("lake", &["lake", "pond"]), ("marsh", &["marsh", "swamp"]), ("shore", &["shore", "beach", "coast"]),
    ("land", &["land", "country"]), ("end", &["end", "head"]), ("road", &["road"]), ("fair", &["peace", "fortune", "happiness", "joy"]),
];
/// Real head kinds that are another shape here, or another kind (`None` is `null`).
pub const HEAD_SAME: &[(&str, Option<&str>)] = &[("virtue", Some("fair")), ("holy", Some("church")), ("estate", Some("farmstead")), ("view", Some("hill")),
    ("small", None), ("of", None), ("having", None), ("people", None)];
pub const WATERY: &[&str] = &["mouth", "ford", "bridge", "port", "stream", "valley", "spring", "dam", "lake", "bay", "shore", "island", "marsh"];

/// The words each kind of modifier is made of.
pub const MOD_WORDS: Table = &[
    ("new", &["new"]), ("old", &["old"]), ("big", &["big", "great"]), ("small", &["small", "little"]), ("upper", &["upper", "high"]), ("lower", &["lower", "low"]), ("middle", &["middle"]),
    ("high", &["high"]), ("long", &["long"]), ("broad", &["wide", "broad"]), ("deep", &["deep"]), ("cold", &["cold"]), ("warm", &["warm", "hot"]), ("dry", &["dry"]), ("free", &["free", "freedom"]),
    ("fair", &["beautiful", "good", "bright", "rich", "sweet", "peace", "fortune"]), ("north", &["north"]), ("south", &["south"]), ("east", &["east"]), ("west", &["west"]),
    ("white", &["white"]), ("black", &["black"]), ("red", &["red"]), ("green", &["green"]), ("blue", &["blue"]), ("yellow", &["yellow"]), ("grey", &["grey"]),
    ("tree", &["oak", "pine", "birch", "willow", "cedar", "apple", "olive", "palm (tree)", "fig", "bamboo", "pear", "nut"]),
    ("plant", &["thorn", "reed", "broom", "flower", "rose", "grass", "moss", "herb"]), ("crop", &["wheat", "barley", "rice", "flax", "grape", "cotton", "tea", "hemp", "maize", "honey"]),
    ("animal", &["wolf", "bear", "deer", "horse", "bull", "cow", "sheep", "goat", "pig", "fox", "eagle", "hawk", "crow", "swan", "goose", "fish", "bee", "boar",
        "lion", "tiger", "elephant", "camel", "buffalo", "crocodile", "parrot", "owl", "otter", "duck"]),
    ("stuff", &["salt", "gold", "silver", "iron", "copper", "stone", "sand", "clay", "amber", "pearl", "coal", "limestone"]),
    ("water", &["water", "river", "lake", "sea", "spring (water)"]), ("hill", &["hill", "mountain"]), ("wood", &["forest", "grove"]), ("rock", &["rock", "cliff", "stone"]),
    ("marsh", &["marsh", "swamp"]), ("title", &["king", "queen", "lord", "prince", "chief", "emperor", "priest", "monk", "knight"]),
    ("people", &["farmer", "peasant", "shepherd", "smith", "fisherman", "merchant", "soldier", "hunter", "potter", "settler", "tribe"]),
    ("holy", &["holy", "god", "saint"]), ("church", &["temple", "church", "shrine"]), ("mill", &["mill"]), ("road", &["road"]), ("bridge", &["bridge"]), ("ford", &["cross"]),
    ("fort", &["fortress", "castle", "tower"]), ("farmstead", &["yard", "fence"]), ("market", &["market"]), ("sun", &["sun", "moon", "star", "sunshine"]),
    ("number", &["two", "three", "seven", "nine"]), ("commemorative", &["victory", "freedom", "peace"]), ("virtue", &["peace", "fortune", "happiness", "hope (n)"]),
    ("view", &["beautiful", "bright"]),
];
/// A modifier the reader can't place: whose it was, which river, or an old word.
pub const NAME_FROM: [(&str, f64); 3] = [("founder", 0.55), ("river", 0.25), ("word", 0.2)];
pub const OLD_WORDS: &[&str] = &["head", "horn", "tooth", "stone", "wall", "gate", "bridge", "mill", "well", "fire", "smoke", "cloud", "wind", "snow", "ice", "sun", "moon",
    "star", "shadow", "boat", "bell", "dog", "cat", "bird", "snake", "frog", "mouse", "spirit", "giant", "stranger", "guest"];
pub const RIVER_QUALITY: &[&str] = &["white", "black", "red", "green", "yellow", "blue", "grey", "big", "long", "wide", "deep", "cold", "clear (sky)", "bright", "dark", "swift", "slow", "quiet", "sweet", "bitter", "muddy", "little"];
pub const PEOPLE_WORDS: &[&str] = &["people", "clan", "tribe", "family", "son"];

/// Real towns named the same way.
pub const LIKE: &[(&str, &str)] = &[
    ("new+town", "Newton, Neustadt, Yenişehir"), ("new+village", "Neudorf, Yeniköy, Nowa Wieś"), ("new+fort", "Newcastle, Newbury, Neuburg, Novgorod"),
    ("new+farmstead", "Newton, Nyby"), ("new+port", "Newport, Neuhafen"), ("new+house", "Newhouse, Neuhaus"), ("new+homestead", "Newnham, Neuheim"),
    ("old+town", "Altstadt, Eskişehir"), ("old+fort", "Aldborough, Altenburg, Starogard"), ("old+village", "Altdorf, Eskiköy"),
    ("north+farmstead", "Norton, Northampton"), ("south+farmstead", "Sutton, Southampton"), ("east+farmstead", "Aston, Easton"), ("west+farmstead", "Weston"),
    ("north+town", "Beijing (“northern capital”)"), ("south+town", "Nanjing (“southern capital”)"), ("west+town", "Westerstede"), ("east+town", "Dongcheng"),
    ("north+dwelling", "Norwich"), ("white+church", "Whitchurch"), ("white+town", "Belgrade (“white city”), Akşehir"), ("white+fort", "Weißenburg, Akhisar"),
    ("white+house", "Casablanca (“white house”)"), ("black+lake", "Blackpool, Karagöl"), ("black+hill", "Schwarzenberg, Montenegro, Karadağ"), ("black+village", "Karaköy"),
    ("red+hill", "Redhill, Rothenberg, Kızıltepe"), ("red+fort", "Rothenburg"), ("red+shore", "Krasnoyarsk (“red bank”)"), ("green+village", "Yeşilköy"),
    ("green+hill", "Grünberg, Zelena Hora"), ("green+town", "Zelenograd (“green town”)"), ("tree+clearing", "Oakley, Ashley"), ("tree+hill", "Eichenberg, Lindenberg, Matsuyama (“pine mountain”)"),
    ("tree+wood", "Buchholz (“beech wood”)"), ("tree+island", "Lindau (“lime-tree isle”)"), ("tree+field", "Birkenfeld"), ("tree+farmstead", "Acton (“oak farm”), Thornton"),
    ("tree+ford", "Ashford, Oakford"), ("plant+clearing", "Bromley (“broom clearing”)"), ("plant+homestead", "Farnham (“fern homestead”)"),
    ("crop+farmstead", "Barton (“barley farm”)"), ("animal+ford", "Oxford, Swinford, Hertford, Schweinfurt"), ("animal+hill", "Swindon (“swine hill”), Wolfsberg"),
    ("animal+farmstead", "Skipton (“sheep farm”), Swinton"), ("animal+fort", "Wolfsburg"), ("animal+clearing", "Hartley (“hart clearing”), Shipley"),
    ("animal+stream", "Cranbrook"), ("stuff+fort", "Salzburg (“salt fort”)"), ("stuff+stream", "Saltburn"), ("stuff+hill", "Goldberg"), ("stuff+rock", "Kuroishi (“black stone”)"),
    ("title+farmstead", "Kingston, Preston (“priests’ farm”)"), ("title+hill", "Königsberg, Montreal (“royal mount”)"), ("title+town", "Kaiserstadt, Ciudad Real"),
    ("people+farmstead", "Charlton (“free peasants’ farm”), Bickerton (“beekeepers’ farm”)"), ("people+homestead", "Birmingham, Nottingham"),
    ("people+village", "Shijiazhuang (“Shi family village”)"), ("holy+well", "Holywell"), ("holy+town", "Heiligenstadt"), ("holy+ford", "Tianjin (“heaven’s ford”)"),
    ("water+end", "Gölbaşı (“lake head”), Subaşı"), ("fair+town", "Guangzhou (“broad prefecture”), Fuzhou (“fortune prefecture”)"), ("fair+fair", "Yongning (“lasting peace”), Sukamaju"),
    ("fair+hill", "Fukuyama (“fortune mountain”), Beaumont (“fair hill”)"), ("fair+field", "Toyota (“rich field”), Belfeld"), ("big+village", "Büyükköy"),
    ("big+field", "Ōta (“big field”)"), ("small+village", "Küçükköy"), ("upper+farmstead", "Upton"), ("lower+town", "Nizhnegorsk"), ("high+farmstead", "Higham"),
    ("broad+ford", "Bradford (“broad ford”)"), ("long+cape", "Nagasaki (“long cape”)"), ("broad+island", "Hiroshima (“wide island”)"), ("cold+spring", "Caldwell"),
    ("middle+farmstead", "Middleton"), ("middle+town", "Mittelstadt"), ("church+village", "Kirkby, Kirchdorf"), ("mill+farmstead", "Milton"), ("mill+village", "Mühldorf"),
    ("road+ford", "Stratford (“street ford”)"), ("name+ford", "Chelmsford, Frankfurt (“Franks’ ford”)"), ("name+mouth", "Plymouth, Exmouth, Hankou (“mouth of the Han”)"),
    ("name+dam", "Amsterdam, Rotterdam (dams on the Amstel and the Rotte)"), ("name+bridge", "Cambridge, Innsbruck (“Inn bridge”)"), ("name+farmstead", "Brighton (“Beorhthelm’s farm”)"),
    ("name+town", "Ahmedabad (“Ahmad’s town”), Jamshedpur"), ("name+fort", "Peterborough, Edinburgh"), ("name+homestead", "Fulham, Mannheim"),
    ("name+village", "Grimsby (“Grímr’s village”), Arnavutköy"), ("name+field", "Sheffield, Bielefeld"), ("name+hill", "Tekirdağ, Sancaktepe"), ("name+spring", "Aïn Témouchent"),
    ("name+cape", "Ras al-Khaimah"), ("name+church", "Deir ez-Zor"), ("name+market", "Souk Ahras, Adapazarı"), ("name+house", "Dar Bouazza, Bayt Lahia"),
    ("name+valley", "Wadi Musa (“Moses’ valley”)"), ("name+shore", "Luoyang (“north bank of the Luo”)"), ("name+port", "Portsmouth"), ("name+island", "Stockholm"),
];
pub const LIKE_HEAD: &[(&str, &str)] = &[
    ("farmstead", "Brighton, Luton"), ("village", "Derby, Düsseldorf, Kafr el-Sheikh"), ("homestead", "Birmingham, Mannheim"), ("house", "Mühlhausen, Bayt Lahia"),
    ("fort", "Salzburg, Gloucester, Akhisar"), ("town", "Hyderabad, Neustadt, Shahr-e Kord"), ("market", "Chipping Norton, Köping, Souk Ahras"), ("church", "Axminster, Kirkby, Deir ez-Zor"),
    ("clearing", "Oakley, Wernigerode"), ("field", "Sheffield, Bielefeld, Toyota"), ("plain", "Bornova, Narashino"), ("ford", "Oxford, Erfurt, Tianjin"), ("bridge", "Cambridge, Innsbruck, Brugge"),
    ("mouth", "Plymouth, Hankou, Ust-Kut"), ("port", "Newport, Bremerhaven, Marsa Alam"), ("dam", "Amsterdam, Rotterdam"), ("hill", "Lindenberg, Matsuyama, Tekirdağ"),
    ("valley", "Ljusdal, Wadi Musa"), ("stream", "Göksu, Hayakawa, Birkenbach"), ("spring", "Wells, Aïn Témouchent, Pınarbaşı"), ("island", "Hiroshima, Lindau, Stockholm"),
    ("bay", "Reykjavík, Narvik"), ("wood", "Buchholz, Lyndhurst"), ("rock", "Çankaya, Kuroishi"), ("cape", "Nagasaki, Ras Tanura"), ("gate", "Shimonoseki, Bab Ezzouar"),
    ("lake", "Windermere, Bingöl"), ("marsh", "Fujisawa, Moosburg"), ("shore", "Yokohama, Luoyang"), ("land", "Oosterland (“east land”)"), ("end", "Gölbaşı (“lake head”)"),
    ("fair", "Dar es Salaam (“abode of peace”), Xi’an (“western peace”)"), ("camp", "Daying (“big camp”)"), ("place", "Bristol (“bridge place”), Padstow"),
    ("palace", "Saray (“palace”), Ksar el-Kebir"), ("garden", "Baumgarten (“tree garden”), Weingarten"), ("mill", "Milton (“mill farm”), Mühlhausen"), ("enclosure", "Tamworth, Worthing"),
    ("dwelling", "Norwich, Ipswich"), ("pass", "Shimonoseki (“lower barrier”)"), ("ruin", "Ören (“ruin”)"),
];
pub const LIKE_SIMPLEX: &[(&str, &str)] = &[
    ("spring", "Wells, Çeşme (“fountain”)"), ("fort", "Bury, Kale (“fort”), Al Burj (“the tower”)"), ("clearing", "Leigh"), ("place", "Stoke"), ("stream", "El Oued (“the river”)"),
    ("gate", "Al Bab (“the gate”)"), ("hill", "At Tall (“the hill”)"), ("port", "La Marsa (“the harbour”)"), ("house", "Konak (“mansion”)"), ("town", "Medina (“the town”)"),
    ("island", "Shima (“island”), Holm (“islet”)"),
];
pub const LIKE_SHAPE: &[(&str, &str)] = &[
    ("possessive", "Ivanovo (“Ivan’s”), Petrovka"), ("nature", "Berezovka (“birch place”), Robledo (“oak grove”), Çamlı (“with pines”)"), ("people", "Hastings (“Hæsta’s people”), Reading, Beni Suef"),
    ("saint", "St Albans, San Sebastián, Sidi Bel Abbès"), ("again", "Great Yarmouth, Nizhny Novgorod, Aşağı Karaman"), ("simplex", "Bath, Wells, Kale (“fort”)"), ("person", "Lázaro Cárdenas, Emiliano Zapata"),
];

fn lookup<T: Copy>(t: &[(&str, T)], k: &str) -> Option<T> { t.iter().find(|(x, _)| *x == k).map(|(_, v)| *v) }
fn head_words(kind: &str) -> &'static [&'static str] { lookup(HEAD_WORDS, kind).unwrap_or(&[]) }
fn mod_words(kind: &str) -> &'static [&'static str] { lookup(MOD_WORDS, kind).unwrap_or(&[]) }
/// `h in HEAD_SAME ? HEAD_SAME[h] : h`
fn head_kind(h: Option<&str>) -> Option<String> {
    let h = h?;
    match HEAD_SAME.iter().find(|(x, _)| *x == h) { Some((_, v)) => v.map(|s| s.to_string()), None => Some(h.to_string()) }
}

// ---------------------------------------------------------------------------------------------------------------
// The naming habit
// ---------------------------------------------------------------------------------------------------------------

/// A size band's shapes and its share of two-word names.
#[derive(Clone, Debug)]
pub struct Band { pub shapes: IndexMap<String, f64>, pub two_words: f64 }

/// `namingHabit`'s result.
#[derive(Clone, Debug)]
pub struct Habit {
    pub traditions: Vec<(String, f64)>,
    /// largest, large, middle, small
    pub bands: Vec<(&'static str, Band)>,
    pub curve: Vec<f64>,
    pub heads: IndexMap<String, f64>,
    pub mods_of: IndexMap<String, IndexMap<String, f64>>,
    pub quals: IndexMap<String, f64>,
    pub repeats: f64,
}
impl Habit {
    pub fn band(&self, b: &str) -> &Band { &self.bands.iter().find(|(k, _)| *k == b).unwrap().1 }
}

fn num(v: Option<&Value>) -> f64 { v.and_then(|x| x.as_f64()).unwrap_or(f64::NAN) }
fn syn_str<'a>(st: &'a NameState, k: &str) -> Option<&'a str> { st.syntax.get(k).and_then(|v| v.as_str()) }

/// `blend(get)`: each tradition's distribution normalised, mixed by share.
fn blend<'a>(mix: &[(&'a Value, f64)], get: impl Fn(&'a Value) -> Option<&'a Value>) -> IndexMap<String, f64> {
    let mut out: IndexMap<String, f64> = IndexMap::default();
    for (t, share) in mix {
        let Some(d) = get(t).and_then(|d| d.as_object()) else { continue };
        let s: f64 = d.values().fold(0.0, |s, v| s + num(Some(v)));
        let tot = if s == 0.0 || s.is_nan() { 1.0 } else { s };
        for (k, v) in d {
            let e = out.entry(k.clone()).or_insert(0.0);
            *e = (if *e == 0.0 || e.is_nan() { 0.0 } else { *e }) + share * num(Some(v)) / tot;
        }
    }
    out
}

/// `namingHabit(real, state, rng, primary)`: the two Earth traditions nearest the language in grammar, 70:30.
pub fn naming_habit(real: &Value, state: &NameState, rng: &mut Rng, primary: Option<&str>) -> Habit {
    let adj = if syn_str(state, "adjective") == Some("NAdj") { "NAdj" } else { "AdjN" };
    let gen = if syn_str(state, "genitive") == Some("NGen") { "NGen" } else { "GenN" };
    let build = state.paradigm_type.as_deref().filter(|s| !s.is_empty()).unwrap_or("fusional");
    let trads = real["traditions"].as_object().expect("traditions");
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    let mut ranked: Vec<(&String, &Value, f64)> = trads.iter().map(|(name, t)| {
        let s = 2.0 * b(t["adjective"].as_str() == Some(adj)) + 2.0 * b(t["genitive"].as_str() == Some(gen)) + b(t["build"].as_str() == Some(build)) + rng.float(0.0, 1.6);
        (name, t, s)
    }).collect();
    ranked.sort_by(|x, y| crate::js::ord(y.2 - x.2));
    let first: (&str, &Value) = match primary.filter(|p| !p.is_empty()).and_then(|p| trads.get_key_value(p)) {
        Some((k, t)) => (k.as_str(), t),
        None => (ranked[0].0.as_str(), ranked[0].1),
    };
    let second = ranked.iter().find(|r| r.0 != first.0).expect("a second tradition");
    let names = [(first.0.to_string(), 0.7), (second.0.clone(), 0.3)];
    let mix: Vec<(&Value, f64)> = vec![(first.1, 0.7), (second.1, 0.3)];
    let mut bands = Vec::new();
    for bn in ["largest", "large", "middle", "small"] {
        let shapes = blend(&mix, |t| t["bands"][bn].get("shapes"));
        let two_words = mix.iter().fold(0.0, |s, (t, share)| s + share * num(t["bands"][bn].get("twoWords")));
        bands.push((bn, Band { shapes, two_words }));
    }
    let mut curve: Vec<f64> = Vec::new();
    for (t, share) in &mix {
        let counts: Vec<f64> = t["headForms"].as_object().map(|o| o.values().map(|v| num(Some(v))).collect()).unwrap_or_default();
        let s: f64 = counts.iter().fold(0.0, |s, v| s + v);
        let tot = if s == 0.0 || s.is_nan() { 1.0 } else { s };
        for (i, v) in counts.iter().enumerate() {
            if curve.len() <= i { curve.push(0.0); }
            let c = curve[i];
            curve[i] = (if c == 0.0 || c.is_nan() { 0.0 } else { c }) + share * v / tot;
        }
    }
    let own = blend(&mix, |t| t.get("pairs"));
    let empty = serde_json::Map::new();
    let world = real.get("world").and_then(|w| w.get("pairs")).and_then(|p| p.as_object()).unwrap_or(&empty);
    let ws: f64 = world.values().fold(0.0, |s, v| s + num(Some(v)));
    let w_tot = if ws == 0.0 || ws.is_nan() { 1.0 } else { ws };
    let or0 = |x: Option<f64>| x.filter(|v| *v != 0.0 && !v.is_nan()).unwrap_or(0.0);
    let mut pairs: IndexMap<String, f64> = IndexMap::default();
    for k in own.keys().chain(world.keys()) {
        if pairs.contains_key(k) { continue; }
        pairs.insert(k.clone(), 0.6 * or0(own.get(k).copied()) + 0.4 * or0(world.get(k).and_then(|v| v.as_f64())) / w_tot);
    }
    let mut heads: IndexMap<String, f64> = IndexMap::default();
    for (k, v) in &pairs {
        let kind = head_kind(k.split('+').nth(1));
        if let Some(kind) = kind.filter(|k| lookup(HEAD_WORDS, k).is_some()) { let e = heads.entry(kind).or_insert(0.0); *e = or0(Some(*e)) + v; }
    }
    let mut mods_of: IndexMap<String, IndexMap<String, f64>> = IndexMap::default();
    for (k, v) in &pairs {
        let mut sp = k.split('+');
        let m = sp.next().unwrap_or("").to_string();
        let Some(kind) = head_kind(sp.next()).filter(|k| lookup(HEAD_WORDS, k).is_some()) else { continue };
        let e = mods_of.entry(kind).or_default().entry(m).or_insert(0.0);
        *e = or0(Some(*e)) + v;
    }
    Habit {
        traditions: names.to_vec(), bands, curve, heads, mods_of,
        quals: blend(&mix, |t| t.get("quals")),
        repeats: mix.iter().fold(0.0, |s, (t, share)| s + share * num(t.get("repeats"))),
    }
}

/// `capital(s)`: the first letter upper-cased.
pub fn capital(s: &str) -> String {
    match s.char_indices().find(|(_, c)| is_letter(*c)) {
        Some((i, c)) => format!("{}{}{}", &s[..i], c.to_uppercase(), &s[i + c.len_utf8()..]),
        None => s.to_string(),
    }
}

/// Letters English lacks and their nearest.
pub const ENGLISH_LETTERS: &[(char, &str)] = &[('ŋ', "ng"), ('ð', "th"), ('þ', "th"), ('θ', "th"), ('ʃ', "sh"), ('ʒ', "zh"), ('æ', "ae"), ('ø', "o"), ('œ', "oe"), ('ß', "ss"), ('ł', "l"), ('đ', "d"),
    ('ħ', "h"), ('ı', "i"), ('ɛ', "e"), ('ɔ', "o"), ('ə', "e"), ('ɨ', "i"), ('ʉ', "u"), ('ɯ', "u"), ('ɑ', "a"), ('ɐ', "a"), ('χ', "kh"), ('ɣ', "gh"), ('ʁ', "r"), ('ɾ', "r"), ('ɹ', "r"),
    ('ʎ', "ly"), ('ɲ', "ny"), ('ʋ', "v"), ('β', "v"), ('ɸ', "f"), ('ç', "h"), ('ɟ', "j"), ('ɡ', "g"), ('ɫ', "l"), ('ɬ', "hl"), ('ʂ', "sh"), ('ʐ', "zh"), ('ɕ', "sh"), ('ʑ', "zh")];

/// One word of `englishName` before its capital: lower-cased, English letters, the marks off, only a-z, no letter thrice.
pub fn english_word(w: &str) -> String {
    let mut x = String::new();
    for c in w.to_lowercase().chars() {
        match ENGLISH_LETTERS.iter().find(|(k, _)| *k == c) { Some((_, r)) => x.push_str(r), None => x.push(c) }
    }
    let az: Vec<char> = nfkd(&x).chars().filter(|c| c.is_ascii_lowercase()).collect();
    let mut out = String::new();
    let mut i = 0;
    while i < az.len() {
        let mut j = i;
        while j < az.len() && az[j] == az[i] { j += 1; }
        let run = (j - i).min(if j - i >= 3 { 2 } else { j - i });
        for _ in 0..run { out.push(az[i]); }
        i = j;
    }
    out
}

/// `englishName(name)`: a name in English letters only, as an English map prints it.
pub fn english_name(name: &str) -> String {
    let s: String = name.chars().map(|c| if c == '(' || c == ')' { ' ' } else { c }).collect();
    let words: Vec<String> = s.split(crate::js::is_js_space).map(|w| {
        let x = english_word(w);
        let mut c = x.chars();
        match c.next() { Some(f) => format!("{}{}", f.to_ascii_uppercase(), c.as_str()), None => String::new() }
    }).filter(|w| !w.is_empty()).collect();
    words.join(" ")
}

/// `plain(gloss)`: "spring (water)" is a spring.
pub fn plain(gloss: &str) -> String {
    let mut out = String::new();
    let mut rest = gloss;
    loop {
        // the first "(" with a ")" after it, and the whitespace before it
        let Some(open) = rest.find('(') else { out.push_str(rest); break };
        let Some(close) = rest[open..].find(')') else { out.push_str(rest); break };
        let before = rest[..open].trim_end_matches(crate::js::is_js_space);
        out.push_str(before);
        rest = &rest[open + close + 1..];
    }
    out
}

/// `draw(rng, weights)`: a key by weight (one float drawn even when nothing has weight; `None` then).
pub fn draw<'a>(rng: &mut Rng, weights: impl IntoIterator<Item = (&'a str, f64)>) -> Option<&'a str> {
    let es: Vec<(&str, f64)> = weights.into_iter().filter(|(_, w)| *w > 0.0).collect();
    let tot = es.iter().fold(0.0, |s, (_, w)| s + w);
    let mut r = rng.float(0.0, tot);
    for (k, w) in &es { r -= w; if r < 0.0 { return Some(k); } }
    es.last().map(|(k, _)| *k)
}
fn draw_map<'a>(rng: &mut Rng, m: &'a IndexMap<String, f64>) -> Option<&'a str> { draw(rng, m.iter().map(|(k, v)| (k.as_str(), *v))) }

// ---------------------------------------------------------------------------------------------------------------
// Namers
// ---------------------------------------------------------------------------------------------------------------

/// A form's identity (see the module note).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FormId { Fresh, Rec(usize), At(usize, usize) }
fn same_array(a: FormId, b: FormId) -> bool { a != FormId::Fresh && a == b }
pub fn entry_id(st: &Rc<NameState>, i: usize) -> FormId {
    match &st.form_ids { Some(ids) => FormId::Rec(ids[i]), None => FormId::At(Rc::as_ptr(st) as usize, i) }
}

/// A founder: `{form, spelling, family}` (lexicon/people.js makePeople, given by the caller).
#[derive(Clone, Debug)]
pub struct Founder { pub form: Vec<Ph>, pub form_id: FormId, pub spelling: String, /// `{spelling, ipa}`
    pub family: Option<(String, String)> }

/// An affix of a stage, its form as phonemes.
#[derive(Clone, Debug)]
pub struct Affix { pub key: String, pub form: Vec<Ph>, pub prefix: bool }

fn affix_of(st: &NameState, key: &str) -> Option<Affix> {
    st.affixes.iter().find(|a| a.get("key").and_then(|k| k.as_str()) == Some(key) && a.get("form").and_then(|f| f.as_array()).map_or(false, |f| !f.is_empty()))
        .map(|a| Affix {
            key: key.to_string(),
            form: a["form"].as_array().unwrap().iter().map(|p| Arc::new(serde_json::from_value::<Phoneme>(p.clone()).expect("affix phoneme"))).collect(),
            prefix: a.get("position").and_then(|p| p.as_str()) == Some("prefix"),
        })
}

/// `wordsOf(state)`: a stage's words by meaning (index into its entries), the commoner where a meaning has two.
pub fn words_of(st: &NameState) -> HashMap<String, usize> {
    let mut by: HashMap<String, usize> = HashMap::default();
    for (i, e) in st.entries.iter().enumerate() {
        if crate::lexicon::names::flag(e, "retired") || crate::lexicon::names::flag(e, "paradigm") || crate::lexicon::names::flag(e, "restricted") || e.form.is_empty() { continue; }
        if !["n", "adj", "num", "v"].contains(&e.pos.as_str()) { continue; }
        match by.get(&e.gloss) {
            Some(&h) if !(e.rank < st.entries[h].rank) => {}
            _ => { by.insert(e.gloss.clone(), i); }
        }
    }
    by
}

/// A stage as a namer.
pub struct Namer {
    pub state: Rc<NameState>,
    pub words: HashMap<String, usize>,
    pub head_weights: IndexMap<String, f64>,
    /// head kind -> entry index
    pub head_word: IndexMap<String, usize>,
    pub noise: IndexMap<String, f64>,
    pub founders: Vec<Founder>,
    pub adjz: Option<Affix>,
    pub place_affix: Option<Affix>,
    pub coll: Option<Affix>,
}
impl Namer {
    fn word(&self, g: &str) -> Option<&Entry> { self.words.get(g).map(|&i| &self.state.entries[i]) }
    fn word_i(&self, g: &str) -> Option<usize> { self.words.get(g).copied() }
}

/// `namerAt(state, habit, rng, prevNoise, founders)`
pub fn namer_at(state: Rc<NameState>, habit: &Habit, rng: &mut Rng, prev_noise: Option<&IndexMap<String, f64>>, founders: Vec<Founder>) -> Namer {
    let words = words_of(&state);
    let mut noise: IndexMap<String, f64> = IndexMap::default();
    let mut ranked: Vec<(String, f64, Option<usize>)> = Vec::new();
    for (kind, w) in &habit.heads {
        let prev = match prev_noise.and_then(|p| p.get(kind)) { Some(v) => *v, None => rng.gaussian(0.0, 1.0) };
        let n = 0.6 * prev + 0.8 * rng.gaussian(0.0, 1.0);
        noise.insert(kind.clone(), n);
        ranked.push((kind.clone(), jsmath::log(*w) + 0.9 * n, head_words(kind).iter().find_map(|g| words.get(*g).copied())));
    }
    let mut ranked: Vec<(String, f64, usize)> = ranked.into_iter().filter_map(|(k, key, w)| w.map(|w| (k, key, w))).collect();
    ranked.sort_by(|a, b| crate::js::ord(b.1 - a.1));
    let mut head_weights = IndexMap::default();
    for (i, h) in ranked.iter().enumerate() {
        head_weights.insert(h.0.clone(), habit.curve.get(i).or(habit.curve.last()).copied().unwrap_or(0.01));
    }
    let head_word = ranked.iter().map(|h| (h.0.clone(), h.2)).collect();
    let (adjz, place_affix, coll) = (affix_of(&state, "ADJZ"), affix_of(&state, "PLACE"), affix_of(&state, "COLL"));
    Namer { state, words, head_weights, head_word, noise, founders, adjz, place_affix, coll }
}

// ---------------------------------------------------------------------------------------------------------------
// makePlaceNames
// ---------------------------------------------------------------------------------------------------------------

/// A river: `{name, english, ipa, meaning, coinedIn, coinedSpelling}` (and what the towns need).
#[derive(Clone, Debug)]
pub struct River { pub name: String, pub english: String, pub ipa: String, pub form: Vec<Ph>, pub coined: Vec<Ph>, pub coined_id: FormId, pub idx: usize,
    pub meaning: String, pub coined_in: String, pub coined_spelling: String }

/// A transfer row's `from`: `{nation, name, canon}`.
#[derive(Clone, Debug)]
pub struct Transfer { pub nation: String, pub name: String, pub canon: bool }

/// One made place, in the JS key order (rank, name, [english for a transfer], ipa, coinedIn, coinedDepth, coinedSpelling,
/// worn, readable, [alsoIn], [english], meaning, shape, head, mod, like, [founder], [river], [sameAs], [of], [from]).
#[derive(Clone, Debug)]
pub struct Place {
    pub rank: f64,
    pub name: String,
    pub english: String,
    pub ipa: String,
    pub coined_in: String,
    pub coined_depth: f64,
    pub coined_spelling: String,
    pub worn: bool,
    pub readable: bool,
    pub also_in: Option<String>,
    pub meaning: String,
    pub shape: String,
    /// absent / null / a kind
    pub head: Option<Option<String>>,
    pub mod_: Option<String>,
    pub like: String,
    pub founder: Option<String>,
    pub river: Option<String>,
    pub same_as: Option<f64>,
    pub of: Option<f64>,
    pub from: Option<Transfer>,
}

impl Place {
    /// The JS's object, key by key.
    pub fn to_value(&self) -> Value {
        let p = self;
        let mut o = Map::new();
        let mut put = |k: &str, v: Value| { o.insert(k.into(), v); };
        put("rank", json!(p.rank));
        put("name", json!(p.name));
        if p.from.is_some() { put("english", json!(p.english)); }
        put("ipa", json!(p.ipa));
        put("coinedIn", json!(p.coined_in));
        put("coinedDepth", json!(p.coined_depth));
        put("coinedSpelling", json!(p.coined_spelling));
        put("worn", json!(p.worn));
        put("readable", json!(p.readable));
        if let Some(a) = &p.also_in { put("alsoIn", json!(a)); }
        if p.from.is_none() { put("english", json!(p.english)); }
        put("meaning", json!(p.meaning));
        put("shape", json!(p.shape));
        if let Some(h) = &p.head { put("head", json!(h)); }
        put("mod", json!(p.mod_));
        put("like", json!(p.like));
        if let Some(f) = &p.founder { put("founder", json!(f)); }
        if let Some(r) = &p.river { put("river", json!(r)); }
        if let Some(s) = p.same_as { put("sameAs", json!(s)); }
        if let Some(x) = p.of { put("of", json!(x)); }
        if let Some(f) = &p.from { put("from", json!({ "nation": f.nation, "name": f.name, "canon": f.canon })); }
        Value::Object(o)
    }
}

impl River {
    pub fn to_value(&self) -> Value {
        json!({ "name": self.name, "english": self.english, "ipa": self.ipa, "meaning": self.meaning, "coinedIn": self.coined_in, "coinedSpelling": self.coined_spelling })
    }
}

/// `makePlaceNames`' result.
pub struct PlaceNames { pub habit: Option<(Vec<(String, f64)>, f64)>, pub rivers: Vec<River>, pub names: Vec<Place> }

/// `makePlaceNames`' options. `taken` is added to; `transfers` is scripts/build-placenames.js's (with `ownCanon` a list).
pub struct PlaceOpts<'a> {
    pub count: f64,
    pub real: Option<&'a Value>,
    pub taken: &'a mut IndexMap<String, String>,
    pub country: Option<&'a str>,
    pub founders_at: Option<&'a dyn Fn(&Rc<NameState>) -> Vec<Founder>>,
    pub transfers: Option<&'a Value>,
    pub named_like: Option<&'a str>,
}

struct Coined {
    form: Option<Vec<Ph>>,
    words: Option<Vec<Vec<Ph>>>,
    now: Option<String>,
    ipa: String,
    meaning: String,
    head: Option<String>,
    mod_: Option<String>,
    founder: Option<String>,
    river: Option<String>,
    head_word: Option<String>,
    affix: Option<String>,
    of: Option<f64>,
}
impl Coined {
    fn new(meaning: String) -> Coined { Coined { form: None, words: None, now: None, ipa: String::new(), meaning, head: None, mod_: None, founder: None, river: None, head_word: None, affix: None, of: None } }
}

/// A modifier: `{form, gloss, founder?, river?, noun}`.
struct Mod { form: Vec<Ph>, id: FormId, gloss: String, founder: Option<String>, river: Option<String>, noun: bool }

fn clip_at(st: &NameState, form: &[Ph], n: usize) -> Vec<Ph> {
    let syl = syllabify(form, &st.phonotactics);
    if syl.len() <= n { form.to_vec() } else { syl[..n].iter().flat_map(|x| x.onset.iter().chain(x.nucleus.iter()).chain(x.coda.iter()).cloned()).collect() }
}
fn clip_keeps(st: &NameState, form: &[Ph], n: usize) -> bool { syllabify(form, &st.phonotactics).len() <= n }
fn join_at(pt: &PtView, forms: &[&[Ph]]) -> Vec<Ph> {
    let flat: Vec<Ph> = forms.iter().flat_map(|f| f.iter().cloned()).collect();
    repair_clusters(&repair_hiatus(&flat, Some(pt)), Some(pt))
}
fn has_triple_letter(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    c.windows(3).any(|w| is_letter(w[0]) && w[0] == w[1] && w[1] == w[2])
}

/// `makePlaceNames(project, langId, rng, opts)`: `count` place names, biggest first. Err is what the JS throws.
pub fn make_place_names(project: &dyn Project, lang_id: &str, rng: &mut Rng, o: PlaceOpts) -> Result<PlaceNames, String> {
    let count = o.count;
    let country = o.country.unwrap_or(lang_id).to_string();
    let taken = o.taken;
    let chain: Vec<Node> = lineage_of(project, lang_id);
    let target = project.state_of(lang_id);
    let (Some(target), Some(real)) = (target, o.real) else { return Ok(PlaceNames { habit: None, rivers: vec![], names: vec![] }) };
    if chain.is_empty() { return Ok(PlaceNames { habit: None, rivers: vec![], names: vec![] }); }
    let last = chain.len() - 1;
    let habit = naming_habit(real, &target, rng, o.named_like);
    let now_words = words_of(&target);
    let now_word = |g: &str| now_words.get(g).map(|&i| &target.entries[i]);
    let spell = |form: &[Ph]| capital(&target.romanisation.spell(form));
    let quality_first = syn_str(&target, "adjective") != Some("NAdj");
    let owner_first = syn_str(&target, "genitive") != Some("NGen");
    let name_of = |n: &Node| n.name.clone().unwrap_or_else(|| n.id.clone());

    let mut namers: IndexMap<usize, Namer> = IndexMap::default();
    let mut prev_noise: Option<IndexMap<String, f64>> = None;
    for idx in 0..=last {
        let st = if idx == last { Some(target.clone()) } else { coining_state(project, &chain[idx].id, lang_id) };
        let Some(st) = st else { continue };
        let founders = o.founders_at.map(|f| f(&st)).unwrap_or_default();
        let n = namer_at(st, &habit, rng, prev_noise.as_ref(), founders);
        prev_noise = Some(n.noise.clone());
        namers.insert(idx, n);
    }
    let stage_idx = |age: f64| -> usize {
        let mut idx = if chain.len() > 1 { jsmath::round((1.0 - age) * last as f64) as isize } else { last as isize };
        while idx < last as isize && !namers.contains_key(&(idx.max(0) as usize)) { idx += 1; }
        idx as usize
    };
    // (a name coined at a stage, carried down to now and worn by every sound change since)
    let carry = |idx: usize, form: &[Ph], nm: &Namer| -> Result<(Vec<Ph>, usize), String> {
        if idx == last { return Ok((form.to_vec(), 0)); }
        let c = carry_forward(project, form, &chain[idx].id, lang_id, &format!("place:{}", word_to_ipa(form)), Some(&nm.state.phonotactics), true)?;
        Ok((c.form, c.steps.len()))
    };

    // --- the rivers first ---
    let mut rivers: Vec<River> = Vec::new();
    let n_rivers = jsmath::max(6.0, jsmath::round(count / 35.0));
    let mut tries = 0.0;
    while (rivers.len() as f64) < n_rivers && tries < n_rivers * 15.0 {
        tries += 1.0;
        let idx = stage_idx(jsmath::min(1.0, 0.8 + rng.float(0.0, 0.2)));
        let nm = &namers[&idx];
        let Some(wi) = ["river", "water", "stream"].iter().find_map(|g| nm.word_i(g)) else { continue };
        let water = &nm.state.entries[wi];
        let kind = rng.float(0.0, 1.0);
        let (form, meaning, coined_id);
        if kind < 0.3 {
            coined_id = if clip_keeps(&nm.state, &water.form, 2) { entry_id(&nm.state, wi) } else { FormId::Fresh };
            form = clip_at(&nm.state, &water.form, 2);
            meaning = format!("the {}", plain(&water.gloss));
        } else {
            let pool: Vec<&str> = if kind < 0.85 { RIVER_QUALITY.to_vec() } else { mod_words("animal").iter().chain(mod_words("tree").iter()).copied().collect() };
            let cands: Vec<&Entry> = pool.iter().filter_map(|g| nm.word(g)).collect();
            let Some(q) = rng.pick(&cands).copied() else { continue };
            let q_first = if q.pos == "adj" { syn_str(&nm.state, "adjective") != Some("NAdj") } else { syn_str(&nm.state, "genitive") != Some("NGen") };
            let (a, b) = (clip_at(&nm.state, &q.form, 1), clip_at(&nm.state, &water.form, 1));
            form = if q_first { join_at(&nm.state.phonotactics, &[&a, &b]) } else { join_at(&nm.state.phonotactics, &[&b, &a]) };
            meaning = format!("{} {}", plain(&q.gloss), plain(&water.gloss));
            coined_id = FormId::Fresh;
        }
        let (cf, _) = carry(idx, &form, nm)?;
        if cf.len() < 2 { continue; }
        let name = spell(&cf);
        if rivers.iter().any(|r| r.name == name) || taken.contains_key(&name.to_lowercase()) { continue; }
        rivers.push(River { english: english_name(&name), ipa: word_to_ipa(&cf), name, form: cf, coined_spelling: capital(&nm.state.romanisation.spell(&form)), coined: form, coined_id, idx,
            meaning, coined_in: name_of(&chain[idx]) });
    }
    // a river's name as it was said at a stage
    let mut river_forms: HashMap<String, (Vec<Ph>, FormId)> = HashMap::default();
    let mut river_at = |r: &River, idx: usize| -> Result<(Vec<Ph>, FormId), String> {
        if idx <= r.idx { return Ok((r.coined.clone(), r.coined_id)); }
        let k = format!("{}@{}", r.name, idx);
        if !river_forms.contains_key(&k) {
            let c = carry_forward(project, &r.coined, &chain[r.idx].id, &chain[idx].id, &format!("river:{}", r.name), Some(&namers[&r.idx].state.phonotactics), true)?;
            river_forms.insert(k.clone(), (c.form, if c.same { r.coined_id } else { FormId::Fresh }));
        }
        Ok(river_forms[&k].clone())
    };

    // --- the towns ---
    let mut out: Vec<Place> = Vec::new();
    let mut by_name: HashMap<String, f64> = HashMap::default();
    let (mut repeats, mut abroad) = (0.0, 0.0);
    let band = |rank: f64| { let f = rank / count; if f <= 0.02 { "largest" } else if f <= 0.10 { "large" } else if f <= 0.40 { "middle" } else { "small" } };
    let word_for = |rng: &mut Rng, nm: &Namer, kind: &str| -> Option<usize> {
        let list: Vec<usize> = mod_words(kind).iter().filter_map(|g| nm.word_i(g)).collect();
        if list.is_empty() { None } else { rng.pick(&list).copied() }
    };
    let pair_up = |rng: &mut Rng, nm: &Namer, m: &Mod, head: &[Ph], two: bool| -> (Option<Vec<Ph>>, Option<Vec<Vec<Ph>>>) {
        let st = &nm.state;
        let first = if m.noun { syn_str(st, "genitive") != Some("NGen") } else { syn_str(st, "adjective") != Some("NAdj") };
        if two {
            let (mm, h) = (clip_at(st, &m.form, 3), clip_at(st, head, 3));
            return (None, Some(if first { vec![mm, h] } else { vec![h, mm] }));
        }
        let mm = clip_at(st, &m.form, 2);
        let n = if syllabify(&mm, &st.phonotactics).len() >= 2 && rng.bool(0.5) { 1 } else { 2 };
        let h = clip_at(st, head, n);
        (Some(if first { join_at(&st.phonotactics, &[&mm, &h]) } else { join_at(&st.phonotactics, &[&h, &mm]) }), None)
    };
    let tr = o.transfers;
    let tr_sources: Vec<&Value> = tr.and_then(|t| t.get("sources")).and_then(|s| s.as_array()).map(|a| a.iter().collect()).unwrap_or_default();
    let own_canon: Vec<&str> = tr.and_then(|t| t.get("ownCanon")).and_then(|s| s.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
    let tr_num = |k: &str, d: f64| tr.and_then(|t| t.get(k)).filter(|v| !v.is_null()).map_or(d, |v| num(Some(v)));

    let mut want: Option<(Option<String>, bool)> = None;
    let mut attempts = 0usize;
    let mut tries = 0.0;
    while (out.len() as f64) < count && tries < count * 100.0 {
        tries += 1.0;
        let rank = (out.len() + 1) as f64;
        let b = band(rank);
        let hb = habit.band(b);
        if want.is_none() || attempts >= 16 {
            if !tr_sources.is_empty() {
                let p = tr.and_then(|t| t["bands"].get(b)).map(|v| num(Some(v))).filter(|v| *v != 0.0 && !v.is_nan()).unwrap_or(0.0);
                if rng.bool(p) { want = Some((Some("transfer".into()), false)); attempts = 0; }
            }
        }
        if matches!(&want, Some((Some(s), _)) if s == "transfer") {
            attempts += 1;
            if attempts > 16 { want = None; continue; }
            let keys: Vec<String> = (0..tr_sources.len()).map(|i| i.to_string()).collect();
            let picked = draw(rng, keys.iter().zip(tr_sources.iter()).map(|(k, s)| (k.as_str(), num(s.get("weight")))));
            let si = picked.map_or(0, |k| k.parse::<usize>().unwrap());
            let src = tr_sources[si];
            let made_list = src.get("made").and_then(|m| m.as_array()).filter(|m| !m.is_empty());
            let from_canon = made_list.is_none() || rng.bool(tr_num("fromTop10", 0.4));
            let list = if from_canon { src.get("canon") } else { src.get("made") }.and_then(|l| l.as_array()).filter(|l| !l.is_empty());
            let cand = match list { Some(l) => rng.pick(l), None => None };
            let Some(cand) = cand.filter(|c| c.get("name").map_or(false, |n| crate::types::truthy(Some(n)))) else { continue };
            let cname = cand["name"].js_str();
            let mut name = cname.clone();
            let mut ipa = cand.get("ipa").filter(|v| crate::types::truthy(Some(v))).map_or(String::new(), |v| v.js_str());
            let mut english = cand.get("english").filter(|v| crate::types::truthy(Some(v))).map_or_else(|| english_name(&cname), |v| v.js_str());
            let new_word = now_word("new");
            let made = match new_word { Some(_) => rng.bool(tr_num("newShare", 0.03)), None => false };
            if made {
                let nwf = new_word.unwrap();
                let nw = spell(&clip_at(&target, &nwf.form, 2));
                name = if quality_first { format!("{} {}", nw, name) } else { format!("{} {}", name, nw) };
                ipa = if quality_first { format!("{} {}", word_to_ipa(&nwf.form), ipa) } else { format!("{} {}", ipa, word_to_ipa(&nwf.form)) };
                english = english_name(&if quality_first { format!("{} {}", nw, english) } else { format!("{} {}", english, nw) });
            }
            let key = name.to_lowercase();
            if by_name.contains_key(&key) || own_canon.contains(&key.as_str()) { continue; }
            by_name.insert(key.clone(), rank);
            if !taken.contains_key(&key) { taken.insert(key, country.clone()); }
            let nation = src["nation"].js_str();
            let meaning = if from_canon { format!("{}{}, after the city in {}", if made { "new " } else { "" }, cname, nation) } else {
                let m = cand.get("meaning").filter(|v| crate::types::truthy(Some(v))).map_or(String::new(), |v| format!(", “{}”", v.js_str()));
                format!("{}{}, after the made town in {} (no. {}{})", if made { "new " } else { "" }, cname, nation, cand.get("rank").map_or("undefined".into(), |v| v.js_str()), m)
            };
            out.push(Place { rank, name, english, ipa: crate::js::trim(&ipa).to_string(), coined_in: format!("{} (copied)", nation), coined_depth: 0.0, coined_spelling: cname.clone(),
                worn: false, readable: true, also_in: None, meaning, shape: "transfer".into(), head: Some(None), mod_: if made { Some("new".into()) } else { None },
                like: if made { "New Plymouth, New Glasgow, New Braunfels" } else { "Boston, Perth, London (Ontario), Córdoba (Argentina)" }.into(),
                founder: None, river: None, same_as: None, of: None, from: Some(Transfer { nation, name: cname, canon: from_canon }) });
            want = None;
            continue;
        }
        if want.is_none() || attempts >= 16 {
            let mut s = draw_map(rng, &hb.shapes).map(|s| s.to_string());
            let opaque = s.as_deref() == Some("opaque");
            if opaque { s = draw(rng, [("compound", 0.7), ("simplex", 0.12), ("people", 0.1), ("possessive", 0.08)]).map(|s| s.to_string()); }
            if (s.as_deref() == Some("again") && out.len() < 8) || (s.as_deref() == Some("person") && o.founders_at.is_none()) { s = Some("compound".into()); }
            want = Some((s, opaque));
            attempts = 0;
        }
        attempts += 1;
        let (shape, opaque) = want.clone().unwrap();
        let shape_s = shape.clone().unwrap_or_default();
        let age = if opaque { 0.5 + rng.float(0.0, 0.5) } else if rng.bool(0.6) { 0.0 } else { rng.float(0.0, 0.3) };
        let idx = stage_idx(age);
        let Some(nm) = namers.get(&idx) else { continue };
        let st = nm.state.clone();
        let mut coined: Option<Coined> = None;
        match shape.as_deref() {
            Some("compound") => {
                let head = draw_map(rng, &nm.head_weights).map(|s| s.to_string());
                let Some(hi) = head.as_ref().and_then(|h| nm.head_word.get(h).copied()) else { continue };
                let head = head.unwrap();
                let hw = &st.entries[hi];
                let mk = match habit.mods_of.get(&head) { Some(m) => draw_map(rng, m).map(|s| s.to_string()), None => draw(rng, [("name", 1.0)]).map(|s| s.to_string()) };
                let mod_kind = mk.unwrap_or_else(|| "name".into());
                let m: Option<Mod> = if mod_kind == "name" || mod_kind == "person" {
                    // a modifier the reader can't place: someone's name, the river's, or an old word
                    let river_w = if WATERY.contains(&head.as_str()) && !rivers.is_empty() { NAME_FROM[1].1 } else { 0.0 };
                    let word_w = if head == "fair" { 0.0 } else { NAME_FROM[2].1 };
                    let from = draw(rng, [("founder", NAME_FROM[0].1), ("river", river_w), ("word", word_w)]);
                    if from == Some("founder") && !nm.founders.is_empty() {
                        let f = rng.pick(&nm.founders).unwrap();
                        Some(Mod { form: f.form.clone(), id: f.form_id, gloss: f.spelling.clone(), founder: Some(f.spelling.clone()), river: None, noun: true })
                    } else if from == Some("river") && !rivers.is_empty() {
                        let r = rng.pick(&rivers).unwrap().clone();
                        let (form, id) = river_at(&r, idx)?;
                        Some(Mod { form, id, gloss: format!("the {}", r.name), founder: None, river: Some(r.name.clone()), noun: true })
                    } else {
                        let list: Vec<usize> = OLD_WORDS.iter().filter_map(|g| nm.word_i(g)).collect();
                        rng.pick(&list).map(|&i| { let e = &st.entries[i]; Mod { form: e.form.clone(), id: entry_id(&st, i), gloss: plain(&e.gloss), founder: None, river: None, noun: e.pos != "adj" } })
                    }
                } else {
                    word_for(rng, nm, &mod_kind).map(|i| { let e = &st.entries[i]; Mod { form: e.form.clone(), id: entry_id(&st, i), gloss: plain(&e.gloss), founder: None, river: None, noun: e.pos != "adj" } })
                };
                let Some(m) = m else { continue };
                if same_array(m.id, entry_id(&st, hi)) { continue; }
                let or0 = |k: &str| hb.shapes.get(k).copied().filter(|v| *v != 0.0 && !v.is_nan()).unwrap_or(0.0);
                let fixed = or0("again") + or0("saint") + or0("person");
                let two = rng.bool(jsmath::max(0.0, jsmath::min(0.8, (hb.two_words - fixed) / jsmath::max(0.2, 1.0 - fixed))));
                let (form, words) = pair_up(rng, nm, &m, &hw.form, two);
                let hg = if head == "ford" { "ford".to_string() } else { plain(&hw.gloss) };
                let meaning = if m.founder.is_some() { format!("{}’s {}", m.gloss, hg) } else if m.river.is_some() { format!("{} of {}", hg, m.gloss) } else { format!("{} {}", m.gloss, hg) };
                let mut c = Coined::new(meaning);
                c.form = form; c.words = words; c.head = Some(head); c.mod_ = Some(if mod_kind == "person" { "name".into() } else { mod_kind });
                c.founder = m.founder; c.river = m.river; c.head_word = Some(hw.gloss.clone());
                coined = Some(c);
            }
            Some("simplex") => {
                let head = draw_map(rng, &nm.head_weights).map(|s| s.to_string());
                let Some(hi) = head.as_ref().and_then(|h| nm.head_word.get(h).copied()) else { continue };
                let hw = &st.entries[hi];
                let mut c = Coined::new(format!("the {}", plain(&hw.gloss)));
                c.form = Some(clip_at(&st, &hw.form, 3)); c.head = head; c.head_word = Some(hw.gloss.clone());
                coined = Some(c);
            }
            Some("possessive") => {
                let own = !nm.founders.is_empty() && rng.bool(0.65);
                let a = if own { nm.adjz.clone() } else { nm.place_affix.clone().or_else(|| nm.coll.clone()).or_else(|| nm.adjz.clone()) };
                let Some(a) = a else { continue };
                let with_affix = |form: &[Ph]| if a.prefix { join_at(&st.phonotactics, &[&a.form, form]) } else { join_at(&st.phonotactics, &[form, &a.form]) };
                if own {
                    let f = rng.pick(&nm.founders).unwrap();
                    let mut c = Coined::new(format!("{}’s", f.spelling));
                    c.form = Some(with_affix(&clip_at(&st, &f.form, 3))); c.founder = Some(f.spelling.clone()); c.head = Some("place".into()); c.affix = Some(a.key.clone());
                    coined = Some(c);
                } else {
                    let kinds = ["tree", "tree", "plant", "animal", "stuff", "crop"];
                    let k = *rng.pick(&kinds).unwrap();
                    let Some(ei) = word_for(rng, nm, k) else { continue };
                    let e = &st.entries[ei];
                    let mut c = Coined::new(if a.key == "ADJZ" { format!("of the {}s", plain(&e.gloss)) } else { format!("{} place", plain(&e.gloss)) });
                    c.form = Some(with_affix(&clip_at(&st, &e.form, 2))); c.head = Some("place".into()); c.mod_ = Some("nature".into()); c.affix = Some(a.key.clone());
                    coined = Some(c);
                }
            }
            Some("people") => {
                let Some(pi) = PEOPLE_WORDS.iter().find_map(|g| nm.word_i(g)) else { continue };
                if nm.founders.is_empty() { continue; }
                let pw = &st.entries[pi];
                let f = rng.pick(&nm.founders).unwrap();
                let two = rng.bool(jsmath::max(0.0, jsmath::min(0.8, hb.two_words)));
                let (form, words) = pair_up(rng, nm, &Mod { form: f.form.clone(), id: f.form_id, gloss: String::new(), founder: None, river: None, noun: true }, &pw.form, two);
                let mut c = Coined::new(format!("{}’s {}", f.spelling, plain(&pw.gloss)));
                c.form = form; c.words = words; c.founder = Some(f.spelling.clone()); c.head = Some("people".into()); c.head_word = Some(pw.gloss.clone());
                coined = Some(c);
            }
            Some("saint") => {
                let Some(sw) = ["saint", "holy"].iter().find_map(|g| now_word(g)) else { continue };
                if nm.founders.is_empty() { continue; }
                let f = rng.pick(&nm.founders).unwrap();
                let clip = clip_at(&target, &sw.form, 2);
                let mut c = Coined::new(format!("{} {}", plain(&sw.gloss), f.spelling));
                c.now = Some(format!("{} {}", spell(&clip), f.spelling)); c.ipa = format!("{} {}", word_to_ipa(&clip), word_to_ipa(&f.form));
                c.founder = Some(f.spelling.clone()); c.head = Some("church".into());
                coined = Some(c);
            }
            Some("person") => {
                let fams: Vec<&Founder> = namers.get(&last).map(|n| n.founders.iter().filter(|p| p.family.is_some()).collect()).unwrap_or_default();
                if fams.is_empty() { continue; }
                let f = *rng.pick(&fams).unwrap();
                let (fs, fi) = f.family.clone().unwrap();
                let mut c = Coined::new(format!("after {} {}", f.spelling, fs));
                c.now = Some(format!("{} {}", f.spelling, fs)); c.ipa = format!("{} {}", word_to_ipa(&f.form), fi);
                c.founder = Some(f.spelling.clone()); c.head = Some("person".into());
                coined = Some(c);
            }
            Some("again") => {
                let bases: Vec<&Place> = out.iter().filter(|r| !["again", "saint", "person"].contains(&r.shape.as_str())).collect();
                let hi = jsmath::min(out.len() as f64, jsmath::max(8.0, out.len() as f64 * 0.6));
                let bi = jsmath::floor(rng.float(0.0, hi)) as usize;
                let base = bases.get(bi).copied();
                let qk = draw_map(rng, &habit.quals).map(|s| s.to_string());
                let qw: Option<&Entry> = match (base, qk.as_deref()) {
                    (Some(_), Some(q)) => if q == "spring" { now_word("spring (water)") } else { mod_words(q).iter().find_map(|g| now_word(g)) },
                    _ => None,
                };
                let Some(qw) = qw else { continue };
                let base = base.unwrap();
                let q = spell(&clip_at(&target, &qw.form, 2));
                let q_first = if qw.pos == "adj" { quality_first } else { owner_first };
                let mut c = Coined::new(format!("{} {}", plain(&qw.gloss), base.name));
                c.now = Some(if q_first { format!("{} {}", q, base.name) } else { format!("{} {}", base.name, q) });
                c.ipa = if q_first { format!("{} {}", word_to_ipa(&qw.form), base.ipa) } else { format!("{} {}", base.ipa, word_to_ipa(&qw.form)) };
                c.head = base.head.clone().flatten(); c.mod_ = qk; c.of = Some(base.rank);
                coined = Some(c);
            }
            _ => {}
        }
        let Some(coined) = coined else { continue };

        let mut row: Place;
        if let Some(now) = &coined.now {
            row = Place { rank, name: now.clone(), english: String::new(), ipa: coined.ipa.clone(), coined_in: target.node_name.clone().unwrap_or_else(|| lang_id.to_string()),
                coined_depth: 0.0, coined_spelling: now.clone(), worn: false, readable: true, also_in: None, meaning: String::new(), shape: String::new(), head: None,
                mod_: None, like: String::new(), founder: None, river: None, same_as: None, of: None, from: None };
        } else {
            let parts: Vec<Vec<Ph>> = coined.words.clone().unwrap_or_else(|| vec![coined.form.clone().unwrap()]);
            let mut carried: Vec<(Vec<Ph>, usize)> = Vec::new();
            for f in &parts { carried.push(carry(idx, f, nm)?); }
            if carried.iter().any(|c| c.0.len() < 2) || carried.iter().map(|c| c.0.len()).sum::<usize>() > 14 { continue; }
            let name = carried.iter().map(|c| spell(&c.0)).collect::<Vec<_>>().join(" ");
            let lname = name.to_lowercase();
            let shows = |form: &[Ph]| { let t = target.romanisation.spell(form).to_lowercase(); len16(&t) >= 2 && lname.contains(&t) };
            let h_now = coined.head_word.as_ref().and_then(|g| now_word(g));
            let a_now = coined.affix.as_ref().and_then(|k| affix_of(&target, k));
            let readable = idx == last || h_now.map_or(false, |h| shows(&clip_at(&target, &h.form, 1))) || a_now.map_or(false, |a| a.form.len() >= 2 && shows(&a.form));
            row = Place { rank, name, english: String::new(), ipa: carried.iter().map(|c| word_to_ipa(&c.0)).collect::<Vec<_>>().join(" "), coined_in: name_of(&chain[idx]),
                coined_depth: crate::js::str_to_num(&to_fixed(1.0 - idx as f64 / jsmath::max(1.0, last as f64), 2)),
                coined_spelling: parts.iter().map(|f| capital(&st.romanisation.spell(f))).collect::<Vec<_>>().join(" "),
                worn: carried.iter().any(|c| c.1 >= 2), readable, also_in: None, meaning: String::new(), shape: String::new(), head: None,
                mod_: None, like: String::new(), founder: None, river: None, same_as: None, of: None, from: None };
        }
        if attempts < 12 && row.readable == opaque { continue; }
        let key = row.name.to_lowercase();
        if len16(&row.name) < 3 || len16(&row.name) > 22 || has_triple_letter(&key) { continue; }
        let special = ["again", "saint", "person"].contains(&shape_s.as_str());
        let mut same_as: Option<f64> = None;
        if let Some(&r) = by_name.get(&key) {
            if b == "largest" || repeats >= habit.repeats * count * 0.5 || special { continue; }
            same_as = Some(r);
            repeats += 1.0;
        } else if let Some(t) = taken.get(&key) {
            if t == "canon" || b == "largest" || abroad >= habit.repeats * count * 0.5 || special { continue; }
            abroad += 1.0;
            row.also_in = Some(t.clone());
        }
        row.english = english_name(&row.name);
        if same_as.is_some() && !rivers.is_empty() && rng.bool(0.3) {
            let rv = rng.pick(&rivers).unwrap();
            row.name = format!("{} ({})", row.name, rv.name);
            row.english = format!("{} ({})", row.english, english_name(&rv.name));
        }
        if same_as.is_none() { by_name.insert(key.clone(), rank); if !taken.contains_key(&key) { taken.insert(key, country.clone()); } }
        let head = coined.head.clone().unwrap_or_default();
        let like = match shape_s.as_str() {
            "compound" => lookup(LIKE, &format!("{}+{}", coined.mod_.as_deref().unwrap_or("name"), head)).or_else(|| lookup(LIKE_HEAD, &head)).unwrap_or(""),
            "simplex" => lookup(LIKE_SIMPLEX, &head).unwrap_or("Bath (“baths”), Wells (“springs”), Kale (“fort”)"),
            "possessive" if coined.mod_.as_deref() == Some("nature") => lookup(LIKE_SHAPE, "nature").unwrap(),
            s => lookup(LIKE_SHAPE, s).unwrap_or(""),
        };
        row.meaning = coined.meaning;
        row.shape = shape_s.clone();
        row.head = Some(coined.head);
        row.mod_ = coined.mod_.or(if shape_s == "compound" { Some("name".into()) } else { None });
        row.like = like.to_string();
        row.founder = coined.founder.filter(|f| !f.is_empty());
        row.river = coined.river.filter(|r| !r.is_empty());
        row.same_as = same_as;
        row.of = coined.of.filter(|x| *x != 0.0);
        out.push(row);
        want = None;
    }
    let reps = crate::js::str_to_num(&to_fixed(habit.repeats, 3));
    Ok(PlaceNames { habit: Some((habit.traditions.clone(), reps)), rivers, names: out })
}

