"""Pagkakaayos ng isla: gusali, gamit, puno. Kailangan ang /tmp/isla/{isla.npz,prefabs.json}.
Takbo: python3 tools/isla/layout.py -> assets/maps/{isla.json,isla_h.z,isla_t.z}, assets/terrain/isla_s.png, assets/textures/mapa.png"""
import numpy as np, json, math, random, zlib, cv2, os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from terrain import N, C, X, Z, S, ROOT, T, fbm
D = np.load(T + "isla.npz", allow_pickle=True); h, forest, slope, R1, R2, terr, river = (D[k].copy() for k in ("h", "forest", "slope", "r1", "r2", "terr", "river")); POI = {p[0]: (float(p[1]), float(p[3]), float(p[4]), float(p[5]), float(p[2])) for p in D["pois"]}; roads = list(D["roads"]); PF = json.load(open(T + "prefabs.json")); R = random.Random(20); road = np.minimum(R1 - 3.6, R2 - 2.2)
def H(x, z): u, v = (x + 1024) / C, (z + 1024) / C; i, j = int(u), int(v); u -= i; v -= j; g = lambda a, b: float(h[b, a]); return g(i, j) + (g(i + 1, j) - g(i, j)) * u + (g(i + 1, j + 1) - g(i + 1, j)) * v if u > v else g(i, j) + (g(i, j + 1) - g(i, j)) * v + (g(i + 1, j + 1) - g(i, j + 1)) * u
def foot(p):
    b = PF[p]["boxes"]; b = [q for q in b if q[4] > .05] or b; return min(q[0] for q in b), min(q[2] for q in b), max(q[3] for q in b), max(q[5] for q in b)
