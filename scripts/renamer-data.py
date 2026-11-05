"""
The City Renamer's data (4 Nov 2026, DJ: "make an artefact for this, since i
will be renaming all the cities by hand"): one small file a country and an
index, from data/placenames/*.json, data/gazetteer.json and data/settlers.json,
written to tools/renamer/data/ beside tools/renamer/renamer.html (the page;
published as https://claude.ai/artifact/4qjomc3N91msQepTdnbVgE, with the data
files beside it). DJ's choices live in that artifact's store: renames/<country>
and settlers/<country>.

    python scripts/renamer-data.py      (after npm run placenames, then node scripts/renamer-realism.mjs --pools)

Made names their language cannot say (a sound it has lost, a syllable it cannot build: about 6.5% of them, listed in
tools/renamer/source/unsayable.json by scripts/renamer-realism.mjs --pools) are left out of the name ideas (5 Nov 2026,
DJ: "Yes, do that", to hiding them).
"""
import json, os, re, glob
from pathlib import Path
LT = Path(__file__).resolve().parent.parent.as_posix()
OUT = f'{LT}/tools/renamer/data'
os.makedirs(OUT, exist_ok=True)
gaz = json.load(open(f'{LT}/data/gazetteer.json', encoding='utf-8'))['states']
settlers = json.load(open(f'{LT}/data/settlers.json', encoding='utf-8'))['colonies']
# the map: DJ's country outlines (andah-atlas)
shapes = json.load(open(f'{LT}/data/canon/country-shapes.json', encoding='utf-8'))
NATION_ALIAS = {'Rijan Bu': 'Rijan bu', 'Yihnurda': 'Yihnurga', 'Oyreain': 'Oryreain', 'Etretes': 'Eteretes', 'Praesyu': 'Praesy', 'Isuibul': 'Isubul',
                'Slyiaduun': 'Syliaduun'}
# the cities to rename (4 Nov 2026, DJ: "This doesn't include the new cities?"): every city on his City Population map
# (https://claude.ai/artifact/5in3TCGK9p89GXktXzBNeT): his sheets' cities and the ~2,100 he added there from the
# generator, where he placed them, with his fixes in its store (edits/<key>: a new name, place, country or population)
# laid over its data. Its data.json and edits are saved in tools/renamer/source/ (ArtifactData list of "edits", and
# Artifact read path data.json); refresh both before rebuilding when he has worked on that map.
SRC = f'{LT}/tools/renamer/source'
citypop = json.load(open(f'{SRC}/citypop-data.json', encoding='utf-8'))
FW, FH = citypop['frame']
map_countries = [NATION_ALIAS.get(c[0], c[0]) for c in citypop['countries']]
# is each sheet city's own name realistic for its language? [grade 0-2, why, how it would say it] (scripts/renamer-fit.mjs)
FIT = json.load(open(f'{LT}/tools/renamer/source/fit.json', encoding='utf-8')) if os.path.exists(f'{LT}/tools/renamer/source/fit.json') else {}
# each city's language, off DJ's 1765 language map (scripts/city-languages.mjs); Dahen on the map is Standard Dahen now
CITY_LANG = json.load(open(f'{LT}/tools/renamer/source/city-langs.json', encoding='utf-8')) if os.path.exists(f'{LT}/tools/renamer/source/city-langs.json') else {}
LIVING = {'dahen': 'standard-dahen'}
living = lambda i: LIVING.get(i, i)  # noqa: E731
mcities = {}
ROLES = citypop['extras']['roles']
RIVER, HIGHLAND = 1 << ROLES.index('river'), 1 << ROLES.index('highland')
for i, row in enumerate(citypop['cities']):
    c = dict(zip(citypop['city_fields'], row))
    roles = (citypop['extras']['cities'].get(str(i)) or [0])[0]
    # where it stands: 1 on the coast, 2 on a river, 4 in the highlands
    geo = (1 if c['coastal'] else 0) | (2 if roles & RIVER else 0) | (4 if roles & HIGHLAND else 0)
    mcities[c['key']] = {'name': c['name'], 'country': map_countries[c['country']], 'x': c['x'], 'y': c['y'], 'pop': c['pop'],
                         'capital': bool(c['capital']), 'added': bool(c['added']), 'gone': bool(c['gone']), 'geo': geo}
