"""Gumagawa ng lahat ng tiling PBR textures. Walang litrato: noise at matematika lang.
<pangalan>_c = base color, _n = normal (OpenGL, +Y), _orm = occlusion/roughness/metallic
Takbo:  python3 tools/texgen/texgen.py [pangalan ...]
"""
import sys, os, zlib
import numpy as np, cv2
from scipy.spatial import cKDTree
OUT = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "textures"); os.makedirs(OUT, exist_ok=True)
SMALL = {"rail", "barrel", "dirt", "burlap", "nylon", "nylon_dark", "leather", "polymer", "bark"}  # 1024; ang iba ay 2048
def size(n):
    global N, X, Y, FX, FY
    N = n; Y, X = np.mgrid[0:N, 0:N].astype(np.float32) / N; FX = np.fft.rfftfreq(N, 1 / N)[None]; FY = np.fft.fftfreq(N, 1 / N)[:, None]
def noise(lo=1, hi=512, p=1.6, sx=1, sy=1):
    """Tileable na fractal noise sa 0..1; lo/hi = cycles bawat tile."""
    s = np.fft.rfft2(rng.standard_normal((N, N))); f = np.sqrt((FX * sy) ** 2 + (FY * sx) ** 2); f[0, 0] = 1
    s *= f ** -p * (f >= lo) * (f <= hi); s[0, 0] = 0; a = np.fft.irfft2(s, (N, N)); return np.clip(a / a.std() * .18 + .5, 0, 1).astype(np.float32)
def blur(a, s): p = int(s * 4) + 1; return cv2.GaussianBlur(np.pad(a, p, "wrap"), (0, 0), s)[p:-p, p:-p]
def smooth(a, lo, hi): t = np.clip((a - lo) / (hi - lo), 0, 1); return t * t * (3 - 2 * t)
def cells(n, warp=0., wf=6):
    """Voronoi (wrap-around): layo sa una at pangalawang punto, at id. warp = pagkakulot ng mga gilid."""
    p = rng.random((n, 2)); q = np.concatenate([p + [i, j] for i in (-1, 0, 1) for j in (-1, 0, 1)]); q = q[((q > -.2) & (q < 1.2)).all(1)] if n > 400 else q
    P = np.stack([Y, X], -1)
    if warp: P = P + np.stack([noise(2, wf * 40, 1.5) - .5, noise(2, wf * 40, 1.5) - .5], -1) * warp
    ids = np.tile(np.arange(n), 9)[((np.concatenate([p + [i, j] for i in (-1, 0, 1) for j in (-1, 0, 1)]) > -.2) & (np.concatenate([p + [i, j] for i in (-1, 0, 1) for j in (-1, 0, 1)]) < 1.2)).all(1)] if n > 400 else np.tile(np.arange(n), 9)
    d, i = cKDTree(q).query(P.reshape(-1, 2), k=2, workers=-1); return d[:, 0].reshape(N, N).astype(np.float32), d[:, 1].reshape(N, N).astype(np.float32), ids[i[:, 0]].reshape(N, N)
def rnd(n): return rng.random(n).astype(np.float32)
def mix(a, b, t): return a + (b - a) * t[..., None]
def col(*c): return np.array(c, np.float32) / 255
def fill(c): return np.broadcast_to(col(*c), (N, N, 3)).copy()
def lum(c, k): return c * k[..., None]
def cracks(n, w=.0016, cover=.5):
    d1, d2, _ = cells(n, .16); return smooth(w * (.35 + 1.3 * noise(4, 60)) - (d2 - d1), 0, w * .7) * smooth(noise(1, 5, 1.8), cover, cover + .07)
def runs(m, keep=.99):
    """Tulo pababa mula sa mask (tileable)."""
    r = m.copy(); k = np.minimum(keep ** (1024 / N) + (noise(20, 400, .5)[0] - .5) * .006, .9992)
    for _ in range(2):
        for y in range(N): r[y] = np.maximum(m[y], r[y - 1] * k)
    return r
def scratches(k, L=120):
    im = np.zeros((N, N), np.float32); s = N / 1024
    for _ in range(k):
        x, y = rng.integers(0, N, 2); a = rng.random() * np.pi; l = rng.integers(8, L) * s; q = (int(x + np.cos(a) * l), int(y + np.sin(a) * l))
        for dx in (-N, 0, N):
            for dy in (-N, 0, N): cv2.line(im, (int(x) + dx, int(y) + dy), (q[0] + dx, q[1] + dy), float(rng.uniform(.2, 1)), 1, cv2.LINE_AA)
    return im
