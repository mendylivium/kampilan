"""Ulan, kulog, apoy, basag na bote, balisong, at makina ng motor. Takbo: python3 tools/audio/panahon.py"""
import os, sys, numpy as np; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sasakyan import *   # bp, lp, out, makina, horn
nz = lambda d: rng.standard_normal(int(d * SR)); T = lambda d: np.arange(int(d * SR)) / SR; hp = lambda x, f: sosfilt(butter(2, f, "high", fs=SR, output="sos"), x)
def paikot(x, d=.6):   # walang tahing loop
    n = int(d * SR); w = np.linspace(0, 1, n); y = x[n:].copy(); y[-n:] = y[-n:] * np.sqrt(1 - w) + x[:n] * np.sqrt(w); return y
def patak(L, rate, lo, hi, k, g):
    y = np.zeros(int(L * SR))
    for _ in range(int(L * rate)):
        i = rng.integers(0, len(y) - 2200); f = rng.uniform(lo, hi); q = T(.045); y[i:i + len(q)] += np.sin(2 * np.pi * f * q) * np.exp(-q * k) * rng.uniform(.2, 1) ** 2 * g
    return y
L = 6.6; u = bp(nz(L), 500, 9000) * .30 + bp(nz(L), 1800, 6000) * .22 * (1 + .25 * lp(nz(L), 2) * 40) + lp(nz(L), 240) * .25; out("ulan", paikot(u + patak(L, 420, 1500, 6500, 150, .5) + patak(L, 60, 500, 1400, 90, .5)), .55)
L = 6.6; b = bp(nz(L), 200, 2600) * .20 + patak(L, 520, 500, 2600, 70, .55) + lp(nz(L), 200) * .2; out("ulan_loob", paikot(b), .5)   # sa ilalim ng yero
for i in range(2):
    d = 5.; q = T(d); e = np.interp(q, [0, .05, .4, .9, 1.4, 2.4, 5], [0, 1, .5, .85, .4, .3, 0]) * (1 + .5 * np.interp(q, np.linspace(0, d, 40), rng.uniform(-1, 1, 40))); x = lp(nz(d), 110, 3) * 3 + bp(nz(d), 60, 420) * .7 * np.exp(-q * 1.2); out(f"kulog{i}", np.tanh(x * e * 2.2), .85)
