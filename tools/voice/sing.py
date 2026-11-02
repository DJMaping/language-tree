"""
Songs in the languages (2 Nov 2026, DJ: "make some songs with the languages").

A line of lyrics, translated into a language (its IPA with the language's
stress), is said by the AI voice (voice.py), and Praat makes the saying a
singing: each syllable's vowel held for its note (the consonants around it
kept as said, so the words stay clear), its pitch set on the note with a
singer's scoop into it and vibrato on the long ones. The melody is composed for
the line: as many notes as it has syllables, a stressed syllable on a longer
note, chord tones on the strong beats, a phrase ending on the tonic or the
fifth; the same words get the same tune. Under it a band made in code: drums,
bass, chords and a plucked string, and a choir is several of the voice's
speakers singing together.

    python sing.py song.lyrics.json out.wav [style]      style: pop | ballad | anthem | lullaby | shanty | waltz
"""

import json
import math
import os
import random
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import voice as V  # noqa: E402
from ipa_map import to_kokoro  # noqa: E402

RATE = V.RATE
NUCLEUS = set('aeiouyøœɛɔəɜɐɑɒæɪʊʌɨɯɤɚᵻAIOQWY') | {'ː', '̃'}
MAJOR, MINOR, DORIAN = [0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 9, 10]

STYLES = {
    # bpm, tonic (MIDI, for the man's voice; a woman sings it an octave up), scale, chords by scale degree (a bar each)
    'pop': dict(bpm=104, tonic=50, scale=MAJOR, verse=[0, 4, 5, 3], chorus=[3, 0, 4, 5], voices=['hf_alpha'], choir_chorus=['af_heart', 'bf_emma', 'if_sara'], drums='pop', pluck=False, pad=True),
    'ballad': dict(bpm=76, tonic=45, scale=MINOR, verse=[0, 5, 2, 6], chorus=[5, 2, 6, 0], voices=['im_nicola'], choir_chorus=['bm_george', 'am_michael'], drums='soft', pluck=True, pad=True),
    'anthem': dict(bpm=96, tonic=48, scale=MAJOR, verse=[0, 3, 4, 0], chorus=[0, 4, 5, 3], voices=['im_nicola'], choir_chorus=['bm_george', 'am_michael', 'pm_alex', 'em_alex', 'af_heart', 'hf_alpha', 'if_sara'], drums='stomp', pluck=False, pad=True),
    # a lullaby: slow, a woman's voice, a music box over a soft pad
    'lullaby': dict(bpm=68, tonic=48, scale=MAJOR, verse=[0, 3, 0, 4], chorus=[3, 0, 4, 0], voices=['af_heart'], choir_chorus=['if_sara'], drums='none', pluck='musicbox', pad=True),
    # a sea shanty: men's voices, the whole crew in the chorus, stamping on the deck, a dorian tune
    # a waltz: three beats to the bar, an accordion, oom-pah-pah, a woman's voice
    'waltz': dict(bpm=138, meter=3, tonic=47, scale=MINOR, verse=[0, 3, 4, 0], chorus=[5, 3, 4, 0], voices=['if_sara'], choir_chorus=['ff_siwis', 'af_heart'], drums='waltz', pluck=False, pad=True, reed=True),
    'shanty': dict(bpm=92, tonic=45, scale=DORIAN, verse=[0, 6, 0, 4], chorus=[0, 3, 6, 0], voices=['bm_george'], choir_chorus=['im_nicola', 'am_michael', 'pm_alex', 'em_alex', 'bm_daniel', 'am_onyx'], drums='deck', pluck=False, pad=True),
}
FEMALE = lambda v: v[1] == 'f'  # noqa: E731
hz = lambda midi: 440.0 * 2 ** ((midi - 69) / 12)  # noqa: E731


