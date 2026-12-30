"""Backhoe at bulldozer: pito ng pag-atras, at kalampag ng pala. Takbo: python3 tools/audio/gawaan.py"""
import os, sys, numpy as np; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sasakyan import *   # bp, lp, out
r = np.random.default_rng(12); nz = lambda d: r.standard_normal(int(d * SR)); T = lambda d: np.arange(int(d * SR)) / SR
q = T(1.0); g = np.interp(q, [0, .012, .47, .49, 1.], [0, 1, 1, 0, 0]); out("atras", (np.sin(2 * np.pi * 1180 * q) + .35 * np.sin(2 * np.pi * 2360 * q) + .18 * np.sin(2 * np.pi * 3540 * q)) * g, .40)
d = 1.5; q = T(d); x = sum(np.sin(2 * np.pi * f * q + p) * np.exp(-q * k) * a for f, k, a, p in ((148, 9, .9, 0), (311, 11, .7, 1), (587, 13, .5, 2), (942, 16, .42, .5), (1630, 22, .3, 1.4), (2710, 30, .2, .2)))
x += np.sin(2 * np.pi * (58 * q - 12 * q * q)) * np.exp(-q * 7) * 1.5 + bp(nz(d), 300, 5200) * np.exp(-q * 26) * .9 + lp(nz(d), 300) * np.exp(-q * 6) * 1.6 + bp(nz(d), 700, 4200) * np.interp(q, [0, .12, .3, 1.5], [0, .16, .10, 0]) * (1 + .8 * np.interp(q, np.linspace(0, d, 60), r.uniform(-1, 1, 60)))
out("kalampag", np.tanh(x * 1.1), .9)
