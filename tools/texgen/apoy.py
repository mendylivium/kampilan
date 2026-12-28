"""Dila ng apoy: assets/textures/apoy.png. Takbo: python3 tools/texgen/apoy.py"""
import os, numpy as np, cv2
N = 256; rng = np.random.default_rng(9); y, x = np.mgrid[0:N, 0:N].astype(np.float32) / (N - 1); x = x * 2 - 1; y = 1 - y
def fbm(f):
    s = np.zeros((N, N), np.float32); a = 1.
    for k in range(5): n = int(f * 2 ** k) + 2; s += a * cv2.resize(rng.random((n, n), np.float32), (N, N), interpolation=cv2.INTER_CUBIC); a *= .55
    return (s - s.min()) / (s.max() - s.min())
w = (fbm(3) - .5) * .9 * y + (fbm(7) - .5) * .35 * y; d = np.zeros((N, N), np.float32)
for cx, h, r in ((0, .95, .50), (-.34, .62, .34), (.36, .70, .32), (.12, .80, .30), (-.15, .85, .28)):
    t = np.clip(y / h, 0, 1); half = r * np.sqrt(np.clip(t * 5, 0, 1)) * (1 - t) ** .75; d = np.maximum(d, np.clip(1 - np.abs(x + w - cx) / np.maximum(half, 1e-3), 0, 1) * (t < 1))
d = cv2.GaussianBlur(d, (0, 0), 3) * (.70 + .45 * fbm(5)); al = np.clip(d * 1.7, 0, 1) * np.clip(y * 12, 0, 1) * np.clip((1 - np.abs(x)) * 6, 0, 1); hot = np.clip(d * 1.25 - y * .18, 0, 1)
o = np.dstack([.10 + .75 * hot ** 3, .18 + .80 * hot ** 1.3, np.ones_like(hot), al]); cv2.imwrite(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/textures/apoy.png"), (o * 255).clip(0, 255).astype(np.uint8))
