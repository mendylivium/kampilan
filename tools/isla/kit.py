"""Pambuo ng mga gusali: bawat kahon ay sabay na hitsura at bangga. Axes ng laro: x kanan, y taas, z papunta sa harap (timog)."""
import sys, os, math, json, random; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "blender"))
from common import *; import numpy as np, cv2
TS = dict(paint=2.6, wallin=2.6, hollow=1.6, bamboo=1.5, roof=2.4, yero=2.0, tiles=1.8, baldosa=1.8, planks=1.6, pawid=1.7, concrete=3., wood=1.0, metal=1.5, steel=1.5, sheet=2., floor=3.2, rail=1.5, brick=1.05, burlap=.5, bark=1.)
B2 = lambda x, y, z: Vector((x, -z, y))
class Kit:
    def __init__(s, name): s.name, s.q, s.low, s.box_, s.loot_, s.lamps, s.objs, s.r = name, [], [], [], [], [], [], random.Random(name)
    # ---- hitsura ----
    def quad(s, p, m, c=(1, 1, 1), uv=None, low=False, n=None, ts=None):
        """p = 4 na punto (counter-clockwise kung nakaharap)"""
        P = [Vector(q) for q in p]; nn = (P[1] - P[0]).cross(P[3] - P[0]).normalized()
        if uv is None:
            t = ts or TS.get(m, 2.); a = max(range(3), key=lambda i: abs(nn[i])); uv = [((q.z, q.y), (q.x, q.z), (q.x, q.y))[a] for q in P]; uv = [(u / t, v / t) for u, v in uv]
        s.q.append((P, uv, m, c, low))
    def cube(s, x0, y0, z0, x1, y1, z1, m, c=(1, 1, 1), skip="", low=False, mats=None, ts=None):
        x0, x1, y0, y1, z0, z1 = min(x0, x1), max(x0, x1), min(y0, y1), max(y0, y1), min(z0, z1), max(z0, z1)
        F = {"N": [(x1, y0, z0), (x0, y0, z0), (x0, y1, z0), (x1, y1, z0)], "S": [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)], "W": [(x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0)], "E": [(x1, y0, z1), (x1, y0, z0), (x1, y1, z0), (x1, y1, z1)], "U": [(x0, y1, z1), (x1, y1, z1), (x1, y1, z0), (x0, y1, z0)], "D": [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)]}
        for k, p in F.items():
            if k in skip: continue
            mm, cc = (mats or {}).get(k, (m, c)); s.quad(p, mm, cc, low=low, ts=ts)
    def cyl(s, a, b, r, m, c=(1, 1, 1), seg=8, r2=None, low=False):
        a, b = Vector(a), Vector(b); d = (b - a).normalized(); u = d.orthogonal().normalized(); w = d.cross(u); r2 = r if r2 is None else r2; L = (b - a).length; t = TS.get(m, 2.)
        for i in range(seg): q0, q1 = i / seg * math.tau, (i + 1) / seg * math.tau; e = lambda q, rr: (u * math.cos(q) + w * math.sin(q)) * rr; s.quad([a + e(q0, r), a + e(q1, r), b + e(q1, r2), b + e(q0, r2)], m, c, [(q0 * r / t, 0), (q1 * r / t, 0), (q1 * r / t, L / t), (q0 * r / t, L / t)], low)
        for p, rr, f in ((a, r, -1), (b, r2, 1)):
            for i in range(0, seg - 2, 2): e = lambda k: p + (u * math.cos(k / seg * math.tau) + w * math.sin(k / seg * math.tau)) * rr; q = [e(0), e(i + 1), e(i + 2), e(min(i + 3, seg))]; s.quad(q if f > 0 else q[::-1], m, c, low=low)
    def sign(s, i, j, w, c, width, height, face="S", lift=.03):
        """Karatula mula sa signs.png"""
        x, y, z = c; a, b = width / 2, height / 2; u0, u1, v0, v1 = i * .25 + .003, (i + w) * .25 - .003, 1 - (j + 1) / 8 + .004, 1 - j / 8 - .004
        q = {"S": [(x - a, y - b, z + lift), (x + a, y - b, z + lift), (x + a, y + b, z + lift), (x - a, y + b, z + lift)], "N": [(x + a, y - b, z - lift), (x - a, y - b, z - lift), (x - a, y + b, z - lift), (x + a, y + b, z - lift)], "E": [(x + lift, y - b, z + a), (x + lift, y - b, z - a), (x + lift, y + b, z - a), (x + lift, y + b, z + a)], "W": [(x - lift, y - b, z - a), (x - lift, y - b, z + a), (x - lift, y + b, z + a), (x - lift, y + b, z - a)]}[face]; s.quad(q, "signs", uv=[(u0, v0), (u1, v0), (u1, v1), (u0, v1)], low=True)
    # ---- bangga ----
    def hit(s, x0, y0, z0, x1, y1, z1, k="c", through=False): s.box_.append((round(min(x0, x1), 3), round(min(y0, y1), 3), round(min(z0, z1), 3), round(max(x0, x1), 3), round(max(y0, y1), 3), round(max(z0, z1), 3), k, through))
    def solid(s, x0, y0, z0, x1, y1, z1, m, c=(1, 1, 1), k=None, **kw):
        s.cube(x0, y0, z0, x1, y1, z1, m, c, **kw); s.hit(x0, y0, z0, x1, y1, z1, k or {"metal": "m", "steel": "m", "sheet": "m", "roof": "m", "yero": "m", "rail": "m", "wood": "w", "planks": "w", "bamboo": "w", "pawid": "w"}.get(m, "c"))
    def loot(s, *p):
        for x, y, z in p: s.loot_.append((round(x, 2), round(y + .02, 2), round(z, 2)))
    def lamp(s, x, y, z, k=1.): s.lamps.append((x, y, z, k)); s.cyl((x, y, z), (x, y + .12, z), .05, "lampglow", seg=6); s.cyl((x, y + .1, z), (x, y + .22, z), .07, "dark", seg=6)
    # ---- mga piyesa ----
    def wall(s, ax, a0, a1, at, y0, y1, t=.15, holes=(), out=1, mo="paint", co=(1, 1, 1), mi="wallin", ci=(1, 1, 1), k=None, low=True):
        """Pader sa kahabaan ng ax ('x' o 'z') na may mga butas (u0, u1, v0, v1). out = panig ng labas (+1/-1), 0 = loob ang dalawa"""
        s.butas = getattr(s, "butas", []) + [(ax, at, *h) for h in holes if h[3] - h[2] > 1.9]
        us = sorted({a0, a1, *[h[0] for h in holes], *[h[1] for h in holes]}); h0, h1 = at - t / 2, at + t / 2; A = (mo if out > 0 else mi, co if out > 0 else ci); B_ = (mo if out < 0 else mi, co if out < 0 else ci)
        def bx(u0, u1, v0, v1):
            if u1 - u0 < 1e-3 or v1 - v0 < 1e-3: return
            if ax == "x": s.solid(u0, v0, h0, u1, v1, h1, mi, ci, k=k, low=low, mats={"S": A, "N": B_, "U": A if out > 0 else B_, "D": A if out > 0 else B_, "E": A if out > 0 else B_, "W": A if out > 0 else B_})
            else: s.solid(h0, v0, u0, h1, v1, u1, mi, ci, k=k, low=low, mats={"E": A, "W": B_, "U": A if out > 0 else B_, "D": A if out > 0 else B_, "N": A if out > 0 else B_, "S": A if out > 0 else B_})
        run = None
        for u0, u1 in zip(us, us[1:]):
            H = sorted([(h[2], h[3]) for h in holes if h[0] <= u0 + 1e-4 and h[1] >= u1 - 1e-4])
            if not H:
                run = (run[0], u1) if run else (u0, u1); continue
            if run: bx(*run, y0, y1); run = None
            v = y0
            for a, b in H: bx(u0, u1, v, a); v = max(v, b)
            bx(u0, u1, v, y1)
        if run: bx(*run, y0, y1)
    def window(s, ax, at, u0, u1, v0, v1, kind="jal", out=1, fr=(.86, .84, .78)):
        """Hamba, pasimano, at jalousie / rehas / salamin / bukas"""
        t, w = .11, .05; P = lambda u, v, h: (u, v, at + h) if ax == "x" else (at + h, v, u)
        def b(u0, v0, h0, u1, v1, h1, m, c=(1, 1, 1)): p, q = P(u0, v0, h0), P(u1, v1, h1); s.cube(*p, *q, m, c)
        for a, q in ((u0, u0 + w), (u1 - w, u1)): b(a, v0, -t, q, v1, t, "wood", fr)
        b(u0, v1 - w, -t, u1, v1, t, "wood", fr); b(u0 - .06, v0 - .05, -t - .04, u1 + .06, v0 + .02, t + .06, "concrete", (.9, .9, .88)); um = (u0 + u1) / 2
        if kind in ("jal", "grill"):   # nakabukas palabas: malulusutan
            L = (u1 - u0) / 2 - w if kind == "jal" else u1 - u0 - 2 * w; T_ = t * out
            for a, d in ((u0 + w, -1), (u1 - w, 1)) if kind == "jal" else ((u0 + w, -1),):
                ang = math.radians(112 + s.r.random() * 38); du, dh = -d * math.cos(ang), out * math.sin(ang)   # mula sa bisagra palabas
                E = lambda r, v, o=0.: P(a + du * r - dh * o * out, v, T_ + dh * r + du * o * out)
                if kind == "jal":
                    for r in (0, L - .03): s.cyl(E(r + .015, v0 + .03), E(r + .015, v1 - w), .018, "wood", fr, 4)
                    n = int((v1 - v0 - w) / .11)
                    for i in range(n):
                        if s.r.random() < .16: continue
                        y = v0 + .04 + i * .11; q = [E(.03, y, .035), E(L - .03, y, .035), E(L - .03, y + .085, -.03), E(.03, y + .085, -.03)]; s.quad(q, "pane"); s.quad(q[::-1], "pane")
                else:
                    for i in range(int(L / .13) + 1): r = min(L, i * .13); s.cyl(E(r, v0 + .04), E(r, v1 - w), .008, "dark", seg=4)
                    for v in (v0 + .05, v0 + (v1 - v0) * .33, v0 + (v1 - v0) * .67, v1 - w): s.cyl(E(0, v), E(L, v), .009, "dark", seg=4)
        elif kind == "shut":   # bukas na dahon ng bintana
            for a, d in ((u0, -1), (u1, 1)): b(a, v0, out * .10, a + d * (u1 - u0) * .46, v1, out * .13, "wood", (.62, .74, .60))
    def door(s, ax, at, u0, u1, y, h=2.1, out=1, leaf=True, c=(.55, .40, .28), hinge=0, m="wood"):
        t, w = .10, .06; P = lambda u, v, hh: (u, v, at + hh) if ax == "x" else (at + hh, v, u)
        def b(u0, v0, h0, u1, v1, h1, m, c=(1, 1, 1)): p, q = P(u0, v0, h0), P(u1, v1, h1); s.cube(*p, *q, m, c)
        for a, q in ((u0, u0 + w), (u1 - w, u1)): b(a, y, -t, q, y + h, t, "wood", (.8, .78, .72))
        b(u0, y + h - w, -t, u1, y + h, t, "wood", (.8, .78, .72))
        if leaf:   # nakabukas papasok
            a = u0 + w if hinge == 0 else u1 - w; L = (u1 - u0) - 2 * w; b(a - .02, y + .02, -out * .10, a + .02, y + h - w - .02, -out * (.10 + L), m, c); 
    def gable(s, x0, x1, z0, z1, y, h, over=.45, m="roof", c=(1, 1, 1), along="x", under="planks", wallm=None, wc=(1, 1, 1), beams=True, steps=5):
        """Bubong na dalawang panig; along = direksyon ng palupo"""
        T = (lambda a, y, b: (a, y, b)) if along == "x" else (lambda a, y, b: (b, y, a)); (a0, a1, b0, b1) = (x0, x1, z0, z1) if along == "x" else (z0, z1, x0, x1); bm_ = (b0 + b1) / 2; hw = (b1 - b0) / 2; sl = h / hw; A0, A1 = a0 - over, a1 + over; t = .05
        for sg in (1, -1):
            e = bm_ + sg * (hw + over); ye = y - sl * over; L = math.hypot(hw + over, h + sl * over); tt = TS.get(m, 2.); q = [T(A0, ye, e), T(A1, ye, e), T(A1, y + h, bm_), T(A0, y + h, bm_)]; up = [Vector(p) + Vector((0, t, 0)) for p in q]; uv = [(A0 / tt, 0), (A1 / tt, 0), (A1 / tt, L / tt), (A0 / tt, L / tt)]
            fl = (sg > 0) == (along == "x"); o = (lambda l: l) if fl else (lambda l: l[::-1]); s.quad(o(up), m, c, o(uv), True); s.quad(o(q)[::-1], under, (.8, .8, .8), o(uv)[::-1]); s.quad(o([q[0], q[1], up[1], up[0]]), m, c, low=True); fb = [T(A0, ye - .16, e), T(A1, ye - .16, e), T(A1, ye + t, e), T(A0, ye + t, e)]; s.quad(o(fb), "wood", (.8, .78, .7)); s.quad(o(fb)[::-1], "wood", (.7, .68, .6))
            for A, d in ((A0, -1), (A1, 1)): g = [T(A, ye - .05, e), T(A, ye + t, e), T(A, y + h + t, bm_), T(A, y + h - .12, bm_)]; s.quad(g, "wood", (.8, .78, .7)); s.quad(g[::-1], "wood", (.8, .78, .7))
            for i in range(steps):   # hagdang bangga
                f0, f1 = i / steps, (i + 1) / steps; b_ = [bm_ + sg * (hw + over) * (1 - f) for f in (f0, f1)]; yy = ye + (y + h - ye) * (f0 + f1) / 2; p, r = T(A0, yy - .10, b_[0]), T(A1, yy + .06, b_[1]); s.hit(*p, *r, "m" if m in ("roof", "yero") else "w")
        s.cyl(T(A0, y + h + .05, bm_), T(A1, y + h + .05, bm_), .09, m, c, 6, low=True)
        if wallm:
            for A, d in ((a0, -1), (a1, 1)):
                g = [T(A, y, bm_ - hw), T(A, y, bm_ + hw), T(A, y + h, bm_), T(A, y + h, bm_)]; g = g if (d < 0) == (along == "x") else g[::-1]; s.quad(g, wallm, wc, low=True); s.quad([tuple(Vector(q) + Vector(T(-d * .03, 0, 0))) for q in g[::-1]], "wallin" if wallm == "paint" else wallm)
        if beams:
            n = max(2, int((a1 - a0) / 2.2)); 
            for i in range(n + 1): A = a0 + .1 + (a1 - a0 - .2) * i / n; p, q = T(A - .04, y - .02, b0), T(A + .04, y + .10, b1); s.cube(*p, *q, "wood", (.75, .62, .5)); s.cyl(T(A, y, bm_), T(A, y + h, bm_), .04, "wood", (.75, .62, .5), 4)
    def stairs(s, x0, z0, dx, dz, w, n, rise, run, y=0., m="concrete", solid=True):
        """Hagdan: simula (x0, z0) = gitna ng paanan, direksyon (dx, dz)"""
        for i in range(n):
            a, b = i * run, (i + 1) * run; px, pz = -dz * w / 2, dx * w / 2; c0 = (x0 + dx * a + px, z0 + dz * a + pz); c1 = (x0 + dx * b - px, z0 + dz * b - pz); yb = y if solid else y + rise * (i + 1) - (rise + .12 if m == "concrete" else .10); s.solid(c0[0], yb if not solid else max(y, y + rise * (i - 1)), c0[1], c1[0], y + rise * (i + 1), c1[1], m, low=False)
    def takbo(s, x0, x1, z0, d, y, n, rise, run, th=.16, puno=False, m="concrete"):
        """Isang takbo ng hagdang konkreto sa kahabaan ng z (d = +1/-1): pantay na pahilig ang ilalim. puno = sarado hanggang sahig"""
        z = lambda i: z0 + d * i * run; h = lambda i: y + i * rise; b = lambda i: y if puno else h(i) - th
        for i in range(n):
            u, v = z(i), z(i + 1); lo, hi = min(u, v), max(u, v); t = h(i + 1)
            s.quad([(x0, t, hi), (x1, t, hi), (x1, t, lo), (x0, t, lo)], m, (1, 1, 1))
            f = [(x0, h(i), u), (x1, h(i), u), (x1, t, u), (x0, t, u)]; s.quad(f if d < 0 else [f[1], f[0], f[3], f[2]], m, (.93, .93, .93))
            e = lambda x: [(x, b(i), u), (x, b(i + 1), v), (x, t, v), (x, t, u)]; g = lambda q: [q[1], q[0], q[3], q[2]]
            s.quad(e(x0) if d > 0 else g(e(x0)), m, (1, 1, 1)); s.quad(g(e(x1)) if d > 0 else e(x1), m, (1, 1, 1))
            s.hit(x0, y if puno else h(i) - th, lo, x1, t, hi, "c")
        if not puno: q = sorted([(z(0), b(0)), (z(n), b(n))]); s.quad([(x0, q[0][1], q[0][0]), (x1, q[0][1], q[0][0]), (x1, q[1][1], q[1][0]), (x0, q[1][1], q[1][0])], "wallin", (.92, .92, .9))
    def gabay(s, x, z0, d, y, n, rise, run, h=.92, m="metal", c=(.5, .5, .5)):
        """Railing na sumusunod sa hilig ng takbo: isang baras bawat baitang, poste sa magkabilang dulo"""
        L = lambda i, u: (x, y + i * rise + u, z0 + d * i * run)
        s.cyl(L(0, h), L(n, h), .026, m, c, 6); s.cyl(L(0, h * .52), L(n, h * .52), .012, m, c, 4)
        for i in range(n + 1): s.cyl(L(i, -.10), L(i, h), .028 if i in (0, n) else .011, m, c, 5 if i in (0, n) else 4)
        for i in range(n): a, b = z0 + d * i * run, z0 + d * (i + 1) * run; s.hit(x - .03, y + i * rise, min(a, b), x + .03, y + (i + .5) * rise + h, max(a, b), "m", True)
    def rail_(s, p, q, y, h=.95, m="metal", c=(.5, .5, .5), step=.14):
        p, q = Vector((p[0], y, p[1])), Vector((q[0], y, q[1])); n = max(1, int((q - p).length / step)); U = Vector((0, h, 0)); s.cyl(p + U, q + U, .025, m, c, 5)
        for i in range(n + 1): a = p.lerp(q, i / n); s.cyl(a, a + U, .010 if i % 6 else .022, m, c, 4)
        a, b = p, q; s.hit(min(a.x, b.x) - .04, y, min(a.z, b.z) - .04, max(a.x, b.x) + .04, y + h, max(a.z, b.z) + .04, "m", True)
    def prop(s, model, x, y, z, rot=0., scale=1., tris=900, pick=None, size=None, solid=None, name=None, planar=False):
        """Na-scan na gamit ng Poly Haven"""
        import props as PR; me = PR.lib(model, pick, tris, name=name, planar=planar); d = PR.size(me)
        if size: scale = tuple(size[i] / d[i] for i in (0, 2, 1)) if hasattr(size, "__len__") else size / max(d)
        g_ = [d[i] * (scale[i] if hasattr(scale, "__len__") else scale) for i in range(3)]; assert max(g_) < 3.4, f"masyadong malaki: {model} {g_}"; o = PR.put(me, (x, -z, y), rot, scale); s.objs.append(o); c = [v.co for v in o.data.vertices]; a = [min(q[i] for q in c) for i in range(3)]; b = [max(q[i] for q in c) for i in range(3)]
        if solid: s.hit(a[0], a[2], -b[1], b[0], b[2], -a[1], solid)
        return (a[0], a[2], -b[1], b[0], b[2], -a[1])
    # ---- tapos ----
    def meshes(s, quads, name):
        by = {}
        for q in quads: by.setdefault(q[2], []).append(q)
        out = []
        for m, Q in by.items():
            v, f, uv, c = [], [], [], []
            for P, u, _, col, _l in Q: k = len(v); v += [(p.x, -p.z, p.y) for p in P]; f.append((k, k + 1, k + 2, k + 3)); uv += [x for q in u for x in q]; c += [x for _ in range(4) for x in (*col, 1)]
            me = bpy.data.meshes.new(name); me.from_pydata(v, [], f); l = me.uv_layers.new(name="UVMap"); l.data.foreach_set("uv", uv); me.materials.append(mat(m)); ca = me.color_attributes.new("Color", "FLOAT_COLOR", "POINT"); ca.data.foreach_set("color", c); o = bpy.data.objects.new(f"{name}_{m}", me); bpy.context.scene.collection.objects.link(o); out.append(o)
        return out