def turn(x, z, r): return [(x, z), (z, -x), (-x, -z), (-z, x)][r & 3]
occ = np.zeros((2048, 2048), np.uint8); OB = []; LOW = {"bakod", "pader", "sako", "harang"}
def rect(p, x, z, r, m=0.): a = foot(p); q = [turn(a[0], a[1], r), turn(a[2], a[3], r)]; return min(q[0][0], q[1][0]) + x - m, min(q[0][1], q[1][1]) + z - m, max(q[0][0], q[1][0]) + x + m, max(q[0][1], q[1][1]) + z + m
def free(p, x, z, r, m=1., rd=.4):
    a = rect(p, x, z, r, m); i = [int(math.floor(v)) + 1024 for v in a[:2]] + [int(math.ceil(v)) + 1024 for v in a[2:]]
    if min(i) < 2 or max(i) > 2045 or occ[i[1]:i[3], i[0]:i[2]].any(): return False
    j = [v // 2 for v in i]; return road[j[1]:j[3] + 1, j[0]:j[2] + 1].min() > rd
def put(p, x, z, r=0, y=None, tint=None, m=1., force=False, rd=.4, flat=None):
    if not force and not free(p, x, z, r, m, rd): return False
    a = rect(p, x, z, r)
    if flat is not None: level(a, flat)
    y = H(x, z) if y is None else y; OB.append([p, round(x, 2), round(y, 2), round(z, 2), r & 3, R.randrange(6) if tint is None else tint]); i = [int(math.floor(v)) + 1024 for v in a[:2]] + [int(math.ceil(v)) + 1024 for v in a[2:]]; occ[i[1]:i[3], i[0]:i[2]] = 1; return True
def level(a, soft=7.):
    """Patagin ang lupa sa ilalim ng gusali"""
    global h; i0, j0, i1, j1 = [int((v + 1024) / C) for v in (a[0] - soft - 4, a[1] - soft - 4, a[2] + soft + 6, a[3] + soft + 6)]; sx, sz = X[j0:j1, i0:i1], Z[j0:j1, i0:i1]; d = np.hypot(np.maximum(np.maximum(a[0] - sx, sx - a[2]), 0), np.maximum(np.maximum(a[1] - sz, sz - a[3]), 0)); w = 1 - S((d - 2.6) / soft); rd = np.minimum(1, np.maximum(road[j0:j1, i0:i1], 0) / 3.); y = float(np.median(h[j0:j1, i0:i1][d < .1])) if (d < .1).any() else H((a[0] + a[2]) / 2, (a[1] + a[3]) / 2); w = w * rd; h[j0:j1, i0:i1] = h[j0:j1, i0:i1] * (1 - w) + max(y, 1.5) * w
HOUSE = ["bahay1", "bahay2", "bahay1", "bahay2", "bahay1", "tindahan", "bahay2"]
def along(x0, z0, x1, z1, kinds, back=8.5, gap=(2.5, 6.), sides=(1, -1), prob=1.):
    """Mga bahay sa magkabilang gilid ng lansangan (nakahanay sa axis), nakaharap sa daan"""
    ew = abs(x1 - x0) > abs(z1 - z0); a, b = (sorted((x0, x1)) if ew else sorted((z0, z1)))
    for s in sides:
        t = a + 4
        while t < b - 4:
            p = R.choice(kinds); f = foot(p); w = (f[2] - f[0]) / 2; dp = f[3]; r = ((2 if s > 0 else 0) if ew else (3 if s > 0 else 1)); t += w; o = back + max(0, dp - 4.); x, z = (t, z0 + s * o) if ew else (x0 + s * o, t)
            if t + w > b: break
            if R.random() < prob: put(p, x, z, r)
            t += w + R.uniform(*gap)
def scatter(px, pz, a, b, kinds, n, m=.8, rd=.2):
    for _ in range(n * 6):
        if n <= 0: break
        p = R.choice(kinds)
        if put(p, px + R.uniform(-a, a), pz + R.uniform(-b, b), R.randrange(4), m=m, rd=rd): n -= 1
def dock(x, z, dx, dz):
    """Pantalan mula sa dalampasigan"""
    for k in range(200):
        q = (x + dx * k, z + dz * k)
        if H(*q) < .75: r = {(1, 0): 0, (0, -1): 1, (-1, 0): 2, (0, 1): 3}[(dx, dz)]; OB.append(["pantalan", round(q[0], 2), 0., round(q[1], 2), r, 0]); return q
def fence(p, x0, z0, x1, z1, L, skip=()):
    ew = abs(x1 - x0) > abs(z1 - z0); n = int((abs(x1 - x0) if ew else abs(z1 - z0)) / L)
    for i in range(n): t = (i + .5) / n; i not in skip and put(p, x0 + (x1 - x0) * t, z0 + (z1 - z0) * t, 0 if ew else 1, m=0., rd=1.2)
# ---- San Pedro
x, z, a, b, y = POI["San Pedro"][0], POI["San Pedro"][1], POI["San Pedro"][2], POI["San Pedro"][3], POI["San Pedro"][4]
put("simbahan", x - 28, z - 26, 0, force=True); put("court", x + 45, z + 58, 0); put("gusali3", x + 45, z - 38, 2); put("gusali3", x + 98, z + 4, 3); put("gusali3", x - 86, z - 6, 1); put("gusali3", x + 45, z + 4, 0); put("gasolinahan", x + 100, z + 40, 2); put("tindahan", x - 54, z + 9, 0); put("tindahan", x - 4, z - 47, 3); put("tindahan", x - 46, z + 9, 0)
for st in ((x - 116, z - 60, x + 118, z - 60), (x - 116, z + 20, x + 118, z + 20)): along(*st, HOUSE)
for st in ((x - 70, z - 90, x - 70, z + 90), (x + 10, z - 90, x + 10, z + 90), (x + 78, z - 90, x + 78, z + 90)): along(*st, HOUSE)
along(x - 110, z + 84, x - 10, z + 84, HOUSE, 0., sides=(1,)); along(x - 110, z - 88, x + 110, z - 88, HOUSE, 0., sides=(-1,))
for i, (dx, dz) in enumerate(((-60, -56), (-20, -56), (30, -56), (60, -56), (100, -56), (-100, 24), (-40, 24), (0, 24), (30, 24), (92, 24), (14, -20), (14, 70), (-66, 60), (-66, -30), (82, 60))): put("poste", x + dx, z + dz, 0, m=.2, rd=.05)
[put("mesa", x + dx, z + dz, R.randrange(4)) for dx, dz in ((-40, 4), (-20, 6), (-12, -4), (-46, -10))]; scatter(x, z, a - 6, b - 6, ["kotse"], 11, rd=-1.5); scatter(x, z, a - 4, b - 4, ["bariles", "kahon", "harang", "bariles2", "kahon2"], 26)
# ---- Pier
x, z, a, b, y = POI["Pier"]; [put("bodega", x + dx, z + dz, r) for dx, dz, r in ((-66, -20, 0), (-24, -20, 0), (44, -22, 0), (44, -52, 2), (-66, -54, 2), (-24, -54, 2))]; put("kreyn", x + 82, z + 46, 1); put("kreyn", x + 82, z - 34, 1)
for i in range(7):
    for j in range(4):
        if R.random() < .80: put(R.choice(["konteyner", "konteyner2", "konteyner2"]), x - 72 + i * 20 + R.uniform(-1, 1), z + 27 + j * 11 + R.uniform(-.6, .6), R.choice([0, 0, 0, 2, 1]), tint=R.randrange(4))
scatter(x, z, a - 8, b - 6, ["kahon", "bariles", "kahon2", "harang", "bariles2", "kotse", "heneretor"], 34); [put("poste", x + dx, z + 15, 0, m=.2, rd=.05) for dx in (-80, -40, 0, 40, 76)]; dock(x + 60, z + 20, 1, 0); dock(x + 60, z - 8, 1, 0); fence("pader", x - 94, z - 74, x - 94, z + 74, 6., (12, 13, 14)); fence("pader", x - 92, z + 74, x + 60, z + 74, 6.)
# ---- Tabing-Dagat
x, z, a, b, y = POI["Tabing-Dagat"]; along(x - 72, z, x + 76, z, ["kubo", "kubo", "bahay1", "kubo", "tindahan"], 9.); along(x - 20, z - 58, x - 20, z - 4, ["kubo", "bahay1"], 9.); along(x - 74, z + 30, x + 74, z + 30, ["kubo", "kubo", "bahay1"], 6.); put("simbahan", x + 50, z - 40, 0) if False else None; dock(x - 30, z + 20, 0, 1); dock(x + 30, z + 20, 0, 1); scatter(x, z, a, b, ["bariles", "kahon", "mesa", "kahon2"], 14); scatter(x, z, a, b, ["bakod"], 12)
for k in range(9): q = x - 75 + k * 19 + R.uniform(-5, 5); zz = next((z + 10 + t for t in range(160) if H(q, z + 10 + t) < 1.1), None); zz and put("bangka", q, zz - 2, R.randrange(4), m=.5)
# ---- Kampo
x, z, a, b, y = POI["Kampo"]; [put("kwartel", x - 52 + i * 24, z - 14 - j * 22, 1 if False else 0) for i in range(4) for j in range(2)]; [put("bantayan", x + sx * (a - 8), z + sz * (b - 8), 0 if sz < 0 else 2) for sx in (-1, 1) for sz in (-1, 1)]; put("bodega", x + 36, z + 46, 3); put("gusali3", x - 44, z + 44, 2); put("radyo", x - 4, z + 46, 0)
for q in ((x - 79, z - 67, x + 79, z - 67), (x - 79, z - 67, x - 79, z + 67), (x + 79, z - 67, x + 79, z + 67), (x - 79, z + 67, x + 79, z + 67)): fence("pader", *q, 6., (5, 16) if abs(q[0] - q[2]) > 1 else (13, 14))
scatter(x, z, a - 8, b - 8, ["sako"], 18); scatter(x, z, a - 8, b - 8, ["kahon2", "bariles2", "harang", "heneretor", "kotse", "konteyner"], 24)
# ---- Eskwela
x, z, a, b, y = POI["Eskwela"]; put("eskwela", x - 22, z - 34, 0); put("eskwela", x - 26, z + 30, 2); put("court", x + 12, z - 0 + 0, 1) if False else None; put("bahay1", x + 54, z - 34, 0); put("tindahan", x + 26, z + 34, 1); put("gusali3", x - 52, z - 2, 1); scatter(x - 10, z, a - 20, 16, ["mesa", "sako", "kahon", "harang"], 9); scatter(x, z, a - 4, b - 4, ["kotse", "bariles", "poste"], 7); fence("pader", x - 66, z - 50, x + 66, z - 50, 6., (12,)); fence("pader", x - 66, z - 50, x - 66, z + 50, 6., (7, 8, 9))
# ---- Resort
x, z, a, b, y = POI["Resort"]; put("gusali3", x - 40, z - 24, 2 if False else 0); put("bahay2", x + 0, z - 22, 0); put("bahay2", x + 22, z - 22, 0); put("court", x + 62, z - 24, 0) if False else None; [put("kubo", x - 74 + i * 15, z + 16 + (i % 2) * 5, 0) for i in range(11)]; [put("kubo", x + 50 + i * 14, z - 22, 0) for i in range(3)]; put("tindahan", x - 14, z + 12, 2); dock(x, z + 20, 0, 1); dock(x + 44, z + 20, 0, 1); scatter(x, z + 14, a, 30, ["mesa", "mesa", "bangka", "kahon"], 14); scatter(x, z, a, 30, ["kotse", "poste"], 7)
# ---- Tore, Minahan, Bukid, Baryo Itaas
x, z, a, b, y = POI["Tore"]; put("radyo", x - 4, z, 0); put("kwartel", x + 6, z - 15, 0) ; scatter(x, z, a - 3, b - 3, ["sako", "kahon2", "heneretor"], 9)
x, z, a, b, y = POI["Minahan"]; put("bodega", x - 24, z - 26, 0); put("bodega", x + 24, z - 20, 1); put("kwartel", x - 26, z + 20, 0); put("kreyn", x + 6, z + 22, 0); scatter(x, z, a - 6, b - 6, ["konteyner", "konteyner2", "kahon", "bariles", "heneretor", "sako", "harang"], 26)
x, z, a, b, y = POI["Bukid"]; along(x, z - 46, x, z + 46, ["bahay1", "bahay2", "kubo"], 10.); put("bodega", x - 38, z - 10, 1); [put("kubo", x + dx, z + dz, R.randrange(4)) for dx, dz in ((38, -30), (40, 0), (38, 30), (-38, 34))]; scatter(x, z, a, b, ["bakod"], 14); scatter(x, z, a, b, ["kahon", "bariles", "kotse", "mesa"], 9)
# kalsadang ginagawa pa: sa pagitan ng dalawang kanto ng hilagang lansangan
x, z = POI["San Pedro"][:2]; put("gawaan", x + 44, z - 60, 0, force=True); put("karatula", x + 26.5, z - 54.6, 0, m=.1, rd=-9, force=True); GAWA = (x + 44, z - 60)
x, z, a, b, y = POI["Baryo Itaas"]; along(x - 28, z, x + 50, z, ["kubo", "bahay1", "tindahan", "kubo"], 9.5); along(x - 30, z - 36, x - 30, z + 36, ["kubo", "bahay1"], 9.5); scatter(x, z, a, b, ["bakod", "kahon", "bariles"], 14)
# tulay
hy = max(H(16, 640), H(-36, 640), 2.0); put("tulay", -10, 640, 0, y=hy + .02, force=True)
for x0, x1 in ((9.2, 30), (-50, -29.2)):   # rampa papunta sa tulay
    m = (X > x0 - 1) & (X < x1 + 1) & (np.abs(Z - 640) < 6); h[m] = np.maximum(h[m] * 0 + hy, 1.5)
# mga bahay sa gilid ng kalsada
near = lambda x, z, k=30: any(abs(x - p[0]) < p[2] + k and abs(z - p[1]) < p[3] + k for p in POI.values())
for k, p in roads:
    d = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]
    if d[-1] < 150: continue
    t = 70.
    while t < d[-1] - 60:
        x, z = np.interp(t, d, p[:, 0]), np.interp(t, d, p[:, 1]); i = min(np.searchsorted(d, t), len(p) - 1); tx, tz = p[i] - p[i - 1]; L = math.hypot(tx, tz) or 1; nx, nz = -tz / L, tx / L
        if not near(x, z):
            for s in R.sample([1, -1], R.choice([1, 2, 2])):
                q = R.choice(["kubo", "kubo", "bahay1", "bahay2", "tindahan"] if k == 2 else ["bahay1", "bahay2", "tindahan", "kubo", "gasolinahan"]); o = 15 + (6 if q == "gasolinahan" else 0); hx, hz = x + nx * s * o, z + nz * s * o; i, j = int((hx + 1024) / C), int((hz + 1024) / C)
                if slope[max(j - 4, 0):j + 5, max(i - 4, 0):i + 5].max() > .55 or h[j, i] < 2.: continue
                r = (0 if nz * s < 0 else 2) if abs(nz) > abs(nx) else (1 if nx * s < 0 else 3)
                if put(q, hx, hz, r, m=2., rd=1.5, flat=8.): scatter(hx, hz, 13, 13, ["bakod", "kahon", "bariles", "mesa", "kotse"], R.choice([1, 2, 3]))
        t += R.uniform(95, 150)
    # harang at sirang sasakyan sa daan
    for t in np.arange(110, d[-1] - 80, 210):
        x, z = np.interp(t, d, p[:, 0]), np.interp(t, d, p[:, 1])
        if not near(x, z, 10) and slope[int((z + 1024) / C), int((x + 1024) / C)] < .25: put(R.choice(["kotse", "harang", "sako"]), x + R.uniform(-2, 2), z + R.uniform(-2, 2), R.randrange(4), rd=-9)
