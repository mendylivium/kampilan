"""Maliliit na mapa para sa Team Deathmatch, Free for All, Capture Points at Bomb Site: apat na pulo sa mga sulok ng dagat ng isla.
Iisang mundo pa rin ang laro, kaya walang hiwalay na pag-load. Puwedeng ulitin: inaalis muna nito ang dating mga pulo.
Takbo: python3 tools/isla/arena.py   (binabago ang assets/maps/isla*, assets/terrain/isla_{s,m}.png at assets/textures/mapa.webp)"""
import numpy as np, json, math, zlib, cv2, os, sys
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."); M = ROOT + "/assets/maps/"; N, C = 1024, 2.
J = json.load(open(M + "isla.json")); PF = J["prefabs"]
if "sandalan" not in PF: pass
dl = np.frombuffer(zlib.decompress(open(M + "isla_h.z", "rb").read()), "<u2").reshape(N, N); h = (np.cumsum(dl.astype(np.uint64), 1) & 65535).astype(np.float32) / 100 - 60
rec = np.frombuffer(zlib.decompress(open(M + "isla_t.z", "rb").read()), np.uint8).reshape(-1, 8)
sp = cv2.imread(ROOT + "/assets/terrain/isla_s.png", -1); ma = cv2.imread(ROOT + "/assets/terrain/isla_m.png", -1); im = cv2.imread(ROOT + "/assets/textures/mapa.webp")
ax = np.arange(N) * C - 1024; X, Z = np.meshgrid(ax.astype(np.float32), ax.astype(np.float32)); S = lambda t: np.clip(t, 0, 1) ** 2 * (3 - 2 * np.clip(t, 0, 1))
def noise(cells, seed): r = np.random.default_rng(seed).random((cells + 3, cells + 3), np.float32); k = N / cells; g = cv2.resize(r, None, fx=k, fy=k, interpolation=cv2.INTER_CUBIC); o = int(k); return g[o:o + N, o:o + N] * 2 - 1
def turn(x, z, r): return [(x, z), (z, -x), (-x, -z), (-z, x)][r & 3]
def rect(p, x, z, r, m=0.):
    b = PF[p]["boxes"]; b = [q for q in b if q[4] > .05] or b; q = [turn(min(k[0] for k in b), min(k[2] for k in b), r), turn(max(k[3] for k in b), max(k[5] for k in b), r)]
    return min(q[0][0], q[1][0]) + x - m, min(q[0][1], q[1][1]) + z - m, max(q[0][0], q[1][0]) + x + m, max(q[0][1], q[1][1]) + z + m
hit = lambda a, b: a[0] < b[2] and b[0] < a[2] and a[1] < b[3] and b[1] < a[3]
Y0 = 3.0; HX, HZ = 60., 46.   # taas ng lupa, at kalahating lapad ng patag
# Kalahati lang ang inilalarawan; ang kabila ay ikot na 180 degrees nito, kaya patas ang dalawang panig.
# (prefab, x, z, ikot, kulay). `gitna` = nag-iisa. daan: (uri 1 aspalto / 2 lupa, x0, z0, x1, z1)
def talipapa():
    gitna = [("court", 0, 0, 0, 0)]
    half = [("tindahan", -27, -13, 1, 1), ("tindahan", -27, -21.5, 1, 3), ("sarisari1", -27, 1, 1, 0), ("sarisari2", -27, 8, 1, 2), ("bahay1", -40, 24, 1, 2), ("bahay2", -23, 27, 2, 1), ("betamart", -7, 27, 2, 0), ("bahay1", -41, -27, 1, 4), ("bahay2", -10, -27, 0, 3),
            ("kotse", -18, 14.8, 1, 1), ("kotse", -34, -4, 0, 3), ("kotse", 6, -17, 1, 2), ("mesa", -21, -4, 0, 0), ("mesa", -21, 3, 0, 0), ("mesa", -18.5, -14.5, 1, 0), ("kahon", -31.5, 14, 0, 0), ("kahon2", -14, 14.5, 0, 0), ("bariles", -30.7, -16, 0, 0), ("bariles2", -31.3, -9, 0, 0),
            ("pader", -47, 0, 1, 0), ("pader", -47, 6.3, 1, 0), ("bakod", -33, 32, 1, 0), ("harang", -38, 9, 1, 0), ("harang", -38, -13, 1, 0), ("sako", 10, 14, 0, 0), ("kahon", -18, -20, 1, 0), ("heneretor", -30.8, -1.8, 0, 0)]
    return dict(name="Talipapa", gitna=gitna, half=half, daan=[(1, -52, 14.5, 52, 14.5), (1, -52, -14.5, 52, -14.5), (1, -20.5, -14, -20.5, 14), (1, 20.5, -14, 20.5, 14), (2, -36, -30, -36, 30), (2, 36, -30, 36, 30)], points=[(-19.5, 20.5), (0, 0), (19.5, -20.5)], sites=[(19.5, -20.5), (13, 20)], seed=3)
