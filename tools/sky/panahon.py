"""Mga langit ng panahon: maulap (din sa ulan) at mahamog -> assets/env/{ulap,hamog}{,_spec,_diff}.ktx2.
Takbo: python3 tools/sky/hdri.py; python3 tools/sky/panahon.py. Ang guhit-tagpuan ay patag na kulay (HORIZON) na kapareho ng hamog sa laro."""
import numpy as np, cv2, os
from cubes import *
W, H = 2048, 1024; u = ((np.arange(W) + .5) / W - .5) * 2 * np.pi; v = (.5 - (np.arange(H) + .5) / H) * np.pi; A, E = np.meshgrid(u, v); D = np.stack([np.sin(A) * np.cos(E), np.sin(E), -np.cos(A) * np.cos(E)], -1).astype(np.float32); y = D[..., 1]
rng = np.random.default_rng(21); G = [np.pad(rng.random((512, 512), np.float32), 4, mode='wrap') for _ in range(3)]
def smp(g, x, z): return cv2.remap(g, np.mod(x, 512).astype(np.float32) + 4, np.mod(z, 512).astype(np.float32) + 4, cv2.INTER_CUBIC)
def fbm(x, z, o=7):
    s = np.zeros_like(x); a = 1.; t = 0.
    for i in range(o): s += a * smp(G[i % 3], x * 2 ** i + i * 37, z * 2 ** i + i * 91); t += a; a *= .52
    s /= t; return (s - s.mean()) / s.std()
def ulap():
    h = np.maximum(y, .035) + .10; px, pz = D[..., 0] / h, D[..., 2] / h; wx, wz = fbm(px * 1.4, pz * 1.4, 4), fbm(px * 1.4 + 60, pz * 1.4 + 20, 4); big = fbm(px * 1.1 + wx * .10, pz * 1.1 + wz * .10); fine = fbm(px * 3.4 + wx * .22, pz * 3.4 + wz * .22)
    k = np.clip(y, 0, 1); base = .42 + .40 * k; lum = base * (1 + .13 * np.clip(big, -2, 2) + .07 * np.clip(fine, -2, 2)); warm = np.clip(big * .5 + .5, 0, 1)[..., None]
    c = lum[..., None] * (np.array([.90, .96, 1.06]) * (1 - warm) + np.array([1.03, 1.02, .99]) * warm); return c.astype(np.float32)
def tagpuan(c, hz, lo, hi):
    f = np.clip((y - lo) / (hi - lo), 0, 1); f = (f * f * (3 - 2 * f))[..., None]; return np.where(y[..., None] < lo, np.array(hz, np.float32), np.array(hz) * (1 - f) + c * f).astype(np.float32)
def isulat(n, c, lupa):
    ktx2(f"{OUT}/{n}.ktx2", [sample(c, dirs(512))]); lo = c.copy(); lo[H // 2 + 6:] = np.array(lupa); prefilter(n, cv2.resize(lo, (1024, 512), interpolation=cv2.INTER_AREA)); cv2.imwrite(f"/tmp/{n}.jpg", (np.clip(cv2.resize(c, (1200, 600))[..., ::-1], 0, 1) ** (1 / 2.2) * 255).astype(np.uint8))
isulat("ulap", tagpuan(ulap(), (.46, .49, .52), .015, .26), (.20, .19, .16))
s = cv2.resize(np.fromfile("/tmp/sky4k.f32", np.float32).reshape(2048, 4096, 3), (W, H), interpolation=cv2.INTER_AREA); S = np.array([-.590, .614, .524]); d = np.clip(D @ S, 0, 1)[..., None]
hz = np.array([.66, .67, .665]); veil = hz * (1 + .06 * np.clip(fbm(A * 2.5, E * 9, 4), -2, 2))[..., None] * (1 + .10 * np.clip(y, 0, 1))[..., None] + np.array([.75, .60, .38]) * d ** 9 * .55 + np.array([1., .9, .7]) * d ** 220 * 2.5
f = np.clip((y - .10) / .80, 0, 1)[..., None] ** 1.2 * .62; isulat("hamog", tagpuan(s * f + veil * (1 - f), hz, .05, .50), (.34, .33, .28))
