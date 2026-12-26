//! js/engine/lexicon/environment.js: the fine words a land calls for (snow and ice in cold lands, dunes and wells
//! in deserts, tides and coves on coasts).
use super::roots::{generate_lexicon, Concept, LexOpts, Phonology};
use crate::rng::Rng;
use crate::types::{truthy, Entry};
use serde_json::{json, Value};

pub const ENV_WORDS: &[(&str, &[(&str, &str)])] = &[
    ("cold", &[("powder snow", "n"), ("wet snow", "n"), ("snowdrift", "n"), ("sleet", "n"), ("icicle", "n"), ("thin ice", "n"),
        ("frozen ground", "n"), ("snowshoe", "n"), ("fur cloak", "n"), ("first frost", "n"), ("meltwater", "n"), ("winter dark", "n")]),
    ("polar", &[("sea ice", "n"), ("ice field", "n"), ("midnight sun", "n"), ("snow house", "n")]),
    ("dry", &[("dune", "n"), ("sandstorm", "n"), ("dry riverbed", "n"), ("salt flat", "n"), ("mirage", "n"), ("waterskin", "n"),
        ("deep well", "n"), ("stony desert", "n"), ("sun shelter", "n"), ("flash flood", "n")]),
    ("tropical", &[("downpour", "n"), ("flood season", "n"), ("swamp forest", "n"), ("leaf roof", "n"), ("canopy", "n"), ("muggy heat", "n"),
        ("mudslide", "n"), ("stilt house", "n")]),
    ("coast", &[("tide pool", "n"), ("sandbar", "n"), ("cove", "n"), ("lagoon", "n"), ("surf", "n"), ("driftwood", "n"),
        ("fishing net", "n"), ("sea wind", "n"), ("low tide", "n"), ("high tide", "n"), ("seaweed", "n"), ("shipwreck", "n")]),
];

fn domain_of(flag: &str) -> &'static str { match flag { "cold" | "polar" | "tropical" => "weather", _ => "nature" } }

/// ENV_WORDS as the JS object.
pub fn env_words_value() -> Value {
    Value::Object(ENV_WORDS.iter().map(|(f, ws)| (f.to_string(), Value::Array(ws.iter().map(|(g, p)| json!([g, p])).collect()))).collect())
}

/// `environmentConcepts(flags)`: `flags` a JSON object (None or null: no concepts).
pub fn environment_concepts(flags: Option<&Value>) -> Vec<Concept> {
    let Some(flags) = flags.filter(|f| truthy(Some(f))) else { return vec![] };
    ENV_WORDS.iter().filter(|(f, _)| truthy(flags.get(*f))).flat_map(|(f, words)| words.iter().map(move |(gloss, pos)| Concept {
        gloss: gloss.to_string(), pos: pos.to_string(), domain: domain_of(f).into(), core: false, wider: true,
        rank_as: None, species: None, environment: Some(json!(f)),
    })).collect()
}

/// A concept as environmentConcepts writes it.
pub fn concept_value(c: &Concept) -> Value {
    json!({"gloss": c.gloss, "pos": c.pos, "domain": c.domain, "core": c.core, "wider": c.wider, "environment": c.environment})
}

/// `coinEnvironment(flags, state, rngFor, year)`: `entries` the state's, `phonology` its inventory, phonotactics,
/// profile and segment map (an empty map where the inventory has none). `year` is written as `enteredAt`.
pub fn coin_environment(flags: Option<&Value>, entries: &[Entry], phonology: &Phonology, rng_for: &dyn Fn(&str) -> Rng, year: &Value) -> Vec<Entry> {
    let have: crate::fx::IndexSet<String> = entries.iter().filter(|e| !e.retired() && !truthy(e.get("paradigm"))).map(|e| format!("{}|{}", e.gloss, e.pos)).collect();
    let want: Vec<Concept> = environment_concepts(flags).into_iter().filter(|c| !have.contains(&format!("{}|{}", c.gloss, c.pos))).collect();
    if want.is_empty() { return vec![]; }
    let stream = |g: &str| rng_for(g);
    let made = generate_lexicon(&want, phonology, &mut rng_for("ranks"), &LexOpts { stream_for: Some(&stream), ..Default::default() }).roots;
    made.into_iter().enumerate().map(|(i, mut r)| {
        r.id = format!("env:{}|{}", want[i].gloss, want[i].pos);
        r.rank = 350.0 + i as f64;
        r.rest.insert("wider".into(), Value::Bool(true));
        r.rest.insert("environment".into(), want[i].environment.clone().unwrap_or(Value::Null));
        r.rest.insert("enteredAt".into(), year.clone());
        r
    }).collect()
}
