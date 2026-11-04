"""
A new name for every city on DJ's City Population map that is not one of the
591 canon cities (4 Nov 2026, DJ: "Can you auto change every city that is new?
To a new name", then: the very original cities "should all stay as the name they
had originally. Every other city, change"). The canon cities are
data/canon/cities.json (his games' flight-cities list), found on the map by name,
or by place (within 0.6 degrees, same country) where the map spells one
differently; those are left for him. Every other city, the ~2,140 he added there
from the old generator and the ~1,900 of his sheets' towns that are not canon,
takes a name from their country's
thousand made names (data/placenames/<Country>.json), matched by size, the way
the generator ranks its names: a new city that is its country's 30th biggest of
300 takes the name the generator made for a place at about that rank (100th of
1,000), so the big new cities get big-city names. Never a name already on the
country's map or already picked there, nor one of the generator's "Upper X"
names, which lean on a town the map may not have, nor a repeat it marked.

Writes one store document a country to tools/renamer/autonames/<slug>.json, in
the City Renamer's own shape (renames/<slug>: {country, map: {cityKey: {old,
name, english, meaning, ipa, coinedIn, auto}}, shortlist, updated}); they are
written to the artifact's store with ArtifactData. Picks DJ made himself are
kept: run it against a fresh read of renames/ (--keep <dir>) once he has started.

    python scripts/renamer-autoname.py [--keep <dir of renames docs> [--refit]]

A name that speaks of the sea goes only to a coastal city, one of a river only to a city on a river or the coast
(the City Population map's own reading of each city; DJ: Lachaa "means sea town, yet is very inland"). With
--refit, picks made for him that already fit their place are kept, and only the rest are picked again.
"""
import glob
import json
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
_ns = {'re': __import__('re')}
exec(_src[_src.index('SEA_WORDS ='):_src.index('def kind(r):')], _ns)
NEEDS = _ns['needs']
now = datetime.now(timezone.utc).isoformat()


# the canon cities, by their key on the map
def canon_keys():
    import math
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
print(f'{len(CANON)} canon cities kept as they are')
total = 0
for p in sorted(glob.glob(f'{DATA}/*.json')):
    if p.endswith(('index.json', 'map.json')):
        continue
    rd = json.load(open(p, encoding='utf-8'))
    c = rd['c']
    cities = rd["cities"]  # [key, name, people (m), lon, lat, capital, added, where it stands], biggest first
    new = [(i, row) for i, row in enumerate(cities) if row[0] not in CANON]
    if not new:
        continue
    made = json.load(open(f'{LT}/data/placenames/{c}.json', encoding='utf-8'))['names']
    kept, shortlist, skipped = {}, [], []
    if keep_dir and os.path.exists(f'{keep_dir}/{slug(c)}.json'):
        shortlist = json.load(open(f'{keep_dir}/{slug(c)}.json', encoding='utf-8')).get('shortlist', [])
        skipped = json.load(open(f'{keep_dir}/{slug(c)}.json', encoding='utf-8')).get('skipped', [])
        # DJ's own picks always; a pick made for him while it still fits its place (--refit)
        saved = json.load(open(f'{keep_dir}/{slug(c)}.json', encoding='utf-8')).get('map', {})
        geo_now = {row[0]: row[7] for row in cities}
        need_now = {r['name']: NEEDS(r) for r in made}
        def still_fits(k, v):
            n = need_now.get(v['name'], 0)
            return n == 0 or (n == 1 and geo_now.get(k, 0) & 3) or (n == 2 and geo_now.get(k, 0) & 1)
        # (never a pick made for him on a canon city: those keep their names until he renames them)
        kept = {k: v for k, v in saved.items() if not v.get('auto') or (k not in CANON and '--refit' in sys.argv and still_fits(k, v))}
        for k, v in saved.items():
            if v.get('auto') and k in CANON:
                print(f'  {c}: {v["old"]} is canon, so it keeps its name (was to be {v.get("english")})')
    on_map = {row[1].lower() for row in cities}
    used = {v['name'].lower() for v in kept.values()} | {n.lower() for n in skipped}
    pool = [r for r in made if r['shape'] != 'again' and not r.get('sameAs') and not r.get('alsoIn') and '(' not in r['name']
            and r['name'].lower() not in on_map]
    need = {r['name']: NEEDS(r) for r in made}
    geo_of = {row[0]: row[7] for row in cities}
    fits = lambda name, key: need.get(name, 0) == 0 or (need[name] == 1 and geo_of[key] & 3) or (need[name] == 2 and geo_of[key] & 1)  # noqa: E731
    picks = dict(kept)
    n = len(cities)
    for i, (key, name, *_rest) in new:
        if key in picks:
            continue
        # the generator's rank for a place this big in this country
        want = (i + 0.5) / n * len(made)
        best = min((r for r in pool if r['name'].lower() not in used and fits(r['name'], key)), key=lambda r: abs(r['rank'] - want), default=None)
        if not best:
            continue
        used.add(best['name'].lower())
        picks[key] = {'old': name, 'name': best['name'], 'english': best.get('english', ''), 'meaning': best['meaning'], 'ipa': best.get('ipa', ''),
                      'coinedIn': best.get('coinedIn', ''), 'auto': True}
    doc = {'country': c, 'map': picks, 'shortlist': shortlist, 'skipped': skipped, 'updated': now}
    json.dump(doc, open(f'{OUT}/{slug(c)}.json', 'w', encoding='utf-8'), ensure_ascii=False)
    total += sum(1 for v in picks.values() if v.get('auto'))
    print(f'{c:22} {len(new):4} cities to name, {sum(1 for v in picks.values() if v.get("auto")):4} named')
print(f'{total} cities named; documents in {OUT}')