# ---- abandonadong sari-sari store sa gilid ng mga daan, sa labas at loob ng bayan
SS_N = 0
for k, p in roads:
    d = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]; t = R.uniform(25, 60)
    while t < d[-1] - 15:
        x, z = np.interp(t, d, p[:, 0]), np.interp(t, d, p[:, 1]); i = min(max(np.searchsorted(d, t), 1), len(p) - 1); tx, tz = p[i] - p[i - 1]; L = math.hypot(tx, tz) or 1; nx, nz = -tz / L, tx / L; ok = False
        for s in R.sample([1, -1], 2):
            o = 7.2 if k == 1 else 5.4; hx, hz = x + nx * s * o, z + nz * s * o; i, j = int((hx + 1024) / C), int((hz + 1024) / C)
            if ok or slope[max(j - 2, 0):j + 3, max(i - 2, 0):i + 3].max() > .5 or h[j, i] < 1.8: continue
            r = (0 if nz * s < 0 else 2) if abs(nz) > abs(nx) else (1 if nx * s < 0 else 3); ok = put(R.choice(["sarisari1", "sarisari2"]), hx, hz, r, m=.6, rd=.35, flat=5.); SS_N += bool(ok)
        t += R.uniform(85, 140) if ok else 18
print("sari-sari", SS_N)
# mga kubo sa palayan
for _ in range(60): a, r = R.random() * 6.28, R.random() ** .5; px, pz = -330 + math.cos(a) * 130 * r, 150 + math.sin(a) * 105 * r; len([o for o in OB if o[0] == "kubo" and math.hypot(o[1] - px, o[3] - pz) < 45]) == 0 and put("kubo", px, pz, R.randrange(4), rd=2., flat=5.)
# ---- mga poste ng kuryente sa gilid ng daan; ang kable ay iguguhit ng laro
KABLE, dulo = [], []
def poste(x, z, tx, tz, last, k):
    """Ilagay ang poste; ikot ayon sa direksyon ng daan"""
    r = 1 if abs(tx) > abs(tz) else 0
    for q in (0, 1.2, -1.2, 2.4, -2.4, 4, -4, 6, -6):
        px, pz = x + tx * q, z + tz * q
        if H(px, pz) > 1.2 and put("kuryente2" if k % 4 == 1 else "kuryente", px, pz, r, m=.12, rd=.05): me = len(OB) - 1; last is not None and math.hypot(OB[last][1] - px, OB[last][3] - pz) < 62 and KABLE.append((last, me, 0)); return me
    return None
