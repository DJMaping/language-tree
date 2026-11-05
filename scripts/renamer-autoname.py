"""
A name for every city on DJ's City Population map that he has not named himself, in the language its people speak
(4 Nov 2026). History: first only the ~2,140 cities he added ("Can you auto change every city that is new?"), then
every one but the 591 canon cities ("Those should all stay as the name they had originally. Every other city,
change"); now (DJ: "look at the linguistic map in the andah language map, then map out all the cities names, use that
to work out its names, you can change the names of all cities as you see fit from now on") every city, canon ones
too, in the language DJ's 1765 language map gives it (scripts/city-languages.mjs).

  * A city DJ named himself keeps his name, whatever it is.
  * A canon city whose name its own language can say as it is keeps it, as a name of that language (marked kept): the
    canon stays where it already fits (scripts/renamer-fit.mjs judges it in the city's language).
  * Every other city takes a made name of its language: the country's first pool (data/placenames/<Country>.json)
    where the city speaks the country's main language, else the pool made for that language there
    (data/placenames/local/<Country>__<lang>.json, scripts/build-local-placenames.js). Matched by size within the
    cities of that language, the way the generator ranks its names, so a big city gets a big-city name.
  * Never a name used in any other country (a colony's copy of a homeland's town excepted, as Boston and Boston), nor
    one already on the country's map, nor one of the generator's "Upper X" names or marked repeats; a sea name only for
    a coastal city, a river name only on a river or the coast.

Writes one store document a country to tools/renamer/autonames/<slug>.json, in the City Renamer's own shape
(renames/<slug>: {country, map: {cityKey: {old, name, english, meaning, ipa, coinedIn, lang, auto[, kept]}},
shortlist, skipped, updated}), to be written to the artifact's store with ArtifactData after a fresh read of it:

    python scripts/renamer-autoname.py --keep <dir of renames docs>
"""
import glob
import json
import math
import os
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

LT = Path(__file__).resolve().parent.parent.as_posix()
DATA = f'{LT}/tools/renamer/data'
OUT = f'{LT}/tools/renamer/autonames'
os.makedirs(OUT, exist_ok=True)
slug = lambda c: re.sub(r'[^A-Za-z0-9]+', '-', c).strip('-')  # noqa: E731
keep_dir = sys.argv[sys.argv.index('--keep') + 1] if '--keep' in sys.argv else None
# what a name needs of its place, as the renamer reads it (scripts/renamer-data.py needs)
_src = open(f'{LT}/scripts/renamer-data.py', encoding='utf-8').read()
_ns = {'re': re}
exec(_src[_src.index('SEA_WORDS ='):_src.index('def kind(r):')], _ns)
NEEDS = _ns['needs']
now = datetime.now(timezone.utc).isoformat()
index = json.load(open(f'{DATA}/index.json', encoding='utf-8'))
LANGS = index['langs']                      # [id, name, colour]
LIVING = {'dahen': 'standard-dahen'}


# the canon cities, by their key on the map
def canon_keys():
    canon = json.load(open(f'{LT}/data/canon/cities.json', encoding='utf-8'))['cities']
    allc = []
    for q in glob.glob(f'{DATA}/*.json'):
        if q.endswith(('index.json', 'map.json')):
            continue
        rd = json.load(open(q, encoding='utf-8'))
        allc += [(rd['c'], row) for row in rd['cities']]
    far = lambda a, b, c, d: math.hypot((a - c) * math.cos(math.radians((b + d) / 2)), b - d)  # noqa: E731
    keys = set()
    for x in canon:
        # by name, where it stands (a town of that name far off is another town: Raledria's added Jitana)
        named = [row for _, row in allc if row[1] == x['name'] and far(x['lon'], x['lat'], row[3], row[4]) < 0.6]
        if len(named) == 1:
            keys.add(named[0][0])
            continue
        # two of that name, or the map spells it differently: the nearest city in its country
        c, row = min(allc, key=lambda cr: far(x['lon'], x['lat'], cr[1][3], cr[1][4]))
        if far(x['lon'], x['lat'], row[3], row[4]) < 0.6 and (row[1] == x['name'] or c == x['nation'] or not any(cc == x['nation'] for cc, _ in allc)):
            keys.add(row[0])
    return keys


