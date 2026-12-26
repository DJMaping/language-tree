"""Read the words written on DJ's yearly maps (country names, and the bracket
tags such as (Em) and (Ta) that mark whose colony or possession a place is),
for `andah-sim colonies`.

Windows' own OCR (scripts/ocr.ps1) reads each map in 2500-pixel tiles (its
limit is about 2600). Writes data/sim/map-labels.json:
  {"<year>": [[text, x, y, w, h], ...]}  x, y in the 10000 x 4999 source pixels.

Usage (from the repo root): py sim/ocr_labels.py [from_year] [to_year]
Years already in the file are kept; only missing ones are read (about 3 s a map).
"""
import json, os, subprocess, sys, tempfile
from PIL import Image

Image.MAX_IMAGE_PIXELS = None
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS = os.path.join(os.path.expanduser('~'), 'Documents', 'Andah Hisotry', 'Every Year')
OUT = os.path.join(ROOT, 'data', 'sim', 'map-labels.json')
OCR = os.path.join(ROOT, 'scripts', 'ocr.ps1')
TILE, STEP = 2500, 2200


def maps(lo, hi):
    out = []
    for sub, sign in (('AFA', 1), ('BFA', -1)):
        d = os.path.join(DOCS, sub)
        for n in os.listdir(d):
            if not n.lower().endswith('.png'):
                continue
            digits = ''.join(c for c in n if c.isdigit())
            if not digits:
                continue
            y = sign * int(digits)
            if lo <= y <= hi:
                out.append((y, os.path.join(d, n)))
    return sorted(set(out))


def starts(n):
    s = list(range(0, max(1, n - TILE) + 1, STEP))
    if s[-1] + TILE < n:
        s.append(n - TILE)
    return s


def main():
    lo = int(sys.argv[1]) if len(sys.argv) > 1 else 1100
    hi = int(sys.argv[2]) if len(sys.argv) > 2 else 1765
    have = json.load(open(OUT, encoding='utf-8')) if os.path.exists(OUT) else {}
    todo = [(y, p) for y, p in maps(lo, hi) if str(y) not in have]
    tmp = tempfile.mkdtemp(prefix='andah-ocr-')
    for k, (year, path) in enumerate(todo):
        im = Image.open(path).convert('RGB')
        W, H = im.size
        tiles = []
        for ty in starts(H):
            for tx in starts(W):
                f = os.path.join(tmp, f'{tx}_{ty}.png')
                im.crop((tx, ty, min(W, tx + TILE), min(H, ty + TILE))).save(f)
                tiles.append((f, tx, ty))
        lst = os.path.join(tmp, 'list.txt')
        with open(lst, 'w', encoding='utf-8') as fh:
            fh.write('\n'.join(t[0] for t in tiles))
        # UTF-8 out, so a letter the console code page lacks cannot break the JSON
        cmd = f"[Console]::OutputEncoding = [Text.Encoding]::UTF8; & '{OCR}' -List '{lst}'"
        res = subprocess.run(['powershell', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', cmd],
                             capture_output=True)
        out = res.stdout.decode('utf-8', errors='replace')
        off = {t[0]: (t[1], t[2]) for t in tiles}
        words = []
        for line in out.splitlines():
            line = line.strip().lstrip('\ufeff')
            if not line.startswith('{'):
                continue
            try:
                d = json.loads(line, strict=False)
            except json.JSONDecodeError as e:
                print(f'  {year}: a tile could not be read ({e})', file=sys.stderr)
                continue
            ox, oy = off.get(d['path'], (0, 0))
            ws = d.get('words') or []
            if isinstance(ws, dict):
                ws = [ws]
            for w in ws:
                words.append([w['t'], w['x'] + ox, w['y'] + oy, w['w'], w['h']])
        # the tiles overlap: keep one of each word read twice
        words.sort(key=lambda w: (w[1], w[2], w[0]))
        kept = []
        for w in words:
            if any(v[0] == w[0] and abs(v[1] - w[1]) < 45 and abs(v[2] - w[2]) < 30 for v in kept[-60:]):
                continue
            kept.append(w)
        have[str(year)] = kept
        print(f'{year}: {len(kept)} words ({k + 1}/{len(todo)})', flush=True)
        if (k + 1) % 10 == 0 or k + 1 == len(todo):
            with open(OUT, 'w', encoding='utf-8') as fh:
                json.dump({y: have[y] for y in sorted(have, key=int)}, fh, ensure_ascii=False, separators=(',', ':'))


if __name__ == '__main__':
    main()
