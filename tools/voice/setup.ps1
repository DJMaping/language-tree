# The AI voice's own Python, outside the repo (about 4 GB with PyTorch; the models, about 0.4 GB,
# download on first use into the Hugging Face cache). The server (POST /api/speak) finds it at
# %USERPROFILE%\.lt-voice\venv, or wherever LT_VOICE_PYTHON points. Without it the app keeps its
# classic built-in voice.
#
#   powershell -ExecutionPolicy Bypass -File tools\voice\setup.ps1          (an NVIDIA card: PyTorch with CUDA)
#   powershell -ExecutionPolicy Bypass -File tools\voice\setup.ps1 -Cpu     (no card: the CPU build, slower but fine)
param([switch]$Cpu)
$ErrorActionPreference = 'Stop'
$home_ = Join-Path $env:USERPROFILE '.lt-voice'
New-Item -ItemType Directory -Force $home_ | Out-Null
$py = Join-Path $home_ 'venv\Scripts\python.exe'
if (-not (Test-Path $py)) { python -m venv (Join-Path $home_ 'venv') }
& $py -m pip install --upgrade pip
if ($Cpu) { & $py -m pip install torch torchaudio }
else { & $py -m pip install torch torchaudio --index-url https://download.pytorch.org/whl/cu128 }
# kokoro: the voice; soundfile: WAV; praat-parselmouth: tones on the pitch;
# transformers: the phone recogniser that measures it (tools/voice/ears.py)
& $py -m pip install kokoro soundfile praat-parselmouth transformers
& $py (Join-Path $PSScriptRoot 'voice.py') --ipa 'ˈkantur ʔa' --out (Join-Path $home_ 'check.wav')
Write-Output "The AI voice is set up: $py"
