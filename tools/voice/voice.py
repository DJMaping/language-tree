"""
A neural voice for the languages (2 Nov 2026, DJ: "make the speaking better ...
use a very very new one made with AI").

Kokoro (hexgrad/Kokoro-82M, Apache 2.0, 2025) says the engine's IPA, mapped to
its phonemes by ipa_map.py; the formant synthesizer (engine/src/speech/synth.rs)
stays as the fallback wherever this is not installed. Kokoro reads phonemes, so
it can say words no language on Earth has, which the newer voices that read
spelling cannot.

What Kokoro cannot do is tone: it gives each phoneme a length (its own timing,
pred_dur), and each toned vowel's pitch is then set in that span with Praat's
overlap-add (Chao's five levels as five steps of a speaker's range), the rest
of the sentence's pitch left as Kokoro said it.

    python voice.py --ipa "ˈkantur ʔa" --voice am_michael --out a.wav
    python voice.py --serve      JSON lines on stdin: {"id", "ipa", "voice", "speed", "out"} -> {"id", "ok", "seconds"}

Set up: tools/voice/setup.ps1 (a venv outside the repo, about 4 GB with PyTorch).
"""

import argparse
import json
import os
import re
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ipa_map import to_kokoro  # noqa: E402

RATE = 24000
REPO = 'hexgrad/Kokoro-82M'
# a toned vowel's pitch, in semitones from the speaker's own middle (Chao 1 low .. 5 high)
TONE_STEPS = {1: -5.0, 2: -2.5, 3: 0.0, 4: 2.5, 5: 5.0}

_model = None
_voices = {}
_device = None


def model():
    global _model, _device
    if _model is None:
        import torch
        from kokoro import KModel
        _device = 'cuda' if torch.cuda.is_available() else 'cpu'
        _model = KModel(repo_id=REPO).to(_device).eval()
    return _model


def voice_pack(name):
    if name not in _voices:
        import torch
        from huggingface_hub import hf_hub_download
        path = hf_hub_download(repo_id=REPO, filename=f'voices/{name}.pt')
        _voices[name] = torch.load(path, weights_only=True).to(_device or 'cpu')
    return _voices[name]


def say_chunk(phonemes, voice, speed):
    """One stretch of phonemes said: the samples, and each phoneme's span in samples."""
    import torch
    m = model()
    vocab = m.vocab
    ps = ''.join(c for c in phonemes if c in vocab)[:510]
    if not ps.strip():
        return np.zeros(0, dtype=np.float32), []
    pack = voice_pack(voice)
    ref_s = pack[len(ps) - 1]
    with torch.no_grad():
        out = m(ps, ref_s, speed, return_output=True)
    audio = out.audio.detach().cpu().numpy().astype(np.float32)
    dur = out.pred_dur.detach().cpu().numpy().astype(np.float64)
    # the durations cover the phonemes and a start and end token; they share the samples out evenly
    hop = len(audio) / max(1.0, dur.sum())
    ends = np.cumsum(dur) * hop
    starts = ends - dur * hop
    spans = [(int(starts[k + 1]), int(ends[k + 1])) for k in range(len(ps))]
    return audio, list(zip(ps, spans))


def set_tones(audio, spans, tones):
    """Each toned vowel's pitch set in its own span (Praat's overlap-add), the rest left alone."""
    if not any(tones) or not len(audio):
        return audio
    import parselmouth
    from parselmouth.praat import call
    snd = parselmouth.Sound(audio.astype(np.float64), sampling_frequency=RATE)
    pitch = snd.to_pitch(time_step=0.01, pitch_floor=60, pitch_ceiling=500)
    f0 = pitch.selected_array['frequency']
    voiced = f0[f0 > 0]
    if not len(voiced):
        return audio
    mid = float(np.median(voiced))
    manip = call(snd, 'To Manipulation', 0.01, 60, 500)
    tier = call(manip, 'Extract pitch tier')
    for (ch, (a, b)), tone in zip(spans, tones):
        if not tone or b <= a:
            continue
        t0, t1 = a / RATE, b / RATE
        hz = mid * 2 ** (TONE_STEPS[tone] / 12)
        call(tier, 'Remove points between', t0, t1)
        pad = (t1 - t0) * 0.15
        call(tier, 'Add point', t0 + pad, hz)
        call(tier, 'Add point', t1 - pad, hz)
    call([tier, manip], 'Replace pitch tier')
    out = call(manip, 'Get resynthesis (overlap-add)')
    return np.asarray(out.values[0], dtype=np.float32)


