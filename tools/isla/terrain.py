"""Lupa ng isla (1024x1024, 2 m bawat hakbang): hugis, bundok, laguna, ilog, palayan, mga lote at kalsada.
Takbo: python3 tools/isla/terrain.py  ->  /tmp/isla/*.npy, assets/maps/isla_h.z, assets/terrain/{isla_s,isla_m}.png
Axes: x = silangan, z = timog, y = taas. Hilera ng array = z."""
import numpy as np, cv2, zlib, os, ctypes, subprocess, heapq
D = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.join(D, "..", ".."); T = "/tmp/isla/"; os.makedirs(T, exist_ok=True); os.makedirs(ROOT + "/assets/terrain", exist_ok=True)
N, C = 1024, 2.; ax = np.arange(N) * C - 1024; X, Z = np.meshgrid(ax.astype(np.float32), ax.astype(np.float32)); S = lambda t: np.clip(t, 0, 1) ** 2 * (3 - 2 * np.clip(t, 0, 1)); ix = lambda v: int(round((v + 1024) / C))
def noise(cells, seed):
    r = np.random.default_rng(seed).random((cells + 3, cells + 3), np.float32); k = N / cells; g = cv2.resize(r, None, fx=k, fy=k, interpolation=cv2.INTER_CUBIC); o = int(k); return g[o:o + N, o:o + N] * 2 - 1
def fbm(cells, seed, oct=5, g=.5): return sum(noise(min(cells * 2 ** i, 512), seed + i) * g ** i for i in range(oct))
def ridge(cells, seed, oct=5): return sum((1 - np.abs(noise(cells * 2 ** i, seed + i))) ** 2 * .5 ** i for i in range(oct))
# mga lugar: pangalan, x, z, kalahating lapad x, z, taas (None = ayon sa paligid)
POI = [("San Pedro", 70, 150, 120, 95, 9.), ("Pier", 640, 330, 95, 75, 3.2), ("Tabing-Dagat", -430, 610, 80, 60, 3.0), ("Kampo", 430, -430, 80, 68, None), ("Eskwela", -90, -210, 68, 52, None), ("Resort", 290, 690, 90, 48, 3.4), ("Tore", -478, -402, 24, 24, None), ("Minahan", -640, 20, 62, 52, None), ("Bukid", 610, -120, 58, 48, None), ("Baryo Itaas", 90, -560, 52, 40, None)]
LAKE = (-120, 400, 105, 78)
def base():
    wx, wz = X + 70 * fbm(5, 11, 4), Z + 70 * fbm(5, 21, 4); r = np.sqrt((wx / 850) ** 2 + (wz / 800) ** 2) + .15 * fbm(4, 33, 5) + .05 * ridge(6, 37, 4) - .04; inl = np.clip(1 - r, 0, 1); h = -18 + 18 * S((1.13 - r) / .13) + 10 * S(inl / .10) * .55 + inl * 16 + 4.5 * fbm(12, 41, 5) * S(inl / .2)
    def hill(x, z, rx, rz, a, seed, p=1.): d = np.sqrt(((X - x + 40 * fbm(6, seed, 3)) / rx) ** 2 + ((Z - z + 40 * fbm(6, seed + 9, 3)) / rz) ** 2); return a * np.clip(1 - d, 0, 1) ** (1.35 * p) * (.62 + .38 * ridge(7, seed + 3, 5) / 1.5)
    h += hill(-478, -402, 470, 410, 210, 51) + hill(480, -470, 360, 260, 62, 61, .8) + hill(330, -120, 240, 170, 34, 71, .8) + hill(-660, 60, 220, 220, 48, 81) + hill(120, -600, 260, 170, 40, 91, .8) + hill(300, 460, 200, 130, 22, 95, .8)
    return h.astype(np.float32), inl
def pads(h, hard=True):
    P = []
    for n, x, z, a, b, y in POI:
        qx, qz = np.maximum(np.abs(X - x) - a + 14, 0), np.maximum(np.abs(Z - z) - b + 14, 0); d = np.hypot(qx, qz) - 14; m = d < 0; d = d + np.clip(d, 0, 20) * .5 * fbm(20, 171, 3); t = float(np.median(h[m])) if y is None else y
        if n == "Tore": t = float(h[m].max() - 5)
        w = 1 - S(d / (70 if n != "Tore" else 30)); h = h * (1 - w) + t * w; P.append((n, x, t, z, a, b))
    return h, P