# ---- the voice's syllables -------------------------------------------------------------------------------
def said(ipa, voice, speed=0.88):
    """The line said, with its syllables: [(start, end, stressed)] in samples, the vowels of each."""
    phon, _ = to_kokoro(ipa)
    audio, spans = V.say_chunk(phon, voice, speed)
    nuclei, joined, stressed = [], False, False
    for ch, (a, b) in spans:
        if ch in 'ˈˌ':
            stressed = ch == 'ˈ'
            continue
        if ch in NUCLEUS:
            # vowels side by side (a diphthong, a long vowel, a nasal mark) are one syllable's
            if joined and nuclei:
                nuclei[-1][1] = b
            elif ch not in 'ː̃':
                nuclei.append([a, b, stressed])
                stressed = False
            joined = True
        else:
            joined = False
    return audio, [(a, b, st) for a, b, st in nuclei if b > a]


# ---- the tune --------------------------------------------------------------------------------------------
def rhythm(stress, meter=4):
    """Each syllable's length in beats: a stressed one a beat, the rest half, the last held to fill the line
    (two bars, or as many more as it needs)."""
    d = [1.0 if s else 0.5 for s in stress]
    if not d:
        return d
    d[-1] = 2.0
    total = sum(d)
    target = 2 * meter
    while total > target:
        target += meter
    d[-1] += target - total
    return d