def save(name, c, h, rough, metal=0., strength=4., ao=None):
    k = strength * N / 128; gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * k; gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * k
    n = np.dstack([-gx, gy, np.ones_like(h)]); n /= np.linalg.norm(n, axis=2, keepdims=True)
    if ao is None: ao = np.clip(1 - np.clip(blur(h, N / 100) - h, 0, 1) * 2.2, .35, 1)
    one = np.ones((N, N), np.float32); orm = np.dstack([ao * one, np.clip(rough * one, .04, 1), np.clip(metal * one, 0, 1)])
    for suf, im in (("c", c), ("n", n * .5 + .5), ("orm", orm)):
        cv2.imwrite(f"{OUT}/{name}_{suf}.jpg", (np.clip(im, 0, 1)[..., ::-1] * 255 + .5).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, 88 if suf == "c" else 85, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, 0x111111 if suf == "n" else 0x221111])
T = {}
def tex(f): T[f.__name__] = f; return f

@tex
def asphalt():  # 3 m
    M = 90000; d, d2, i = cells(M); t = rnd(M)[i]; e = smooth(d2 - d, .0001, .001); st = e * smooth(noise(6, 200, 1.1) + t * .3, .42, .68)
    big = noise(1, 5, 1.4); f = noise(200, 1024, .2); worn = smooth(noise(1, 9, 1.6), .5, .75); hue = mix(fill((255, 252, 246)), col(214, 196, 172), (rnd(M)[i] > .8) * 1.)
    k = .35 + .07 * (big - .5) + .05 * worn + st * (.05 + .15 * t) + (f - .5) * .04; cr = cracks(5, .0022, .47)
    c = lum(hue, k); c = lum(c, 1 - .7 * cr); c = mix(c, col(128, 112, 88), smooth(noise(1, 80, 1.5), .55, .85) * .28)
    save("asphalt", c, st * .11 * (.6 + .4 * t) + f * .02 - cr * .4, .88 - .16 * worn * st + .06 * (1 - st), 0, 1.4)
@tex
def floor():  # 4 m
    b = noise(1, 7, 1.5); f = noise(20, 1024, 1.); g = np.minimum(np.minimum(X % .5, .5 - X % .5), np.minimum(Y % .5, .5 - Y % .5)); j = smooth(g, .0018, .0007); edge = smooth(g, .02, .002)
    cr = cracks(4, .0013, .5); oil = smooth(noise(1, 24, 1.9), .66, .82); s = scratches(500, 160); tire = smooth(noise(1, 5, 2), .5, .7) * smooth(noise(3, 260, 1.1, 1, .03), .55, .85)
    c = lum(col(158, 154, 146), .80 + (b - .5) * .28 + (f - .5) * .1); c = lum(c, 1 - .65 * j - .12 * edge - .55 * cr + s * .04 - .22 * tire); c = mix(c, col(52, 46, 40), oil * .5)
    save("floor", c, f * .03 - j * .4 - cr * .3 - s * .01, np.clip(.46 - oil * .22 + (b - .5) * .55 + (f - .5) * .15 + .3 * j, .16, 1), 0, 1.4)
@tex
def concrete():  # 4 m
    b = noise(1, 5, 1.5); cl = noise(2, 40, 1.7); f = noise(40, 1024, .8); g = np.minimum(np.minimum(X % .5, .5 - X % .5), np.minimum(Y % .5, .5 - Y % .5))
    j = smooth(g, .0022, .0008); lip = smooth(g, .012, .002); pan = rnd((2, 2))[(Y * 2).astype(int), (X * 2).astype(int)]; hx, hy = (X % .5) - .25, Y % .5; h = np.zeros((N, N), np.float32); ring = h.copy()
    for ox in (-.16, .16):
        for oy in (.1, .4): r = np.hypot(hx - ox, hy - oy); h = np.maximum(h, smooth(r, .0056, .0042)); ring = np.maximum(ring, smooth(r, .0095, .008))
    M = 5200; d, _, i = cells(M); sz = rnd(M)[i] ** 6 * .0022 + .0003; pit = smooth(d, sz, sz * .4) * smooth(noise(1, 8), .45, .65); cr = cracks(4, .001, .55)
    dr = runs(smooth(noise(3, 60, 1.2), .74, .82) * lip * .7 + h * .55, .996) * (.4 + .6 * noise(20, 300, .6)); dr = blur(dr, 2.5)
    c = lum(col(182, 178, 170), .84 + (pan - .5) * .09 + (b - .5) * .2 + (cl - .5) * .2 + (f - .5) * .06); c = lum(c, 1 - .5 * j - .08 * lip - .7 * h - .08 * ring - .4 * pit - .5 * cr); c = mix(c, col(96, 88, 76), np.clip(dr, 0, 1) * .3)
    save("concrete", c, (cl - .5) * .035 + f * .018 - lip * .03 - j * .3 - h * .9 - ring * .035 - pit * .13 - cr * .22, .84 - .12 * (cl - .5), 0, 1.5)
