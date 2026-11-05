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

With --realism (5 Nov, DJ: "Give one last realism check") it instead picks again every Claude pick that
scripts/renamer-realism.mjs found at fault (tools/renamer/source/realism.json): a sound or syllable its language cannot
say, an awkward or rude English form (copies of a homeland town too, by another copy where there is one), a language
other than the map's (picked in the map's), or a name another country also has (the smaller city's, never DJ's). Names
the language cannot say (unsayable.json, from renamer-realism.mjs --pools) are never picked.
"""
import glob
import json
import os
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

sys.stdout.reconfigure(encoding='utf-8')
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
        if v.get('english'):
            used.add(v['english'].lower())
REALISM = '--realism' in sys.argv
UNSAY, FIX = {}, {}
if REALISM:
    for f, names in json.load(open(f'{LT}/tools/renamer/source/unsayable.json', encoding='utf-8')).items():
        UNSAY[f] = set(names)
    rows = json.load(open(f'{LT}/tools/renamer/source/realism.json', encoding='utf-8'))
    for r in rows:
        kinds = {k for k, _ in r['faults']}
        if r['who'] == 'Claude' and kinds - {'twice'}:
            FIX[(r['country'], r['key'])] = r
    # a name in two countries: the one DJ named, or kept, or the biggest city keeps it
    groups = {}
    for r in rows:
        if any(k == 'twice' for k, _ in r['faults']):
            groups.setdefault(r['en'].lower(), []).append(r)
    for g in groups.values():
        g.sort(key=lambda r: (r['who'] == 'Claude', -r['pop']))
        for r in g[1:]:
            if r['who'] == 'Claude':
                FIX[(r['country'], r['key'])] = r
    print(f'{len(FIX)} Claude picks at fault to pick again')
LANG_IDX = {l[0]: i for i, l in enumerate(LANGS)}
LANG_IDX.setdefault('standard-dahen', LANG_IDX.get('dahen'))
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
    pool_file = {main['language']: f'data/placenames/{c}.json'}
    for lp in glob.glob(f'{LT}/data/placenames/local/{c}__*.json'):
        d = json.load(open(lp, encoding='utf-8'))
        if d['language'] != 'world':
            pools[d['language']] = d['names']
            pool_file[d['language']] = Path(lp).relative_to(LT).as_posix()
    lang_of_row = {r[0]: r[9] for r in rd['names']}
    on_map = {row[1].lower() for row in rd['cities']}
    n_changed = 0
    for row in rd['cities']:
        key, old, pop, geo = row[0], row[1], row[2] or 0, row[7]
        v = picks.get(key)
        if not v or not v.get('auto') or v.get('kept'):
            continue
        fault = FIX.get((c, key)) if REALISM else None
        if REALISM:
            if not fault:
                continue
            why = [f'{k}: {w}' for k, w in fault['faults']]
        else:
            if pop < MIN or ' after ' in (v.get('meaning') or ''):
                continue
            why = awkward(v.get('english') or v['name'])
            if not why:
                continue
        li = v.get('lang')
        lid = LANGS[li][0] if li is not None and li < len(LANGS) else main['language']
        lid = {'dahen': 'standard-dahen'}.get(lid, lid)
        # (in the map's language where it was in another)
        if fault and any(k == 'lang' for k, _ in fault['faults']) and fault['mapLang'] in pools:
            lid, li = fault['mapLang'], LANG_IDX.get(fault['mapLang'], li)
        pool = pools.get(lid) or pools[main['language']]
        no_say = UNSAY.get(pool_file.get(lid) or pool_file[main['language']], set())
        rank_now = next((r['rank'] for r in pool if r['name'] == v['name']), len(pool) // 20)
        def fits(r):
            n = NEEDS(r)
            return n == 0 or (n == 1 and geo & 3) or (n == 2 and geo & 1)
        ok = lambda r: (not r.get('sameAs') and not r.get('alsoIn') and '(' not in r['name'] and r['name'] not in no_say  # noqa: E731
                        and r['name'].lower() not in used and (r.get('english') or '').lower() not in used and r['name'].lower() not in on_map
                        and fits(r) and not awkward(r.get('english') or r['name']))
        cand = []
        # a copy of a homeland town stays a copy where another will do (Laselteh, New Misos...)
        if REALISM and ' after ' in (v.get('meaning') or ''):
            cand = [r for r in pool if r['shape'] == 'transfer' and ok(r)]
        if not cand:
            # (a town of its own is in the city's language off the map, where that pool exists)
            if REALISM and fault['mapLang'] in pools and fault['mapLang'] != lid:
                lid, li = fault['mapLang'], LANG_IDX.get(fault['mapLang'], li)
                pool = pools[lid]
                no_say = UNSAY.get(pool_file.get(lid), set())
                rank_now = next((r['rank'] for r in pool if r['name'] == v['name']), len(pool) // 20)
            cand = [r for r in pool if r['shape'] not in ('again', 'transfer') and ok(r)]
        if not cand:
            print(f'  {c}: {v.get("english")} ({pop}m) has no readable name left in {lid}')
            continue
        best = min(cand, key=lambda r: abs(r['rank'] - rank_now))
        used.add(best['name'].lower())
        used.add((best.get('english') or '').lower())
        # (a town of its own is in the pool's language; a copy in its homeland's)
        li = (lang_of_row.get(best['name'], li) if best['shape'] == 'transfer' else LANG_IDX.get(lid, li)) if REALISM else lang_of_row.get(best['name'], li)
        picks[key] = {'old': old, 'name': best['name'], 'english': best.get('english', ''), 'meaning': best['meaning'], 'ipa': best.get('ipa', ''),
                      'coinedIn': best.get('coinedIn', ''), 'lang': li, 'auto': True,
                      'prev': {x: y for x, y in v.items() if x != 'prev'}}
        changed.append((c, pop, v.get('english'), best.get('english'), best['meaning'], ', '.join(dict.fromkeys(why))))
        n_changed += 1
    if n_changed:
        doc = dict(doc, map=picks, updated=now)
        json.dump(doc, open(f'{OUT}/{slug(c)}.json', 'w', encoding='utf-8'), ensure_ascii=False)
for c, pop, a, b, m, why in sorted(changed, key=lambda x: -x[1]):
    print(f'{c:<14} {pop:5.1f}m  {a:<22} -> {b:<14} "{m}"   ({why})')
print(f'{len(changed)} awkward names of cities of {MIN}m+ picked again')