edits = {}
for p in glob.glob(f'{SRC}/edits/*.json'):
    edits[os.path.basename(p)[:-5]] = json.load(open(p, encoding='utf-8'))
unplaced = 0
for key, e in sorted(edits.items(), key=lambda kv: kv[1].get('t', 0)):
    if e.get('gen_skip'):
        continue
    c = mcities.get(key)
    if c is None:
        if not (e.get('added') and e.get('n') and e.get('x') is not None and e.get('c')):
            unplaced += 1
            continue
        c = mcities[key] = {'name': e['n'], 'country': NATION_ALIAS.get(e['c'], e['c']), 'x': e['x'], 'y': e['y'], 'pop': e.get('pop') or e.get('gpop'),
                            'capital': False, 'added': True, 'gone': False, 'geo': 0}
    if e.get('n'): c['name'] = e['n']
    if e.get('x') is not None: c['x'], c['y'] = e['x'], e['y']
    if e.get('c'): c['country'] = NATION_ALIAS.get(e['c'], e['c'])
    if e.get('pop'): c['pop'] = e['pop']
    if 'gone' in e: c['gone'] = bool(e['gone'])
CITIES = {}
for key, c in mcities.items():
    if c['gone']:
        continue
    lon, lat = round(c['x'] / FW * 360 - 180, 3), round(90 - c['y'] / FH * 180, 3)
    CITIES.setdefault(c['country'], []).append([key, c['name'], round((c['pop'] or 0) / 1e6, 3), lon, lat, c['capital'], c['added'], c['geo'], FIT.get(key)])
for lst in CITIES.values():
    lst.sort(key=lambda r: -r[2])
print(sum(len(v) for v in CITIES.values()), 'cities on the map,', sum(r[6] for v in CITIES.values() for r in v), 'added by DJ;', unplaced, 'fixes without a place skipped')
slug = lambda c: re.sub(r'[^A-Za-z0-9]+', '-', c).strip('-')
kinds, likes = [], []
# the language each made name is in, and its colour on DJ's language maps
PAINT = json.load(open(f'{LT}/data/language-maps/colours.json', encoding='utf-8'))['languages']
LANG_NAMES = {l['id']: l['name'] for l in json.load(open(f'{LT}/data/languages.json', encoding='utf-8'))['languages']}
langs = []
# the order the renamer has published, kept: a pick stores its language as a place in this list (renames/*.map[].lang)
_order = f'{LT}/tools/renamer/langs-order.json'
for _lid in (json.load(open(_order, encoding='utf-8')) if os.path.exists(_order) else []):
    langs.append([_lid, LANG_NAMES.get(_lid, _lid), PAINT.get(_lid, '#888888')])
def lang_idx(lid):
    for i, l in enumerate(langs):
        if l[0] == lid: return i
    langs.append([lid, LANG_NAMES.get(lid, lid), PAINT.get(lid, '#888888')])
    return len(langs) - 1
home_lang = {}
def homeland_lang(nation):
    if nation not in home_lang:
        try: home_lang[nation] = json.load(open(f'{LT}/data/placenames/{nation}.json', encoding='utf-8'))['language']
        except OSError: home_lang[nation] = None
    return home_lang[nation]
def idx(table, v):
    if v not in table: table.append(v)
    return table.index(v)
# what a name needs of its place: 2 the sea, 1 water (a river or the sea), 0 nothing. A copied name needs nothing
# (Boston, Lincolnshire is a port; Boston's name went inland with its people too)
SEA_WORDS = re.compile(r'\b(sea|harbour|port|bay|coast|beach|shore|lagoon|cape|point|tide|whale|seal|driftwood)\b')
WATER_WORDS = re.compile(r'\b(river|stream|ford|bridge|mouth|dam|delta|rapids|ferry)\b')
def needs(r):
    if r.get('shape') == 'transfer':
        return 0
    m = r.get('meaning', '').lower()
    if SEA_WORDS.search(m):
        return 2
    if WATER_WORDS.search(m) or r.get('river'):
        return 1
    return 0