L = 4.6; g = np.interp(T(L), np.linspace(0, L, 60), rng.uniform(.6, 1.2, 60)); a = lp(nz(L), 340) * .8 * g + bp(nz(L), 400, 2200) * .10 * g
for _ in range(90): i = rng.integers(0, len(a) - 3000); q = T(.05); a[i:i + len(q)] += bp(rng.standard_normal(len(q)), 1200, 8000) * np.exp(-q * rng.uniform(90, 320)) * rng.uniform(.1, .7)
out("apoy", paikot(a), .6)
d = 1.1; q = T(d); x = hp(nz(d), 2500) * np.exp(-q * 30) * .9
for _ in range(46): i = int(rng.uniform(0, .45) ** 1.6 * SR); p = T(.30); f = rng.uniform(2300, 9000); m = min(len(p), len(x) - i); x[i:i + m] += (np.sin(2 * np.pi * f * p) * np.exp(-p * rng.uniform(18, 60)) * rng.uniform(.05, .45))[:m]
w = T(.9); fw = lp(nz(.9), 500) * np.interp(w, [0, .08, .3, .9], [0, 1, .5, 0]) * 2.4; x[int(.03 * SR):int(.03 * SR) + len(fw)] += fw; out("basag", np.tanh(x), .8)
def tik(f, k=120, g=1.): q = T(.09); return (np.sin(2 * np.pi * f * q) + .6 * np.sin(2 * np.pi * f * 1.52 * q) + .4 * np.sin(2 * np.pi * f * 2.31 * q)) * np.exp(-q * k) * g + bp(nz(.09), 2500, 11000) * np.exp(-q * 260) * g * .7
x = np.zeros(int(.62 * SR))
for at, f, g in ((.0, 3400, .7), (.10, 4300, .5), (.17, 3900, .8), (.27, 4700, .5), (.36, 3600, 1.), (.385, 5200, .5)): p = tik(f, 85, g); i = int(at * SR); x[i:i + len(p)] += p[:len(x) - i]
out("balisong", x + np.pad(bp(nz(.4), 900, 5000) * np.sin(np.pi * T(.4) / .4) ** 2 * .12, (0, len(x) - int(.4 * SR))), .55)
makina("makina_motor", 32, 1, 128, [(330, 70, .55), (880, 130, .28), (1650, 210, .12)], .42)   # 150cc, mas pino kaysa sa tricycle
out("busina_motor", bp(horn((520, 655), 1.1), 420, 6000), .55)
# scooter: tuloy-tuloy na ugong ng CVT; ebike: huni ng motor na de-kuryente at gulong; pintig ng puso kapag nakadown
makina("makina_scoot", 40, 1, 128, [(260, 80, .50), (720, 150, .30), (1450, 260, .16)], .36)
out("busina_scoot", bp(horn((430, 540), .9), 380, 5200), .50); out("busina_ebike", bp(horn((760, 762), .7), 600, 6500), .40)
L = 2.6; q = T(L); e = sum(g * np.sin(2 * np.pi * f * q + .35 * np.sin(2 * np.pi * 5 * q)) for f, g in ((310, .34), (620, .20), (930, .30), (1860, .10), (2790, .05))) + lp(nz(L), 320) * 1.0 + bp(nz(L), 400, 1500) * .06; out("makina_ebike", paikot(e), .42)
q = T(1.72); h = np.zeros(len(q))
for at, f, g in ((.05, 54, 1.), (.30, 66, .62), (.91, 54, 1.), (1.16, 66, .62)): p = T(.26); i = int(at * SR); h[i:i + len(p)] += np.sin(2 * np.pi * (f * p - 30 * p * p)) * np.exp(-p * 17) * np.minimum(1, p * 160) * g
out("pintig", h + bp(nz(1.72), 200, 900) * .012 * (1 + np.sin(2 * np.pi * q / 1.72)), .8)
# tanke: malalim na diesel at kalansing ng uod; kanyon: matalas na putok, mababang dagundong, at alingawngaw
N_ = rng; makina("makina_tank", 22, 6, 46, [(92, 30, .75), (210, 60, .40), (520, 120, .18)], .55)
from scipy.io import wavfile as _w; _r, x = _w.read(f"{OUT}/makina_tank.wav"); x = x / 32768.; q = np.arange(len(x)) / SR; per = len(x) // 16; k = np.zeros(len(x))
for i in range(16): p = T(.07); c_ = (np.sin(2 * np.pi * 1350 * p) + .7 * np.sin(2 * np.pi * 2130 * p) + .5 * np.sin(2 * np.pi * 3170 * p)) * np.exp(-p * 75) * (.6 + .4 * (i % 2)); k[i * per:i * per + len(c_)] += c_[:len(x) - i * per]
out("makina_tank", x + k * .16, .85)
d = 3.6; q = T(d); x = hp(nz(d), 900) * np.exp(-q * 34) * 1.1 + bp(nz(d), 90, 900) * np.exp(-q * 9) * 1.5 + np.sin(2 * np.pi * (62 * q - 9 * q * q)) * np.exp(-q * 4.2) * 1.6 + lp(nz(d), 130, 3) * 5 * np.interp(q, [0, .03, .5, 1.4, 3.6], [0, 1, .5, .18, 0])
e = np.zeros(len(x)); 
for at, g in ((.34, .20), (.61, .13), (.98, .08)): i = int(at * SR); e[i:] += lp(x, 900)[:-i] * g
out("kanyon", np.tanh((x + e) * 1.5), .97)