def carve_water(h):
    lx, lz, a, b = LAKE; d = np.sqrt(((X - lx + 18 * fbm(9, 131, 3)) / a) ** 2 + ((Z - lz + 18 * fbm(9, 141, 3)) / b) ** 2); bed = np.where(d < 1, -4.5 * S((1 - d) / .5), (d - 1) * 9); w = 1 - S((d - 1.02) / .75); h = h * (1 - w) + np.minimum(h, bed) * w
    pts = np.array([(-105, 455), (-80, 520), (-20, 560), (-10, 620), (-10, 660), (-35, 720), (-60, 800), (-70, 930)], np.float32); m = np.ones((N, N), np.uint8); cv2.polylines(m, [((chaikin(pts, 3) + 1024) / C).round().astype(np.int32).reshape(-1, 1, 2)], False, 0, 1); dr = cv2.distanceTransform(m, cv2.DIST_L2, 5) * C; w = 1 - S((dr - 6) / 26); bank = -2.6 + S((dr - 5) / 8) * 3.2 + np.maximum(dr - 13, 0) * .22; return h * (1 - w) + np.minimum(h, bank) * w, dr
def chaikin(p, k):
    for _ in range(k): q = np.empty((2 * len(p), 2), np.float32); q[0] = p[0]; q[-1] = p[-1]; q[1:-1:2] = p[:-1] * .75 + p[1:] * .25; q[2::2] = p[:-1] * .25 + p[1:] * .75; p = q
    return p
def terraces(h):
    d = np.sqrt(((X + 330) / 150) ** 2 + ((Z - 150) / 120) ** 2) + .12 * fbm(8, 151, 3); w = S((1 - d) / .16); st = 1.7; q = h / st; f = q - np.floor(q); s = (np.floor(q) + S((f - .80) / .20)) * st; return h * (1 - w) + s * w, w
