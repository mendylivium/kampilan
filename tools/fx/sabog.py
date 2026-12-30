"""Mga larawan ng sabog.rs papunta sa 8x8 na texture, at ang marka ng sunog sa lupa. Takbo: python3 tools/fx/sabog.py A.raw B.raw"""
import sys, os, numpy as np, cv2
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures")
load = lambda p: np.fromfile(p, np.float32).reshape(64, 256, 256, 4)
def ayos(a):   # lumabo sa gilid ng bawat larawan para walang putol na linya
    x = np.linspace(-1, 1, 256); s = np.clip((1 - np.abs(x)) / .10, 0, 1); s = s * s * (3 - 2 * s); y = np.linspace(1, 0, 256); up = np.clip((1 - y) / .10, 0, 1)
    dn = np.clip(y / .035, 0, 1); return a * (s[None, :] * (up * dn)[:, None])[None, ..., None]
def sheet(a): n = a.shape[1]; return a.reshape(8, 8, n, n, -1).swapaxes(1, 2).reshape(8 * n, 8 * n, -1)
def ramp(h): h = h[..., None]; return np.concatenate([(1 - np.exp(-h * 5)) * (.25 + h * 2.2) * 1.35, (1 - np.exp(-h * 2.2)) * h * 2.4 * .52, (1 - np.exp(-h * .7)) * h * 1.2 * .16], -1)
for p, n in zip(sys.argv[1:3], "ab"):
    a = ayos(load(p)); q = a.copy(); q[..., 2] = np.sqrt(np.clip(a[..., 2] / 8, 0, 1))
    s = (np.clip(sheet(q), 0, 1) * 255 + .5).astype(np.uint8); cv2.imwrite(f"{OUT}/sabog_{n}.png", s[..., [2, 1, 0, 3]], [cv2.IMWRITE_PNG_COMPRESSION, 9])
    if n == "a":   # may kulay na, para sa Low
        c = np.array([.17, .155, .14]) * (a[..., :1] * np.array([1.5, 1.3, 1.05]) + a[..., 1:2] * np.array([.62, .70, .82])) + ramp(a[..., 2]) * .9
        c = c * (2.51 * c + .03) / (c * (2.43 * c + .59) + .14); al = np.maximum(a[..., 3:4], c.max(-1, keepdims=True) * .6); c = np.clip(c / np.maximum(al, .02), 0, 1) ** (1 / 2.2)
        s = sheet(np.concatenate([c, al], -1).astype(np.float32)); s = cv2.resize(s, (1024, 1024), interpolation=cv2.INTER_AREA)
        cv2.imwrite(f"{OUT}/sabog_l.png", (np.clip(s, 0, 1) * 255).astype(np.uint8)[..., [2, 1, 0, 3]], [cv2.IMWRITE_PNG_COMPRESSION, 9])
# sunog na lupa: itim sa gitna, mga guhit na palabas, tilamsik ng lupa
N = 512; r = np.random.default_rng(5); y, x = np.mgrid[0:N, 0:N] / N * 2 - 1; d = np.hypot(x, y); th = np.arctan2(y, x)
def ng(n, blur): z = cv2.GaussianBlur(r.standard_normal((N, N)).astype(np.float32), (0, 0), blur); return z / z.std() * n
ray = np.zeros_like(d)
for f, k in ((5, .5), (11, .4), (23, .35), (47, .3)): ray += k * np.sin(th * f + r.uniform(0, 6.3) + ng(.25, 12))
edge = .52 + .13 * ray + ng(.05, 14); a = np.clip((edge - d) / .32 + .25, 0, 1) ** 1.4 * (.86 + ng(.05, 3)); a *= np.clip((1 - d) / .12, 0, 1)
core = np.exp(-(d / .20) ** 2); c = np.stack([.050 + .10 * np.clip(d * 1.6 - .25, 0, 1) + ng(.010, 2)] * 3, -1) * np.array([1.1, .95, .78]) * (1 - .55 * core)[..., None]
im = np.concatenate([np.clip(c, 0, 1) ** (1 / 2.2), np.clip(a, 0, .96)[..., None]], -1); cv2.imwrite(f"{OUT}/sunog_lupa.png", (im * 255).astype(np.uint8)[..., [2, 1, 0, 3]])
