"""Find the bracket tags, e.g. (Ta), on DJ's yearly maps by their shape, for
`andah-sim colonies`.

Windows OCR (ocr_labels.py) reads (Em) well but skips most (Ta): on the 1500
map it reads neither "(Ta)" under Upper Misos nor the one under New Misos,
however the picture is cropped, enlarged or cleaned. So the tags are also
found directly: DJ writes them in one font and size, black, so a tag is an
opening and a closing bracket of the same height on one line, 25-110 pixels
apart. What lies between is matched against the codes OCR did read (their
average shape), and kept only when it is close to one.

Writes data/sim/map-tags.json: {"<year>": [[code, x, y, w, h, score], ...]}
(source pixels, the tag's box). Usage: py sim/find_tags.py [from] [to]
"""
import json, os, sys
import numpy as np
from PIL import Image
from scipy import ndimage

Image.MAX_IMAGE_PIXELS = None
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS = os.path.join(os.path.expanduser('~'), 'Documents', 'Andah Hisotry', 'Every Year')
LABELS = os.path.join(ROOT, 'data', 'sim', 'map-labels.json')
OUT = os.path.join(ROOT, 'data', 'sim', 'map-tags.json')
TW, TH = 24, 16      # a code's shape, resampled
MIN_SCORE = 0.80     # correlation with the nearest code's average shape
MARGIN = 0.04        # and this much better than the second nearest


def path_of(year):
    sub = 'AFA' if year >= 0 else 'BFA'
    return os.path.join(DOCS, sub, f'{abs(year)} {sub}.png')


def ink(path):
    a = np.asarray(Image.open(path).convert('RGB'))
    return a.max(axis=2) < 60      # DJ's text and borders are black


def brackets(mask):
    """Opening and closing brackets: thin, tall, curved components."""
    lab, n = ndimage.label(mask, structure=np.ones((3, 3)))
    objs = ndimage.find_objects(lab)
    opens, closes = [], []
    for k, sl in enumerate(objs):
        if sl is None:
            continue
        h = sl[0].stop - sl[0].start
        w = sl[1].stop - sl[1].start
        if not (26 <= h <= 52 and 4 <= w <= 16 and h >= 2.6 * w):
            continue
        sub = lab[sl] == k + 1
        if sub.sum() < h * 1.2:
            continue
        rows = [r for r in (0, h // 2, h - 1)]
        xs = []
        for r in rows:
            c = np.nonzero(sub[r])[0]
            if len(c) == 0:
                break
            xs.append(c.mean())
        if len(xs) < 3:
            continue
        bend = (xs[0] + xs[2]) / 2 - xs[1]
        box = (sl[1].start, sl[0].start, w, h)
        if bend > 1.5:
            opens.append(box)
        elif bend < -1.5:
            closes.append(box)
    return opens, closes


def pairs(opens, closes):
    closes = sorted(closes)
    xs = np.array([c[0] for c in closes]) if closes else np.zeros(0)
    out = []
    for (x, y, w, h) in opens:
        lo = np.searchsorted(xs, x + w + 18)
        hi = np.searchsorted(xs, x + 110)
        best = None
        for c in closes[lo:hi]:
            if abs(c[1] - y) <= 6 and abs(c[3] - h) <= 6:
                best = c
                break
        if best:
            out.append((x, y, best[0] + best[2] - x, max(h, best[3]), x + w, best[0]))
    return out


def shape(mask, x0, x1, y, h):
    sub = mask[y:y + h, x0:x1]
    if sub.size == 0 or sub.sum() < 20:
        return None
    ys, xs = np.nonzero(sub)
    sub = sub[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    im = Image.fromarray((sub * 255).astype(np.uint8)).resize((TW, TH), Image.BILINEAR)
    v = np.asarray(im, dtype=float).ravel()
    v -= v.mean()
    nrm = np.linalg.norm(v)
    return v / nrm if nrm > 0 else None


def tag_code(t):
    if len(t) == 4 and t[0] == '(' and t[3] == ')' and t[1].isupper() and t[2].islower():
        return t[1:3]
    return None


def main():
    lo = int(sys.argv[1]) if len(sys.argv) > 1 else 1100
    hi = int(sys.argv[2]) if len(sys.argv) > 2 else 1765
    labels = json.load(open(LABELS, encoding='utf-8'))
    years = sorted(int(y) for y in labels if lo <= int(y) <= hi and os.path.exists(path_of(int(y))))
    found = {}
    shapes = {}
    cache = {}
    # pass 1: each map's bracket pairs, and the shapes of the tags OCR read cleanly
    for k, y in enumerate(years):
        mask = ink(path_of(y))
        ps = pairs(*brackets(mask))
        ocr = [(tag_code(w[0]), w[1], w[2], w[3], w[4]) for w in labels[str(y)]]
        ocr = [o for o in ocr if o[0]]
        rows = []
        for (x, yy, w, h, a, b) in ps:
            v = shape(mask, a, b, yy, h)
            if v is None:
                continue
            rows.append((x, yy, w, h, v))
            for (c, ox, oy, ow, oh) in ocr:
                if abs(ox - x) < 25 and abs(oy - yy) < 20:
                    shapes.setdefault(c, []).append(v)
                    break
        cache[y] = rows
        print(f'{y}: {len(rows)} bracket pairs', flush=True)
    codes = sorted(c for c in shapes if len(shapes[c]) >= 5)
    mean = {}
    for c in codes:
        m = np.mean(shapes[c], axis=0)
        mean[c] = m / np.linalg.norm(m)
    print('codes with a shape:', {c: len(shapes[c]) for c in codes})
    M = np.array([mean[c] for c in codes])
    for y, rows in cache.items():
        out = []
        for (x, yy, w, h, v) in rows:
            s = M @ v
            o = np.argsort(-s)
            if s[o[0]] >= MIN_SCORE and (len(o) < 2 or s[o[0]] - s[o[1]] >= MARGIN):
                out.append([codes[o[0]], int(x), int(yy), int(w), int(h), round(float(s[o[0]]), 3)])
        found[str(y)] = out
    with open(OUT, 'w', encoding='utf-8') as fh:
        json.dump(found, fh, separators=(',', ':'))
    tot = {}
    for v in found.values():
        for t in v:
            tot[t[0]] = tot.get(t[0], 0) + 1
    print('tags found:', dict(sorted(tot.items(), key=lambda t: -t[1])))


if __name__ == '__main__':
    main()
