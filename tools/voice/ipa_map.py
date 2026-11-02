"""
The engine's IPA said with a neural voice's phonemes (2 Nov 2026).

Kokoro (hexgrad/Kokoro-82M, 2025) speaks from a fixed set of 114 phoneme
symbols, learnt from English, Spanish, French, Italian, Portuguese, Hindi,
Japanese and Mandarin. Most of what the engine writes is among them; the rest
is said with the nearest sound it has (a pharyngeal ħ as h, a lateral
fricative ɬ as hl, an implosive ɓ as b, a click as the stop at its place),
as a speaker of those languages would say a word borrowed from far away.

What the voice cannot do it is told apart from the string: each vowel's tone
(the engine's Chao letters ˩˨˧˦˥, set afterwards on the pitch, voice.py) and
where the stress falls (Kokoro wants the mark just before the vowel, the IPA
puts it before the syllable).

    to_kokoro('ˈkantur ʔa') -> ('kˈantur a', [None, None, ...])   one tone per character of the string
"""

import os
import re
import unicodedata

# The voice's own symbols (its config's vocab, less the punctuation).
KOKORO = set(
    "ʣʥʦʨᵝꭧAIOQSTWYᵊabcdefhijklmnopqrstuvwxyzɑɐɒæβɔɕçɖðʤəɚɛɜɟɡɥɨɪʝɯɰŋɳɲɴøɸθœɹɾɻʁɽʂʃʈʧʊʋʌɣɤχʎʒʔˈˌːʰʲ↓→↗↘ᵻ"
    + "̃"
)
PUNCT = set(";:,.!?—…\"()“” ")

# affricates written with a tie (or without one), as the voice has them
AFFRICATES = {
    't͡ʃ': 'ʧ', 'tʃ': 'ʧ', 'd͡ʒ': 'ʤ', 'dʒ': 'ʤ', 't͡s': 'ʦ', 'ts': 'ʦ', 'd͡z': 'ʣ', 'dz': 'ʣ',
    't͡ɕ': 'ʨ', 'tɕ': 'ʨ', 'd͡ʑ': 'ʥ', 'dʑ': 'ʥ', 'ʈ͡ʂ': 'ʈʂ', 'ɖ͡ʐ': 'ɖʒ', 't͡ɬ': 'tl', 'd͡ɮ': 'dl',
    'p͡f': 'pf', 'k͡x': 'kx', 'q͡χ': 'qχ', 'k͡p': 'kp', 'ɡ͡b': 'ɡb', 'ŋ͡m': 'ŋm',
}
# sounds the voice lacks, said with the nearest it has
NEAREST = {
    'g': 'ɡ', 'ħ': 'h', 'ʕ': 'ʔ', 'ɦ': 'h', 'ʜ': 'h', 'ʢ': 'ʔ', 'ʡ': 'ʔ', 'ʍ': 'hw', 'ɬ': 'hl', 'ɮ': 'l',
    'ʙ': 'b', 'ʀ': 'ʁ', 'ɭ': 'l', 'ɺ': 'ɾ', 'ʟ': 'l', 'ɱ': 'm', 'ɧ': 'ʃ', 'ʑ': 'ʒ', 'ʐ': 'ʒ', 'ɢ': 'ɡ',
    'ɠ': 'ɡ', 'ɓ': 'b', 'ɗ': 'd', 'ʄ': 'ɟ', 'ʛ': 'ɡ', 'ʘ': 'p', 'ǀ': 't', 'ǃ': 'k', 'ǂ': 'c', 'ǁ': 'l',
    'ⱱ': 'v', 'ɹ': 'ɹ', 'ɕ': 'ɕ',
    # vowels
    'ɵ': 'ø', 'ɘ': 'ə', 'ʉ': 'u', 'ɞ': 'œ', 'ɶ': 'œ', 'ʏ': 'y', 'ɷ': 'ʊ', 'ɝ': 'ɜ', 'ä': 'a', 'ë': 'ə',
}
VOWELS = set('aeiouyøœɛɔəɜɐɑɒæɪʊʌɨɯɤɚᵻɵɘʉɞɶʏɷɝ')
TONES = {'˩': 1, '˨': 2, '˧': 3, '˦': 4, '˥': 5}
# marks the voice has no use for: dental, lowered, raised, retracted, advanced, centralised, syllabic,
# non-syllabic, unreleased, creaky, breathy, more or less rounded, rhotic, half-long, velarised, pharyngealised
DROP = set('̪̞̝̠̟̩̯̰̤̹̜̈̽̚˞ˑˠˤ̴͜͡ʼ')
VOICELESS = '̥'   # m̥, l̥: said with a breath before


