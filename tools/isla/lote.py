"""Ilagay ang mga tindahan at kainan (grocery.py) sa tapos nang mapa, sa tabi ng mga daan. Pinapatag ang lupa at inaalis ang nasasagasaan.
Takbo: python3 tools/isla/lote.py FOLDER (kopya ng isla.json, isla_h.z, isla_t.z, isla_s.png, mapa.png bago ilagay); kailangan ang /tmp/isla/{isla.npz,prefabs.json}"""
import numpy as np, json, math, zlib, cv2, os, sys, collections; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from terrain import N, C, X, Z, S, ROOT, T
SRC = sys.argv[1] + "/"; J = json.load(open(SRC + "isla.json")); PF = json.load(open(T + "prefabs.json")); D = np.load(T + "isla.npz", allow_pickle=True); road = np.minimum(D["r1"] - 3.6, D["r2"] - 2.2); roads = list(D["roads"]); POI = {p[0]: (float(p[1]), float(p[3]), float(p[4]), float(p[5])) for p in D["pois"]}
dl = np.frombuffer(zlib.decompress(open(SRC + "isla_h.z", "rb").read()), "<u2").reshape(N, N); h = (np.cumsum(dl.astype(np.uint64), 1) & 65535).astype(np.float32) / 100 - 60; h0 = h.copy(); OB = J["objects"]; BAGO = ("madali", "betamart", "puregreen", "mangronalds", "beelijins"); PF = {**J["prefabs"], **{k: PF[k] for k in BAGO}}
def H(x, z): u, v = (x + 1024) / C, (z + 1024) / C; i, j = int(u), int(v); u -= i; v -= j; g = lambda a, b: float(h[b, a]); return g(i, j) + (g(i + 1, j) - g(i, j)) * u + (g(i + 1, j + 1) - g(i + 1, j)) * v if u > v else g(i, j) + (g(i, j + 1) - g(i, j)) * v + (g(i + 1, j + 1) - g(i, j + 1)) * u
def turn(x, z, r): return [(x, z), (z, -x), (-x, -z), (-z, x)][r & 3]
def foot(p, low=.05): b = PF[p]["boxes"]; b = [q for q in b if q[4] > low] or b; return min(q[0] for q in b), min(q[2] for q in b), max(q[3] for q in b), max(q[5] for q in b)
F = {p: foot(p) for p in PF}
def rect(p, x, z, r, m=0.): a = F[p]; q = [turn(a[0], a[1], r), turn(a[2], a[3], r)]; return min(q[0][0], q[1][0]) + x - m, min(q[0][1], q[1][1]) + z - m, max(q[0][0], q[1][0]) + x + m, max(q[0][1], q[1][1]) + z + m
hit = lambda a, b: a[0] < b[2] and b[0] < a[2] and a[1] < b[3] and b[1] < a[3]
COST = dict(bahay1=3, bahay2=4, kubo=2.5, tindahan=3, sarisari1=2, sarisari2=2, mesa=.3, kotse=.4, bariles=.2, bariles2=.2, kahon=.2, kahon2=.2, harang=.3, poste=.6, bakod=.3, sako=.4, bangka=.6, heneretor=.5)
RC = [rect(o[0], o[1], o[3], o[4]) for o in OB]; wala = set(); bago = []; J["cars"] = [list(c) for c in J["cars"]]
def lagay(p, x0, z0, abot):
    best = None; f = F[p]; w0, w1, front = f[0], f[2], f[3]
    for k, pts in roads:
        d = np.r_[0, np.cumsum(np.hypot(*np.diff(pts, axis=0).T))]; half = 3.6 if k == 1 else 2.2
        for t in np.arange(3, d[-1] - 3, 1.5):
            x, z = float(np.interp(t, d, pts[:, 0])), float(np.interp(t, d, pts[:, 1])); far = math.hypot(x - x0, z - z0)
            if far > abot: continue
            i = min(max(np.searchsorted(d, t), 1), len(pts) - 1); tx, tz = pts[i] - pts[i - 1]; L = math.hypot(tx, tz) or 1; tx, tz = tx / L, tz / L
            if max(abs(tx), abs(tz)) < .97: continue
            for s in (1, -1):
                for ex in (2.6, 4.2, 6.):   # layo ng harap sa gilid ng daan
                    o = half + ex + front
                    if abs(tx) > abs(tz): r = 2 if s > 0 else 0; hx, hz = x, z + s * o
                    else: r = 3 if s > 0 else 1; hx, hz = x + s * o, z
                    a = rect(p, hx, hz, r, .7); i0, j0, i1, j1 = [int((v + 1024) / C) for v in a]
                    if min(i0, j0) < 4 or max(i1, j1) > N - 5 or road[j0:j1 + 2, i0:i1 + 2].min() < .5: continue
                    g = h[j0:j1 + 2, i0:i1 + 2]
                    if g.min() < 1.6 or g.max() - g.min() > 3.2: continue
                    c = far * .05 + (g.max() - g.min()) * 1.2 + ex * .25
                    for n, b in enumerate(RC):
                        if n in wala or not hit(a, b): continue
                        c += COST.get(OB[n][0], 1e9)
                    if any(hit(rect(q[0], q[1], q[3], q[4], 3.), a) for q in bago) or any(q[0] in (p,) and math.hypot(q[1] - hx, q[3] - hz) < 120 for q in bago): continue
                    if c < 60 and (best is None or c < best[0]): best = (c, hx, hz, r, a)
    if best is None: print("WALANG LOTE", p, x0, z0); return
    c, x, z, r, a = best; out = [n for n, b in enumerate(RC) if n not in wala and hit(a, b)]; wala.update(out); q = rect(p, x, z, r); level(q); bago.append([p, round(x, 2), 0., round(z, 2), r, 0]); print(f"{p:12} {x:7.1f} {z:7.1f} r{r} gastos {c:.1f} inalis {[OB[n][0] for n in out]}")