@tex
def brick():  # 1.6 m
    R, C = 20, 7; r = np.floor(Y * R); xs = X * C + (r % 2) * .5; cc = np.floor(xs) % C; u, v = xs % 1, (Y * R) % 1; ri, ci = r.astype(int), cc.astype(int); q = lambda: rnd((R, C))[ri, ci]
    w = noise(12, 160, 1.2) - .5; w2 = noise(60, 700, 1) - .5; asp = R / C; e = np.minimum(np.minimum(u, 1 - u) * asp, np.minimum(v, 1 - v)) + w * .16 + w2 * .05; m = smooth(e, .07, .15); ro = smooth(e, .07, .32)
    t, t2, t3 = q(), q(), q(); f = noise(30, 1024, .8); mo = noise(3, 60, 1.6); chip = smooth(noise(10, 140, 1.1) + (1 - ro) * .12, .71, .76) * m
    c = mix(fill((146, 84, 66)), col(168, 106, 82), t); c = mix(c, col(108, 66, 58), smooth(t2, .66, .8) * .8); c = mix(c, col(190, 146, 118), smooth(t3, .84, .92) * .6); c = lum(c, .86 + (f - .5) * .32 + (mo - .5) * .4); c = mix(c, col(190, 138, 112), chip * .45)
    mt = lum(col(166, 160, 148), .74 + f * .22 + (mo - .5) * .3); c = mix(mt, c, m); c = lum(c, .74 + .26 * smooth(np.abs(e - .07), .0, .05)); c = mix(c, col(190, 182, 170), smooth(noise(1, 20, 1.7), .6, .8) * .16)
    save("brick", c, ro * (.55 + t * .2) - chip * .16 + f * .04 + mo * .05, .9 - .08 * m, 0, 2.)
@tex
def plaster():  # 4 m
    b = noise(1, 5, 1.5); f = noise(30, 1024, .9); tr = noise(4, 120, 1.5); p = noise(1, 90, 1.75); off = smooth(p, .70, .706); edge = smooth(p, .66, .70) * (1 - off); cr = cracks(5, .001, .5) * (1 - off)
    dr = blur(runs(smooth(noise(2, 40, 1.4), .76, .84) * .6 + edge * .25, .9965), 2)
    c = lum(col(212, 202, 176), .86 + (b - .5) * .18 + (tr - .5) * .12 + (f - .5) * .05); under = lum(col(156, 142, 126), .7 + f * .35 + (tr - .5) * .3); c = mix(c, under, off); c = lum(c, 1 - .12 * edge - .5 * cr); c = mix(c, col(112, 102, 84), np.clip(dr, 0, 1) * .35)
    save("plaster", c, (1 - off) * .2 + (tr - .5) * .1 + f * .025 - cr * .16, .88, 0, 1.5)
def rusty(base, amount, name, corr=0, rough=.45, metal=0., rustc=((132, 76, 42), (76, 46, 32)), st=1.7):
    b = noise(1, 6, 1.5); f = noise(30, 1024, .9); mo = noise(4, 90, 1.5); r = noise(2, 420, 1.45) * .72 + noise(1, 6, 1.4) * .28; q = np.quantile(r, 1 - amount * .16); ru = smooth(r, q, q + .012); halo = smooth(r, q - .035, q); s = scratches(260, 70) * (1 - ru)
    dr = np.clip(runs(ru * .75, .9935) - ru, 0, 1) * (.3 + .9 * noise(30, 500, .6)); dust = noise(1, 30, 1.6)
    c = lum(col(*base), .92 + (b - .5) * .14 + (mo - .5) * .09 + (f - .5) * .035); g = c.mean(2, keepdims=True); c = c + (g * 1.1 - c) * (smooth(b, .45, .8) * .25)[..., None] + s[..., None] * .05
    rc = lum(mix(fill(rustc[0]), col(*rustc[1]), smooth(noise(12, 300, 1.2), .35, .65)), .65 + .7 * f); c = mix(c, col(*rustc[0]), np.clip(halo * .28 + dr * .5, 0, 1)); c = mix(c, rc, ru); c = mix(c, col(124, 112, 96), smooth(dust, .5, .85) * .2)
    h = (mo - .5) * .025 - ru * .04 + ru * noise(60, 1024, .7) * .08 + halo * (1 - ru) * .02 - s * .01; ao = 1 - .15 * ru
    if corr:
        w = np.sin(X * corr * 2 * np.pi) * .5 + .5; h = h + w; c = lum(c, .82 + .18 * w); ao = ao * (.62 + .38 * w); lap = smooth(np.minimum(Y % .5, .5 - Y % .5), .003, .001); c = lum(c, 1 - .4 * lap); h -= lap * .25
        bx = ((X * corr) % 2) - .25; by = (Y % .5) - .04; k = np.hypot(bx / corr, by); bolt = smooth(k, .0048, .0036); c = mix(c, col(120, 112, 100), bolt * .7); h += bolt * .3
    save(name, c, h, np.clip(rough + ru * (.92 - rough) + dr * .25 + (dust - .5) * .3 + (f - .5) * .1, .12, 1), metal * (1 - np.clip(ru + dr * .5, 0, 1)), st, ao); return c
