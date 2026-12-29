"""Dumadaang bala, rocket launcher, mortar at sipol nito, at supply crate. Takbo: python3 tools/audio/bala.py"""
import os, sys, numpy as np; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sasakyan import *   # bp, lp, out
from scipy.signal import fftconvolve
T = lambda d: np.arange(int(d * SR)) / SR; nz = lambda d: rng.standard_normal(int(d * SR)); hp = lambda x, f: sosfilt(butter(2, f, "high", fs=SR, output="sos"), x)
def halo(L, *P):
    y = np.zeros(int(L * SR))
    for at, x in P: i = int(at * SR); n = min(len(x), len(y) - i); y[i:i + n] += x[:n]
    return y
def lugar(x, L, k, wet, lo=150, hi=2600):   # alingawngaw sa bukas na lugar
    ir = bp(nz(L), lo, hi) * np.exp(-T(L) * k); ir /= np.sqrt((ir ** 2).sum()); y = np.concatenate([x, np.zeros(int(L * SR))]); r = fftconvolve(x, ir)[:len(y)]; y[:len(r)] += wet * r; return y
# lagitik ng mabilis na bala, saka ang hanging naiwan
for i, (f, g) in enumerate(((3600, 1.), (2900, .85), (4300, .75))):
    d = .34; q = T(d); w = bp(nz(d), 500, f) * np.exp(-((q - .055) / .045) ** 2) * .9; s = np.sin(2 * np.pi * np.cumsum(np.interp(q, [0, .05, .12, d], [f * .62, f * .50, f * .30, f * .22])) / SR) * np.exp(-((q - .05) / .035) ** 2) * .25
    out(f"sagitsit{i}", np.tanh(halo(d, (.045, hp(nz(.012), 2200) * np.exp(-T(.012) * 420) * 2.6 * g), (0, w), (0, s)) * 1.3), .7)
# RPG: putok ng pantulak, saka sagitsit ng makina
d = 1.5; q = T(d); x = halo(d, (0, hp(nz(.03), 900) * np.exp(-T(.03) * 130) * 1.6), (0, lp(nz(.5), 700) * np.exp(-T(.5) * 9) * 4.2), (0, np.sin(2 * np.pi * (46 * T(.5) + 3 * (1 - np.exp(-T(.5) * 18)))) * np.exp(-T(.5) * 8) * 1.7), (.05, bp(nz(1.4), 420, 5200) * np.interp(T(1.4), [0, .06, .35, 1.4], [0, 1, .55, 0]) * 1.05))
out("rpg", np.tanh(lugar(x, 1.1, 4.2, .5) * 1.5), .95)
# tuloy-tuloy na hugong ng lumilipad na rocket (loop)
L = 1.7; r = bp(nz(L), 260, 3400) * .8 + lp(nz(L), 260) * 1.3; n = int(.4 * SR); w = np.linspace(0, 1, n); y = r[n:].copy(); y[-n:] = y[-n:] * np.sqrt(1 - w) + r[:n] * np.sqrt(w); out("rocket", y, .7)
# mortar: metalikong tubo
d = .9; q = T(d); x = halo(d, (0, hp(nz(.02), 1400) * np.exp(-T(.02) * 220) * .8), (0, lp(nz(d), 520) * np.exp(-q * 11) * 4.4), (0, np.sin(2 * np.pi * (58 * q + 3.4 * (1 - np.exp(-q * 20)))) * np.exp(-q * 9) * 2.0), (0, sum(np.sin(2 * np.pi * f * q) * np.exp(-q * (9 + i * 4)) * .34 / (i + 1) for i, f in enumerate((212, 418, 655, 902)))))
out("mortar", np.tanh(lugar(x, 1.3, 3.8, .55, 110, 1900) * 1.4), .95)
d = .8; q = T(d); t1 = lambda f, k, g: np.sin(2 * np.pi * f * T(.3)) * np.exp(-T(.3) * k) * g
out("mortar_karga", halo(d, (0, bp(nz(.32), 700, 3600) * np.sin(np.pi * T(.32) / .32) ** 2 * .35), (.30, t1(480, 24, .8) + t1(935, 32, .5) + t1(1510, 44, .3)), (.30, lp(nz(.12), 600) * np.exp(-T(.12) * 45) * 2.)), .6)
# sipol ng papalapit na bala: bumababa ang tono, palakas nang palakas
d = 1.7; q = T(d); f = np.interp(q, [0, d * .7, d], [1850, 1180, 760]); a = np.interp(q, [0, .3, 1.35, 1.66, d], [0, .12, .75, 1., 0]); ph = 2 * np.pi * np.cumsum(f * (1 + .004 * np.sin(2 * np.pi * 21 * q))) / SR
out("sipol", (np.sin(ph) * .55 + np.sin(2.01 * ph) * .14 + bp(nz(d), 700, 3200) * .32) * a, .75)
# supply crate: lapag at bukas
d = .8; out("crate_lapag", np.tanh(halo(d, (0, lp(nz(.5), 230) * np.exp(-T(.5) * 13) * 6.), (.01, bp(nz(.3), 500, 2600) * np.exp(-T(.3) * 22) * 1.), (.16, bp(nz(.4), 900, 4200) * np.exp(-T(.4) * 12) * .35), (.21, lp(nz(.2), 300) * np.exp(-T(.2) * 26) * 2.2))), .85)
kaluskos = lambda d, lo, hi: bp(nz(d), lo, hi) * np.sin(np.pi * T(d) / d) ** 2; lagutok = lambda f, k, g: (np.sin(2 * np.pi * f * T(.16)) + .5 * np.sin(2 * np.pi * f * 1.71 * T(.16))) * np.exp(-T(.16) * k) * g
sq = T(.42); ingit = np.sin(2 * np.pi * np.cumsum(np.interp(sq, [0, .2, .42], [410, 620, 520]) * (1 + .05 * np.sin(2 * np.pi * 33 * sq))) / SR) * np.sin(np.pi * sq / .42) ** 2 * .28
out("crate_bukas", halo(1.25, (0, lagutok(1750, 60, .7)), (.09, lagutok(1500, 60, .6)), (.20, ingit), (.22, kaluskos(.4, 500, 2600) * .5), (.62, lagutok(190, 26, 1.3) + np.pad(lp(nz(.12), 500) * np.exp(-T(.12) * 40) * 2., (0, int(.16 * SR) - int(.12 * SR)))), (.80, kaluskos(.3, 900, 4800) * .35)), .7)
