"""Tunog ng pagsabog (malapit at malayo), ulan ng lupa, ugong ng tenga, at motor ng turret. Takbo: python3 tools/audio/sabog.py"""
import os, sys, numpy as np; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sasakyan import *   # bp, lp, out
r = np.random.default_rng(23); nz = lambda d: r.standard_normal(int(d * SR)); T = lambda d: np.arange(int(d * SR)) / SR
def hp(x, f, o=2): return sosfilt(butter(o, f, "high", fs=SR, output="sos"), x)
def wob(d, n): return np.interp(T(d), np.linspace(0, d, n), r.uniform(.45, 1.35, n))
def echo(x, taps): y = x.copy(); [y.__setitem__(slice(int(a * SR), None), y[int(a * SR):] + lp(x, f)[:len(x) - int(a * SR)] * g) for a, g, f in taps]; return y
def fade(x, s): k = int(s * SR); x[-k:] *= np.linspace(1, 0, k) ** 2; return x
# malapit: matalas na bitak, tulak ng hangin, malalim na ugong na may gaspang
d = 3.4; q = T(d); x = hp(nz(d), 1800) * np.exp(-q * 95) * 2.2 + bp(nz(d), 250, 3800) * np.exp(-q * 13) * 1.9 + lp(nz(d), 420) * np.exp(-q * 3.2) * wob(d, 46) * 5.0 + lp(nz(d), 110) * np.exp(-q * 1.7) * wob(d, 22) * 9.0
x += np.sin(2 * np.pi * (34 * q + 3.6 * (1 - np.exp(-q * 16)))) * np.exp(-q * 4.2) * 3.2; x = np.tanh(x * .75)
out("boom", fade(echo(x, ((.09, .30, 1500), (.21, .24, 900), (.43, .18, 600))), .8), .98)
# malayo: walang bitak, gumugulong na kulog
d = 5.0; q = T(d); on = np.minimum(1, q / .035); x = lp(nz(d), 240, 3) * np.exp(-q * 1.25) * wob(d, 34) * 5 + lp(nz(d), 75) * np.exp(-q * .9) * wob(d, 18) * 8 + bp(nz(d), 160, 700) * np.exp(-q * 5) * 1.2
out("boom_far", fade(echo(np.tanh(x * on * .7), ((.35, .35, 300), (.8, .25, 220))), 1.6), .95)
# lupa at bato na bumabagsak
d = 2.8; N = int(d * SR); x = np.zeros(N)
for _ in range(190):
    a = r.gamma(3.0, .33) + .25; i = int(a * SR); L = int(r.uniform(.015, .06) * SR)
    if i + L < N: f = r.uniform(500, 3600); x[i:i + L] += bp(r.standard_normal(L), f, min(f * 2.4, 9000)) * np.exp(-np.arange(L) / L * 5) * r.uniform(.1, 1) ** 2
out("tilamsik", fade(x + bp(nz(d), 1500, 6000) * np.exp(-((T(d) - .9) / .55) ** 2) * .05, .5), .7)
d = 3.2; q = T(d); out("tinig", fade((np.sin(2 * np.pi * 3650 * q) + .5 * np.sin(2 * np.pi * 3667 * q)) * np.minimum(1, q * 12) * np.exp(-q * 1.3), .8), .5)
# motor ng turret: ugong ng de-kuryenteng motor at kaluskos ng ngipin; buong siklo kaya walang putol
d = 2.0; q = T(d); x = sum(np.sin(2 * np.pi * f * q + p) * a for f, a, p in ((92, .8, 0), (184, .6, 1), (368, .55, 2), (736, .30, .4), (1104, .12, 1.7))) * (1 + .18 * np.sin(2 * np.pi * 11 * q)); g = nz(d * 1.5); k = int(.5 * d * SR); w = np.linspace(0, 1, k); g = bp(g, 600, 2600); g[:k] = g[:k] * w + g[-k:] * (1 - w)
out("ikot_tore", x + g[:len(q)] * .35 * (1 + .6 * np.sign(np.sin(2 * np.pi * 23 * q))), .75)
# nababaling puno: sunod-sunod na lagitik, saka malakas na bitak
def bitak(d, f, k): q = T(d); return bp(nz(d), f, f * 3.2) * np.exp(-q * k) + np.sin(2 * np.pi * f * .22 * q) * np.exp(-q * k * .7) * .7
def lagay(x, y, a, g): i = int(a * SR); n = min(len(y), len(x) - i); x[i:i + n] += y[:n] * g
d = 1.5; x = np.zeros(int(d * SR))
for a, g in ((0, 1.3), (.035, .8), (.11, .5), (.18, .7), (.27, .35), (.42, .5), (.60, .3), (.81, .35)): lagay(x, bitak(.22, r.uniform(420, 1500), r.uniform(26, 60)), a, g * 1.6)
out("bali", np.tanh(fade(x + lp(nz(d), 300) * np.exp(-T(d) * 9) * 2.0, .3)), .85)
d = 1.2; q = T(d); out("kaluskos", fade(bp(nz(d), 1400, 7500) * np.exp(-((q - .16) / .16) ** 2) + bp(nz(d), 500, 3000) * np.exp(-q * 6) * wob(d, 40) * .7, .4), .6)
# bagsak ng puno: hampas ng mga dahon at kalabog
d = 1.8; q = T(d); x = bp(nz(d), 900, 7000) * np.exp(-((q - .10) / .13) ** 2) * 1.1 + bp(nz(d), 1500, 6000) * np.exp(-q * 3.2) * wob(d, 60) * .45; lagay(x, lp(nz(1.2), 170) * np.exp(-T(1.2) * 7) * 7 + np.sin(2 * np.pi * (52 * T(1.2) - 14 * T(1.2) ** 2)) * np.exp(-T(1.2) * 8) * 2, .10, 1.0)
out("bagsak", np.tanh(fade(x, .5)), .9)
# gumuguhong kubo: maraming tabla at kawayan na nagkakalampagan
d = 2.6; N = int(d * SR); x = lp(nz(d), 260) * np.exp(-((T(d) - .45) / .45) ** 2) * 4
for _ in range(46):
    a = abs(r.normal(.42, .33)); f = r.uniform(180, 900); L = T(.25); lagay(x, (np.sin(2 * np.pi * f * L) * np.exp(-L * r.uniform(22, 48)) + bp(nz(.25), f * 2, f * 6) * np.exp(-L * 60) * .8), min(a, 2.2), r.uniform(.25, 1.1))
out("guho", np.tanh(fade(x + bp(nz(d), 1200, 5200) * np.exp(-T(d) * 1.9) * .22, .7) * .8), .92)
