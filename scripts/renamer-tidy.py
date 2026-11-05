"""
Big cities with awkward names, named again (5 Nov 2026, DJ: "are any of the largest population ones have weird
spelling/pronunciation names?", under his "you can change the names of all cities as you see fit").

A name is awkward in its English (map) form when it is long (13+ letters, 6+ syllables), starts in a way English never
does (Rr, Hn, Nr...), has a run English cannot read (khh, hh, a cluster of four consonants, four vowels, a tripled
letter), or many h's. For every city of a million people or more whose name Claude picked and is awkward, this picks
again from the same language's pool there: a name with none of those, near the old one's size rank, fitting the place,
used nowhere else. DJ's picks and kept canon names are never touched. Writes tools/renamer/autonames/<slug>.json for the
countries changed (start from a fresh read of the store: --keep <dir>).

    python scripts/renamer-tidy.py --keep <dir of renames docs> [--min 1.0]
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
keep_dir = sys.argv[sys.argv.index('--keep') + 1]
MIN = float(sys.argv[sys.argv.index('--min') + 1]) if '--min' in sys.argv else 1.0
slug = lambda c: re.sub(r'[^A-Za-z0-9]+', '-', c).strip('-')  # noqa: E731
_src = open(f'{LT}/scripts/renamer-data.py', encoding='utf-8').read()
_ns = {'re': re}
exec(_src[_src.index('SEA_WORDS ='):_src.index('def kind(r):')], _ns)
NEEDS = _ns['needs']
LANGS = json.load(open(f'{DATA}/index.json', encoding='utf-8'))['langs']

ODD_START = re.compile(r"^(hn|nr|ml|mn|nm|tl|sr|pf|dz|ng|mb|nd|nt|rr|ll|hl|hr|hw|pn|ps|pt|tk|kt|gb|kp|bv|vl|zr|xr|fm|lh|rh|wr|yh|jh|mr|tn|tm|km|dl|dn|bn|fk|xk|pm|pk|kh[^aeiou]|ph[^aeiouy]|qw)")


# English words a town should not be called (a whole word), and a few never to appear inside a name at all
RUDE = set('fart farts shit piss cum cock dick tit tits ass arse butt poo poop porn sex fuck cunt twat wank bum crap damn hell nazi rape slut whore fag '
           'retard kill death dead vomit puke turd anus penis vagina boob boobs bitch bastard prick pussy scum satan sperm semen nob knob dung pus'.split())
RUDE_IN = re.compile(r'fuck|cunt|nigg|shit|twat|wank|rape|piss|porn|cock|dick')


def awkward(en):
    letters = re.sub(r'[^a-z]', '', en.lower())
    why = []
    if any(w in RUDE for w in re.findall(r'[a-z]+', en.lower())) or RUDE_IN.search(letters):
        why.append('an English rude word')
    if len(letters) >= 13:
        why.append('long')
    if len(re.findall(r'[aeiouy]+', letters)) >= 6:
        why.append('6+ syllables')
    for w in en.lower().split():
        if ODD_START.match(w): why.append(f'starts {w[:2]}')
        if re.search(r'(.)\1\1', w): why.append('tripled letter')
        if re.search(r'khh|hh|ww|yy|aaa|iii|uuu|ooo|xx|qq', w): why.append('hard run')
        if re.search(r'[^aeiouy]{4,}', w): why.append('four consonants')
        if re.search(r'[aeiou]{4,}', w): why.append('four vowels')
        if re.search(r'q(?!u)[^aeiouy]', w): why.append('q + consonant')
        if w.count('h') >= 3: why.append('many h')
    return why


saved = {}
for q in glob.glob(f'{keep_dir}/*.json'):
    d = json.load(open(q, encoding='utf-8'))
    if d.get('country'):
        saved[d['country']] = d
used = set()
for d in saved.values():
    for v in (d.get('map') or {}).values():
        if v.get('name'):
            used.add(v['name'].lower())
changed, now = [], datetime.now(timezone.utc).isoformat()
for q in sorted(glob.glob(f'{DATA}/*.json')):
    if q.endswith(('index.json', 'map.json')):
        continue
    rd = json.load(open(q, encoding='utf-8'))
    c = rd['c']
    doc = saved.get(c)
    if not doc:
        continue
    picks = doc['map']
    try:
        main = json.load(open(f'{LT}/data/placenames/{c}.json', encoding='utf-8'))
    except FileNotFoundError:
        continue
    pools = {main['language']: main['names']}
    for lp in glob.glob(f'{LT}/data/placenames/local/{c}__*.json'):
        d = json.load(open(lp, encoding='utf-8'))
        if d['language'] != 'world':
            pools[d['language']] = d['names']
    lang_of_row = {r[0]: r[9] for r in rd['names']}
    on_map = {row[1].lower() for row in rd['cities']}
    n_changed = 0
    for row in rd['cities']:
        key, old, pop, geo = row[0], row[1], row[2] or 0, row[7]
        v = picks.get(key)
        if pop < MIN or not v or not v.get('auto') or v.get('kept') or ' after ' in (v.get('meaning') or ''):
            continue
        why = awkward(v.get('english') or v['name'])
        if not why:
            continue
        li = v.get('lang')
        lid = LANGS[li][0] if li is not None and li < len(LANGS) else main['language']
        lid = {'dahen': 'standard-dahen'}.get(lid, lid)
        pool = pools.get(lid) or pools[main['language']]
        rank_now = next((r['rank'] for r in pool if r['name'] == v['name']), len(pool) // 20)
        def fits(r):
            n = NEEDS(r)
            return n == 0 or (n == 1 and geo & 3) or (n == 2 and geo & 1)
        cand = [r for r in pool if r['shape'] not in ('again', 'transfer') and not r.get('sameAs') and not r.get('alsoIn') and '(' not in r['name']
                and r['name'].lower() not in used and r['name'].lower() not in on_map and fits(r) and not awkward(r.get('english') or r['name'])]
        if not cand:
            print(f'  {c}: {v.get("english")} ({pop}m) has no readable name left in {lid}')
            continue
        best = min(cand, key=lambda r: abs(r['rank'] - rank_now))
        used.add(best['name'].lower())
        picks[key] = {'old': old, 'name': best['name'], 'english': best.get('english', ''), 'meaning': best['meaning'], 'ipa': best.get('ipa', ''),
                      'coinedIn': best.get('coinedIn', ''), 'lang': lang_of_row.get(best['name'], li), 'auto': True,
                      'prev': {x: y for x, y in v.items() if x != 'prev'}}
        changed.append((c, pop, v.get('english'), best.get('english'), best['meaning'], ', '.join(dict.fromkeys(why))))
        n_changed += 1
    if n_changed:
        doc = dict(doc, map=picks, updated=now)
        json.dump(doc, open(f'{OUT}/{slug(c)}.json', 'w', encoding='utf-8'), ensure_ascii=False)
for c, pop, a, b, m, why in sorted(changed, key=lambda x: -x[1]):
    print(f'{c:<14} {pop:5.1f}m  {a:<22} -> {b:<14} "{m}"   ({why})')
print(f'{len(changed)} awkward names of cities of {MIN}m+ picked again')
