"""
A new name for every city DJ added on his City Population map (4 Nov 2026, DJ:
"Can you auto change every city that is new? To a new name"): the ~2,140 towns
he added there from the old generator each take a name from their country's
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

    python scripts/renamer-autoname.py [--keep <dir of renames docs>]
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
now = datetime.now(timezone.utc).isoformat()
total = 0
for p in sorted(glob.glob(f'{DATA}/*.json')):
    if p.endswith(('index.json', 'map.json')):
        continue
    rd = json.load(open(p, encoding='utf-8'))
    c = rd['c']
    cities = rd['cities']  # [key, name, people (m), lon, lat, capital, added], biggest first
    new = [(i, row) for i, row in enumerate(cities) if row[6]]
    if not new:
        continue
    made = json.load(open(f'{LT}/data/placenames/{c}.json', encoding='utf-8'))['names']
    kept = {}
    if keep_dir and os.path.exists(f'{keep_dir}/{slug(c)}.json'):
        kept = {k: v for k, v in json.load(open(f'{keep_dir}/{slug(c)}.json', encoding='utf-8')).get('map', {}).items() if not v.get('auto')}
    on_map = {row[1].lower() for row in cities}
    used = {v['name'].lower() for v in kept.values()}
    pool = [r for r in made if r['shape'] != 'again' and not r.get('sameAs') and not r.get('alsoIn') and '(' not in r['name']
            and r['name'].lower() not in on_map]
    picks = dict(kept)
    n = len(cities)
    for i, (key, name, *_rest) in new:
        if key in picks:
            continue
        # the generator's rank for a place this big in this country
        want = (i + 0.5) / n * len(made)
        best = min((r for r in pool if r['name'].lower() not in used), key=lambda r: abs(r['rank'] - want), default=None)
        if not best:
            continue
        used.add(best['name'].lower())
        picks[key] = {'old': name, 'name': best['name'], 'english': best.get('english', ''), 'meaning': best['meaning'], 'ipa': best.get('ipa', ''),
                      'coinedIn': best.get('coinedIn', ''), 'auto': True}
    doc = {'country': c, 'map': picks, 'shortlist': [], 'updated': now}
    json.dump(doc, open(f'{OUT}/{slug(c)}.json', 'w', encoding='utf-8'), ensure_ascii=False)
    total += sum(1 for v in picks.values() if v.get('auto'))
    print(f'{c:22} {len(new):4} new cities, {sum(1 for v in picks.values() if v.get("auto")):4} named', file=sys.stderr if total > 10**9 else sys.stdout)
print(f'{total} new cities named; documents in {OUT}')