def segments(ipa):
    """The IPA in segments: a base letter with every mark after it."""
    s = unicodedata.normalize('NFD', ipa).replace('ç', 'ç')
    out = []
    for ch in s:
        if out and (unicodedata.combining(ch) or ch in 'ʰʱʲʷˠˤʼːˑ' or ch in TONES or ch == '͡'):
            out[-1] += ch
        else:
            out.append(ch)
    # a tie joins the next letter to this one
    joined = []
    for seg in out:
        if joined and joined[-1].endswith('͡'):
            joined[-1] += seg
        else:
            joined.append(seg)
    return joined


def to_kokoro(ipa, glottal=None):
    """The IPA as the voice's phonemes, and each character's tone (1..5 or None)."""
    # the voice's own ʔ is often heard as a t (the ears, 2 Nov 2026: "aʔarur" heard "atarur"); a glottal stop is
    # said as a break between the sounds on either side, which cut the phones heard wrong from 0.26 to 0.23
    glottal = glottal or os.environ.get('LT_GLOTTAL', 'break')
    phon, tones = [], []
    pending_stress = ''
    segs = segments(ipa)
    i = 0
    while i < len(segs):
        seg = segs[i]
        base = seg[0]
        if base in 'ˈˌ':
            pending_stress = base
            i += 1
            continue
        if base in '|‖':
            phon.append(',' if base == '|' else '.')
            tones.append(None)
            i += 1
            continue
        if base in PUNCT or base == '.':
            phon.append(base)
            tones.append(None)
            i += 1
            continue
        tone = next((TONES[c] for c in seg if c in TONES), None)
        marks = ''.join(c for c in seg[1:] if c not in TONES)
        core = base
        # an affricate is written with a tie (t͡ʃ); two letters without one stay two sounds
        if '͡' in seg:
            letters = [c for c in seg if not unicodedata.combining(c) and c not in 'ʰʱʲʷˠˤʼːˑ' and c not in TONES]
            core = AFFRICATES.get(letters[0] + '͡' + ''.join(letters[1:2]), ''.join(letters[:2]))
            marks = ''.join(c for c in seg[seg.index(letters[-1]) + 1:] if c not in TONES)
        core = NEAREST.get(core, core) if len(core) == 1 else core
        if core == 'ʔ' and glottal != 'keep':
            # a break where it stands ('drop' leaves it out, 'keep' gives the voice its own ʔ)
            if glottal == 'break' and phon and phon[-1] != ' ':
                phon.append(' ')
                tones.append(None)
            i += 1
            continue
        if not all(c in KOKORO for c in core):
            core = ''.join(NEAREST.get(c, c) for c in core)
            core = ''.join(c for c in core if c in KOKORO)
        out = core
        if VOICELESS in marks and out and out[0] in 'mnŋɲlrɾj w':
            out = 'h' + out
        if 'ʷ' in marks:
            out += 'w'
        if 'ʰ' in marks or 'ʱ' in marks:
            out += 'ʰ'
        if 'ʲ' in marks:
            out += 'ʲ'
        if '̃' in marks:
            out += '̃'
        if 'ː' in marks:
            out += 'ː'
        is_vowel = base in VOWELS or NEAREST.get(base, '') in VOWELS
        if is_vowel and pending_stress:
            out = pending_stress + out
            pending_stress = ''
        # a doubled consonant is one held long, as Italian writes it for this voice
        if not is_vowel and phon and phon[-1] == out and out not in PUNCT:
            phon.append('ː')
            tones.append(None)
            i += 1
            continue
        for c in out:
            phon.append(c)
            tones.append(tone if is_vowel else None)
        i += 1
    raw = ''.join(phon)
    s = re.sub(r' +', ' ', raw).strip()
    return s, _align(raw, tones, s)


def _align(raw, tones, clean):
    """The tones of the raw string carried over to the cleaned one (spaces squeezed, ends trimmed)."""
    out, j = [], 0
    for ch in clean:
        while j < len(raw) and raw[j] != ch:
            j += 1
        out.append(tones[j] if j < len(raw) else None)
        j += 1
    return out


if __name__ == '__main__':
    import sys
    for arg in sys.argv[1:] or ['ˈkantur ʔa', 'raʔiːtsu | pʰa˥ma˩', 'ħɜlar mamãjĩ', 't͡ʃaŋ ʈʂʰu']:
        p, t = to_kokoro(arg)
        print(arg, '->', p, [x for x in t if x])