for k, p in roads:
    d = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]; o = 5.4 if k == 1 else 3.7; last = None; n = 0; t = 7.
    if d[-1] < 40: continue
    while t < d[-1] - 4:
        x, z = np.interp(t, d, p[:, 0]), np.interp(t, d, p[:, 1]); i = min(max(np.searchsorted(d, t), 1), len(p) - 1); tx, tz = p[i] - p[i - 1]; L = math.hypot(tx, tz) or 1; tx, tz = tx / L, tz / L
        if any(math.hypot(q[1] - (x - tz * o), q[3] - (z + tx * o)) < 17 for q in OB if q[0].startswith("kuryente")): t += 34; last = None; continue
        me = poste(x - tz * o, z + tx * o, tx, tz, last, n); last = me if me is not None else last; n += 1; t += 38
# kable papunta sa mga bahay
bahay = [i for i, o in enumerate(OB) if o[0] in ("bahay1", "bahay2", "tindahan", "gusali3", "eskwela", "gasolinahan", "simbahan")]; po = [i for i, o in enumerate(OB) if o[0].startswith("kuryente")]
for b in bahay:
    j = min(po, key=lambda i: math.hypot(OB[i][1] - OB[b][1], OB[i][3] - OB[b][3])); math.hypot(OB[j][1] - OB[b][1], OB[j][3] - OB[b][3]) < 27 and KABLE.append((j, b, 1))
