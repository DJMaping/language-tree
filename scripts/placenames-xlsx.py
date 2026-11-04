"""
The made place names as workbooks, one a continent with a sheet a country, as
DJ keeps his canon cities (data/<Continent> Cities.xlsx in miraheze-local):
data/placenames/<Continent> Generated Names.xlsx. Proposals only: the canon
workbooks are never touched.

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
HEAD = ['City Name', 'Meaning', 'Pronunciation (IPA)', 'Size', 'Name coined in', 'Coined as', 'Worn past recognition', 'Kind']
for continent, countries in by_continent.items():
    wb = Workbook()
    wb.remove(wb.active)
    for country, data in countries:
        ws = wb.create_sheet(country[:31])
        ws.append(HEAD)
        for c in ws[1]:
            c.font = Font(bold=True)
        n = len(data['names'])
        for r in data['names']:
            ws.append([r['name'], r['meaning'], r['ipa'], SIZE(r['rank'], n), r['coinedIn'], r.get('coinedSpelling', ''),
                       'yes' if r.get('worn') else '', r['pattern'].replace('+', ' + ')])
        for i, w in enumerate([22, 34, 22, 9, 22, 22, 10, 22], start=1):
            ws.column_dimensions[get_column_letter(i)].width = w
        ws.freeze_panes = 'A2'
    out = os.path.join(DIR, f'{continent} Generated Names.xlsx')
    wb.save(out)
    print(f'{continent}: {len(countries)} countries, {sum(len(d["names"]) for _, d in countries)} names -> {out}')
sys.exit(0)