def pack(quads, props, res):
    """Siguradong walang nagpapatong: shelf packing ng bawat mukha sa pantay na laki ng texel"""
    R = []
    for o in quads:
        me = o.data; me.uv_layers.new(name="LM")
        for p in me.polygons:
            P = [me.vertices[i].co for i in p.vertices]; u = (P[1] - P[0]); u = u.normalized() if u.length > 1e-6 else (P[2] - P[1]).normalized(); n = p.normal; v = n.cross(u).normalized(); A = [(q.dot(u), q.dot(v)) for q in P]; x0, y0 = min(a[0] for a in A), min(a[1] for a in A); A = [(a - x0, b - y0) for a, b in A]; w, h = max(a[0] for a in A), max(a[1] for a in A)
            if h > w: A = [(b, a) for a, b in A]; w, h = h, w
            R.append([w, h, me, p.loop_start, A])
    lo, hi, best = .5, 400., None
    for _ in range(18):
        d = math.sqrt(lo * hi); S = sorted(range(len(R)), key=lambda i: -R[i][1]); x, y, sh, ok, at = 1, 1, 0, True, {}
        for i in S + [("p", j) for j in range(len(props))]:
            w, h = (4, 4) if isinstance(i, tuple) else (max(1, math.ceil(R[i][0] * d)) + 2, max(1, math.ceil(R[i][1] * d)) + 2)
            if x + w > res - 1: x, y, sh = 1, y + sh, 0
            if y + h > res - 1 or w > res - 2: ok = False; break
            at[i] = (x, y, w, h); x += w; sh = max(sh, h)
        if ok: lo, best = d, (d, at)
        else: hi = d
    d, at = best; print("  texel bawat metro", round(d, 1))
    for i, (w, h, me, ls, A) in enumerate(R):
        x, y, pw, ph = at[i]; sx, sy = (pw - 2) / max(w, 1e-6), (ph - 2) / max(h, 1e-6)
        for j, (a, b) in enumerate(A): me.uv_layers["LM"].data[ls + j].uv = ((x + 1 + a * sx) / res, (y + 1 + b * sy) / res)
    for j, o in enumerate(props):   # maliit na bola sa ibabaw ng gamit ang susukat ng liwanag nito
        x, y, _, _ = at[("p", j)]; c = ((x + 2) / res, (y + 2) / res); me = o.data; l = me.uv_layers.new(name="LM"); l.data.foreach_set("uv", c * len(l.data)); V_ = [v.co for v in me.vertices]; lo_, hi_ = [min(v[i] for v in V_) for i in range(3)], [max(v[i] for v in V_) for i in range(3)]
        q = bpy.data.meshes.new("probe"); z = hi_[2] + .06; cx, cy = (lo_[0] + hi_[0]) / 2, (lo_[1] + hi_[1]) / 2; r = .05; q.from_pydata([(cx - r, cy - r, z - r * .7), (cx + r, cy - r, z - r * .7), (cx + r, cy + r, z + r * .7), (cx - r, cy + r, z + r * .7)], [], [(0, 1, 2, 3)]); q.uv_layers.new(name="UVMap"); l = q.uv_layers.new(name="LM"); [setattr(l.data[i], "uv", ((x + a) / res, (y + b) / res)) for i, (a, b) in enumerate(((.5, .5), (3.5, .5), (3.5, 3.5), (.5, 3.5)))]; q.materials.append(mat("_probe")); ca = q.color_attributes.new("Color", "FLOAT_COLOR", "POINT"); ca.data.foreach_set("color", [1.] * 16); e = bpy.data.objects.new("probe", q); bpy.context.scene.collection.objects.link(e); quads.append(e)