CANON = canon_keys()
saved = {}
if keep_dir:
    for q in glob.glob(f'{keep_dir}/*.json'):
        d = json.load(open(q, encoding='utf-8'))
        if d.get('country'):
            saved[d['country']] = d
# every name DJ has given, in every country: never given again elsewhere
used_by = {}
for c, d in saved.items():
    for v in (d.get('map') or {}).values():
        if v.get('name') and not v.get('auto'):
            used_by.setdefault(v['name'].lower(), set()).add(c)
is_copy = lambda r: r.get('shape') == 'transfer'  # noqa: E731
# a made name's language anywhere, as the renamer shows it (for picks DJ took from another country's names)
ROWLANG = {}
for q in glob.glob(f'{DATA}/*.json'):
    if not q.endswith(('index.json', 'map.json')):
        for r in json.load(open(q, encoding='utf-8'))['names']:
            ROWLANG.setdefault(r[0], r[9])
RELANG = '--relang' in sys.argv
# (--only <Country>: that country alone, every name in use elsewhere, Claude's too, kept from it)
ONLY = sys.argv[sys.argv.index('--only') + 1] if '--only' in sys.argv else None
if ONLY:
    for c, d in saved.items():
        if c != ONLY:
            for v in (d.get('map') or {}).values():
                if v.get('name'):
                    used_by.setdefault(v['name'].lower(), set()).add(c)
# countries whose towns love to copy the world's best-known cities (tools/renamer/world-copiers.json), and how many do
COPIERS = json.load(open(f'{LT}/tools/renamer/world-copiers.json', encoding='utf-8'))['countries']
relang_n = 0

