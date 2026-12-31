"""Tunog ng C4, remote at trip bomb. Takbo: python3 tools/audio/bomba.py"""
import numpy as np, wave, os
R = 44100; D = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/sounds/"); g = np.random.default_rng(7)
def save(n, x): x = x / np.abs(x).max() * .8; w = wave.open(D + n + ".wav", "wb"); w.setparams((1, 2, R, 0, "NONE", "")); w.writeframes((x * 32767).astype("<i2").tobytes()); w.close()
t = lambda s: np.arange(int(s * R)) / R
def pitik(s, f, k, noise=.6): x = t(s); return (np.sin(6.283 * f * x) + noise * g.normal(size=x.size)) * np.exp(-x * k)
def mix(L, parts):
    o = np.zeros(int(L * R))
    for at, a, x in parts: i = int(at * R); x = x[: o.size - i]; o[i:i + x.size] += a * x
    return o
x = t(.075); b = np.sign(np.sin(6.283 * 2350 * x)) * .35 + np.sin(6.283 * 2350 * x); save("bip", b * np.minimum(1, np.minimum(x / .003, (.075 - x) / .012)))
save("kabit", mix(.34, [(0, 1., pitik(.12, 130, 42, .35)), (.004, .5, pitik(.05, 900, 120)), (.12, .35, pitik(.03, 2600, 190)), (.17, .3, pitik(.03, 3100, 200))]))
save("pihit", mix(.20, [(0, 1., pitik(.03, 2100, 210)), (.055, .8, pitik(.04, 1500, 170)), (.012, .25, pitik(.10, 420, 60, .2))]))
z = t(.42); zip_ = g.normal(size=z.size) * (.5 + .5 * np.sin(6.283 * 58 * z) ** 6) * np.sin(3.1416 * z / .42) ** 1.5; zip_ = np.convolve(zip_, np.ones(5) / 5, "same"); save("alambre", mix(.62, [(0, .8, zip_), (.44, 1.2, pitik(.05, 1900, 130)), (.50, .8, pitik(.05, 2600, 150))]))