def daungan():
    gitna = [("kreyn", 0, 0, 0, 0)]
    half = [("bodega", -14, -28, 0, 1), ("konteyner2", -9, -9, 0, 1), ("konteyner2", -9, -6.4, 0, 3), ("konteyner", -18, -2, 1, 2), ("konteyner2", -25, -9, 1, 4), ("konteyner2", -31, 6, 0, 2), ("konteyner", -31, 9.4, 0, 0), ("konteyner2", -38, -8, 1, 1), ("konteyner2", -41, 19, 0, 3), ("konteyner", -40, 28, 1, 1), ("konteyner2", -10, 10.5, 1, 0),
            ("konteyner2", -35, -26, 0, 2), ("konteyner2", -35, -29, 0, 4), ("kwartel", -42, -36.5, 0, 0), ("harang", -21, -14, 0, 0), ("harang", -3, -14.5, 0, 0), ("kahon", -15, 5, 0, 0), ("kahon", -24, -17, 1, 0), ("bariles", -28.6, -14, 0, 0), ("bariles", -5, 5.5, 0, 0), ("bariles2", -5.8, 5.9, 0, 0), ("kahon2", -27, 16, 0, 0),
            ("harang", -46, 3, 1, 0), ("harang", -46, 6, 1, 0), ("sako", -21, 14, 1, 0), ("heneretor", -14, 12, 0, 0), ("kotse", -31, -1.5, 0, 1)]
    return dict(name="Daungan", gitna=gitna, half=half, daan=[(1, -50, -14, 50, -14), (1, -50, 0, 50, 0), (1, -50, 14, 50, 14), (1, -46, -30, -46, 30), (1, 46, -30, 46, 30), (1, -21, -20, -21, 30), (1, 21, -30, 21, 20)], points=[(-14, -28), (0, 6.5), (14, 28)], sites=[(14, 28), (16.5, -16)], seed=5, tuyo=1)
def kuta():
    gitna = [("gusali3", 0, 0, 0, 1)]
    half = [("kwartel", -27, -22, 0, 0), ("kwartel", -27, 23, 2, 0), ("bantayan", -43, 0, 1, 0), ("bodega", -6, 30, 2, 2), ("konteyner", -22, -5, 1, 2), ("konteyner2", -16, 12, 0, 2), ("pader", -11, -14, 0, 0), ("pader", -17.3, -14, 0, 0), ("pader", -13, 5, 1, 0), ("pader", -34.5, -12, 1, 0), ("pader", -34.5, 12, 1, 0),
            ("sako", -12, -6, 1, 0), ("sako", -24, 4, 0, 0), ("sako", -29, -10, 0, 0), ("sako", -38, 8, 1, 0), ("harang", -10, 18, 0, 0), ("harang", -21, 17, 1, 0), ("kahon", -17, 2, 0, 0), ("kahon2", -31, 5, 0, 0), ("bariles", -14, -17, 0, 0), ("bariles", -13.3, -17.5, 0, 0), ("bariles2", -22, 10, 0, 0),
            ("kotse", -40, -18, 0, 0), ("heneretor", -37, 20, 0, 0), ("sako", -3, -11.5, 0, 0), ("harang", -28, -15, 0, 0)]
    return dict(name="Kuta", gitna=gitna, half=half, daan=[(2, -50, 0, -14, 0), (2, 14, 0, 50, 0), (2, -30, -14, 30, -14), (2, -30, 14, 30, 14), (2, -30, -14, -30, 14), (2, 30, -14, 30, 14)], points=[(-24, -13), (0, 9), (24, 13)], sites=[(24, 13), (20, -17.5)], seed=9, tuyo=1)
