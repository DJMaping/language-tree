"""
The made place names as workbooks, one a continent with a sheet a country, as
DJ keeps his canon cities (data/<Continent> Cities.xlsx in miraheze-local):
data/placenames/<Continent> Generated Names.xlsx. Each also has an "About"
sheet (each country's language and the Earth traditions it names towns like)
and a "Rivers" sheet. Proposals only: the canon workbooks are never touched.

    python scripts/placenames-xlsx.py        (after node scripts/build-placenames.js)
"""

import json
import os
import sys

from openpyxl import Workbook
from openpyxl.styles import Font
from openpyxl.utils import get_column_letter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DIR = os.path.join(ROOT, 'data', 'placenames')
gaz = json.load(open(os.path.join(ROOT, 'data', 'gazetteer.json'), encoding='utf-8'))

by_continent = {}
for country, st in sorted(gaz['states'].items()):
    path = os.path.join(DIR, f'{country}.json')
    if os.path.exists(path):
        by_continent.setdefault(st.get('continent') or 'Other', []).append((country, json.load(open(path, encoding='utf-8'))))

SIZE = lambda rank, n: 'city' if rank <= max(1, round(n * 0.03)) else 'town' if rank <= round(n * 0.25) else 'village'  # noqa: E731


def kind(r):
    """What the name is made of, in words."""
    s = r.get('shape')
    if s == 'compound':
        mod = 'person' if r.get('founder') else 'river' if r.get('river') else r.get('mod') or 'name'
        return f"{mod} + {r.get('head')}"
    if s == 'transfer':
        return f"copied from {r['from']['nation']}" + (' (made new)' if r.get('mod') == 'new' else '')
    if s == 'possessive':
        return "someone's (possessive)" if r.get('founder') else 'place of a thing (possessive)'
    return {'people': "a people's name", 'saint': 'saint', 'again': f"{r.get('mod')} + an older town's name", 'simplex': f"{r.get('head')} alone",
            'person': "a person's full name"}.get(s, s or '')


def bold_header(ws, widths):
    for c in ws[1]:
        c.font = Font(bold=True)
    for i, w in enumerate(widths, start=1):
        ws.column_dimensions[get_column_letter(i)].width = w
    ws.freeze_panes = 'A2'


HEAD = ['City Name', 'Name in English', 'Meaning', 'Pronunciation (IPA)', 'Size', 'Kind', 'Named like (real towns)', 'Name coined in', 'Coined as', 'Still readable',
        'Same name as rank', 'Same name also in']
for continent, countries in by_continent.items():
    wb = Workbook()
    about = wb.active
    about.title = 'About'
    about.append(['Country', 'Language', 'Names its towns like (Earth)', 'Settled from (copies their town names)', 'Names', 'Rivers'])
    rivers = wb.create_sheet('Rivers')
    rivers.append(['Country', 'River', 'River in English', 'Meaning', 'Pronunciation (IPA)', 'Name coined in', 'Coined as'])
    for country, data in countries:
        like = ', '.join(f"{t['name']} ({round(100 * t['share'])}%)" for t in data.get('namedLike') or [])
        settled = ', '.join(f"{k} ({round(100 * v)}%)" for k, v in (data.get('settledFrom') or {}).items())
        about.append([country, data['names'][0]['language'] if data['names'] else data['language'], like, settled, len(data['names']), len(data.get('rivers') or [])])
        for rv in data.get('rivers') or []:
            rivers.append([country, rv['name'], rv.get('english', ''), rv['meaning'], rv['ipa'], rv['coinedIn'], rv.get('coinedSpelling', '')])
        ws = wb.create_sheet(country[:31])
        ws.append(HEAD)
        n = len(data['names'])
        for r in data['names']:
            ws.append([r['name'], r.get('english', ''), r['meaning'], r['ipa'], SIZE(r['rank'], n), kind(r), r.get('like', ''), r['coinedIn'], r.get('coinedSpelling', ''),
                       'yes' if r.get('readable') else 'no, worn past reading', r.get('sameAs') or '', r.get('alsoIn') or ''])
        bold_header(ws, [24, 22, 34, 24, 9, 26, 44, 22, 24, 20, 10, 16])
    bold_header(about, [22, 20, 40, 34, 8, 8])
    bold_header(rivers, [22, 20, 20, 26, 22, 22, 22])
    out = os.path.join(DIR, f'{continent} Generated Names.xlsx')
    wb.save(out)
    print(f'{continent}: {len(countries)} countries, {sum(len(d["names"]) for _, d in countries)} names -> {out}')
sys.exit(0)
