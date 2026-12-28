"""Makina at busina ng jeepney at tricycle. Takbo: python3 tools/audio/sasakyan.py"""
import os, numpy as np
from scipy.signal import butter, sosfilt
from scipy.io import wavfile
SR = 44100; OUT = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "sounds"); rng = np.random.default_rng(11)
def bp(x, lo, hi, o=2): return sosfilt(butter(o, [lo, hi], "band", fs=SR, output="sos"), x)
def lp(x, f, o=2): return sosfilt(butter(o, f, "low", fs=SR, output="sos"), x)
def out(n, x, peak): wavfile.write(f"{OUT}/{n}.wav", SR, (x / np.abs(x).max() * peak * 32767).astype(np.int16))
def makina(n, rate, cyl, body, ring, noise, secs=2.0, peak=.8):
    """Sunod-sunod na putok ng silindro; buong bilang ng siklo kaya walang putol ang loop."""
    N = int(secs * SR); fires = int(rate * secs / cyl) * cyl; x = np.zeros(N * 2)
    amp = 1 + rng.uniform(-.16, .16, cyl); late = rng.uniform(-.04, .04, cyl)
    T = np.arange(int(.11 * SR)) / SR
    for k in range(fires * 2):
        i = int((k + late[k % cyl]) * N / fires) % (2 * N)
        p = np.sin(2 * np.pi * body * T * (1 - .8 * T)) * np.exp(-T * 42) + sum(np.sin(2 * np.pi * f * T + j) * np.exp(-T * d) * g for j, (f, d, g) in enumerate(ring))
        p = p + bp(rng.standard_normal(len(T)), 700, 5200) * np.exp(-T * 95) * noise
        p = p * amp[k % cyl]; m = min(len(p), 2 * N - i); x[i:i + m] += p[:m]
        if m < len(p): x[:len(p) - m] += p[m:]
    x += lp(rng.standard_normal(2 * N), 420) * .10
    out(n, np.tanh(x[N:] * 1.1) if False else np.tanh(np.roll(x, N // 2)[:N] * 1.1), peak)
makina("makina_trike", 27, 1, 96, [(260, 75, .6), (640, 120, .3)], .75)                         # 125cc na maingay ang tambutso
t = np.arange(int(.62 * SR)) / SR; env = np.minimum(1, t * 70) * np.minimum(1, (.62 - t) * 30)
def horn(fs, k): return np.tanh(sum(sum(np.sin(2 * np.pi * f * m * t) / m ** .8 for m in range(1, 11)) for f in fs) * k) * env
out("busina_jeep", lp(horn((311, 392, 466), .8), 5200), .7); out("busina_trike", bp(horn((430,), 1.5), 380, 5200), .6)
