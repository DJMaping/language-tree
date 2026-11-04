"""
The City Renamer's data (4 Nov 2026, DJ: "make an artefact for this, since i
will be renaming all the cities by hand"): one small file a country and an
index, from data/placenames/*.json, data/gazetteer.json and data/settlers.json,
written to tools/renamer/data/ beside tools/renamer/renamer.html (the page;
published as https://claude.ai/artifact/4qjomc3N91msQepTdnbVgE, with the data
files beside it). DJ's choices live in that artifact's store: renames/<country>
and settlers/<country>.

    python scripts/renamer-data.py      (after npm run placenames)
"""
import json, os, re, glob
from pathlib import Path
LT = Path(__file__).resolve().parent.parent.as_posix()
OUT = f'{LT}/tools/renamer/data'
os.makedirs(OUT, exist_ok=True)
gaz = json.load(open(f'{LT}/data/gazetteer.json', encoding='utf-8'))['states']
settlers = json.load(open(f'{LT}/data/settlers.json', encoding='utf-8'))['colonies']
slug = lambda c: re.sub(r'[^A-Za-z0-9]+', '-', c).strip('-')
kinds, likes = [], []
def idx(table, v):
    if v not in table: table.append(v)
    return table.index(v)
def kind(r):
    s = r.get('shape')
    if s == 'compound':
        mod = 'person' if r.get('founder') else 'river' if r.get('river') else r.get('mod') or 'name'
        return f"{mod} + {r.get('head')}"
    if s == 'transfer': return f"copied from {r['from']['nation']}" + (' (made new)' if r.get('mod') == 'new' else '')
    if s == 'possessive': return "someone's" if r.get('founder') else 'place of a thing'
    return {'people': "a people's name", 'saint': 'saint', 'again': f"{r.get('mod')} + older town", 'simplex': f"{r.get('head')} alone", 'person': "a person's full name"}.get(s, s or '')
index = []
for p in sorted(glob.glob(f'{LT}/data/placenames/*.json')):
    d = json.load(open(p, encoding='utf-8'))
    c = d['country']; st = gaz[c]; n = len(d['names'])
    rows = []
    for r in d['names']:
        f = r['rank'] / n
        size = 0 if r['rank'] <= max(1, round(n * 0.03)) else 1 if r['rank'] <= round(n * 0.25) else 2
        flags = (1 if r.get('readable') else 0) | (2 if r.get('shape') == 'transfer' else 0) | (4 if r.get('sameAs') or r.get('alsoIn') else 0)
        rows.append([r['name'], r.get('english', ''), r['meaning'], r.get('ipa', ''), size, idx(kinds, kind(r)), idx(likes, r.get('like', '')), flags,
                     r.get('coinedIn', '')])
    col = settlers.get(c)
    out = {'c': c, 'lang': d['names'][0]['language'] if d['names'] else d['language'],
           'like': [[t['name'], t['share']] for t in d.get('namedLike') or []],
           'settled': [[k, v, col['evidence'].get(k, '')] for k, v in col['origins'].items()] if col else None,
           'canon': [[x['name'], x.get('pop')] for x in st.get('cities') or []],
           'rivers': [[rv['name'], rv.get('english', ''), rv['meaning']] for rv in d.get('rivers') or []],
           'names': rows}
    json.dump(out, open(f'{OUT}/{slug(c)}.json', 'w', encoding='utf-8'), ensure_ascii=False, separators=(',', ':'))
    index.append({'c': c, 'f': f'data/{slug(c)}.json', 'cont': st.get('continent') or 'Other', 'lang': out['lang'], 'canon': len(out['canon']), 'colony': bool(col)})
setl = {c: {'cont': v['continent'], 'origins': [[k, w, v['evidence'].get(k, '')] for k, w in v['origins'].items()]} for c, v in settlers.items()}
json.dump({'countries': index, 'kinds': kinds, 'likes': likes, 'settlers': setl, 'noSettlers': [c for c, st in gaz.items() if st.get('continent') in ('Atirha', 'New Ayre') and c not in settlers]}, open(f'{OUT}/index.json', 'w', encoding='utf-8'), ensure_ascii=False, separators=(',', ':'))
sizes = [os.path.getsize(f'{OUT}/{f}') for f in os.listdir(OUT)]
print(len(index), 'countries', len(sizes), 'files', round(sum(sizes) / 1e6, 1), 'MB total, biggest', round(max(sizes) / 1e3), 'KB', len(kinds), 'kinds', len(likes), 'likes')
