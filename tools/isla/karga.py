"""Maglagay ng mga pickup (8) at truck (9) sa tapos nang mapa: ang ilang jeep ay pinapalitan, at may idinadagdag sa likod o harap ng mga nakaparada na.
Takbo (isang beses lang, pagkatapos ng lote.py): python3 tools/isla/karga.py"""
import json, math, zlib, os, numpy as np
M = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/maps/"); J = json.load(open(M + "isla.json")); C = [c for c in J["cars"] if c[0] < 8]; PF = J["prefabs"]
assert len(C) == len(J["cars"]), "nailagay na"
dl = np.frombuffer(zlib.decompress(open(M + "isla_h.z", "rb").read()), "<u2"); N = int(len(dl) ** .5); h = (np.cumsum(dl.reshape(N, N).astype(np.uint64), 1) & 65535).astype(np.float32) / 100 - 60; K = 2048 / (N - 1)
H = lambda x, z: float(h[int(round((z + 1024) / K)), int(round((x + 1024) / K))])
rec = np.frombuffer(zlib.decompress(open(M + "isla_t.z", "rb").read()), np.uint8).reshape(-1, 8); u = lambda i: (rec[:, i].astype(np.float32) + rec[:, i + 1] * 256.) / 65535 * 2048 - 1024; tx, tz = u(1), u(3)
turn = lambda x, z, r: [(x, z), (z, -x), (-x, -z), (-z, x)][r & 3]; box = []
for o in J["objects"]:
    for b in PF[o[0]]["boxes"]:
        if b[4] < .35: continue
        p, q = turn(b[0], b[2], o[4]), turn(b[3], b[5], o[4]); box.append((min(p[0], q[0]) + o[1], min(p[1], q[1]) + o[3], max(p[0], q[0]) + o[1], max(p[1], q[1]) + o[3]))
box = np.array(box)
def libre(x, z, yaw, me=None):
    f = (-math.sin(yaw), -math.cos(yaw)); pts = [(x + f[0] * d, z + f[1] * d) for d in (-2.2, -1.1, 0, 1.1, 2.2)]; y = [H(*p) for p in pts]
    if min(y) < .8 or max(y) - min(y) > .45: return False
    for a, b in pts:
        dx = np.maximum(np.maximum(box[:, 0] - a, a - box[:, 2]), 0); dz = np.maximum(np.maximum(box[:, 1] - b, b - box[:, 3]), 0)
        if (np.hypot(dx, dz) < 1.35).any() or (np.hypot(tx - a, tz - b) < 1.9).any(): return False
    return all(c is me or math.hypot(c[1] - x, c[2] - z) > 5.9 for c in C)
rng = np.random.default_rng(143); jeep = [c for c in C if c[0] == 0]; rng.shuffle(jeep); gawa = []; n = {8: 5, 9: 4}
idx = {id(c): c for c in C}; used = []
for c in sorted(C, key=lambda c: math.hypot(c[1], c[2] - 100)):
    if c[0] != 0 or not any(n.values()): continue
    if used and min(math.hypot(c[1] - a[1], c[2] - a[2]) for a in used) < 130 or not libre(c[1], c[2], c[3], c): continue
    k = max(n, key=n.get); n[k] -= 1; c[0] = k; used.append(c)
print("pinalitan", len(used)); dagdag = {8: 4, 9: 3}
for c in rng.permutation(len(C)):
    if not any(dagdag.values()): break
    c = C[c]
    if c[0] > 4 or min(math.hypot(c[1] - a[1], c[2] - a[2]) for a in used) < 90: continue
    for s in (6.8, -6.8, 8.5, -8.5):
        x, z = c[1] - math.sin(c[3]) * s, c[2] - math.cos(c[3]) * s
        if libre(x, z, c[3]): k = max(dagdag, key=dagdag.get); dagdag[k] -= 1; q = [k, round(x, 2), round(z, 2), c[3]]; C.append(q); used.append(q); break
J["cars"] = C; json.dump(J, open(M + "isla.json", "w"), separators=(",", ":"), ensure_ascii=False); print("kulang", n, dagdag, "lahat", len(C), [q for q in C if q[0] > 7])