VOWEL_CHARS = set('aeiouyøœɛɔəɜɐɑɒæɪʊʌɨɯɤɚᵻ')


def colour(audio, spans, semitones=0.0, hold=0.0):
    """A voice raised (semitones up, as an excited speaker's goes) and its first vowel held for `hold` seconds
    (a commentator's "goooal"), by Praat's overlap-add."""
    if (not semitones and not hold) or not len(audio):
        return audio
    import parselmouth
    from parselmouth.praat import call
    snd = parselmouth.Sound(audio.astype(np.float64), sampling_frequency=RATE)
    manip = call(snd, 'To Manipulation', 0.01, 60, 600)
    if semitones:
        tier = call(manip, 'Extract pitch tier')
        call(tier, 'Shift frequencies', 0, snd.duration, semitones, 'semitones')
        call([tier, manip], 'Replace pitch tier')
    first = next(((a, b) for ch, (a, b) in spans if ch in VOWEL_CHARS and b > a), None)
    if hold and first:
        t0, t1 = first[0] / RATE, first[1] / RATE
        hold = max(1.0, hold / max(0.02, t1 - t0))
        dur = call('Create DurationTier', 'hold', 0, snd.duration)
        call(dur, 'Add point', t0 - 0.001, 1.0)
        call(dur, 'Add point', t0 + 0.01, hold)
        call(dur, 'Add point', t1 - 0.01, hold)
        call(dur, 'Add point', t1 + 0.001, 1.0)
        call([manip, dur], 'Replace duration tier')
    out = call(manip, 'Get resynthesis (overlap-add)')
    return np.asarray(out.values[0], dtype=np.float32)


def speak(ipa, voice='im_nicola', speed=1.0, semitones=0.0, hold=0.0):
    """The IPA said: sentences one after another, a short pause between; raised and held if asked."""
    parts = [p for p in re.split(r'\s*(?:‖|(?<=[.!?]))\s*', ipa) if p.strip()]
    pieces = []
    for part in parts:
        phon, tones = to_kokoro(part)
        audio, spans = say_chunk(phon, voice, speed)
        # the tones belong to the characters the voice kept (the vocab drops nothing ipa_map makes)
        if any(tones) and len(spans) == len(tones):
            audio = set_tones(audio, spans, tones)
        audio = colour(audio, spans, semitones, hold if not pieces else 0.0)
        pieces.append(audio)
        pieces.append(np.zeros(int(RATE * 0.28), dtype=np.float32))
    if not pieces:
        return np.zeros(0, dtype=np.float32)
    out = np.concatenate(pieces[:-1])
    peak = float(np.max(np.abs(out))) if len(out) else 0
    return out * (0.89 / peak) if peak > 0 else out


def write_wav(path, audio):
    import soundfile as sf
    sf.write(path, audio, RATE, subtype='PCM_16')


def serve():
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        job = {}
        try:
            job = json.loads(line)
            audio = speak(job['ipa'], job.get('voice') or 'im_nicola', float(job.get('speed') or 1),
                          float(job.get('semitones') or 0), float(job.get('hold') or 0))
            write_wav(job['out'], audio)
            print(json.dumps({'id': job.get('id'), 'ok': True, 'seconds': round(len(audio) / RATE, 2)}), flush=True)
        except Exception as e:  # noqa: BLE001 - every failure goes back to the caller, which falls back
            print(json.dumps({'id': job.get('id') if isinstance(job, dict) else None, 'ok': False, 'error': str(e)}), flush=True)


if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('--ipa')
    ap.add_argument('--voice', default='im_nicola')
    ap.add_argument('--speed', type=float, default=1.0)
    ap.add_argument('--out', default='voice.wav')
    ap.add_argument('--serve', action='store_true')
    a = ap.parse_args()
    if a.serve:
        model()
        print(json.dumps({'ready': True, 'device': _device}), flush=True)
        serve()
    else:
        write_wav(a.out, speak(a.ipa, a.voice, a.speed))
        print(a.out)
