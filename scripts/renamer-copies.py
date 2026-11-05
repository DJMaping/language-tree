"""
Names copied from the world's best-known cities, for countries that love to (5 Nov 2026, DJ: "make Phuris use names
from all over the world, they love taking city names from known places"), as American towns took Paris, Athens,
Moscow and Cairo. Which countries, and how many of their towns copy, is tools/renamer/world-copiers.json.

The known places are the 200 biggest cities on DJ's City Population map and every capital, under the names they have
now in the City Renamer (DJ's pick, Claude's, or the old name), each as its own spelling and English form and in its own
language. Writes data/placenames/local/<Country>__world.json, a pool the renamer shows among the country's name ideas
(copied, "after <city>, <country>") and scripts/renamer-autoname.py draws on.

    python scripts/renamer-copies.py --names <dir of renames docs>
"""
import glob
import json
import os
import re
import sys
from pathlib import Path

LT = Path(__file__).resolve().parent.parent.as_posix()
DATA = f'{LT}/tools/renamer/data'
names_dir = sys.argv[sys.argv.index('--names') + 1] if '--names' in sys.argv else f'{LT}/tools/renamer/current/renames'
COPIERS = json.load(open(f'{LT}/tools/renamer/world-copiers.json', encoding='utf-8'))['countries']
index = json.load(open(f'{DATA}/index.json', encoding='utf-8'))
LANGS = index['langs']
saved = {}
for q in glob.glob(f'{names_dir}/*.json'):
    d = json.load(open(q, encoding='utf-8'))
    if d.get('country'):
        saved[d['country']] = d.get('map') or {}

# every city, under its name now
world = []
for q in glob.glob(f'{DATA}/*.json'):
    if q.endswith(('index.json', 'map.json')):
        continue
    rd = json.load(open(q, encoding='utf-8'))
    c = rd['c']
    for row in rd['cities']:
        key, old, pop, cap = row[0], row[1], row[2] or 0, row[5]
        r = saved.get(c, {}).get(key)
        name = r['name'] if r else re.sub(r'\s*\(.*\)\s*$', '', old)
        english = (r.get('english') if r else None) or re.sub(r'\s*\(.*\)\s*$', '', old)
        li = r.get('lang') if r and r.get('lang') is not None else (row[9] if len(row) > 9 else None)
        world.append({'country': c, 'name': name, 'english': english, 'ipa': (r or {}).get('ipa', ''), 'pop': pop, 'capital': bool(cap),
                      'lang': LANGS[li][0] if li is not None and li < len(LANGS) else None})
world.sort(key=lambda x: -x['pop'])
cont_of = {c['c']: c['cont'] for c in index['countries']}
for country, how in COPIERS.items():
    # the continents it copies from (DJ: Phuris, "use only Quian and Ayuman cities"); their 200 biggest and every capital
    conts = set(how.get('from') or []) if isinstance(how, dict) else set()
    among = [x for x in world if not conts or cont_of.get(x['country']) in conts]
    known = among[:200] + [x for x in among[200:] if x['capital']]
    pool, seen = [], set()
    for x in known:
        if x['country'] == country or x['english'].lower() in seen or len(x['english']) < 3:
            continue
        seen.add(x['english'].lower())
        pool.append(x)
    names = [{'rank': i + 1, 'name': x['name'], 'english': x['english'], 'ipa': x['ipa'], 'meaning': f"after {x['english']}, {x['country']}",
              'shape': 'transfer', 'from': {'nation': x['country'], 'city': x['english'], 'people': x['pop'], 'capital': x['capital']}, 'lang': x['lang'], 'readable': True,
              'coinedIn': ''} for i, x in enumerate(pool)]
    out = {'country': country, 'language': 'world', 'made': 'copied from the world\'s best-known cities', 'names': names}
    json.dump(out, open(f'{LT}/data/placenames/local/{country}__world.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print(f'{country}: {len(names)} known places to copy{" from " + " and ".join(sorted(conts)) if conts else ""}, e.g. {", ".join(n["english"] + " (" + n["from"]["nation"] + ")" for n in names[:8])}')