def level(a, soft=6.):
    i0, j0, i1, j1 = [int((v + 1024) / C) for v in (a[0] - soft - 4, a[1] - soft - 4, a[2] + soft + 6, a[3] + soft + 6)]; sx, sz = X[j0:j1, i0:i1], Z[j0:j1, i0:i1]; d = np.hypot(np.maximum(np.maximum(a[0] - sx, sx - a[2]), 0), np.maximum(np.maximum(a[1] - sz, sz - a[3]), 0)); w = 1 - S((d - 2.2) / soft); w *= np.minimum(1, np.maximum(road[j0:j1, i0:i1], 0) / 2.5); y = float(np.median(h[j0:j1, i0:i1][d < .1])); h[j0:j1, i0:i1] = h[j0:j1, i0:i1] * (1 - w) + max(y, 1.6) * w
x, z = POI["San Pedro"][:2]
for p, dx, dz, m in (("puregreen", 60, 20, 95), ("mangronalds", -20, -60, 95), ("beelijins", 10, 20, 95), ("madali", -60, 20, 95), ("betamart", 102, -54, 45)): lagay(p, x + dx, z + dz, m)
for p, q, m in (("betamart", "Pier", 130), ("madali", "Eskwela", 120), ("mangronalds", "Eskwela", 170), ("beelijins", "Resort", 150), ("betamart", "Resort", 150), ("madali", "Tabing-Dagat", 120), ("betamart", "Tabing-Dagat", 140), ("madali", "Bukid", 160), ("betamart", "Baryo Itaas", 120), ("mangronalds", "Pier", 190), ("beelijins", "Bukid", 200)): lagay(p, *POI[q][:2], m)
# ---- muling bilangin ang mga bagay at kable
new, OB2 = {}, []
for n, o in enumerate(OB):
    if n not in wala: new[n] = len(OB2); OB2.append(o)
first = len(OB2); OB2 += bago; K = [[new[a], new[b], k] for a, b, k in J["kable"] if a in new and b in new]; po = [i for i, o in enumerate(OB2) if o[0].startswith("kuryente")]
for b in range(first, len(OB2)):
    j = min(po, key=lambda i: math.hypot(OB2[i][1] - OB2[b][1], OB2[i][3] - OB2[b][3])); math.hypot(OB2[j][1] - OB2[b][1], OB2[j][3] - OB2[b][3]) < 32 and K.append([j, b, 1])
gx, gz = next((o[1], o[3]) for o in OB2 if o[0] == "gawaan"); J["cars"] = [c for c in J["cars"] if c[0] < 6] + [[6, round(gx + 10., 2), round(gz - 1.9, 2), 2.1], [7, round(gx - 8., 2), round(gz + 6.4, 2), -1.45]]   # backhoe at bulldozer: sa ginagawang kalsada lang
qh = ((h + 60) * 100).round().clip(0, 65535).astype(np.uint16); h = qh.astype(np.float32) / 100 - 60; n = 0
for o in OB2:
    if o[0] in ("tulay", "pantalan"): continue
    y = round(H(o[1], o[3]), 2)
    if abs(y - o[2]) > .015: n += 1; o[2] = y