def kind(r):
    s = r.get('shape')
    if s == 'compound':
        mod = 'person' if r.get('founder') else 'river' if r.get('river') else r.get('mod') or 'name'
        return f"{mod} + {r.get('head')}"
    if s == 'transfer': return f"copied from {r['from']['nation']}" + (' (made new)' if r.get('mod') == 'new' else '')
    if s == 'possessive': return "someone's" if r.get('founder') else 'place of a thing'
    return {'people': "a people's name", 'saint': 'saint', 'again': f"{r.get('mod')} + older town", 'simplex': f"{r.get('head')} alone", 'person': "a person's full name"}.get(s, s or '')
# the made names each pool's language cannot say, by pool file (scripts/renamer-realism.mjs --pools)
UNSAY_F = f'{SRC}/unsayable.json'
UNSAY = {f: set(v) for f, v in json.load(open(UNSAY_F, encoding='utf-8')).items()} if os.path.exists(UNSAY_F) else {}
_pool_files = glob.glob(f'{LT}/data/placenames/*.json') + glob.glob(f'{LT}/data/placenames/local/*.json')
if not UNSAY or max(os.path.getmtime(f) for f in _pool_files) > os.path.getmtime(UNSAY_F):
    print('WARNING: unsayable.json is missing or older than the name pools: run node scripts/renamer-realism.mjs --pools first')
left_out = 0
index = []
for p in sorted(glob.glob(f'{LT}/data/placenames/*.json')):
    d = json.load(open(p, encoding='utf-8'))
    c = d['country']; st = gaz[c]
    keyed = []
    # its first pool, then a pool for each other language its cities speak; all in one list, biggest places first
    pool_paths = [f'data/placenames/{Path(p).name}'] + [f'data/placenames/local/{Path(q).name}' for q in sorted(glob.glob(f'{LT}/data/placenames/local/{c}__*.json'))]
    pools = [d] + [json.load(open(f'{LT}/{q}', encoding='utf-8')) for q in pool_paths[1:]]
    # a first pool in a language none of its cities speaks (Chaenia's Yihnurdan) gives only its settler copies
    spoken = {living(CITY_LANG[row[0]]) for row in CITIES.get(c, []) if CITY_LANG.get(row[0])}
    if spoken and d['language'] not in spoken:
        pools[0] = dict(d, names=[r for r in d['names'] if r.get('shape') == 'transfer'])
    for pool, pp in zip(pools, pool_paths):
        n = len(pool['names']) or 1
        no_say = UNSAY.get(pp, set())
        for r in pool['names']:
            if r['name'] in no_say and r.get('shape') != 'transfer':
                left_out += 1
                continue
            f = r['rank'] / n
            size = 0 if r['rank'] <= max(1, round(n * 0.03)) else 1 if r['rank'] <= round(n * 0.25) else 2
            flags = (1 if r.get('readable') else 0) | (2 if r.get('shape') == 'transfer' else 0) | (4 if r.get('sameAs') or r.get('alsoIn') else 0)
            # (a copied name is in its homeland's language: Raledria's Lycroan towns are Lycroan)
            # (a copy of a known city is in that city's own language: renamer-copies.py gives it)
            lid = r.get('lang') or (homeland_lang(r['from']['nation']) if r.get('shape') == 'transfer' else None) or pool['language']
            keyed.append((f, [r['name'], r.get('english', ''), r['meaning'], r.get('ipa', ''), size, idx(kinds, kind(r)), idx(likes, r.get('like', '')), flags,
                              r.get('coinedIn', ''), lang_idx(lid), needs(r)]))
    rows = [row for _, row in sorted(keyed, key=lambda x: x[0])]
    # each city's own language ([9]), where the map gives one
    for row in CITIES.get(c, []):
        cl = CITY_LANG.get(row[0])
        row.append(lang_idx(living(cl)) if cl else None)
    col = settlers.get(c)
    out = {'c': c, 'lang': d['names'][0]['language'] if d['names'] else d['language'],
           'like': [[t['name'], t['share']] for t in d.get('namedLike') or []],
           'settled': [[k, v, col['evidence'].get(k, '')] for k, v in col['origins'].items()] if col else None,
           # [key, name, people (millions), lon, lat, capital, added by DJ, where it stands (1 coast, 2 river, 4 highland),
           #  is its name realistic for the language: [0 no / 1 could be / 2 yes, why, how the language says it] or null], biggest first
           'cities': CITIES.get(c, []),
           'rivers': [[rv['name'], rv.get('english', ''), rv['meaning']] for rv in d.get('rivers') or []],
           'names': rows}
    json.dump(out, open(f'{OUT}/{slug(c)}.json', 'w', encoding='utf-8'), ensure_ascii=False, separators=(',', ':'))
    index.append({'c': c, 'f': f'data/{slug(c)}.json', 'cont': st.get('continent') or 'Other', 'lang': out['lang'], 'cities': len(out['cities']), 'colony': bool(col),
                  # [key, lon, lat] of every city, for "on to the nearest city" across countries
                  'pts': [[row[0], round(row[3], 2), round(row[4], 2)] for row in out['cities']],
                  # the languages its cities speak, most cities first
                  'langs': [i for i, _ in sorted(((i, sum(1 for row in out['cities'] if row[9] == i)) for i in {row[9] for row in out['cities'] if row[9] is not None}), key=lambda x: -x[1])]})