def route(h, a, b, slope_k=14.):
    """A* sa 8 m na grid na umiiwas sa matarik at tubig"""
    k = 4; g = cv2.resize(h, (N // k, N // k), interpolation=cv2.INTER_AREA); n = N // k; s = (ix(a[1]) // k, ix(a[0]) // k); e = (ix(b[1]) // k, ix(b[0]) // k); cost = {s: 0.}; prev = {}; q = [(0., s)]; seen = set()
    while q:
        _, c = heapq.heappop(q)
        if c == e: break
        if c in seen: continue
        seen.add(c)
        for dj, di in ((0, 1), (1, 0), (0, -1), (-1, 0), (1, 1), (1, -1), (-1, 1), (-1, -1), (1, 2), (2, 1), (-1, 2), (2, -1), (1, -2), (-2, 1), (-1, -2), (-2, -1)):
            m = (c[0] + dj, c[1] + di)
            if not (2 <= m[0] < n - 2 and 2 <= m[1] < n - 2): continue
            L = np.hypot(dj, di) * 8; sl = abs(g[m] - g[c]) / L; v = cost[c] + L * (1 + slope_k * sl + 90 * max(0, sl - .16) ** 1.) + (900 if g[m] < 1.2 else 0)
            if v < cost.get(m, 1e18): cost[m] = v; prev[m] = c; heapq.heappush(q, (v + 8 * np.hypot(m[0] - e[0], m[1] - e[1]), m))
    p = [e]
    while p[-1] != s: p.append(prev[p[-1]])
    p = np.array([(i * 8 - 1024 + 4, j * 8 - 1024 + 4) for j, i in p[::-1]], np.float32); p[0] = a; p[-1] = b; return p
def smooth_path(p, it=8):
    p = p.copy()
    for _ in range(it): p[1:-1] = p[1:-1] * .5 + (p[:-2] + p[2:]) * .25
    return chaikin(p[::1], 2)
def resample(p, s=3.): d = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]; t = np.linspace(0, d[-1], max(2, int(d[-1] / s))); return np.stack([np.interp(t, d, p[:, 0]), np.interp(t, d, p[:, 1])], 1).astype(np.float32)
def lay(h, p, half, soft=11.):
    """Patagin ang daan: ang taas ay ang pinakinis na profile sa kahabaan nito"""
    p = resample(p); y = cv2.remap(h, ((p[:, 0] + 1024) / C)[None], ((p[:, 1] + 1024) / C)[None], cv2.INTER_LINEAR)[0]; y = np.maximum(y, 1.4); k = min(31, len(y) // 2 * 2 - 1)
    if k > 3: y = np.convolve(np.pad(y, k // 2, mode="edge"), np.hanning(k + 2)[1:-1] / np.hanning(k + 2)[1:-1].sum(), "valid")
    num = np.zeros((N, N), np.float32); dist = np.full((N, N), 1e9, np.float32); r = int((half + soft) / C) + 2
    for (x, z), yy in zip(p, y):
        i, j = ix(x), ix(z); a, b = max(i - r, 0), min(i + r + 1, N); c, e = max(j - r, 0), min(j + r + 1, N); d = np.hypot(X[c:e, a:b] - x, Z[c:e, a:b] - z); m = d < dist[c:e, a:b]; dist[c:e, a:b][m] = d[m]; num[c:e, a:b][m] = yy
    w = 1 - S((dist - half - 1.) / soft); w[dist > 1e8] = 0; return h * (1 - w) + num * w, dist
def main():
    so = T + "erode.so"; subprocess.run(["gcc", "-O3", "-march=native", "-shared", "-fPIC", D + "/erode.c", "-o", so, "-lm"], check=True); h, inl = base(); h = np.ascontiguousarray(h, np.float32); m = S(inl / .05).astype(np.float32); l = ctypes.CDLL(so); F = ctypes.POINTER(ctypes.c_float); l.erode(h.ctypes.data_as(F), m.ctypes.data_as(F), N, 420000, ctypes.c_float(C), 7); h = cv2.GaussianBlur(h, (0, 0), .8); raw = h.copy()
    h, tw = terraces(h); h, P = pads(h); h, river = carve_water(h); pos = {n: (x, z) for n, x, y, z, a, b in P}; e = lambda n, dx, dz: (pos[n][0] + dx, pos[n][1] + dz)
    # pambansang kalsada at mga daan; ang mga dulo ay nasa gilid ng lote
    B = (-10, 640)  # tulay sa ilog (silangan-kanluran)
    paved = [(e("San Pedro", 120, 20), e("Pier", -95, 10)), (e("San Pedro", 20, 95), (120, 640)), ((120, 640), e("Resort", -90, 0)), ((120, 640), (30, B[1])), ((-50, B[1]), e("Tabing-Dagat", 80, 0)), (e("San Pedro", 10, -95), e("Eskwela", 40, 52)), (e("Eskwela", 68, -10), e("Kampo", -80, 20)), (e("Kampo", 60, 68), e("Bukid", -20, -48)), (e("Bukid", 0, 48), e("Pier", 10, -75))]
    dirt = [(e("Tabing-Dagat", -20, -60), (-330, 290)), ((-330, 290), (-190, 60)), ((-190, 60), e("San Pedro", -120, -20)), ((-330, 290), e("Minahan", 40, 52)), (e("Eskwela", -68, 0), (-300, -260)), ((-300, -260), e("Tore", 24, 6)), (e("Eskwela", 10, -52), e("Baryo Itaas", -30, 40)), (e("Baryo Itaas", 52, 0), e("Kampo", -60, -68)), (e("Minahan", 10, -52), (-330, -130)), ((-330, -130), (-190, 60))]
    R1, R2 = np.full((N, N), 1e9, np.float32), np.full((N, N), 1e9, np.float32); roads = []
    for a, b in paved: p = smooth_path(route(h, a, b)); h, d = lay(h, p, 4.2); R1 = np.minimum(R1, d); roads.append((1, p))
    h2, d = lay(h, np.array([(30, B[1]), (-50, B[1])], np.float32), 4.2); R1 = np.minimum(R1, np.where(np.abs(X - B[0]) < 17, 1e9, d)); roads.append((1, np.array([(30, B[1]), (-50, B[1])], np.float32))); br = np.abs(X - B[0]) > 14; h = np.where(br & (np.abs(X - B[0]) < 60) & (np.abs(Z - B[1]) < 20), h2, h)
    for a, b in dirt: p = smooth_path(route(h, a, b, 9.)); h, d = lay(h, p, 2.6, 7.); R2 = np.minimum(R2, d); roads.append((2, p))
    # mga lansangan sa loob ng mga lote (nakahanay sa mga gusali)
    def street(k, x0, z0, x1, z1): 
        nonlocal R1, R2; d = np.hypot(np.maximum(np.maximum(min(x0, x1) - X, X - max(x0, x1)), 0), np.maximum(np.maximum(min(z0, z1) - Z, Z - max(z0, z1)), 0)); roads.append((k, np.array([(x0, z0), (x1, z1)], np.float32)))
        if k == 1: R1 = np.minimum(R1, d)
        else: R2 = np.minimum(R2, d)
    sx, sz = pos["San Pedro"]
    for z in (-60, 20): street(1, sx - 116, sz + z, sx + 120, sz + z)
    for x in (-70, 10, 78): street(1, sx + x, sz - 92, sx + x, sz + 92)
    street(1, sx + 10, sz + 92, sx + 20, sz + 95); px, pz = pos["Pier"]; street(1, px - 95, pz + 10, px + 90, pz + 10); street(1, px + 10, pz - 75, px + 10, pz + 10); tx, tz = pos["Tabing-Dagat"]; street(2, tx - 70, tz, tx + 80, tz); street(2, tx - 20, tz - 60, tx - 20, tz); kx, kz = pos["Kampo"]; street(2, kx - 80, kz + 20, kx + 60, kz + 20); street(2, kx + 60, kz + 20, kx + 60, kz + 68); ex, ez = pos["Eskwela"]; street(1, ex + 40, ez + 52, ex + 40, ez - 10); street(1, ex + 40, ez - 10, ex + 68, ez - 10); rx, rz = pos["Resort"]; street(1, rx - 90, rz, rx + 70, rz); bx, bz = pos["Bukid"]; street(1, bx, bz - 48, bx, bz + 48); bx, bz = pos["Baryo Itaas"]; street(2, bx - 30, bz + 40, bx - 30, bz); street(2, bx - 30, bz, bx + 52, bz)
    edge = np.maximum(np.abs(X), np.abs(Z)); h = np.where(edge > 960, np.minimum(h, -18), h); h = np.clip(h, -25, 400).astype(np.float32); print("taas", h.min(), h.max(), "lupa km2", (h > .3).sum() * 4 / 1e6)
    q = ((h + 60) * 100).round().astype(np.uint16); dl = q.copy(); dl[:, 1:] = q[:, 1:] - q[:, :-1]; open(ROOT + "/assets/maps/isla_h.z", "wb").write(zlib.compress(dl.astype("<u2").tobytes(), 9)); h = q.astype(np.float32) / 100 - 60
    gy, gx = np.gradient(h, C); slope = np.hypot(gx, gy); forest = S((fbm(9, 201, 5) + .12 + .55 * S((h - 22) / 30) - 1.6 * S((slope - .9) / .4)) / .55); forest = forest * S((h - 2.2) / 2.5)
    for n, x, y, z, a, b in P: d = np.maximum(np.abs(X - x) - a, np.abs(Z - z) - b); forest = forest * S((d + 4) / 24)
    forest = forest * (1 - tw) * S((np.minimum(R1, R2) - 6) / 10); enc = lambda d, m: np.clip(255 - d / m * 255, 0, 255).astype(np.uint8); occ = np.clip(1 - (cv2.GaussianBlur(h, (0, 0), 9) - h) * .06, .55, 1.12)
    cv2.imwrite(ROOT + "/assets/terrain/isla_s.png", np.dstack([(forest * 255).astype(np.uint8), enc(R2, 8), enc(R1, 12), (tw * 255 * (h > 1)).astype(np.uint8)])); cv2.imwrite(ROOT + "/assets/terrain/isla_m.png", np.dstack([((fbm(14, 221, 5) * .5 + .5).clip(0, 1) * 255).astype(np.uint8), (np.clip(occ, 0, 1) * 255).astype(np.uint8), ((fbm(5, 231, 5) * .55 + .5).clip(0, 1) * 255).astype(np.uint8)]))
    np.savez(T + "isla.npz", h=h, forest=forest, slope=slope, r1=R1, r2=R2, terr=tw, river=river, pois=np.array(P, dtype=object), roads=np.array(roads, dtype=object)); view(h, R1, R2, forest, P, tw)
def view(h, R1, R2, forest, P, tw):
    gy, gx = np.gradient(h, C); n = np.dstack([-gx, np.ones_like(h), -gy]); n /= np.linalg.norm(n, axis=2, keepdims=True); L = np.array([-.55, .65, -.52]); sh = np.clip(n @ L, 0, 1) * .85 + .25; sl = np.hypot(gx, gy)
    c = np.zeros((N, N, 3), np.float32); c[:] = (118, 132, 74); mix = lambda w, k: c * (1 - w[..., None]) + np.array(k, np.float32) * w[..., None]; c = mix(forest * .8, (64, 90, 46)); c = mix(S((sl - .75) / .35), (118, 110, 98)); c = mix(1 - S((h - 1.6) / 1.4), (206, 188, 146)); c = mix(tw * .6, (128, 148, 62)); c = mix((R2 < 2.6) * 1., (150, 124, 90)); c = mix((R1 < 4) * 1., (128, 126, 122)); c = c * sh[..., None]; w = S(-h / 8); wt = np.array((74, 150, 160)) * (1 - w[..., None]) + np.array((28, 78, 108)) * w[..., None]; c = np.where((h < 0)[..., None], wt, c); im = np.clip(c, 0, 255).astype(np.uint8)[..., ::-1].copy(); np.save(T + "view.npy", im); cv2.imwrite(T + "view.png", im)
if __name__ == "__main__": main()
