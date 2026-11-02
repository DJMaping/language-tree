"""Every sound the engine can write (js/engine/features.js's tables, with its modifiers and tones) maps onto the voice's phonemes."""

import itertools
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ipa_map import KOKORO, to_kokoro  # noqa: E402

CONSONANTS = '''p b p͡ɸ b͡β ɸ β m ʙ f v ɱ ʋ t̪ d̪ t̪͡θ d̪͡ð θ ð n̪ t d t͡s d͡z s z n r ɾ ɹ t͡ʃ d͡ʒ ʃ ʒ ʈ ɖ ʈ͡ʂ ɖ͡ʐ ʂ ʐ ɳ ɽ ɻ
t͡ɕ d͡ʑ ɕ ʑ c ɟ c͡ç ɟ͡ʝ ç ʝ ɲ j k ɡ k͡x ɡ͡ɣ x ɣ ŋ ɰ k͡p ɡ͡b w q ɢ q͡χ ɢ͡ʁ χ ʁ ɴ ʀ ħ ʕ ʔ h ɦ ɬ ɮ t͡ɬ d͡ɮ l ɭ ʎ ʟ'''.split()
VOWELS = 'i y ɨ ʉ ɯ u e ø ɘ ɵ ɤ o e̞ ø̞ ə ɵ̞ ɤ̞ o̞ ɛ œ ɜ ɞ ʌ ɔ a ɶ ä ɒ̈ ɑ ɒ'.split()
C_MODS = ['', 'ʰ', 'ʼ', 'ʲ', 'ʷ', 'ː', 'ʰʷ', 'ʲː']
V_MODS = ['', '̃', 'ː', '˥', '˩', '̃˧', 'ː˦']

bad = []
for c, m in itertools.product(CONSONANTS, C_MODS):
    for v, vm in itertools.product(VOWELS[::5], V_MODS[:3]):
        ipa = f'ˈ{c}{m}{v}{vm}'
        phon, tones = to_kokoro(ipa)
        if not phon or any(ch not in KOKORO for ch in phon) or len(tones) != len(phon):
            bad.append((ipa, phon))
for v, vm in itertools.product(VOWELS, V_MODS):
    ipa = f'ka{v}{vm}ta'
    phon, tones = to_kokoro(ipa)
    want = next((int('12345'['˩˨˧˦˥'.index(ch)]) for ch in vm if ch in '˩˨˧˦˥'), None)
    if any(ch not in KOKORO for ch in phon) or (want and want not in tones):
        bad.append((ipa, phon, tones))
# a stress mark goes just before the vowel; a doubled consonant is one held long
assert to_kokoro('ˈkantur')[0] == 'kˈantur', to_kokoro('ˈkantur')
assert to_kokoro('patta')[0] == 'patːa', to_kokoro('patta')
# a glottal stop is a break between the sounds either side (the voice's own ʔ sounds like a t)
assert to_kokoro('peʔʔorar')[0] == 'pe orar', to_kokoro('peʔʔorar')
assert to_kokoro('peʔorar', glottal='keep')[0] == 'peʔorar'
assert to_kokoro('t̪͡θaʰ')[0].startswith('tθa'), to_kokoro('t̪͡θa')
print(f'{len(bad)} bad' + ''.join(f'\n  {b}' for b in bad[:20]))
sys.exit(1 if bad else 0)