def melody(n_syll, stress, chords, line_no, style, rng, lift=0):
    """Scale steps for each syllable: chord tones on the strong beats, stepwise between, ending home."""
    scale, meter = style['scale'], style.get('meter', 4)
    durs = rhythm(stress, meter)
    pos, notes = 0.0, []
    step = 4 + lift   # start on the fifth (scale step 4)
    for k in range(n_syll):
        bar = int(pos // meter) % len(chords)
        chord = chords[(line_no * 2 + bar) % len(chords)]
        tones = [chord, chord + 2, chord + 4]
        strong = (pos % (2 if meter == 4 else meter) == 0) or stress[k]
        if k == n_syll - 1:
            # the phrase ends home on the even lines, on the fifth on the odd ones
            target = (0 if line_no % 2 else 4) + lift
            step = min((target + 7 * o for o in (-1, 0, 1)), key=lambda t: abs(t - step))
        elif strong:
            cand = [t + 7 * o for t in tones for o in (-1, 0, 1)]
            cand = [c for c in cand if -2 + lift <= c <= 9 + lift]
            step = min(cand, key=lambda c: abs(c - step) + rng.random() * 1.6)
        else:
            step += rng.choice([-1, 1, 1, -1, 0, 2, -2])
            step = max(-2 + lift, min(9 + lift, step))
        notes.append(step)
        pos += durs[k]
    midi = [style['tonic'] + 12 * (s // 7) + scale[s % 7] for s in notes]
    return midi, durs


# ---- singing ---------------------------------------------------------------------------------------------
def sing(audio, nuclei, midi, durs, bpm, octave=0, detune=0.0):
    """The said line sung: each vowel held for its note at its pitch. Returns (samples, lead) where lead is
    the time before the first vowel (so the first vowel can be put on the beat)."""
    import parselmouth
    from parselmouth.praat import call
    beat = 60.0 / bpm
    snd = parselmouth.Sound(audio.astype(np.float64), sampling_frequency=RATE)
    manip = call(snd, 'To Manipulation', 0.01, 60, 900)
    pitch = call(manip, 'Extract pitch tier')
    call(pitch, 'Remove points between', 0, snd.duration)
    dur = call('Create DurationTier', 'sing', 0, snd.duration)
    n = len(nuclei)
    for k, (a, b, _) in enumerate(nuclei):
        t0, t1 = a / RATE, b / RATE
        nxt = nuclei[k + 1][0] / RATE if k + 1 < n else min(snd.duration, t1 + 0.12)
        gap = max(0.0, nxt - t1)                      # the consonants after the vowel, kept as said
        want = max(0.06, durs[k] * beat - gap)        # the vowel takes the rest of the note
        f = max(1.0, want / max(0.02, t1 - t0))
        e = min(0.004, (t1 - t0) / 4)
        call(dur, 'Add point', t0 - e, 1.0)
        call(dur, 'Add point', t0 + e, f)
        call(dur, 'Add point', t1 - e, f)
        call(dur, 'Add point', t1 + e, 1.0)
        target = hz(midi[k] + 12 * octave) * 2 ** (detune / 1200)
        # a scoop up into the note, then the note, with vibrato once it has been held a while (in the vowel's own,
        # unstretched time: the stretch comes after)
        pts = 14
        for i in range(pts + 1):
            u = i / pts
            t = t0 + (t1 - t0) * u
            out_t = (t - t0) * f
            scoop = -0.6 * math.exp(-out_t / 0.05)
            vib = 0.35 * math.sin(2 * math.pi * 5.6 * out_t) * min(1.0, max(0.0, (out_t - 0.25) / 0.3))
            call(pitch, 'Add point', t, target * 2 ** ((scoop + vib) / 12))
    call([pitch, manip], 'Replace pitch tier')
    call([manip, dur], 'Replace duration tier')
    out = call(manip, 'Get resynthesis (overlap-add)')
    y = np.asarray(out.values[0], dtype=np.float32)
    lead = nuclei[0][0] / RATE if nuclei else 0.0
    return y, lead


# ---- the band --------------------------------------------------------------------------------------------
def adsr(n, a=0.01, d=0.1, s=0.7, r=0.1):
    t = np.arange(n) / RATE
    env = np.minimum(1, t / max(a, 1e-4))
    env = np.where(t > a, 1 - (1 - s) * np.minimum(1, (t - a) / max(d, 1e-4)), env)
    tail = np.minimum(1, (n / RATE - t) / max(r, 1e-4))
    return (env * tail).astype(np.float32)


def osc(f, n, kind='saw', phase=0.0):
    t = np.arange(n) / RATE
    x = (t * f + phase) % 1.0
    if kind == 'saw':
        return (2 * x - 1).astype(np.float32)
    if kind == 'tri':
        return (2 * np.abs(2 * x - 1) - 1).astype(np.float32)
    return np.sin(2 * np.pi * x).astype(np.float32)


def lowpass(x, fc):
    a = math.exp(-2 * math.pi * fc / RATE)
    y = np.empty_like(x)
    acc = 0.0
    for i, v in enumerate(x):
        acc = (1 - a) * v + a * acc
        y[i] = acc
    return y


def onepole_fast(x, fc):
    # the same one-pole low-pass, vectorised by scipy when present
    try:
        from scipy.signal import lfilter
        a = math.exp(-2 * math.pi * fc / RATE)
        return lfilter([1 - a], [1, -a], x).astype(np.float32)
    except ImportError:
        return lowpass(x, fc)


def pluck(f, n, rng):
    """Karplus-Strong: a plucked string."""
    p = max(2, int(RATE / f))
    buf = (rng.random(p) * 2 - 1).astype(np.float32)
    out = np.empty(n, dtype=np.float32)
    for i in range(n):
        v = buf[i % p]
        out[i] = v
        buf[i % p] = 0.996 * 0.5 * (v + buf[(i + 1) % p])
    return out


def kick(n):
    t = np.arange(n) / RATE
    return (np.sin(2 * np.pi * (45 * t + 60 * (1 - np.exp(-t * 30)) / 30)) * np.exp(-t * 9)).astype(np.float32)


def snare(n, rng):
    t = np.arange(n) / RATE
    noise = rng.standard_normal(n).astype(np.float32)
    noise = noise - onepole_fast(noise, 1200)
    return (0.6 * noise * np.exp(-t * 18) + 0.4 * np.sin(2 * np.pi * 185 * t) * np.exp(-t * 25)).astype(np.float32)


def hat(n, rng):
    t = np.arange(n) / RATE
    noise = rng.standard_normal(n).astype(np.float32)
    return ((noise - onepole_fast(noise, 7000)) * np.exp(-t * 60)).astype(np.float32)


def place(into, x, at, gain=1.0):
    o = int(at * RATE)
    if o >= len(into) or o + len(x) <= 0:
        return
    if o < 0:
        x, o = x[-o:], 0
    m = min(len(x), len(into) - o)
    into[o:o + m] += x[:m] * gain


def reverb(x, wet=0.25):
    out = x.copy()
    for d, g in [(0.0297, 0.5), (0.0371, 0.45), (0.0411, 0.42), (0.0437, 0.4), (0.071, 0.3), (0.113, 0.22)]:
        k = int(d * RATE)
        y = np.zeros_like(x)
        y[k:] = x[:-k]
        for _ in range(3):
            y[k:] += g * y[:-k]
        out += wet * 0.25 * y
    return out


# ---- the song --------------------------------------------------------------------------------------------
def make_song(lyrics, style_name, out_path):
    style = STYLES[style_name]
    rng = random.Random(lyrics['id'])
    nrng = np.random.default_rng(abs(hash(lyrics['id'])) % 2 ** 32)
    bpm = style['bpm']
    beat = 60.0 / bpm
    meter = style.get('meter', 4)
    bar = meter * beat
    # the language's own singer where one is asked for (a man's or a woman's voice as the style wants), else the style's
    lead_voice = lyrics.get('lead') or style['voices'][0]
    plan, t = [], 2 * bar   # two bars of band first
    tunes = {}
    for sec in lyrics['sections']:
        chords = style[sec['kind']]
        lift = 2 if sec['kind'] == 'chorus' else 0
        for i, line in enumerate(sec['lines']):
            audio, nuclei = said(line['ipa'], lead_voice)
            if not nuclei:
                continue
            key = (sec['kind'], line['ipa'])
            if key not in tunes:
                tunes[key] = melody(len(nuclei), [s for _, _, s in nuclei], chords, i, style, rng, lift)
            midi, durs = tunes[key]
            beats = sum(durs)
            plan.append(dict(t=t, line=line, kind=sec['kind'], i=i, audio=audio, nuclei=nuclei, midi=midi, durs=durs, chords=chords, beats=beats))
            t += beats * beat
        t += 0  # sections run on
    end = t + 2 * bar
    n = int((end + 2) * RATE)
    vox, band = np.zeros(n, dtype=np.float32), np.zeros(n, dtype=np.float32)
    # the singing: the lead, and in the chorus the choir with it
    for p in plan:
        singers = [(lead_voice, p['audio'], p['nuclei'])]
        if p['kind'] == 'chorus':
            for v in style['choir_chorus']:
                a2, n2 = said(p['line']['ipa'], v)
                if len(n2) == len(p['nuclei']):
                    singers.append((v, a2, n2))
        for j, (v, a, nu) in enumerate(singers):
            octave = 1 if FEMALE(v) else 0   # the tune is in a man's register; a woman sings it an octave up
            y, lead = sing(a, nu, p['midi'], p['durs'], bpm, octave, detune=0 if j == 0 else rng.uniform(-12, 12))
            y = y / (np.max(np.abs(y)) + 1e-6)
            place(vox, y, p['t'] - lead + (0 if j == 0 else rng.uniform(-0.015, 0.02)), 0.8 if j == 0 else 0.42)
    # the band: a bar per chord
    scale, tonic = style['scale'], style['tonic']
    deg = lambda d, o=0: tonic + 12 * (d // 7) + scale[d % 7] + 12 * o  # noqa: E731
    bars = []
    t = 0.0
    intro_chords = style['verse']
    for k in range(2):
        bars.append((t, intro_chords[k % len(intro_chords)])); t += bar
    for p in plan:
        nb = int(round(p['beats'] / meter))
        for k in range(nb):
            bars.append((p['t'] + k * bar, p['chords'][(p['i'] * 2 + k) % len(p['chords'])]))
    last = bars[-1][0] + bar
    for k in range(2):
        bars.append((last + k * bar, 0))
    for bt, chord in bars:
        nb = int(bar * RATE)
        triad = [deg(chord), deg(chord + 2), deg(chord + 4)]
        if style['pad']:
            padx = sum(osc(hz(m), nb, 'saw', phase=0.13 * i) + osc(hz(m) * 1.004, nb, 'saw') for i, m in enumerate(triad))
            if style.get('reed'):
                # an accordion: reeds a little apart, the bellows' tremolo
                padx = padx * (1 + 0.22 * np.sin(2 * np.pi * 5.8 * np.arange(nb) / RATE)).astype(np.float32)
            padx = onepole_fast(padx * adsr(nb, 0.25, 0.4, 0.8, 0.2), 2600 if style.get('reed') else 1400 if style_name != 'anthem' else 2200)
            place(band, padx, bt, 0.05 if not style.get('reed') else 0.035)
        # bass: the root, on each beat (anthem, pop) or each half bar (ballad)
        step = bar if style_name == 'waltz' else 2 * beat if style_name in ('ballad', 'lullaby') else beat
        for b in np.arange(0, bar - 1e-6, step):
            m = deg(chord, -1)
            nn = int(step * RATE)
            place(band, osc(hz(m), nn, 'tri') * adsr(nn, 0.005, 0.15, 0.6, 0.05), bt + b, 0.32)
        if style['pluck'] == 'musicbox':
            # a music box: high, bright, each note ringing out
            arp = [triad[0] + 24, triad[2] + 12, triad[1] + 24, triad[2] + 12]
            for k, m in enumerate(arp):
                nn = int(beat * 2 * RATE)
                tone = (osc(hz(m), nn, 'sine') + 0.3 * osc(hz(m) * 4.2, nn, 'sine')) * np.exp(-np.arange(nn) / RATE * 3.5).astype(np.float32)
                place(band, tone, bt + k * beat, 0.12)
        elif style['pluck']:
            arp = [triad[0], triad[1], triad[2], triad[1] + 12, triad[2], triad[1], triad[0] + 12, triad[2]]
            for k, m in enumerate(arp):
                place(band, pluck(hz(m + 12), int(beat * 1.5 * RATE), nrng), bt + k * beat / 2, 0.22)
        # drums
        if style['drums'] == 'pop':
            for b in range(4):
                if b in (0, 2):
                    place(band, kick(int(0.4 * RATE)), bt + b * beat, 0.7)
                if b in (1, 3):
                    place(band, snare(int(0.3 * RATE), nrng), bt + b * beat, 0.35)
                for h in (0, 0.5):
                    place(band, hat(int(0.06 * RATE), nrng), bt + (b + h) * beat, 0.12)
        elif style['drums'] == 'stomp':
            for b in range(4):
                place(band, kick(int(0.4 * RATE)), bt + b * beat, 0.8 if b in (0, 2) else 0.55)
                if b in (1, 3):
                    place(band, snare(int(0.35 * RATE), nrng), bt + b * beat, 0.45)
                    for c in range(6):   # claps: many hands
                        place(band, hat(int(0.05 * RATE), nrng), bt + b * beat + nrng.uniform(0, 0.02), 0.25)
        elif style['drums'] == 'deck':
            # boots on a deck: a heavy stamp on one and three, a lighter one and a slap on two and four
            for b in range(4):
                place(band, kick(int(0.3 * RATE)), bt + b * beat, 0.75 if b in (0, 2) else 0.4)
                if b in (1, 3):
                    for c in range(4):
                        place(band, hat(int(0.04 * RATE), nrng), bt + b * beat + nrng.uniform(0, 0.015), 0.18)
        elif style['drums'] == 'waltz':
            # oom-pah-pah: the bass on one (above), a light chord on two and three
            for b in (1, 2):
                nn = int(0.22 * RATE)
                stab = sum(osc(hz(m), nn, 'saw') for m in triad) * adsr(nn, 0.005, 0.12, 0.3, 0.05)
                place(band, onepole_fast(stab, 2000), bt + b * beat, 0.07)
            place(band, kick(int(0.3 * RATE)), bt, 0.3)
        elif style['drums'] == 'soft':
            place(band, kick(int(0.4 * RATE)), bt, 0.35)
            place(band, hat(int(0.06 * RATE), nrng), bt + 2 * beat, 0.06)
    mix = reverb(vox, 0.35) * 1.0 + reverb(band, 0.12) * 0.9
    mix = np.tanh(mix * 1.2) / np.tanh(1.2)
    mix = mix / (np.max(np.abs(mix)) + 1e-6) * 0.92
    fade = int(2 * RATE)
    mix[-fade:] *= np.linspace(1, 0, fade)
    V.write_wav(out_path, mix.astype(np.float32))
    return len(mix) / RATE


if __name__ == '__main__':
    lyr = json.load(open(sys.argv[1], encoding='utf-8'))
    secs = make_song(lyr, sys.argv[3] if len(sys.argv) > 3 else 'pop', sys.argv[2])
    print(f'{lyr["title"]}: {secs:.0f} s -> {sys.argv[2]}')