def baryo():
    gitna = [("sarisari2", 0, .6, 0, 1)]
    half = [("kubo", -13, -9, 1, 0), ("kubo", -14, 9, 1, 0), ("kubo", -26, -2, 1, 0), ("bahay1", -27, -20, 0, 1), ("bahay1", -30, 18, 1, 3), ("bahay2", -11, -26, 0, 0), ("bahay2", -13, 27, 2, 4), ("kubo", -41, -10, 1, 0), ("kubo", -42, 7, 1, 0), ("tindahan", 3, 22, 2, 2), ("kubo", -26, 31, 1, 0),
            ("bakod", -20, -13, 1, 0), ("bakod", -20, 13.5, 1, 0), ("bakod", -34, -4, 0, 0), ("bakod", -35.5, 12, 1, 0), ("mesa", -6, 5, 0, 0), ("mesa", -20, 4, 1, 0), ("kotse", -19, -20, 0, 2), ("kahon", -33, -12, 0, 0), ("kahon2", -8, 15, 0, 0), ("bariles", -18, -5.5, 0, 0), ("bariles2", -22, 22, 0, 0),
            ("pader", -47, -1, 1, 0), ("bangka", -36, 34, 1, 0), ("sako", -7, -2, 1, 0), ("kahon", -32, 4, 1, 0)]
    return dict(name="Baryo", gitna=gitna, half=half, daan=[(2, -50, -1, 50, -1), (2, -50, 1, 50, 1), (2, -20, -30, -20, 30), (2, 20, -30, 20, 30), (2, -20, -15, 20, -15), (2, -20, 15, 20, 15)], points=[(-20, 17), (0, 6), (20, -17)], sites=[(20, -17), (22.5, 11)], seed=13, puno=1)