@tex
def corrugated(): rusty((158, 162, 164), .8, "corrugated", corr=16, rough=.38, metal=.8, st=1.5)
PAINT = ((186, 52, 42), (48, 112, 164), (214, 146, 38), (74, 134, 84))
@tex
def container():  # iisang pattern, apat na pintura; pinagsasaluhan ang _n at _orm
    global rng
    for k, c in enumerate(PAINT):
        rng = np.random.default_rng(77); rusty(c, .22, f"container{k}", rough=.40)
        for q in ("n", "orm"): os.replace(f"{OUT}/container{k}_{q}.jpg", f"{OUT}/container_{q}.jpg")
@tex
def barrel(): rusty((52, 88, 122), .5, "barrel", rough=.34)
@tex
def metal():
    c = rusty((128, 130, 130), .45, "metal", rough=.4, metal=.85); h = np.zeros((N, N), np.float32)
    for k, (ox, oy) in enumerate(((0, 0), (.5, .5))):  # diamond plate
        u = (X * 16 + ox) % 1 - .5; v = (Y * 16 + oy) % 1 - .5; a = np.pi / 4 * (1 if k else -1); p, q = u * np.cos(a) + v * np.sin(a), -u * np.sin(a) + v * np.cos(a); h = np.maximum(h, smooth((p / .38) ** 2 + (q / .1) ** 2, 1, .5))
    save("metal", c * (.9 + .2 * h[..., None]), h * .5 + noise(8, 512, 1.1) * .05, .5 - .18 * h, .75, 1.6)
@tex
def steel(): rusty((120, 124, 122), .35, "steel", rough=.42, metal=.55)
@tex
def sheet(): rusty((176, 180, 182), .85, "sheet", rough=.45, metal=.35)
@tex
def rail(): rusty((206, 166, 40), .4, "rail", rough=.36)
@tex
def dirt():
    b = noise(1, 10); f = noise(8, 512, 1); d, _, i = cells(2600); p = smooth(d, .006, .003); c = mix(fill((126, 108, 82)), col(92, 94, 58), smooth(b, .48, .62)); c = lum(c, .7 + f * .6); c = mix(c, col(150, 140, 126), p * .5)
    save("dirt", c, f * .4 + p * .3, .97, 0, 2.)
@tex
def bark():
    r = noise(1, 60, 1.1, 1, .25); f = noise(20, 512, .8); ring = np.abs((Y * 9 + (noise(1, 8) - .5) * .5) % 1 - .5) * 2; e = smooth(ring, .8, 1.)
    save("bark", lum(col(128, 112, 94), .6 + r * .6 + (f - .5) * .3 - .35 * e), r * .5 - e * .6 + f * .1, .92, 0, 2.)