# ---- mga sasakyan: nakaparada sa gilid ng daan, nakahanay sa takbo nito
KOTSE = []; blk = cv2.dilate(occ, np.ones((3, 3), np.uint8))
def parada(x, z, yaw, kind):
    L = (3.9, 1.6, 1.1)[kind]; c, s = -math.sin(yaw), -math.cos(yaw)
    if math.hypot(x + 257, z + 153) < 14: return False   # masikip na liko sa bundok
    if any(math.hypot(x - q[1], z - q[2]) < 11 for q in KOTSE) or H(x, z) < 1.2 or any(blk[int(z + s * a + c * b) + 1024, int(x + c * a - s * b) + 1024] for a in np.arange(-L, L + .1, .6) for b in (-1.1, 0, 1.1)): return False
    KOTSE.append((kind, round(x, 2), round(z, 2), round(yaw, 3))); return True
for k, p in roads:
    d = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]; t = R.uniform(12, 40)
    while t < d[-1] - 8:
        x, z = np.interp(t, d, p[:, 0]), np.interp(t, d, p[:, 1]); i = min(max(np.searchsorted(d, t), 1), len(p) - 1); tx, tz = p[i] - p[i - 1]; L = math.hypot(tx, tz) or 1; tx, tz = tx / L, tz / L; s = R.choice([1, -1]); q_ = R.random(); kind = (0 if q_ < .62 else 1 if q_ < .80 else 2) if k == 1 else (0 if q_ < .22 else 1 if q_ < .55 else 2); o = 2.3 if k == 1 else 1.2; dx, dz = tx * s, tz * s
        slope[int((z + 1024) / C), int((x + 1024) / C)] < .22 and any(parada(x - dz * o, z + dx * o, math.atan2(-dx, -dz), q) for q in (kind, 2)); t += R.uniform(38, 72) if near(x, z, 5) else R.uniform(95, 165)