def harang(k):
    """Mga bagay na nakaharang sa gitna ng bawat pinto (hitsura, hindi lang bangga)"""
    for ax, at, u0, u1, v0, v1 in getattr(k, "butas", []):
        n = {}
        for P, _, m, _, _ in k.q:
            Q = [((p.x if ax == "x" else p.z), p.y, (p.z if ax == "x" else p.x) - at) for p in P]; lo = [min(q[i] for q in Q) for i in range(3)]; hi = [max(q[i] for q in Q) for i in range(3)]
            if lo[0] < u1 - .28 and hi[0] > u0 + .28 and lo[1] < v0 + 1.7 and hi[1] > v0 + .25 and lo[2] < .35 and hi[2] > -.35: n[m] = n.get(m, 0) + 1
        if n: print("  HARANG", k.name, ax, round(at, 2), "pinto", round(u0, 2), round(u1, 2), "sa taas", round(v0, 2), n)
def patong(k, urong=.004):
    """Mga mukhang magkapatong sa iisang plane at harap: kumukurap ang ganito sa laro. Iniuurong papasok ang mas maliit."""
    import collections
    def pares():
        B = collections.defaultdict(list)
        for n, q in enumerate(k.q):
            P = q[0]
            for ax in range(3):
                v = [p[ax] for p in P]
                if max(v) - min(v) > 1e-4: continue
                o = [i for i in range(3) if i != ax]; N = (P[1] - P[0]).cross(P[3] - P[0])
                if N.length < 1e-9: N = (P[2] - P[1]).cross(P[3] - P[1])
                if N.length < 1e-9: break
                a = [min(p[o[0]] for p in P), min(p[o[1]] for p in P), max(p[o[0]] for p in P), max(p[o[1]] for p in P)]
                B[(ax, round(v[0] * 500), N[ax] > 0)].append((a, n, (a[2] - a[0]) * (a[3] - a[1]))); break
        for (ax, _, pos), L in B.items():
            L.sort(key=lambda x: (-x[2], x[1])); lv = {}
            for i, (a, n, _) in enumerate(L):
                hit = [m for b, m, _ in L[:i] if min(a[2], b[2]) - max(a[0], b[0]) > .003 and min(a[3], b[3]) - max(a[1], b[1]) > .003]
                used = {lv[m] for m in hit}; lv[n] = next(z for z in range(99) if z not in used)
                if lv[n]: yield n, ax, -1 if pos else 1, lv[n]
    una = None
    for _ in range(6):
        L = list(pares()); una = len(L) if una is None else una
        if not L: break
        for n, ax, s, z in L:
            q = k.q[n]; P = [p.copy() for p in q[0]]
            for p in P: p[ax] += s * urong * z
            k.q[n] = (P, *q[1:])
    print("PATONG", k.name, una, "->", len(L), flush=True)
