"""Makapal na usok ng tambutso at sunog: assets/textures/usok.png. Takbo: python3 tools/texgen/usok.py"""
import os, numpy as np, cv2
N = 256; rng = np.random.default_rng(5); y, x = np.mgrid[0:N, 0:N].astype(np.float32) / (N - 1) * 2 - 1
def fbm(f):
    s = np.zeros((N, N), np.float32); a = 1.
    for k in range(5): n = int(f * 2 ** k) + 2; s += a * cv2.resize(rng.random((n, n), np.float32), (N, N), interpolation=cv2.INTER_CUBIC); a *= .55
    return (s - s.min()) / (s.max() - s.min())
d = np.zeros((N, N), np.float32); lum = np.zeros((N, N), np.float32)
for _ in range(26):   # bilog-bilog na bulto
    a, r = rng.uniform(0, 6.283), rng.uniform(0, .50) ; R = rng.uniform(.20, .40); cx, cy = np.cos(a) * r, np.sin(a) * r
    q = np.clip(1 - ((x - cx) ** 2 + (y - cy) ** 2) / R ** 2, 0, 1); m = q > d; lum = np.where(m, np.sqrt(q) * .7 + .3 - (y - cy) / R * .28, lum); d = np.maximum(d, q)
al = np.clip(np.sqrt(d) * 1.5 - fbm(5) * .55, 0, 1) * np.clip((1 - np.hypot(x, y)) * 4, 0, 1); al = cv2.GaussianBlur(al, (0, 0), 2.2)
g = np.clip(cv2.GaussianBlur(lum, (0, 0), 2) * .8 + fbm(7) * .35, .25, 1)
o = np.dstack([g, g, g, al * .97]); cv2.imwrite(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/textures/usok.png"), (o * 255).astype(np.uint8))
print("alpha", al.mean(), al.max())