print("bagong taas ng", n, "bagay"); BR = [rect(q[0], q[1], q[3], q[4], 1.6) for q in bago]; cars = [c for c in J["cars"] if not any(hit((c[1] - 2.2, c[2] - 2.2, c[1] + 2.2, c[2] + 2.2), b) for b in BR)]; print("sasakyan", len(J["cars"]), "->", len(cars))
rec = np.frombuffer(zlib.decompress(open(SRC + "isla_t.z", "rb").read()), np.uint8).reshape(-1, 8); u = lambda i: (rec[:, i].astype(np.float32) + rec[:, i + 1] * 256.) / 65535 * 2048 - 1024; tx, tz = u(1), u(3); keep = np.ones(len(rec), bool)
for b in BR: keep &= ~((tx > b[0] - 1.5) & (tx < b[2] + 1.5) & (tz > b[1] - 1.5) & (tz < b[3] + 1.5))
print("halaman", len(rec), "->", keep.sum()); M = ROOT + "/assets/maps/"; open(M + "isla_t.z", "wb").write(zlib.compress(rec[keep].tobytes(), 9)); dl = qh.copy(); dl[:, 1:] = qh[:, 1:] - qh[:, :-1]; open(M + "isla_h.z", "wb").write(zlib.compress(dl.astype("<u2").tobytes(), 9))
used = {o[0] for o in OB2}; J.update(objects=OB2, kable=K, cars=cars, prefabs={k: v for k, v in PF.items() if k in used}); json.dump(J, open(M + "isla.json", "w"), separators=(",", ":"), ensure_ascii=False); print("loot", sum(len(PF[o[0]]["loot"]) for o in OB2))
# lupa sa ilalim, at mapa ng HUD
sp = cv2.imread(SRC + "isla_s.png", -1); im = cv2.imread(SRC + "mapa.png"); old = cv2.imread(SRC + "mapa.png"); px = lambda v: int(v) + 1024; occ = np.zeros((2048, 2048), np.uint8); KUL = dict(madali=(170, 60, 200), betamart=(60, 60, 220), puregreen=(80, 170, 60), mangronalds=(50, 190, 240), beelijins=(90, 90, 245))
for n in wala:   # burahin sa mapa ang inalis
    a = RC[n]; x0, y0, x1, y1 = px(a[0]) - 2, px(a[1]) - 2, px(a[2]) + 5, px(a[3]) + 5; m = np.zeros(im.shape[:2], np.uint8); m[y0:y1, x0:x1] = 255; im[y0 - 12:y1 + 12, x0 - 12:x1 + 12] = cv2.inpaint(im[y0 - 12:y1 + 12, x0 - 12:x1 + 12], m[y0 - 12:y1 + 12, x0 - 12:x1 + 12], 3, cv2.INPAINT_TELEA)
for q in bago: a = rect(q[0], q[1], q[3], q[4]); p0, p1 = (px(a[0]), px(a[1])), (px(a[2]), px(a[3])); cv2.rectangle(im, (p0[0] + 2, p0[1] + 2), (p1[0] + 2, p1[1] + 2), (30, 40, 34), -1); cv2.rectangle(im, p0, p1, KUL[q[0]], -1); cv2.rectangle(occ, p0, p1, 1, -1)
cv2.imwrite(ROOT + "/assets/textures/mapa.png", im); o2 = cv2.resize(cv2.GaussianBlur(cv2.dilate(occ, np.ones((5, 5))) * 255., (0, 0), 1.5), (N, N), interpolation=cv2.INTER_AREA); sp[..., 0] = np.maximum(sp[..., 0], (o2 * .9).astype(np.uint8)); cv2.imwrite(ROOT + "/assets/terrain/isla_s.png", sp)
x, z = POI["San Pedro"][:2]; c = (slice(px(z) - 130, px(z) + 130), slice(px(x) - 150, px(x) + 150)); cv2.imwrite("/tmp/w/mapa.jpg", cv2.resize(np.hstack([old[c], im[c]]), None, fx=2.6, fy=2.6, interpolation=cv2.INTER_NEAREST))