for o in OB:
    if o[0] not in ("tulay", "pantalan"): o[2] = round(H(o[1], o[3]), 2)
# ---- halaman
gy, gx = np.gradient(h, C); slope = np.hypot(gx, gy); P = []; tk = cv2.dilate(occ, np.ones((5, 5), np.uint8)); hx = fbm(16, 301, 4); wet = np.minimum(river, 1e9); lake = np.hypot((X + 120) / 105, (Z - 400) / 78)
rng = np.random.default_rng(77); used = np.zeros((2048, 2048), np.uint8)
def grow(kind, n, prob, gap, smin, smax):
    c = 0; g = int(gap)
    for _ in range(60):
        x, z = rng.uniform(-1000, 1000, 20000), rng.uniform(-1000, 1000, 20000); j, i = ((z + 1024) / C).astype(int), ((x + 1024) / C).astype(int); ok = (rng.random(20000) < prob[j, i]) & (road[j, i] > .8) & (h[j, i] > .9); 
        for xx, zz in zip(x[ok], z[ok]):
            a, b = int(xx) + 1024, int(zz) + 1024
            if tk[b, a] or used[max(b - g, 0):b + g + 1, max(a - g, 0):a + g + 1].any(): continue
            used[b, a] = 1; s = rng.uniform(smin, smax); P.append((kind, xx, zz, s)); c += 1
            if c >= n: return
