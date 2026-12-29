"""Golden hour: Poly Haven HDRI na kloppenheim_06 (CC0) -> assets/env/ginto{,_spec,_diff}.ktx2. Inilalapit ang liwanag ng palubog na araw
sa araw ng laro (17 degrees) at pinaiinit ang mga ulap na malapit dito. Takbo: KMP_SRC=... python3 tools/sky/ginto.py"""
import os, glob, numpy as np, cv2, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
SRC = os.environ.get("KMP_SRC", os.path.expanduser("~/kampilan-src")); f = glob.glob(SRC + "/polyhaven-hdris-pure-skies/kloppenheim_06*/*2k.hdr")[0]
a = cv2.imread(f, cv2.IMREAD_UNCHANGED)[..., ::-1].astype(np.float32); h, w = a.shape[:2]; y = cv2.GaussianBlur(a.sum(-1), (0, 0), 6); y[h // 2:] = 0; i = np.unravel_index(y.argmax(), y.shape); el0 = (.5 - (i[0] + .5) / h) * 180; az = ((i[1] + .5) / w - .5) * 360
EL = 17.; S0 = np.array([-.62, 0, .55]); want = np.degrees(np.arctan2(S0[0], -S0[2])); r = np.cos(np.radians(EL)) / np.hypot(S0[0], S0[2]); S = np.array([S0[0] * r, np.sin(np.radians(EL)), S0[2] * r]); print("araw sa larawan: el %.1f az %.1f" % (el0, az), "SUN_DIR = (%.3f, %.3f, %.3f)" % tuple(S))
a = np.roll(a, int(round((want - az) / 360 * w)), 1); W, H = 4096, 2048; u = ((np.arange(W) + .5) / W - .5) * 2 * np.pi; v = (.5 - (np.arange(H) + .5) / H) * np.pi; A, E = np.meshgrid(u, v); D = np.stack([np.sin(A) * np.cos(E), np.sin(E), -np.cos(A) * np.cos(E)], -1).astype(np.float32); e = np.degrees(E)
# itaas nang kaunti ang maliwanag na guhit ng abot-tanaw: mas malayo sa araw, mas walang usog
near = np.exp(-((A - np.radians(want) + np.pi) % (2 * np.pi) - np.pi) ** 2 / .9); src = np.where(e > 0, np.interp(e, [0, 6, EL, 40, 90], [0, 1.6, el0 + 2.0, 34, 90]), e) * near + e * (1 - near)
P = np.concatenate([a[:, -16:], a, a[:, :16]], 1); q = cv2.remap(P, ((A / (2 * np.pi) + .5) * w - .5 + 16).astype(np.float32), ((.5 - src / 180) * h - .5).astype(np.float32), cv2.INTER_CUBIC, borderMode=cv2.BORDER_REPLICATE)
q = np.maximum(q, 0); med = np.median(q[:H // 2]); q = np.minimum(q, med * 22); d = np.clip(D @ S.astype(np.float32), 0, 1)[..., None]; k = np.clip(e / 90, 0, 1)[..., None]; l = q @ np.array([.25, .62, .13], np.float32); L = l[..., None]
# kulay: mainit sa paligid ng araw at sa abot-tanaw, malalim na bughaw sa kabila
q = L + (q - L) * 1.05; warm = np.array([1.34, .86, .50]); cool = np.array([.98, .97, 1.10]); t = np.clip(d ** 2.2 * 1.05 + np.exp(-(e / 9.) ** 2)[..., None] * (.35 + .65 * d), 0, 1); q = q * (warm * t + cool * (1 - t))
glow = np.array([1., .56, .20]) * (d ** 7 * .30 + d ** 45 * .8) + np.array([1., .74, .38]) * (d ** 260 * 3.2 + d ** 2600 * 9.); q = q / med * .40; q = q / (1 + .42 * q * (.4 + .6 * d ** 3)); q = q + glow * (e > -1.)[..., None]
haze = np.exp(-np.maximum(e, 0) / 5.5)[..., None]; hz = np.array([.62, .47, .36]) * (1 - d ** .8) + np.array([1.75, 1.02, .48]) * d ** .8; q = q * (1 - .62 * haze) + hz * .62 * haze
g = np.array([.23, .185, .135]); f = np.clip((-e - .4) / 3, 0, 1)[..., None]; q = q * (1 - f) + g * (.6 + .8 * d) * f; q = np.maximum(q, 0).astype(np.float32) * float(os.environ.get("SKYK", 1.0)); q.tofile("/tmp/ginto4k.f32")
print("karaniwan sa langit", q[:H // 2].mean((0, 1))); cv2.imwrite("/tmp/ginto.jpg", (np.clip(cv2.resize(q, (1600, 800), interpolation=cv2.INTER_AREA)[..., ::-1] * .95, 0, 1) ** (1 / 2.2) * 255).astype(np.uint8))
if "tingin" not in sys.argv:
    from cubes import *
    lo = q.copy(); lo[H // 2 + 8:] = np.array([.27, .215, .155]); ktx2(f"{OUT}/ginto.ktx2", [sample(q, dirs(1024))]); prefilter("ginto", np.minimum(cv2.resize(lo, (1024, 512), interpolation=cv2.INTER_AREA), 14))
