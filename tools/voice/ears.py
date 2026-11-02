"""
Ears for the voices (2 Nov 2026): how well a recording says the IPA it was
given, and how natural it sounds, measured, so a change to a voice is judged by
more than its maker's guess.

  heard      a phone recogniser trained on many languages
             (facebook/wav2vec2-xlsr-53-espeak-cv-ft) writes down the sounds it
             hears; both it and the IPA asked for are brought to broad classes
             (t̪ and ʈ both t, ɾ and r both r, the tones and lengths dropped), and
             the phone error rate is the edits from one to the other over the
             length asked for (lower is better);
  natural    UTMOS (Saeki et al. 2022, the VoiceMOS challenge's best), a
             listener's score of naturalness from 1 to 5 (higher is better).

    python ears.py list.json      [{"wav", "ipa", "label"}] -> each with its per and mos, and the means by label
"""

import json
import sys
import unicodedata

import numpy as np

PHONE_MODEL = 'facebook/wav2vec2-xlsr-53-espeak-cv-ft'
_rec = None
_mos = None

# broad classes: what a listener from anywhere would still hear as the same sound
BROAD = {}
for group, to in [
    ('aɑæɒɐ', 'a'), ('eɛ', 'e'), ('iɪ', 'i'), ('oɔ', 'o'), ('uʊ', 'u'), ('əɜʌɨɘɵᵻɚ', 'ə'), ('yʏ', 'y'), ('øœɞɶ', 'ø'), ('ɯɤ', 'ɯ'),
    ('rɾɹʁʀɻɽ', 'r'), ('tʈ', 't'), ('dɖ', 'd'), ('nɳ', 'n'), ('sʂ', 's'), ('ʃɕ', 'ʃ'), ('ʒʑʐ', 'ʒ'), ('xχ', 'x'),
    ('hħɦ', 'h'), ('fɸ', 'f'), ('vβʋⱱ', 'v'), ('ɣɰ', 'ɣ'), ('lɭʎɬɮ', 'l'), ('kcq', 'k'), ('ɡgɟɢ', 'ɡ'), ('ʔʕ', ''),
    ('ʧ', 'ʃ'), ('ʤ', 'ʒ'), ('ʦ', 's'), ('ʣ', 'z'), ('ʨ', 'ʃ'), ('ʥ', 'ʒ'),
]:
    for ch in group:
        BROAD[ch] = to


def broad(ipa):
    """The IPA as a list of broad phones: marks, stress, tone and length gone, affricates their fricative."""
    s = unicodedata.normalize('NFD', ipa)
    out = []
    for ch in s:
        if unicodedata.combining(ch) or ch in 'ˈˌːˑʰʱʲʷˠˤʼ˩˨˧˦˥|‖.,!? ͡':
            continue
        b = BROAD.get(ch, ch)
        if b:
            out.append(b)
    # an affricate (t͡ʃ, ts) is heard as its fricative mostly: drop a stop just before its own fricative
    merged = []
    for p in out:
        if merged and ((merged[-1] == 't' and p in 'sʃ') or (merged[-1] == 'd' and p in 'zʒ')):
            merged[-1] = p
        else:
            merged.append(p)
    return merged


def edits(a, b):
    d = list(range(len(b) + 1))
    for i in range(1, len(a) + 1):
        prev, d[0] = d[0], i
        for j in range(1, len(b) + 1):
            cur = d[j]
            d[j] = min(d[j] + 1, d[j - 1] + 1, prev + (a[i - 1] != b[j - 1]))
            prev = cur
    return d[len(b)]


def load16k(path):
    import soundfile as sf
    import torch
    import torchaudio
    x, sr = sf.read(path, dtype='float32')
    if x.ndim > 1:
        x = x.mean(axis=1)
    t = torch.from_numpy(x)
    if sr != 16000:
        t = torchaudio.functional.resample(t, sr, 16000)
    return t


def recogniser():
    global _rec
    if _rec is None:
        import torch
        from transformers import Wav2Vec2FeatureExtractor, Wav2Vec2ForCTC, Wav2Vec2PhonemeCTCTokenizer
        dev = 'cuda' if torch.cuda.is_available() else 'cpu'
        fe = Wav2Vec2FeatureExtractor.from_pretrained(PHONE_MODEL)
        tok = Wav2Vec2PhonemeCTCTokenizer.from_pretrained(PHONE_MODEL, do_phonemize=False)
        m = Wav2Vec2ForCTC.from_pretrained(PHONE_MODEL).to(dev).eval()
        _rec = (fe, tok, m, dev)
    return _rec


def heard(wave16k):
    import torch
    fe, tok, m, dev = recogniser()
    inp = fe(wave16k.numpy(), sampling_rate=16000, return_tensors='pt').input_values.to(dev)
    with torch.no_grad():
        ids = m(inp).logits.argmax(-1)
    return tok.batch_decode(ids)[0]


def naturalness(wave16k):
    global _mos
    import torch
    dev = 'cuda' if torch.cuda.is_available() else 'cpu'
    if _mos is None:
        _mos = torch.hub.load('tarepan/SpeechMOS:v1.2.0', 'utmos22_strong', trust_repo=True).to(dev).eval()
    with torch.no_grad():
        return float(_mos(wave16k[None, :].to(dev), 16000).item())


def judge(items):
    rows = []
    for k, it in enumerate(items):
        if k and k % 50 == 0:
            print(f'{k} of {len(items)}', file=sys.stderr, flush=True)
        w = load16k(it['wav'])
        got = heard(w)
        ref = broad(it['ipa'])
        hyp = broad(got.replace(' ', ''))
        per = edits(ref, hyp) / max(1, len(ref))
        rows.append({**it, 'heard': got, 'per': round(per, 3), 'mos': round(naturalness(w), 2)})
    return rows


if __name__ == '__main__':
    items = json.load(open(sys.argv[1], encoding='utf-8'))
    rows = judge(items)
    out = sys.argv[2] if len(sys.argv) > 2 else sys.argv[1].replace('.json', '.judged.json')
    json.dump(rows, open(out, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    by = {}
    for r in rows:
        by.setdefault(r.get('label', ''), []).append(r)
    for label, rs in sorted(by.items()):
        print(f"{label:40s} per {np.mean([r['per'] for r in rs]):.3f}   mos {np.mean([r['mos'] for r in rs]):.2f}   ({len(rs)})")