OUT = np.ones_like(h)
for p in POI.values(): OUT *= S((np.maximum(np.abs(X - p[0]) - p[2], np.abs(Z - p[1]) - p[3]) + 8) / 10)
inpoi = 1 - OUT; low = S((9 - h) / 6) * S((h - 1.) / .6); flat = S((.75 - slope) / .3); vil = np.zeros_like(h)
for o in OB:
    if o[0] in ("kubo", "bahay1", "bahay2"): i, j = int((o[1] + 1024) / C), int((o[3] + 1024) / C); vil[max(j - 9, 0):j + 10, max(i - 9, 0):i + 10] = 1
grow(4, 330, (S((slope - .35) / .5) * .5 + .02 + .25 * S((h - 60) / 60)) * (1 - inpoi) * (1 - terr), 5, .45, 1.45); grow(5, 700, (S((slope - .2) / .5) * .5 + .04 + .2 * S((2.4 - h) / 1.)) * (1 - inpoi * .8) * (1 - terr), 3, .5, 1.4)
grow(0, 1700, low * flat * (.10 + .9 * S((5 - h) / 3)) * (.25 + .75 * S(hx + .3)) * (1 - inpoi * .72), 4, .75, 1.25); grow(2, 1500, forest * flat * S(hx + .35) * .8 * (1 - inpoi) + .012 * flat * (h > 3), 5, .7, 1.35); grow(1, 1700, forest * flat * S(.45 - hx) * .8 * (1 - inpoi) + .012 * flat * (h > 3) + .05 * vil, 4, .7, 1.3)
grow(7, 420, flat * (S((60 - wet) / 45) * .9 + S((1.9 - lake) / .5) * .8 + forest * .10) * (h > 1.2) * (1 - inpoi), 5, .75, 1.2); grow(3, 650, flat * (vil * .5 + low * .05 + forest * .05) * (h > 1.6), 3, .75, 1.3); grow(6, 5200, flat * (forest * .55 + .10 + .25 * S(hx)) * (h > 1.8) * (1 - terr * .85) * (1 - inpoi * .6), 2, .55, 1.35)
import collections; print("mga gusali", len(OB), collections.Counter(o[0] for o in OB).most_common()); print("halaman", collections.Counter(p[0] for p in P))
rec = np.zeros((len(P), 8), np.uint8); q = lambda v: int(round((v + 1024) / 2048 * 65535))
for k, (kd, x, z, s) in enumerate(P): a, b = q(x), q(z); rec[k] = (kd, a & 255, a >> 8, b & 255, b >> 8, int(np.clip((s - .6) / .9, 0, 1) * 255), rng.integers(0, 256), 0)
M = ROOT + "/assets/maps/"; open(M + "isla_t.z", "wb").write(zlib.compress(rec.tobytes(), 9)); qh = ((h + 60) * 100).round().clip(0, 65535).astype(np.uint16); dl = qh.copy(); dl[:, 1:] = qh[:, 1:] - qh[:, :-1]; open(M + "isla_h.z", "wb").write(zlib.compress(dl.astype("<u2").tobytes(), 9))
used_p = {o[0] for o in OB}; print("kable", len(KABLE), "poste", sum(o[0].startswith("kuryente") for o in OB), "sasakyan", len(KOTSE), collections.Counter(q[0] for q in KOTSE)); json.dump(dict(name="Isla Kampilan", kable=KABLE, cars=KOTSE, prefabs={k: dict(boxes=v["boxes"], loot=v["loot"]) for k, v in PF.items() if k in used_p}, objects=OB, pois=[(n, p[0], round(H(p[0], p[1]), 1), p[1]) for n, p in POI.items()]), open(M + "isla.json", "w"), separators=(",", ":")); print("loot", sum(len(PF[o[0]]["loot"]) for o in OB), "json KB", os.path.getsize(M + "isla.json") // 1024)
# kagubatan sa ilalim ng mga gusali = lupa; mapa para sa HUD
sp = cv2.imread(ROOT + "/assets/terrain/isla_s.png", -1); o2 = cv2.resize(cv2.GaussianBlur(cv2.dilate(occ, np.ones((3, 3))) * 255., (0, 0), 1.5), (N, N), interpolation=cv2.INTER_AREA); ext = np.zeros_like(h)
sp[..., 0] = np.maximum(sp[..., 0], (o2 * .9).astype(np.uint8)); cv2.imwrite(ROOT + "/assets/terrain/isla_s.png", sp)
import terrain as TT; TT.view(h, R1, R2, forest, None, terr); im = cv2.resize(np.load(T + "view.npy"), (2048, 2048), interpolation=cv2.INTER_CUBIC); im = np.clip(im.astype(np.float32) * 1.12 + 6, 0, 255).astype(np.uint8)
for kd, x, z, s in P:
    if kd in (0, 1, 2, 7): c = {0: (58, 104, 62), 1: (38, 78, 40), 2: (34, 70, 38), 7: (60, 118, 74)}[kd]; cv2.circle(im, (int(x) + 1024, int(z) + 1024), {0: 2, 1: 3, 2: 5, 7: 3}[kd], c, -1, cv2.LINE_AA)
for o in OB:
    if o[0].startswith("kuryente") or o[0] == "karatula": continue
    if o[0] in ("pader", "bakod", "poste", "mesa", "bariles", "bariles2", "sako", "harang"): col = (150, 150, 150)
    else: col = (222, 226, 230) if o[0] not in ("konteyner", "konteyner2") else (90, 120, 190)
    a = rect(o[0], o[1], o[3], o[4]); p, q_ = (int(a[0]) + 1024, int(a[1]) + 1024), (int(a[2]) + 1024, int(a[3]) + 1024); cv2.rectangle(im, (p[0] + 2, p[1] + 2), (q_[0] + 2, q_[1] + 2), (30, 40, 34), -1); cv2.rectangle(im, p, q_, col, -1)
cv2.imwrite(ROOT + "/assets/textures/mapa.png", im)