files = sorted(q for q in glob.glob(f'{DATA}/*.json') if not q.endswith(('index.json', 'map.json')))
total = kept_n = made_n = 0
for q in files:
    rd = json.load(open(q, encoding='utf-8'))
    c = rd['c']
    if ONLY and c != ONLY:
        continue
    cities = rd['cities']           # [key, name, people (m), lon, lat, capital, added, geo, fit, langIdx], biggest first
    try:
        main = json.load(open(f'{LT}/data/placenames/{c}.json', encoding='utf-8'))
    except FileNotFoundError:
        continue
    pools = {main['language']: main['names']}
    world = []
    for lp in glob.glob(f'{LT}/data/placenames/local/{c}__*.json'):
        d = json.load(open(lp, encoding='utf-8'))
        if d['language'] == 'world':
            world = d['names']
        else:
            pools[d['language']] = d['names']
    copy_rate = COPIERS.get(c, 0)
    copy_rate = copy_rate.get('rate', 0) if isinstance(copy_rate, dict) else copy_rate
    lang_of_row = {r[0]: r[9] for r in rd['names']}     # a made name's language index, as the renamer shows it
    doc = saved.get(c) or {}
    mine = {k: v for k, v in (doc.get('map') or {}).items() if not v.get('auto')}
    # (--relang) a pick of DJ's in a language his language map does not give that city is made again in its own, his
    # kept as the pick before it (prev), so the card's Undo brings it back: he said "you can change the names of all
    # cities as you see fit"
    redo = {}
    if RELANG:
        cl = {row[0]: (row[9] if len(row) > 9 else None) for row in cities}
        for k, v in list(mine.items()):
            pl = v.get('lang') if v.get('lang') is not None else (cl.get(k) if v.get('own') else ROWLANG.get(v['name']))
            if cl.get(k) is not None and pl is not None and pl != cl[k] and ' after the ' not in (v.get('meaning') or '') and not v.get('kept') and not v.get('own'):
                redo[k] = {x: y for x, y in v.items() if x != 'prev'}
                del mine[k]
                n_used = used_by.get(v['name'].lower())
                if n_used:
                    n_used.discard(c)
    skipped = doc.get('skipped', [])
    on_map = {row[1].lower() for row in cities}
    here = {v['name'].lower() for v in mine.values()} | {n.lower() for n in skipped}
    picks = dict(mine)
    # the cities of each language, biggest first, for size-matching within the language
    groups = {}
    for i, row in enumerate(cities):
        li = row[9] if len(row) > 9 else None
        lid = LIVING.get(LANGS[li][0], LANGS[li][0]) if li is not None else main['language']
        if lid not in pools:
            lid = main['language']
        groups.setdefault(lid, []).append(row)
    for lid, rows in groups.items():
        pool = [r for r in pools[lid] if r['shape'] != 'again' and not r.get('sameAs') and not r.get('alsoIn') and '(' not in r['name']
                and r['name'].lower() not in on_map]
        need = {r['name']: NEEDS(r) for r in pool}
        n = len(rows)
        for j, row in enumerate(rows):
            key, name, geo, fit = row[0], row[1], row[7], row[8]
            if key in picks:
                continue
            total += 1
            li = LANGS.index(next(x for x in LANGS if x[0] == lid)) if any(x[0] == lid for x in LANGS) else None
            # a town of a copying country takes a known place's name, at its rate (the same towns each run), the more
            # famous the likelier, never twice in the country
            if copy_rate and world and (int(__import__('hashlib').md5(f'{c}|{key}'.encode()).hexdigest(), 16) % 1000) / 1000 < copy_rate:
                free_w = [r for r in world if r['name'].lower() not in here and r['english'].lower() not in on_map]
                if free_w:
                    h = int(__import__('hashlib').md5(f'pick|{c}|{key}'.encode()).hexdigest(), 16)
                    # fame: a place's people, and a capital twice over (the world knows its capitals)
                    ws = [((r['from'].get('people') or 0.01) ** 1.3) * (2 if r['from'].get('capital') else 1) for r in free_w]
                    t = (h % 100000) / 100000 * sum(ws)
                    for r, wgt in zip(free_w, ws):
                        t -= wgt
                        if t <= 0:
                            break
                    rl = r.get('lang')
                    picks[key] = {'old': name, 'name': r['name'], 'english': r['english'], 'meaning': r['meaning'], 'ipa': r.get('ipa', ''), 'coinedIn': '',
                                  'lang': LANGS.index(next(x for x in LANGS if x[0] == rl)) if rl and any(x[0] == rl for x in LANGS) else li, 'auto': True}
                    here.add(r['name'].lower()); made_n += 1
                    continue
            # a canon name its language can say as it is stays, as a name of that language
            if key in CANON and fit and fit[0] == 2 and len(fit) > 8 and fit[7]:
                own = fit[8] or name
                if own.lower() not in used_by or used_by[own.lower()] <= {c}:
                    picks[key] = {'old': name, 'name': own, 'english': re.sub(r'\s*\(.*\)\s*$', '', name), 'meaning': '', 'ipa': fit[2] or '',
                                  'coinedIn': '', 'lang': li, 'auto': True, 'kept': True}
                    here.add(own.lower()); used_by.setdefault(own.lower(), set()).add(c); kept_n += 1
                    continue
            fits = lambda r: need.get(r['name'], 0) == 0 or (need[r['name']] == 1 and geo & 3) or (need[r['name']] == 2 and geo & 1)  # noqa: E731
            free = lambda r: r['name'].lower() not in here and (is_copy(r) or not (used_by.get(r['name'].lower(), set()) - {c}))  # noqa: E731
            want = (j + 0.5) / n * len(pools[lid])
            best = min((r for r in pool if free(r) and fits(r)), key=lambda r: abs(r['rank'] - want), default=None)
            if not best:
                continue
            here.add(best['name'].lower()); used_by.setdefault(best['name'].lower(), set()).add(c); made_n += 1
            picks[key] = {'old': name, 'name': best['name'], 'english': best.get('english', ''), 'meaning': best['meaning'], 'ipa': best.get('ipa', ''),
                          'coinedIn': best.get('coinedIn', ''), 'lang': lang_of_row.get(best['name'], li), 'auto': True}
            if key in redo:
                picks[key]['prev'] = redo[key]
                relang_n += 1
    out = {'country': c, 'map': picks, 'shortlist': doc.get('shortlist', []), 'skipped': skipped, 'updated': now}
    json.dump(out, open(f'{OUT}/{slug(c)}.json', 'w', encoding='utf-8'), ensure_ascii=False)
print(f'{relang_n} of DJ picks in another language than their city made again in its own (his kept for Undo)')
print(f'{total} cities named for DJ: {kept_n} canon names kept in their own language, {made_n} made names; his own picks kept; documents in {OUT}')
