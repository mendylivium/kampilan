"""Langit, minimap, muzzle flash at iba pang maliliit na larawan."""
import os, json, numpy as np, cv2
R = os.path.join(os.path.dirname(__file__), "..", ".."); O = R + "/assets/textures/"; rng = np.random.default_rng(3)
# langit (equirect): gradient + ulap na dinidistansya
W, H = 2048, 1024
def tile_noise(n, p):
    s = np.fft.rfft2(rng.standard_normal((n, n))); fx = np.fft.rfftfreq(n, 1 / n)[None]; fy = np.fft.fftfreq(n, 1 / n)[:, None]; f = np.hypot(fx, fy); f[0, 0] = 1; s *= f ** -p; s[0, 0] = 0
    a = np.fft.irfft2(s, (n, n)); return (a / a.std()).astype(np.float32)
n1 = tile_noise(1024, 1.75); az = (np.arange(W) + .5) / W * 2 * np.pi; el = (.5 - (np.arange(H) + .5) / H) * np.pi; A, E = np.meshgrid(az, el)
d = np.stack([np.sin(A) * np.cos(E), np.sin(E), -np.cos(A) * np.cos(E)], -1); up = np.clip(d[..., 1], .02, 1)
u, v = d[..., 0] / (up + .12) * 150 + 512, d[..., 2] / (up + .12) * 150 + 512; c = cv2.remap(np.tile(n1, (3, 3)), (u % 1024 + 1024).astype(np.float32), (v % 1024 + 1024).astype(np.float32), cv2.INTER_LINEAR)
e = np.clip(d[..., 1], 0, 1)[..., None]; sky = np.array([.86, .80, .70]) * (1 - e) ** 5 + np.array([.30, .50, .78]) * (1 - (1 - e) ** 5) * (1 - .35 * e)
sun = np.array([-.52, .62, .62]); sun /= np.linalg.norm(sun); s = np.clip((d * sun).sum(-1), 0, 1)[..., None]
cl = np.clip((c - .25) / 1.3, 0, 1)[..., None] * np.clip(e * 7, 0, 1); lit = np.array([1, .95, .88]) * (.95 - .3 * np.clip(c[..., None] - .8, 0, 1)); sky = sky * (1 - cl * .85) + lit * cl * .85
sky = sky + np.array([1, .8, .55]) * (s ** 24 * .3 + s ** 900 * 2); sky = np.where(d[..., 1:2] < 0, np.array([.62, .57, .49]), sky)
# muzzle flash at usok (RGBA)
n = 256; y, x = np.mgrid[0:n, 0:n] / (n / 2) - 1 + 1 / n; r = np.hypot(x, y); a = np.arctan2(y, x)
st = np.exp(-r * 5) + sum(np.exp(-np.abs(np.sin((a - q) / 2)) * 26) * np.clip(1 - r / l, 0, 1) for q, l in ((.3, .95), (1.7, .7), (2.7, .95), (4.1, .75), (5.2, .85))) * .8 + np.exp(-(r * 7) ** 2)
st = np.clip(st, 0, 1.6); f = np.dstack([.42 + .5 * np.clip(st, 0, 1), .74 + .26 * np.clip(st, 0, 1), np.ones_like(st), np.clip(st, 0, 1) * np.clip((1 - r) * 4, 0, 1)]); cv2.imwrite(O + "flash.png", (f * 255).astype(np.uint8))
nn = tile_noise(256, 1.6); sm = np.clip(1 - r * 1.05, 0, 1) ** 1.2 * np.clip(.62 + nn * .28, 0, 1); cv2.imwrite(O + "smoke.png", (np.dstack([np.ones((n, n, 3)), sm]) * 255).astype(np.uint8))
hole = np.clip(1.25 - r * 4.2 + nn * .12, 0, 1); ring = np.clip(1 - np.abs(r - .4) * 4 + nn * .3, 0, 1) * .45; cv2.imwrite(O + "hole.png", (np.dstack([np.full((n, n, 3), .05), np.maximum(hole, ring * (r < .9))]) * 255).astype(np.uint8))
cv2.imwrite(O + "blob.png", (np.dstack([np.zeros((n, n, 3)), np.clip(1 - r, 0, 1) ** 1.3 * .75]) * 255).astype(np.uint8))
# minimap: 1 m = 8 px
D = json.load(open(R + "/assets/maps/bodega.json")); K = 8; m = np.zeros((50 * K, 66 * K, 4), np.uint8); m[:] = (46, 44, 40, 215)
P = lambda X, Z: (int((X + 33) * K), int((Z + 25) * K)); cv2.rectangle(m, P(-11, -8), P(11, 8), (74, 72, 66, 225), -1)
for b in sorted([b for b in D["blocks"] if not b["decor"]], key=lambda b: b["max"][1]):
    if b["max"][1] < .6 or b["mat"] in ("corrugated", "rail"): continue
    cv2.rectangle(m, P(b["min"][0], b["min"][2]), P(b["max"][0], b["max"][2]), (112, 118, 122, 235) if b["mat"] == "metal" else (196, 204, 208, 255), -1)
col = dict(container=(140, 150, 158, 255), crate=(96, 122, 150, 255), crate_big=(96, 122, 150, 255))
for p in D["props"]:
    s = D["sizes"][p["kind"]]; w, d_ = (s[2], s[0]) if p["rot"] else (s[0], s[2]); X, _, Z = p["pos"]; cv2.rectangle(m, P(X - w / 2, Z - d_ / 2), P(X + w / 2, Z + d_ / 2), col.get(p["kind"], (120, 126, 130, 255)), -1)
cv2.imwrite(O + "minimap.png", m)

yy, xx = np.mgrid[0:180, 0:320]; q = np.maximum(np.abs(xx / 159.5 - 1) ** 3, np.abs(yy / 89.5 - 1) ** 3) * .6 + (np.hypot(xx / 159.5 - 1, yy / 89.5 - 1) / 1.41) ** 3 * .5
cv2.imwrite(O + "vignette.png", (np.dstack([np.ones((180, 320, 3)), np.clip(q, 0, 1)]) * 255).astype(np.uint8))