def planks(name, base, dark, n=4, dirtk=.4, gap=True):
    r = np.floor(Y * n).astype(int); v = (Y * n) % 1; off = rnd(n)[r]; g, fine, ring = (np.zeros((N, N), np.float32) for _ in range(3))
    for k in range(n):
        m = r == k; g[m] = noise(3, 300, 1.2, .05, 1)[m]; fine[m] = noise(40, 1024, .5, .02, 1)[m]; q = Y * n * (3 + 3 * rng.random()) + noise(1, 6, 2.2, .35, 1) * 5.
        for _ in range(2 if gap else 1):
            kx, ky = rng.random(), (k + rng.uniform(.25, .75)) / n; dx = np.abs(X - kx); dx = np.minimum(dx, 1 - dx); q = q + 2.6 * np.exp(-(np.hypot(dx * .55, Y - ky) * n / .16) ** 2)
        ring[m] = ((np.sin(q * 5.2) * .5 + .5) ** 2.2)[m]
    c = mix(fill(base), col(*dark), np.clip(ring * .5 + (g - .5) * 1.1 + (fine - .5) * .7, 0, 1)); c = lum(c, .84 + .3 * off)
    if gap: gr = c.mean(2, keepdims=True); c = c + (gr - c) * (.35 * smooth(noise(1, 9), .4, .8))[..., None]
    z = np.zeros((N, N), np.float32); e = smooth(np.minimum(v, 1 - v), .016, .005) if gap else z; so = smooth(np.minimum(v, 1 - v), .06, .01) if gap else z; c = lum(c, 1 - .85 * e - .18 * so); c = mix(c, col(76, 66, 54), smooth(noise(1, 40, 1.6), .52, .82) * dirtk)
    save(name, c, (g - .5) * .14 + (fine - .5) * .08 - ring * .04 - e * .7 - so * .1, .74 - .1 * ring + (g - .5) * .2 - (0 if gap else .2), 0, 1.6 if gap else .6)
@tex
def wood(): planks("wood", (188, 156, 118), (116, 88, 60), 6, .35)
@tex
def gunwood(): planks("gunwood", (152, 88, 48), (84, 42, 22), 1, .1, False)
def weave(name, c, k=230, rough=.93, st=1., wr=.25):
    w = np.sin((X + Y) * k * 2 * np.pi) * .5 + .5; fd = noise(1, 9, 1.9, 1, .45); fd2 = noise(3, 30, 1.7); fz = noise(100, 1024, .3)
    c = lum(c, .88 + .05 * w + (fd - .5) * .4 + (fd2 - .5) * .2 + (fz - .5) * .07); c = mix(c, col(128, 116, 96), smooth(noise(1, 14, 1.5), .55, .85) * .12); save(name, c, w * .012 + fd * 5.2 * wr + fd2 * wr * 1.1, rough, 0, st)
def camo(cs, sizes, ts):
    c = fill(cs[0])
    for k, s, t in zip(cs[1:], sizes, ts): c = mix(c, col(*k), smooth(noise(s, s * 7, 1.9), t, t + .008))
    return c
@tex
def camo_alpha(): weave("camo_alpha", camo([(112, 116, 78), (72, 84, 52), (104, 84, 58), (44, 44, 36)], (3, 3, 4), (.52, .58, .64)))
@tex
def camo_bravo(): weave("camo_bravo", camo([(180, 160, 128), (150, 122, 92), (122, 102, 80), (202, 186, 156)], (3, 3, 4), (.52, .59, .62)))
@tex
def nylon(): weave("nylon", fill((92, 86, 64)), 110, st=1.1)
@tex
def nylon_dark(): weave("nylon_dark", fill((50, 50, 53)), 110, st=1.1)
@tex
def burlap(): weave("burlap", mix(fill((172, 152, 114)), col(130, 112, 82), noise(1, 30, 1.4)), 70, st=1.5, wr=.35)
@tex
def gunmetal():
    b = noise(1, 30, 1.4); f = noise(60, 1024, .3); s = scratches(700, 60); w = noise(2, 160, 1.4); g = np.ones((N, N), np.float32)
    save("gunmetal", lum(col(104, 106, 110), .92 + (b - .5) * .18 + s * .28), f * .025 - s * .02, np.clip(.36 + (b - .5) * .3 + (w - .5) * .25 - s * .1, .14, 1), .88, 1., g)
@tex
def polymer():
    f = noise(140, 512, .1); b = noise(1, 30, 1.4); s = scratches(160, 50); save("polymer", lum(col(66, 67, 68), .95 + (b - .5) * .25 + s * .22), f * .035, .6 + (b - .5) * .22, 0, 1., np.ones((N, N), np.float32))
@tex
def leather():
    d1, d2, _ = cells(30000); e = smooth(d2 - d1, .0002, .002); b = noise(1, 24, 1.6); w = noise(3, 80, 1.6); save("leather", lum(col(66, 61, 54), .88 + .08 * e + (b - .5) * .35 + (w - .5) * .25), e * .03 + w * .28, .62 + (b - .5) * .3, 0, 1.1)

if __name__ == "__main__":
    for k in sys.argv[1:] or T:
        size(1024 if k in SMALL else 2048); rng = np.random.default_rng(zlib.crc32(k.encode())); T[k](); print(k, flush=True)