setl = {c: {'cont': v['continent'], 'origins': [[k, w, v['evidence'].get(k, '')] for k, w in v['origins'].items()]} for c, v in settlers.items()}
# the outlines as SVG paths in tenths of a degree (x east from the west edge, y south from the north edge), and each country's box
x0, y0, x1, y1 = shapes['bounds']
S = 10
def path(parts):
    out = []
    for part in parts:
        pts = [(round((lon - x0) * S), round((y1 - lat) * S)) for lon, lat in part]
        d = [f'M{pts[0][0]} {pts[0][1]}']
        rel = [f'{b[0] - a[0]} {b[1] - a[1]}' for a, b in zip(pts, pts[1:]) if b != a]
        out.append(d[0] + ('l' + ' '.join(rel) if rel else '') + 'z')
    return ''.join(out)
mapdata = {'w': round((x1 - x0) * S), 'h': round((y1 - y0) * S), 'scale': S, 'west': x0, 'north': y1, 'countries': {}}
for name, parts in shapes['shapes'].items():
    xs = [p[0] for part in parts for p in part]; ys = [p[1] for part in parts for p in part]
    # (the outlines spell six countries as the atlas does, Praesyu for Praesy: named here as the lists name them)
    mapdata['countries'][NATION_ALIAS.get(name, name)] = {'d': path(parts), 'box': [round((min(xs) - x0) * S), round((y1 - max(ys)) * S), round((max(xs) - min(xs)) * S), round((max(ys) - min(ys)) * S)]}
json.dump(mapdata, open(f'{OUT}/map.json', 'w', encoding='utf-8'), separators=(',', ':'))
json.dump({'countries': index, 'kinds': kinds, 'likes': likes, 'langs': langs, 'settlers': setl, 'noSettlers': [c for c, st in gaz.items() if st.get('continent') in ('Atirha', 'New Ayre') and c not in settlers]}, open(f'{OUT}/index.json', 'w', encoding='utf-8'), ensure_ascii=False, separators=(',', ':'))
sizes = [os.path.getsize(f'{OUT}/{f}') for f in os.listdir(OUT)]
print(left_out, 'made names left out of the ideas: their language cannot say them')
print(len(index), 'countries', len(sizes), 'files', round(sum(sizes) / 1e6, 1), 'MB total, biggest', round(max(sizes) / 1e3), 'KB', len(kinds), 'kinds', len(likes), 'likes')

# the copy to publish: the page with its script in plain ASCII (escapes for every other character, so no
# reader's encoding can break it) and the data beside it
import shutil
PUB = f'{LT}/tools/renamer/publish'
shutil.rmtree(PUB, ignore_errors=True)
shutil.copytree(OUT, f'{PUB}/data')
page = open(f'{LT}/tools/renamer/renamer.html', encoding='utf-8').read()
page = re.sub(r'<script>(.*)</script>', lambda m: '<script>' + ''.join(c if ord(c) < 128 else '\\u%04x' % ord(c) for c in m.group(1)) + '</script>', page, flags=re.S)
open(f'{PUB}/renamer.html', 'w', encoding='utf-8').write(page)
print('publish copy in', PUB)