PULO = [(talipapa, -850, 888), (daungan, 850, 888), (kuta, 850, -888), (baryo, -850, -888)]
def main():
    global h, rec
    OB = J["objects"]; near = lambda x, z: any(abs(x - cx) < 100 and abs(z - cz) < 85 for _, cx, cz in PULO)
    J["objects"] = OB = [o for o in OB if not near(o[1], o[3])]; J["arenas"] = []; first = len(OB); u = lambda i: (rec[:, i].astype(np.float32) + rec[:, i + 1] * 256.) / 65535 * 2048 - 1024
    px, pz = u(1), u(3); keep = np.array([not near(a, b) for a, b in zip(px, pz)]); rec = rec[keep]; bago = []; bad = 0
    for fn, cx, cz in PULO:
        A = fn(); w = noise(40, A["seed"]) * 5 + noise(90, A["seed"] + 1) * 2.5; lx, lz = X - cx, Z - cz; box = (np.abs(lx) < 106) & (np.abs(lz) < 92); h[box] = np.minimum(h[box], -18)
        d = np.hypot(np.maximum(np.abs(lx) - HX + 22, 0), np.maximum(np.abs(lz) - HZ + 22, 0)) - 22 + np.clip(w, -4, 4); hh = np.where(d < 0, Y0, np.where(d < 16, Y0 - 3.6 * S(d / 16), -.6 - (d - 16) * .75)); hh = np.maximum(hh, -18); h = np.where(box, np.maximum(h, hh), h)
        k = box & (d < 4); r1 = np.full((N, N), 1e9, np.float32); r2 = r1.copy()
        for t, x0, z0, x1, z1 in A["daan"]:
            q = np.hypot(np.maximum(np.maximum(min(x0, x1) - lx, lx - max(x0, x1)), 0), np.maximum(np.maximum(min(z0, z1) - lz, lz - max(z0, z1)), 0))
            if t == 1: r1 = np.minimum(r1, q)
            else: r2 = np.minimum(r2, q)
        enc = lambda q, m: np.clip(255 - q / m * 255, 0, 255).astype(np.uint8); sp[box] = 0
        if A.get("tuyo"): r2 = np.minimum(r2, np.where(d < -3, np.clip(noise(120, A["seed"] + 4) * 3 + 1.2, 0, 9), 9))
        sp[..., 2][box] = enc(r1, 12)[box]; sp[..., 1][box] = enc(r2, 8)[box]
        # mga gusali
        L = [(*o, 1) for o in A["gitna"]] + [q for (p, x, z, r, t) in A["half"] for q in ((p, x, z, r, t, 0), (p, -x, -z, (r + 2) & 3, t + (t > 0), 0))]; R = []
        for p, x, z, r, t, g in L:
            a = rect(p, x, z, r)
            for q, b in R:
                if hit((a[0] + .05, a[1] + .05, a[2] - .05, a[3] - .05), b) and not ("konteyner" in p and "konteyner" in q): bad += 1; print("NAGKAKABANGGA", A["name"], p, (x, z), q)
            if max(abs(a[0]), abs(a[2])) > HX - 3 or max(abs(a[1]), abs(a[3])) > HZ - 1: bad += 1; print("LABAS", A["name"], p, (x, z), [round(v, 1) for v in a])
            R.append((p, a)); OB.append([p, round(cx + x, 2), Y0, round(cz + z, 2), r, t])
        # sa dulo ang simula ng bawat panig; (x, z)
        sA = [(-54 + (i % 2) * 3.2, -27.5 + i * 5.) for i in range(12)]; free = lambda x, z, m: not any(b[0] - m < x < b[2] + m and b[1] - m < z < b[3] + m for _, b in R); sA = [s for s in sA if free(*s, .7)]; print(A["name"], "simula", len(sA))
        g = np.random.default_rng(A["seed"]); ffa = []
        for _ in range(4000):
            x, z = g.uniform(-52, 52), g.uniform(-40, 40)
            if free(x, z, .9) and all(math.hypot(x - a, z - b) > 13 for a, b in ffa): ffa.append((x, z))
        for q in A["points"] + A["sites"]:
            if "bodega" not in [p for p, b in R if b[0] < q[0] < b[2] and b[1] < q[1] < b[3]] and "court" not in [p for p, b in R if b[0] < q[0] < b[2] and b[1] < q[1] < b[3]] and not free(*q, .5): bad += 1; print("NAKASARA ANG PUNTO", A["name"], q)
        W = lambda q: [round(cx + q[0], 2), round(cz + q[1], 2)]
        J["arenas"].append(dict(name=A["name"], x=cx, z=cz, r=68., spawns=[[W(s) for s in sA], [W((-a, -b)) for a, b in sA]], free=[W(q) for q in ffa], points=[W(q) for q in A["points"]], sites=[W(q) for q in A["sites"]]))
        # mga halaman: niyog sa dalampasigan, palumpong at bato sa pagitan
        def tanim(kind, x, z, s): v = lambda q: int(round((q + 1024) / 2048 * 65535)); a, b = v(cx + x), v(cz + z); bago.append([kind, a & 255, a >> 8, b & 255, b >> 8, int(np.clip((s - .6) / .9 * 255, 0, 255)), int(g.integers(256)), 0])
        pts = A["points"] + A["sites"] + sA + [(-a, -b) for a, b in sA] + ffa; road = lambda x, z: min(r1[int((cz + z + 1024) / 2), int((cx + x + 1024) / 2)] - 3.6, r2[int((cz + z + 1024) / 2), int((cx + x + 1024) / 2)] - 1.2); ok = lambda x, z, m, far=2.4: free(x, z, m) and all(math.hypot(x - a, z - b) > far for a, b in pts)
        T = []
        for kind, n, m, lo, hi, s0, s1, gap in ((0, 46, 1.0, -5, 8, .8, 1.3, 4.), (6, 60, .5, -30, 5, .7, 1.2, 2.), (4, 7, 1.6, -4, 9, .6, 1., 8.), (5, 14, 1., -26, 8, .6, 1.2, 4.), (1 if A.get("puno") else 7, 8 if A.get("puno") else 4, 1.6, -26, -3, .7, 1., 9.), (3, 16 if A.get("puno") else 6, .8, -26, -2, .8, 1.3, 2.)):
            c = 0
            for _ in range(9000):
                x, z = g.uniform(-78, 78), g.uniform(-66, 66); dd = d[int((cz + z + 1024) / 2), int((cx + x + 1024) / 2)]
                if not lo < dd < hi or not ok(x, z, m, 3.) or kind not in (6,) and any(math.hypot(x - a, z - b) < gap for a, b in T) or (road(x, z) < .4 and not (A.get("tuyo") and dd > -4)): continue
                T.append((x, z)); tanim(kind, x, z, g.uniform(s0, s1)); c += 1
                if c == n: break
        f = np.zeros((N, N), np.float32); [cv2.circle(f, (int((cx + x + 1024) / 2), int((cz + z + 1024) / 2)), 2, 1., -1) for x, z in T]; sp[..., 0][box] = (cv2.GaussianBlur(f, (0, 0), 1.6) * 150)[box].clip(0, 255).astype(np.uint8); ma[box] = ma[575, 540]
        # sa malaking mapa
        P = lambda v: int(round(v)) + 1024; x0, x1, z0, z1 = P(cx) - 104, P(cx) + 104, P(cz) - 90, P(cz) + 90; up = lambda q: cv2.resize(q[z0 // 2:z1 // 2, x0 // 2:x1 // 2], (x1 - x0, z1 - z0), interpolation=cv2.INTER_LINEAR); t = np.zeros((z1 - z0, x1 - x0, 3), np.float32); hd = up(h); sea = im[40, 1024].astype(np.float32); mix = lambda c, w, k: c * (1 - w[..., None]) + np.array(k, np.float32) * w[..., None]
        t[:] = sea; t = mix(t, S((hd + 7) / 7), (150, 140, 70)); t = mix(t, S((hd + .3) / .5), (150, 196, 214)); t = mix(t, S((hd - 2.0) / .8), (74, 128, 100)); t = mix(t, S((3.2 - up(np.minimum(r2, 99))) / 1.5) * (hd > 1.5), (110, 150, 170)); t = mix(t, S((4.2 - up(np.minimum(r1, 99))) / 1.) * (hd > 1.5), (120, 122, 124)); t = np.ascontiguousarray(t)
        for a, b in T: cv2.circle(t, (P(cx + a) - x0, P(cz + b) - z0), 2, (52, 92, 62), -1, cv2.LINE_AA)
        for p, b in R:
            q = [P(cx + b[0]) - x0, P(cz + b[1]) - z0, P(cx + b[2]) - x0, P(cz + b[3]) - z0]; big = (b[2] - b[0]) * (b[3] - b[1]) > 12; cv2.rectangle(t, (q[0] + 1, q[1] + 1), (q[2] + 1, q[3] + 1), (40, 50, 44), -1); cv2.rectangle(t, tuple(q[:2]), tuple(q[2:]), (212, 218, 220) if big else (90, 110, 130), -1)
        im[z0:z1, x0:x1] = np.clip(t, 0, 255).astype(np.uint8)
    qh = ((h + 60) * 100).round().clip(0, 65535).astype(np.uint16); out = qh.copy(); out[:, 1:] = qh[:, 1:] - qh[:, :-1]; open(M + "isla_h.z", "wb").write(zlib.compress(out.astype("<u2").tobytes(), 9)); rec2 = np.r_[rec, np.array(bago, np.uint8)]; open(M + "isla_t.z", "wb").write(zlib.compress(rec2.tobytes(), 9))
    J["una"] = first; json.dump(J, open(M + "isla.json", "w"), separators=(",", ":"), ensure_ascii=False); cv2.imwrite(ROOT + "/assets/terrain/isla_s.png", sp); cv2.imwrite(ROOT + "/assets/terrain/isla_m.png", ma); cv2.imwrite(ROOT + "/assets/textures/mapa.webp", im, [cv2.IMWRITE_WEBP_QUALITY, 88]); print("bagay", len(OB) - first, "halaman", len(bago), "mali", bad)
    v = [cv2.resize(im[P1 - 90:P1 + 90, P0 - 104:P0 + 104], None, fx=4, fy=4, interpolation=cv2.INTER_AREA) for P0, P1 in [(cx + 1024, cz + 1024) for _, cx, cz in PULO]]
    for i, A in enumerate(J["arenas"]):
        q = lambda s: (int((s[0] - A["x"] + 104) * 4), int((s[1] - A["z"] + 90) * 4)); [cv2.circle(v[i], q(s), 6, c, -1) for t, c in ((0, (255, 80, 0)), (1, (0, 0, 255))) for s in A["spawns"][t]]; [cv2.putText(v[i], "ABC"[k], q(s), 0, 1, (0, 255, 255), 3) for k, s in enumerate(A["points"])]; [cv2.putText(v[i], "xy"[k], q(s), 0, 1, (255, 0, 255), 3) for k, s in enumerate(A["sites"])]; [cv2.circle(v[i], q(s), 3, (0, 0, 0), -1) for s in A["free"]]
    if os.path.isdir("/tmp/w"): cv2.imwrite("/tmp/w/arena.jpg", np.vstack([np.hstack(v[:2]), np.hstack(v[2:])]))
main()