def finish(k, res=512, spp=48):
    """Pagsamahin, gawan ng lightmap UV, ihurno ang liwanag ng langit, i-export (lod0 at lod1)."""
    obs = k.meshes(k.q, "a"); low = k.meshes([q for q in k.q if q[4]], "b"); [setattr(o, "hide_render", True) for o in low]   # kung kita ang lod1 habang nagbe-bake, maitim ang mga pader
    for o in k.objs:
        if not o.data.color_attributes: ca = o.data.color_attributes.new("Color", "FLOAT_COLOR", "POINT"); ca.data.foreach_set("color", [1.] * (4 * len(o.data.vertices)))
        else: pass
    # UV ng lightmap: isang parihaba bawat patag na mukha, at isang selda lang bawat na-scan na gamit
    probes = pack(obs, k.objs, res); hi = join(obs + k.objs, "lod0"); me = hi.data; me.color_attributes.active_color = me.color_attributes["Color"]; me.color_attributes.render_color_index = me.color_attributes.active_color_index; me.uv_layers.active = me.uv_layers["LM"]
    S = bpy.context.scene; S.render.engine = "CYCLES"; S.cycles.device = "CPU"; S.cycles.samples = spp; S.cycles.use_adaptive_sampling = False; W = bpy.data.worlds.get("w") or bpy.data.worlds.new("w"); S.world = W; W.use_nodes = True; W.node_tree.nodes["Background"].inputs[0].default_value = (1, 1, 1, 1); W.node_tree.nodes["Background"].inputs[1].default_value = 1.
    ext = []
    for x, y, z, p in k.lamps: l = bpy.data.lights.new("l", "POINT"); l.energy = 13. * p; l.shadow_soft_size = .25; o = bpy.data.objects.new("l", l); o.location = (x, -z, y - .12); S.collection.objects.link(o); ext.append(o)
    bpy.ops.mesh.primitive_plane_add(size=80, location=(0, 0, -.01)); g = bpy.context.active_object; g.data.materials.append(mat("_lupa")); m = mat("_lupa"); m.use_nodes = True; m.node_tree.nodes["Principled BSDF"].inputs[0].default_value = (.16, .17, .11, 1); ext.append(g)
    img = bpy.data.images.new("lm", res, res, float_buffer=True); keep = {}
    for sl in me.materials:   # payak na materyal habang nagluluto
        a = dict(paint=.55, pinta=.62, panel=.6, baldosa=.5, wallin=.55, pane=.1, dark=.05, pawid=.2, bamboo=.25, planks=.2, wood=.2, yero=.25).get(sl.name, .32); sl.use_nodes = True; nt = sl.node_tree; b = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if b is None: nt.nodes.clear(); ot = nt.nodes.new("ShaderNodeOutputMaterial"); b = nt.nodes.new("ShaderNodeBsdfPrincipled"); nt.links.new(b.outputs[0], ot.inputs[0])
        [nt.links.remove(x) for x in list(b.inputs["Base Color"].links)]; b.inputs["Base Color"].default_value = (a, a, a, 1); b.inputs["Metallic"].default_value = 0; t = nt.nodes.new("ShaderNodeTexImage"); t.image = img; nt.nodes.active = t; keep[sl.name] = 1
        if sl.name == "glass": b.inputs["Alpha"].default_value = .12   # dapat tumagos ang liwanag
    bpy.ops.object.select_all(action="DESELECT"); hi.select_set(True); bpy.context.view_layer.objects.active = hi; S.render.bake.use_pass_direct = S.render.bake.use_pass_indirect = True; S.render.bake.use_pass_color = False; S.render.bake.margin = 2; S.render.bake.margin_type = "EXTEND"; S.render.bake.use_selected_to_active = False; bpy.ops.object.bake(type="DIFFUSE"); a = np.empty(res * res * 4, np.float32); img.pixels.foreach_get(a); a = a.reshape(res, res, 4)[::-1, :, :3]
    # tanggalin ang butil nang hindi tumatawid sa gilid ng isla
    q = np.clip(a.mean(-1), 0, 4); q = cv2.bilateralFilter(cv2.medianBlur(q.astype(np.float32), 3), 5, .10, 1.4); lum = np.sqrt(np.clip(q / 1.6, 0, 1)); cv2.imwrite(f"{ROOT}/assets/maps/lm_{k.name}.png", (lum * 255 + .5).astype(np.uint8)); [bpy.data.objects.remove(o) for o in ext]
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.delete(bm, geom=[f for f in bm.faces if me.materials[f.material_index].name == "_probe"], context="FACES"); bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS"); bm.to_mesh(me); bm.free(); i = me.materials.find("_probe"); i >= 0 and me.materials.pop(index=i); me.uv_layers.active = me.uv_layers["UVMap"]; [setattr(o, "hide_render", False) for o in low]; lo = join(low, "lod1") if low else None; out = [hi] + ([lo] if lo else []); path = f"{MODELS}/i_{k.name}.glb"; export(path, out); tr = [sum(len(p.vertices) - 2 for p in o.data.polygons) for o in out]
    print("GUSALI", k.name, "tris", tr, "mats", len(me.materials), "bangga", len(k.box_), "loot", len(k.loot_), flush=True); return dict(boxes=k.box_, loot=k.loot_)
