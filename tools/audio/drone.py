"""Tunog ng FPV drone (motor, static, goggles) at ng kalibre .50 sa tanke. Takbo: python3 tools/audio/drone.py"""
import os, numpy as np
from scipy.signal import butter, sosfilt, fftconvolve
from scipy.io import wavfile
SR = 44100; OUT = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "sounds"); rng = np.random.default_rng(23)
T = lambda d: np.arange(int(d * SR)) / SR
nz = lambda d: rng.standard_normal(int(d * SR))
def bp(x, lo, hi, o=2): return sosfilt(butter(o, [lo, hi], "band", fs=SR, output="sos"), x)
def lp(x, f, o=2): return sosfilt(butter(o, f, "low", fs=SR, output="sos"), x)
def hp(x, f, o=2): return sosfilt(butter(o, f, "high", fs=SR, output="sos"), x)
def out(n, x, peak): wavfile.write(f"{OUT}/{n}.wav", SR, (x / np.abs(x).max() * peak * 32767).astype(np.int16))
def loop(x, k=.4): k = int(k * SR); w = np.linspace(0, 1, k); x[:k] = x[:k] * w + x[-k:] * (1 - w); return x[:-k]
# apat na motor na hindi eksaktong magkakapareho ang ikot: umuugong at tumitinis
L = 3.4; t = T(L); y = np.zeros(len(t))
for f in (231.0, 236.5, 243.0, 228.2):
    w = f * (1 + .010 * np.sin(2 * np.pi * rng.uniform(.6, 1.7) * t + rng.uniform(0, 6)) + .004 * np.sin(2 * np.pi * rng.uniform(5, 9) * t)); ph = 2 * np.pi * np.cumsum(w) / SR + rng.uniform(0, 6)
    y += sum(np.sin(m * ph + m * m * .7) * g for m, g in ((1, .8), (2, 1.), (3, .85), (4, .55), (5, .5), (6, .42), (8, .26), (10, .20), (13, .13), (17, .08)))
air = bp(nz(L), 900, 7000) * (.8 + .2 * np.sin(2 * np.pi * 236 * t)); y = np.tanh(y * .35) + air / np.abs(air).max() * .55; out("elisi", loop(hp(y, 170)), .8)
# puting ingay ng nawawalang signal, may ugong na 60 Hz
L = 2.4; t = T(L); y = bp(nz(L), 500, 9000) * (.75 + .25 * np.sign(np.sin(2 * np.pi * 60 * t))) + sum(np.sin(2 * np.pi * 60 * m * t) / m for m in (1, 2, 3, 5, 7)) * .35; out("static", loop(y, .3), .7)
# pagsuot ng goggles: kaluskos ng tali, lagitik, at dalawang beep
def click(f, k=150): q = T(.05); return (np.sin(2 * np.pi * f * q) * .5 + bp(nz(.05), f * .6, min(f * 2.4, 17000))) * np.exp(-q * k)
def lagay(x, a, y, g=1.): i = int(a * SR); n = min(len(y), len(x) - i); x[i:i + n] += y[:n] * g
x = np.zeros(int(1.55 * SR)); q = T(.42); s = bp(nz(.42), 500, 3600) * np.sin(np.pi * q / .42) ** 2; lagay(x, .05, s, .5); lagay(x, .50, click(900), 1.0); lagay(x, .55, bp(nz(.25), 700, 2600) * np.exp(-T(.25) * 14), .5); lagay(x, .95, click(2300), .6)
for a, f in ((1.12, 1760), (1.30, 2349)): q = T(.13); lagay(x, a, np.sin(2 * np.pi * f * q) * np.minimum(1, q * 300) * np.minimum(1, (.13 - q) * 120), .55)
out("goggles", x, .55)
# kalibre .50: mabigat na dagok, matalas na lagapak, mahabang alingawngaw
d = .42; q = T(d); th = np.sin(2 * np.pi * (44 * q + 3.4 * (1 - np.exp(-q * 30)))) * np.exp(-q * 13); x = np.zeros(int(1.5 * SR))
lagay(x, 0, hp(nz(.03), 1800) * np.exp(-T(.03) * 170), 2.0); lagay(x, 0, bp(nz(d), 110, 5200) * np.exp(-q * 15), 1.0); lagay(x, 0, th, 2.6)
for a, f, g in ((.052, 620, .30), (.075, 1450, .22)): lagay(x, a, click(f, 70), g)
ir = bp(nz(1.0), 160, 2600) * np.exp(-T(1.0) * 5.2); ir /= np.sqrt((ir ** 2).sum()); x = x + .75 * fftconvolve(x, ir)[:len(x)]; x = np.tanh(x / np.abs(x).max() * 3.0); x[-3000:] *= np.linspace(1, 0, 3000); out("kal50", x, .96)
