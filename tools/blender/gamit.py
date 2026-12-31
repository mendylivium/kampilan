"""Eroplano, parachute, vest, helmet, at mga gamit na napupulot. Axes ng laro: x kanan, y taas, harap = -z."""
import sys, os, math; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *; import numpy as np
G2B = lambda p: (p[0], -p[2], p[1])
class Obj:
    def __init__(s): s.v, s.f, s.uv, s.c, s.m, s.sm = [], [], [], [], [], []
    def grid(s, P, m, c=(1, 1, 1), t=1., smooth=True, close=False, flip=False, col=None):
        """P[i][j] = mga punto; col(i, j) = kulay"""
        P = np.asarray(P, float); n, k = P.shape[:2]; b = len(s.v); s.v += [tuple(q) for r in P for q in r]
        du = np.linalg.norm(np.diff(P, axis=1), axis=2).cumsum(1); du = np.c_[np.zeros(n), du]; dv = np.linalg.norm(np.diff(P, axis=0), axis=2).mean(1).cumsum(); dv = np.r_[0, dv]
        uv = [(du[i, j] / t, dv[i] / t) for i in range(n) for j in range(k)]; cc = [(*(col(i, j) if col else c), 1) for i in range(n) for j in range(k)]; s.c += cc
        for i in range(n - 1):
            for j in range(k if close else k - 1):
                a, d = i * k + j, i * k + (j + 1) % k; q = (a, d, d + k, a + k); q = q[::-1] if flip else q; s.f.append(tuple(b + x for x in q)); s.m.append(m); s.sm.append(smooth)
                U = [uv[x] if x % k or not close or x in (a, a + k) else (uv[x - (0)][0], uv[x][1]) for x in q]
                if close and j == k - 1: L = float(np.linalg.norm(P[i, 0] - P[i, -1])); U = [((du[i, -1] + L) / t, uv[x][1]) if x in (d, d + k) else uv[x] for x in q]
                s.uv.append(U)
    def tube(s, a, b, r, m, c=(1, 1, 1), seg=8, r2=None, caps=True, smooth=True, t=1.):
        a, b = Vector(a), Vector(b); d = (b - a).normalized(); u = d.orthogonal().normalized(); w = d.cross(u); r2 = r if r2 is None else r2; ring = lambda p, q: [tuple(p + (u * math.cos(i / seg * math.tau) + w * math.sin(i / seg * math.tau)) * q) for i in range(seg)]
        s.grid([ring(a, r), ring(b, r2)], m, c, t, smooth, True)
        if caps: s.grid([ring(a, 1e-4), ring(a, r)], m, c, t, False, True); s.grid([ring(b, r2), ring(b, 1e-4)], m, c, t, False, True)
    def box(s, x0, y0, z0, x1, y1, z1, m, c=(1, 1, 1), t=1., bev=.004):
        """Kahon na may bilog na gilid"""
        o = (Vector((x0 + x1, y0 + y1, z0 + z1)) / 2); h = [abs(x1 - x0) / 2, abs(y1 - y0) / 2, abs(z1 - z0) / 2]; bev = min(bev, min(h) * .6)
        bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1.); [setattr(v, "co", Vector((v.co.x * 2 * h[0], v.co.y * 2 * h[1], v.co.z * 2 * h[2]))) for v in bm.verts]; bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bev, segments=2, affect="EDGES", profile=.6); bm.normal_update(); b = len(s.v); s.v += [tuple(o + v.co) for v in bm.verts]; s.c += [(*c, 1)] * len(bm.verts)
        for f in bm.faces:
            a = max(range(3), key=lambda i: abs(f.normal[i])); q = [v.index for v in f.verts]; s.f.append(tuple(b + i for i in q)); s.m.append(m); s.sm.append(True); s.uv.append([((o + f.verts[i].co)[(a + 1) % 3] / t, (o + f.verts[i].co)[(a + 2) % 3] / t) for i in range(len(q))])
        bm.free()
    def make(s, name, recalc=True):
        me = bpy.data.meshes.new(name); me.from_pydata([G2B(p) for p in s.v], [], s.f); ms = list(dict.fromkeys(s.m)); [me.materials.append(mat(m)) for m in ms]
        me.polygons.foreach_set("material_index", [ms.index(m) for m in s.m]); me.polygons.foreach_set("use_smooth", s.sm); l = me.uv_layers.new(name="UVMap"); l.data.foreach_set("uv", [x for f in s.uv for q in f for x in q]); ca = me.color_attributes.new("Color", "FLOAT_COLOR", "POINT"); ca.data.foreach_set("color", [x for q in s.c for x in q]); me.color_attributes.active_color = ca; me.color_attributes.render_color_index = 0
        if recalc: bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); bm.to_mesh(me); bm.free()
        me.update(); o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o); return o
def out(name, *objs): export(f"{MODELS}/{name}.glb", list(objs)); print("GAMIT", name, sum(len(o.data.polygons) for o in objs), flush=True); reset()

def uvat(px, py, S=2048): return (px / S, 1 - py / S)
def sheet(o, P, UV, m, flip=False, smooth=True, c=(1, 1, 1), keep=None):
    """Tela ng mga punto na may sariling UV (sa pixel na ginawang 0-1)"""
    n, k = len(P), len(P[0]); b = len(o.v); o.v += [tuple(map(float, q)) for r in P for q in r]; o.c += [(*c, 1)] * (n * k)
    for i in range(n - 1):
        for j in range(k - 1):
            if keep and not keep(i, j): continue
            q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]; q = q[::-1] if flip else q; o.f.append(tuple(b + a * k + d for a, d in q)); o.m.append(m); o.sm.append(smooth); o.uv.append([UV[a][d] for a, d in q])
MAKINA = [(5.0, 1.98), (10.1, 2.10)]
def plane():
    """C-130: apat na makina, nakabukas na rampa sa likod. Hiwalay ang mga elisi (elisi130) para umikot. Tela: lipad_tela.py"""
    o = Obj(); PX = 2048 / 30.; Z0 = -14.5
    R = [(0, -.75, .02, .02), (.06, -.75, .26, .25), (.25, -.74, .55, .53), (.7, -.70, .90, .88), (1.4, -.58, 1.25, 1.22), (2.2, -.42, 1.56, 1.52), (3.0, -.18, 1.82, 1.86), (3.9, .0, 2.03, 2.18), (5.0, .05, 2.15, 2.30), (18.4, .05, 2.15, 2.30), (20.5, .36, 2.10, 2.00), (22.5, .80, 1.90, 1.58), (24.5, 1.25, 1.55, 1.18), (26.5, 1.62, 1.05, .82), (28.3, 1.90, .55, .46), (29.7, 2.05, .06, .06)]
    M = []
    for a, b in zip(R, R[1:]): n = max(1, int((b[0] - a[0]) / .9)); M += [tuple(np.array(a) * (1 - i / n) + np.array(b) * i / n) for i in range(n)]
    M.append(R[-1]); H = 20
    def ring(m, y, rx, ry, s_, k=1.):   # kalahati: mula tuktok pababa sa isang gilid; medyo parisukat
        q = []
        for i in range(H + 1): a = i / H * math.pi; e = lambda t: math.copysign(abs(t) ** .88, t); q.append((s_ * rx * k * e(math.sin(a)), y + ry * k * e(math.cos(a)), Z0 + m))
        return q
    for s_ in (-1, 1):
        P = [ring(*r, s_) for r in M]; row = 0 if s_ < 0 else 512
        UV = [[uvat(r[0] * PX if s_ < 0 else 2048 - r[0] * PX, row + 256 - q[1] * PX) for q in p] for r, p in zip(M, P)]
        butas = lambda i, j: not (18.3 < M[i][0] < 23.6 and j >= H * .66); sheet(o, P, UV, "c130", flip=s_ > 0, keep=butas)
        L = [r for r in M if 11 < r[0] < 23.7]; Q = [ring(*r, s_, .955) for r in L]; sheet(o, Q, [[uvat(1700, 1900)] * (H + 1) for _ in Q], "dark", flip=s_ < 0, keep=lambda i, j: not (L[i][0] > 18.3 and j >= H * .66), c=(1.5, 1.5, 1.55))
        # pulang ilaw sa loob
        [o.tube((s_ * 1.2, 1.75, Z0 + z), (s_ * 1.2, 1.75, Z0 + z + .5), .05, "c130", (3., .3, .2), 6) for z in (13.5, 16., 18.)]
    o.grid([ring(11.2, .05, 2.05, 2.2, 1), ring(11.2, .05, 2.05, 2.2, -1)], "dark"); o.box(-1.55, -1.72, Z0 + 11.2, 1.55, -1.62, Z0 + 18.6, "dark", (1.2, 1.2, 1.2))
    # rampa
    a, b = (-1.95, Z0 + 18.3), (-3.05, Z0 + 22.3)
    for dy, fl in ((0, False), (-.16, True)): sheet(o, [[(x, a[0] + dy, a[1]) for x in (-1.5, 1.5)], [(x, b[0] + dy * .5, b[1]) for x in (-1.5, 1.5)]], [[uvat(300, 900), uvat(500, 900)], [uvat(300, 1000), uvat(500, 1000)]], "c130", flip=not fl, smooth=False)
    for x in (-1.5, 1.5): sheet(o, [[(x, a[0], a[1]), (x, a[0] - .16, a[1])], [(x, b[0], b[1]), (x, b[0] - .08, b[1])]], [[uvat(300, 900)] * 2, [uvat(320, 920)] * 2], "c130", smooth=False); sheet(o, [[(x, a[0], a[1]), (x, a[0] - .16, a[1])], [(x, b[0], b[1]), (x, b[0] - .08, b[1])]], [[uvat(300, 900)] * 2, [uvat(320, 920)] * 2], "c130", smooth=False, flip=True)
    for x in (-1.45, 1.45): o.tube((x, a[0] + 2.2, a[1] + 1.6), (x, b[0] + .1, b[1] - .6), .035, "steel", seg=5)
    # salamin ng piloto: dalawang hanay
    def at(m): t = [r for r in M]; k = max(1, min(len(t) - 1, next(i for i, r in enumerate(t) if r[0] >= m))); f = (m - t[k - 1][0]) / (t[k][0] - t[k - 1][0]); return tuple(np.array(t[k - 1]) * (1 - f) + np.array(t[k]) * f)
    def pane(m0, m1, a0, a1):
        G = []
        for i in range(4): r = at(m0 + (m1 - m0) * i / 3); G.append([(r[2] * 1.012 * math.copysign(abs(math.sin(x)) ** .88, math.sin(x)), r[1] + r[3] * 1.012 * math.copysign(abs(math.cos(x)) ** .88, math.cos(x)), Z0 + r[0]) for x in np.linspace(a0, a1, 5)])
        o.grid(G, "pane")
    for k in range(-3, 4): pane(2.35, 3.25, k * .36 - .155, k * .36 + .155)
    for s_ in (-1, 1): pane(3.38, 4.1, *sorted((s_ * .95, s_ * 1.28))); pane(2.45, 3.2, *sorted((s_ * 1.42, s_ * 1.70))); pane(3.38, 4.1, *sorted((s_ * 1.42, s_ * 1.72)))
    foil = [(0., 0.), (.02, .035), (.08, .068), (.2, .095), (.4, .10), (.7, .055), (1., .004), (.7, -.028), (.35, -.048), (.10, -.040), (.02, -.02), (0., 0.)]
    def wing(ST, m_, row, span, th=1.6, tip=True):
        """ST = [(x, y, z ng unahan, haba)]"""
        for s_ in (-1, 1):
            P, UV = [], []
            for A, B in zip(ST, ST[1:] + [ST[-1]]):
                n = 5 if A is not B else 1
                for i in range(n): x, y, z, ch = np.array(A) * (1 - i / n) + np.array(B) * i / n; P.append([(s_ * x, y + t * ch * th * .55, Z0 + z + a * ch) for a, t in foil]); UV.append([uvat(1024 + s_ * x / span * 1020, row + 44 + a * 420) for a, t in foil])
            sheet(o, P, UV, m_, flip=s_ < 0)
            if tip: e = P[-1]; c = tuple(np.mean(e, axis=0) + np.array((s_ * .16, 0, 0))); sheet(o, [e, [c] * len(e)], [UV[-1], [uvat(1024 + s_ * 1015, row + 200)] * len(e)], m_, flip=s_ < 0)
    wing([(0, 2.12, 9.3, 4.9), (10.4, 2.36, 9.5, 4.55), (20.2, 2.62, 10.5, 2.5)], "c130", 1024, 20.2); wing([(0, 2.55, 24.6, 4.4), (8.0, 2.62, 25.9, 2.3)], "c130", 1024, 20.2, 1.2)
    o.box(-1.5, 2.0, Z0 + 9.0, 1.5, 2.62, Z0 + 14.6, "paint", (.22, .24, .25), 2.6, .3)
    for s_ in (-1, 1):
        for x, y in MAKINA:
            E = [(6.95, .05, .30, .30), (7.05, 0, .46, .46), (7.5, -.04, .58, .62), (8.4, -.08, .64, .74), (9.6, -.06, .64, .74), (11.0, .0, .56, .58), (12.6, .08, .36, .34), (13.4, .12, .12, .10)]
            P = [[(s_ * x + rx * math.sin(i / 18 * math.tau), y + yc + ry * math.cos(i / 18 * math.tau), Z0 + m) for i in range(19)] for m, yc, rx, ry in E]; sheet(o, P, [[uvat(780 + i / 18 * 610, 1540 + (e[0] - 6.95) / 6.45 * 500) for i in range(19)] for e in E], "c130")
            o.grid([[(s_ * x + .30 * math.cos(q), y - .52 + .16 * math.sin(q), Z0 + 7.02) for q in np.linspace(0, math.tau, 13)], [(s_ * x, y - .52, Z0 + 7.03)] * 13], "dark"); o.tube((s_ * x, y - .52, Z0 + 7.0), (s_ * x, y - .50, Z0 + 8.3), .33, "c130", (.55, .58, .60), 12, .42, False); o.tube((s_ * x, y - .42, Z0 + 12.2), (s_ * x, y - .46, Z0 + 13.0), .24, "dark", seg=10)
        # tangke ng gasolina sa ilalim ng pakpak
        T = [(8.6, .02), (8.9, .28), (9.6, .50), (10.8, .60), (13.4, .60), (15.0, .44), (16.2, .16), (16.6, .02)]; P = [[(s_ * 7.55 + r * math.sin(i / 16 * math.tau), 1.30 + r * math.cos(i / 16 * math.tau), Z0 + m) for i in range(17)] for m, r in T]; sheet(o, P, [[uvat(780 + i / 16 * 610, 1580 + (m - 8.6) * 26) for i in range(17)] for m, r in T], "c130"); o.box(s_ * 7.55 - .10, 1.7, Z0 + 10.2, s_ * 7.55 + .10, 2.35, Z0 + 13.2, "paint", (.22, .24, .25), 2.6, .05)
        # lagayan ng gulong
        G = [(9.8, .02, .02), (10.3, .34, .42), (11.3, .60, .72), (13.0, .66, .80), (15.6, .66, .80), (17.0, .52, .60), (18.2, .05, .05)]; P = [[(s_ * (1.86 + max(0, math.sin(i / 14 * math.pi)) * rx), -1.45 + ry * math.cos(i / 14 * math.pi) * 1.05, Z0 + m) for i in range(15)] for m, rx, ry in G]; row = 0 if s_ < 0 else 512; sheet(o, P, [[uvat(r[0] * PX if s_ < 0 else 2048 - r[0] * PX, row + 256 - q[1] * PX) for q in p] for r, p in zip(G, P)], "c130", flip=s_ > 0)
    # palikpik ng buntot
    FN = [(1.2, 19.6, 8.6), (2.3, 21.6, 6.9), (2.9, 23.0, 5.9), (5.6, 24.4, 4.6), (9.0, 26.1, 3.0), (9.35, 26.6, 2.2)]; f2 = [(0., 0.), (.05, .035), (.25, .062), (.55, .05), (1., .004)]
    for s_ in (-1, 1): P = [[(s_ * t * ch * .75, y, Z0 + z + a * ch) for a, t in f2] for y, z, ch in FN]; UV = [[uvat((q[2] - Z0 - 20.6) / 8.6 * 740 + 12 if s_ < 0 else 752 - (q[2] - Z0 - 20.6) / 8.6 * 740, 2040 - (q[1] - 2.0) / 7.4 * 500) for q in p] for p in P]; sheet(o, P, UV, "c130", flip=s_ < 0)
    top = [(s_ * t * 2.2 * .75, 9.35, Z0 + 26.6 + a * 2.2) for s_, L in ((-1, f2), (1, f2[::-1])) for a, t in L]; o.grid([top, [(0, 9.42, Z0 + 27.6)] * len(top)], "c130", (.6, .1, .08))
    out("eroplano", o.make("eroplano"))
    # elisi: anim na nakakurbang talim, at takip
    o = Obj(); S = [(-.62, .02), (-.58, .13), (-.44, .23), (-.2, .30), (.05, .31)]; o.grid([[(r * math.sin(i / 16 * math.tau), r * math.cos(i / 16 * math.tau), z) for i in range(16)] for z, r in S], "dark", (2.2, 2.2, 2.3), close=True)
    for b in range(6):
        a = b / 6 * math.tau; T = [(.26, .10, .9, 0.), (.6, .17, .75, .02), (1.0, .21, .55, .05), (1.5, .21, .40, .02), (1.85, .17, .32, -.08), (2.02, .09, .28, -.16)]; P, UV = [], []
        for r, w, tw, sw in T:
            u = np.array((math.cos(a), math.sin(a), 0)); v = np.array((-u[1], u[0], 0)); z = np.array((0, 0, 1.)); d = v * math.cos(tw) + z * math.sin(tw); q = u * r + v * sw - z * .22; P.append([tuple(q + d * w * k) for k in (-1, -.3, .4, 1)]); UV.append([uvat(1500 + k * 60, 1990 if r < 1.8 else 1580) for k in (0, 1, 2, 3)])
        sheet(o, P, UV, "c130"); sheet(o, [[tuple(np.array(x) + (0, 0, .035)) for x in p] for p in P], UV, "c130", flip=True)
    out("elisi130", o.make("elisi130", False))

def chute():
    """Parisukat na parachute (ram-air): 13 na umbok na silid, kumpol ng mga tali, slider, riser, at maliit na pilot chute sa likod. Ang ugat ay nasa pagitan ng mga balikat. Tela: lipad_tela.py"""
    o = Obj(); N, W, R, H = 13, 9.8, 6.4, 6.7; half = .68; Q = 6
    def pt(u, v, top):   # u -1..1 sa lapad, v 0..1 mula bunganga hanggang buntot
        a = u * half; c = (u + 1) / 2 * N; puff = abs(math.sin(c * math.pi)) ** .6; foil = .60 * (2.6 * math.sqrt(max(v, 1e-6)) * (1 - v) * .62 + .30 * (1 - v)) if v < 1 else 0; low = -.10 * puff * math.sin(math.pi * v) ** .8
        th = foil * (.88 + .12 * puff) + .07 * puff * math.sin(math.pi * min(1, v * 1.08)) ** .7 if top else low; k = W / 2 / (R * math.sin(half)); r = R + th; taper = 1 - .08 * abs(u) ** 3; z = -1.80 + 3.60 * (.5 + (v - .5) * taper); return (r * math.sin(a) * k, H - R + r * math.cos(a) - .50 * v ** 1.5 + .10 * (1 - v) ** 4, z)
    U = np.linspace(-1, 1, N * Q + 1); Vt = [0, .015, .04, .08, .14, .22, .32, .44, .57, .70, .82, .92, .97, 1.]; Vb = [.0, .10, .25, .42, .6, .78, .92, 1.]; uv = lambda u, v, t: ((u + 1) / 2, 1 - (v * .5 if t else .5 + v * .5))
    sheet(o, [[pt(u, v, True) for u in U] for v in Vt], [[uv(u, v, True) for u in U] for v in Vt], "parasyut"); sheet(o, [[pt(u, v, False) for u in U] for v in Vb], [[uv(u, v, False) for u in U] for v in Vb], "parasyut", flip=True)
    for k in range(N + 1):   # mga tadyang, kita sa bukas na bunganga
        u = -1 + 2 * k / N; V = [0, .05, .15, .3, .5, .75, 1.]; sheet(o, [[pt(u, v, t) for v in V] for t in (False, True)], [[((u + 1) / 2, .5 + .1 * t + .3 * v) for v in V] for t in (0, 1)], "parasyut", c=(.6, .6, .6))
    o.grid([[tuple(np.array(pt(u, .06, t)) + (0, 0, .02)) for u in U] for t in (False, True)], "dark")   # madilim na loob
    for s_ in (-1, 1): sheet(o, [[pt(s_, v, False) for v in Vb], [tuple(np.array(pt(s_, v, False)) + (s_ * .12, -.55 * math.sin(math.pi * min(1, .15 + v)) ** .6, 0)) for v in Vb]], [[(.02 + .05 * t, .2 + .25 * v) for v in Vb] for t in (0, 1)], "parasyut")   # pang-istabilisa sa gilid
    dk = (.55, .52, .50)
    for k in range(N + 1):   # mga tali: apat bawat tadyang, nagsasama sa gitna, saka sa slider
        u = -1 + 2 * k / N; s_ = 1 if u > 0 else -1; f = abs(u)
        for g, (va, vb) in enumerate(((.05, .30), (.55, .80))):
            top = [np.array(pt(u, v, False)) for v in (va, vb)]; end = np.array((s_ * (.225 + .03 * f), 1.42, -.06 + .12 * g)); j = end + (sum(top) / 2 - end) * .62; [o.tube(tuple(t), tuple(j), .0055, "burlap", dk, seg=3, caps=False) for t in top]; o.tube(tuple(j), tuple(end), .0062, "burlap", dk, seg=3, caps=False)
        if f > .3: t = np.array(pt(u, .99, False)); e = np.array((s_ * .26, 1.42, .10)); j = e + (t - e) * .55 + (s_ * -.12 * (1 - f), 0, 0); o.tube(tuple(t), tuple(j), .0050, "burlap", (.50, .10, .08), 3, caps=False); o.tube(tuple(j), tuple(e), .0056, "burlap", (.50, .10, .08), 3, caps=False)
    for fl, c in ((False, (.34, .08, .07)), (True, (.26, .07, .06))): o.grid([[(x, 1.46 - .01 * fl + .035 * math.cos(x * 6) * math.cos(z * 12) + .012 * math.sin(x * 40), z) for x in np.linspace(-.30, .30, 13)] for z in np.linspace(-.15, .15, 5)], "burlap", c, .4, flip=fl)
    for s_ in (-1, 1):   # riser at toggle
        for z in (-.055, .055): K = [(s_ * .165, .02, z * .3 - .03), (s_ * .20, .45, z * .7), (s_ * .225, 1.42, z)]; [o.grid([[(x - .020, y, z_), (x + .020, y, z_)] for x, y, z_ in K], "burlap", (.10, .10, .11), .4, flip=fl) for fl in (False, True)]
        o.box(s_ * .225 - .022, .60, .065, s_ * .225 + .022, .70, .078, "burlap", (.60, .10, .06), .4, .004)
    # pilot chute sa dulo ng tali
    a = np.array(pt(0, .62, True)); b = a + (0.15, 1.15, 2.3); o.tube(tuple(a), tuple(b), .009, "burlap", dk, 4, caps=False); d = (b - a) / np.linalg.norm(b - a); u_ = np.cross(d, (1, 0, 0)); u_ /= np.linalg.norm(u_); w_ = np.cross(d, u_); G = [(0, .02), (.10, .30), (.30, .42), (.46, .34), (.55, .16), (.58, .01)]
    sheet(o, [[tuple(b + d * h + (u_ * math.cos(q) + w_ * math.sin(q)) * r_ * (1 + .05 * math.cos(q * 8))) for q in np.linspace(0, math.tau, 25)] for h, r_ in G], [[(.86 + .12 * i / 24, .62 + .3 * h) for i in range(25)] for h, r_ in G], "parasyut")
    out("parasyut", o.make("parasyut", False))
def benda():
    o = Obj(); w = (.93, .92, .88); o.tube((-.030, 0, 0), (.030, 0, 0), .026, "burlap", w, 18, t=.4); o.tube((-.0305, 0, 0), (.0305, 0, 0), .008, "dark", seg=8); o.grid([[(x, -.026 - .05 * t + .004 * math.sin(t * 5), .006 + .035 * t * t) for x in (-.029, 0, .029)] for t in np.linspace(0, 1, 6)], "burlap", w, .4); o.grid([[(x, -.0265 - .05 * t + .004 * math.sin(t * 5), .006 + .035 * t * t) for x in (-.029, 0, .029)] for t in np.linspace(0, 1, 6)], "burlap", w, .4, flip=True); out("rolyo", o.make("rolyo"))

def body(who):
    """Puntos ng ulo at katawan ng mga tauhan (axes ng laro)"""
    bpy.ops.import_scene.gltf(filepath=f"{MODELS}/{who}.glb"); L = [x for x in bpy.data.objects if x.type == "MESH"]; a = [x for x in L if x.name.startswith("lod0")][0]; bpy.context.view_layer.update(); arm = [x for x in bpy.data.objects if x.type == "ARMATURE"][0]
    P = np.array([a.matrix_world @ v.co for v in a.data.vertices]); P = np.c_[P[:, 0], P[:, 2], -P[:, 1]]; g = {q.index: q.name for q in a.vertex_groups}; W = [max(v.groups, key=lambda q: q.weight).group for v in a.data.vertices]; W = np.array([g[i] for i in W]); J = {b.name: (lambda h: (h.x, h.z, -h.y))(arm.matrix_world @ b.head_local) for b in arm.data.bones}; reset(); return P, W, J
def wear(sex, team):
    D = [body(w) for w in team]; ang = np.linspace(-math.pi, math.pi, 33)[:-1]; J = D[0][2]; c0 = np.array(J["chest"]); sho = np.array(J["sho_r"]); low, top = c0[1] - .20, sho[1] - .055; Y = np.linspace(low, top, 9)
    # sobre ng katawan bawat taas
    R = np.zeros((len(Y), 32)); zc = np.mean([d[0][np.isin(d[1], ["chest", "spine"])][:, 2].mean() for d in D])
    for P, W, _ in D:
        T = P[np.isin(W, ["chest", "spine", "pelvis", "clav_r", "clav_l"]) & (abs(P[:, 0]) < abs(sho[0]) * 1.02)]
        for i, y in enumerate(Y):
            Q = T[abs(T[:, 1] - y) < .035]; a = np.arctan2(Q[:, 0], -(Q[:, 2] - zc)); r = np.hypot(Q[:, 0], Q[:, 2] - zc)
            for j, t in enumerate(ang): d = abs((a - t + math.pi) % math.tau - math.pi); k = d < .16; R[i, j] = max(R[i, j], r[k].max() if k.any() else 0)
    for i in range(len(Y)): j = np.nonzero(R[i] > 0)[0]; R[i] = np.interp(np.arange(32), j, R[i, j], period=32)
    for _ in range(2): R = np.maximum(R, (np.roll(R, 1, 1) + np.roll(R, -1, 1)) / 2); R[1:-1] = np.maximum(R[1:-1], (R[:-2] + R[2:]) / 2)
    def P3(y, a, e): 
        i = np.clip((y - low) / (top - low) * 8, 0, 7.999); i0 = int(i); f = i - i0; j = (a + math.pi) / math.tau * 32 % 32; j0 = int(j); g = j - j0; q = lambda i, j: R[i, j % 32]; r = (q(i0, j0) * (1 - g) + q(i0, j0 + 1) * g) * (1 - f) + (q(i0 + 1, j0) * (1 - g) + q(i0 + 1, j0 + 1) * g) * f; r += e; return (r * math.sin(a), y, zc - r * math.cos(a))
    for lv, c in ((1, (.62, .50, .33)), (2, (.24, .27, .16)), (3, (.075, .078, .085))):
        o = Obj(); c = tuple(c)
        def shell(a0, a1, y0, y1, e0, e1, n=10, k=8, cc=c, taper=0.):
            G = lambda e: [[P3(y0 + (y1 - y0) * i / k, (a0 + a1) / 2 + (a1 - a0) * (j / n - .5) * (1 - taper * max(0, i / k - .55) * 2.2), e) for j in range(n + 1)] for i in range(k + 1)]
            A, B = G(e1), G(e0); o.grid(A, "burlap", cc, .5); o.grid(B, "burlap", tuple(x * .5 for x in cc), .5, flip=True); rim = lambda M: [r[0] for r in M] + M[-1][1:] + [r[-1] for r in M[::-1]][1:] + M[0][::-1][1:]; o.grid([rim(A), rim(B)], "burlap", tuple(x * .7 for x in cc), .5, smooth=False)
        th = (.018, .026, .034)[lv - 1]; shell(-.98, .98, low + .02, top - .02, .006, .006 + th, taper=.42); shell(math.pi - .98, math.pi + .98, low + .02, top - .01, .006, .006 + th, taper=.30)
        if lv > 1: [shell(s * math.pi / 2 - .72, s * math.pi / 2 + .72, low + .03, low + .03 + (.12, .16)[lv - 2], .004, .016, 6, 2, tuple(x * .85 for x in c)) for s in (-1, 1)]
        else: [shell(s * math.pi / 2 - .72, s * math.pi / 2 + .72, low + y, low + y + .035, .004, .010, 6, 1, (.12, .11, .10)) for s in (-1, 1) for y in (.04, .11)]
        for s in (-1, 1):   # tirante sa balikat
            f, b = Vector(P3(top - .04, s * .52, .006 + th)), Vector(P3(top - .03, math.pi - s * .52, .006 + th)); f.x = b.x = s * max(.085, abs(f.x)); up = sho[1] + .062; rows = []
            for i in range(9): t = i / 8; q = f.lerp(b, t); q.y = f.y * (1 - t) + b.y * t + (up - top + .04) * math.sin(t * math.pi) ** .55; rows.append([(q.x - .030, q.y, q.z), (q.x, q.y + .006, q.z), (q.x + .030, q.y - .006 * 1, q.z)])
            o.grid(rows, "burlap", tuple(x * .9 for x in c), .5); o.grid([[(x, y - .010, z) for x, y, z in r] for r in rows], "burlap", tuple(x * .5 for x in c), .5, flip=True)
        # bulsa sa harap
        n = (0, 3, 4)[lv - 1]
        for i in range(n): a = (i - (n - 1) / 2) * .36; p = Vector(P3(low + .10, a, .006 + th)); q = Obj(); q.box(-.034, -.062, -.026, .034, .055, .0, "burlap", tuple(x * .92 for x in c), .5, .008); q.box(-.035, .022, -.030, .035, .060, -.0, "burlap", tuple(x * .75 for x in c), .5, .006); ca, sa = math.cos(-a), math.sin(-a); q.v = [(x * ca + z * sa + p.x, y + p.y, -x * sa + z * ca + p.z) for x, y, z in q.v]; k = len(o.v); o.v += q.v; o.f += [tuple(k + i for i in f) for f in q.f]; o.uv += q.uv; o.c += q.c; o.m += q.m; o.sm += q.sm
        # nakasentro sa buto ng dibdib
        o.v = [(x - c0[0], y - c0[1], z - c0[2]) for x, y, z in o.v]; out(f"vest{lv}_{sex}", o.make("vest", False))
    bag(sex, P3, low, top, sho, c0); balot_benda(sex, D[0])
    # ---- helmet ----
    h = np.array(J["head"]); H = np.concatenate([d[0][(d[1] == "head") & (d[0][:, 1] > h[1] + .06)] for d in D]); mx = H[:, 0].max(); y1 = H[:, 1].max(); z0, z1 = H[H[:, 1] > y1 - .12][:, 2].min(), H[H[:, 1] > y1 - .12][:, 2].max(); cy = y1 - .105; ce = np.array((0, cy, (z0 + z1) / 2)); ex = np.array((mx + .022, y1 - cy + .026, (z1 - z0) / 2 + .026)); print("ulo", sex, ex)
    for lv, c, m in ((1, (.80, .62, .10), "paint"), (2, (.23, .26, .15), "burlap"), (3, (.07, .072, .08), "paint")):
        o = Obj(); K = 28; rows, ins = [], []
        def rim_y(a): f = math.cos(a); return .012 * max(f, 0) - (.075, .092, .098)[lv - 1] * max(0, min(1, (.55 - f) / .5)) + (.0 if lv < 3 else -.01)   # a = 0 ay harap
        for i in range(11):
            r, q = [], []
            for j in range(K):
                a = j / K * math.tau; e = rim_y(a); el0 = math.asin(max(-.95, min(.95, e / ex[1]))); el = math.pi / 2 - (math.pi / 2 - el0) * i / 10; fl = 1 + (.045 if lv > 1 else .02) * max(0, i - 8) / 2; ru = lambda t: (ex[0] * t * math.cos(el) * math.sin(a) * fl, ex[1] * t * math.sin(el), -ex[2] * t * math.cos(el) * math.cos(a) * fl); r.append(tuple(ce + np.array(ru(1.)))); q.append(tuple(ce + np.array(ru(.93))))
            rows.append(r); ins.append(q)
        o.grid(rows, m, c, .35 if m == "burlap" else 1.3, close=True, col=(lambda i, j: (.75, .10, .08) if lv == 1 and (j <= 1 or j >= K - 1) and i < 9 else c)); o.grid(ins, "dark", (1, 1, 1), close=True, flip=True); o.grid([rows[-1], ins[-1]], "dark", close=True)
        for s in (-1, 1):   # strap sa baba
            a = Vector(ce) + Vector((s * ex[0] * .93, -.075, .01)); b = Vector((s * .035, h[1] + .012, ce[2] - ex[2] * .60)); o.tube(a, b, .0055, "dark", seg=5)
            if lv == 3: o.tube(Vector(ce) + Vector((s * ex[0] * .93, -.070, .012)), Vector(ce) + Vector((s * (ex[0] + .030), -.070, .012)), .036, "dark", seg=12); o.box(s * (ex[0] * .97), cy * 0 + ce[1] - .012, ce[2] - .06, s * (ex[0] * 1.06), ce[1] + .004, ce[2] + .06, "dark", bev=.003)
        if lv >= 2: o.box(-.019, ce[1] + .045, ce[2] - ex[2] * 1.03, .019, ce[1] + .085, ce[2] - ex[2] * .86, "dark", bev=.004)
        if lv == 3: g = [[(ex[0] * .80 * math.sin(a), ce[1] + y, ce[2] - (ex[2] * 1.05 + (.02 if i == 1 else 0)) * math.cos(a * .9)) for a in np.linspace(-1.05, 1.05, 11)] for i, y in enumerate((.018, .045, .075))]; o.grid(g, "pane"); o.grid([[(x * .97, y, z + .006) for x, y, z in r] for r in g], "dark", flip=True)
        o.v = [(x - h[0], y - h[1], z - h[2]) for x, y, z in o.v]; out(f"helmet{lv}_{sex}", o.make("helmet", False))

def balot_benda(who, D):
    """Benda sa kaliwang bisig, kasya sa ibabaw ng balat, guwantes o manggas ng tauhang ito. x = 0 sa pulso, 1 sa siko"""
    P, W, J = D; a, b = np.array(J["hand_l"]), np.array(J["fore_l"]); L = np.linalg.norm(b - a); x = (b - a) / L; T = P[np.isin(W, ["fore_l", "foret_l", "hand_l"])]; t = (T - a) @ x / L; r = np.linalg.norm(T - a - np.outer((T - a) @ x, x), axis=1); w = (.93, .92, .88); n = 40; o = Obj(); Q = []
    R = lambda u: max((r[np.abs(t - (.10 + .62 * u)) < .05].max() if (np.abs(t - (.10 + .62 * u)) < .05).any() else .04), .03) + .0035
    f = np.polyfit(np.linspace(0, 1, 9), [R(u) for u in np.linspace(0, 1, 9)], 2); f[-1] += max(0, max(R(u) - np.polyval(f, u) for u in np.linspace(0, 1, 9)))
    for i in range(n + 1): u = i / n; q = np.polyval(f, u) + .0018 * ((u * 7) % 1); Q.append([(u, q * math.cos(k), q * math.sin(k)) for k in (math.tau * j / 18 for j in range(18))])
    o.grid([[(0, y * .75, z * .75) for _, y, z in Q[0]]] + Q + [[(1, y * .8, z * .8) for _, y, z in Q[-1]]], "burlap", w, .35, close=True, col=lambda i, j: tuple(x * (.78 if (i / n * 7) % 1 < .14 else 1.) for x in w)); out(f"nakabenda_{who}", o.make("nakabenda"))
def bag(sex, P3, low, top, sho, c0):
    """Bag ng parachute: lalagyan sa likod, tirante, at strap sa dibdib"""
    o = Obj(); c, d = (.17, .19, .15), (.07, .07, .075); p = Vector(P3((low + top) / 2 + .02, math.pi, .012)); z = p.z; y0, y1 = low - .01, top + .035
    o.box(-.150, y0, z, .150, y1, z + .125, "burlap", c, .5, .030); o.box(-.128, y0 + .05, z + .115, .128, y1 - .05, z + .142, "burlap", tuple(x * 1.25 for x in c), .5, .014)
    for y in (y0 + .12, y1 - .10): o.box(-.153, y - .012, z + .02, .153, y + .012, z + .146, "burlap", d, .4, .004)
    o.box(-.020, y0 + .10, z + .140, .020, y0 + .16, z + .152, "burlap", (.75, .08, .06), .4, .004)
    for s in (-1, 1):
        f, b = Vector(P3(top - .02, s * .50, .010)), Vector((s * .10, y1 - .03, z + .02)); up = sho[1] + .070; rows = []
        for i in range(11): t = i / 10; q = f.lerp(b, t); q.x = s * max(.095, abs(f.x) * (1 - t) + abs(b.x) * t); q.y = f.y * (1 - t) + b.y * t + (up - max(f.y, b.y)) * math.sin(t * math.pi) ** .6; rows.append(q)
        for y in np.linspace(top - .05, low - .02, 5): rows.insert(0, Vector(P3(max(y, low), s * (.50 + .12 * (top - y) / .3), .010)) + Vector((0, min(0, y - low), 0)))
        for off, fl, k in ((0, False, 1.), (-.006, True, .5)): o.grid([[(q.x - .024, q.y + off, q.z + off * .5), (q.x, q.y + off + .003, q.z + off * .5 - .002), (q.x + .024, q.y + off, q.z + off * .5)] for q in rows], "burlap", tuple(x * k for x in d), .4, flip=fl)
    y = top - .10; A = np.linspace(-.52, .52, 9); o.grid([[P3(y + e, a, .014) for a in A] for e in (-.014, .014)], "burlap", d, .4, flip=True); q = Vector(P3(y, 0, .018)); o.box(-.022, y - .018, q.z - .008, .022, y + .018, q.z + .004, "dark", bev=.003)
    o.v = [(x - c0[0], y - c0[1], z - c0[2]) for x, y, z in o.v]; out(f"bag_{sex}", o.make("bag", False))
def loot():
    for i, (c, r, L) in enumerate((((.10, .30, .12), .0030, .045), ((.60, .16, .06), .0040, .056), ((.80, .62, .10), .0048, .028), ((.70, .06, .05), .0095, .062), ((.10, .16, .42), .0070, .080))):
        o = Obj(); o.box(-.10, 0, -.055, .10, .105, .055, "burlap" if i == 3 else "paint", (.23, .25, .15) if i != 3 else c, .8, .006); o.box(-.103, .092, -.058, .103, .118, .058, "paint", (.20, .22, .13) if i != 3 else tuple(x * .8 for x in c), .8, .005); o.box(-.1015, .028, -.0565, .1015, .070, .0565, "paint", c, .8, .001); o.tube((-.045, .124, 0), (.045, .124, 0), .006, "dark", seg=6); [o.tube((s * .045, .110, 0), (s * .045, .126, 0), .004, "dark", seg=5) for s in (-1, 1)]
        for k in range(5): x = -.05 + k * .026; z = .075 + (k % 2) * .012; a, b = Vector((x, r, z)), Vector((x + .3 * L, r, z + .95 * L)); q = a.lerp(b, .68); o.tube(a, q, r, "brass" if i != 3 else "paint", (1, 1, 1) if i != 3 else (.7, .06, .05), 8); o.tube(q, b, r * .72, "brass" if i != 3 else "brass", (.9, .55, .35), 8, r * .18 if i != 3 else r)
        out(f"l_ammo{i}", o.make("ammo"))
    o = Obj(); w = (.93, .92, .88)
    o.tube((-.045, .038, 0), (.045, .038, 0), .038, "burlap", w, 18, t=.4); o.tube((-.0455, .038, 0), (.0455, .038, 0), .011, "dark", seg=8); o.box(-.043, 0, .030, .043, .004, .115, "burlap", w, .4, .001); o.box(.062, 0, -.035, .112, .052, .045, "paint", w, 1., .004); o.box(.061, .018, .044, .113, .034, .046, "paint", (.75, .05, .05), 1., .0005); out("l_bandage", o.make("bandage"))
    o = Obj(); red = (.72, .045, .04); o.box(-.155, 0, -.055, .155, .22, .055, "paint", red, 1., .018); o.box(-.157, .108, -.057, .157, .114, .057, "dark", bev=.001)
    for s in (-1, 1): o.box(-.050, .064, s * .054, .050, .094, s * .0585, "paint", w, 1., .001); o.box(-.015, .029, s * .054, .015, .129, s * .0585, "paint", w, 1., .001)
    o.tube((-.05, .245, 0), (.05, .245, 0), .009, "dark", seg=8); [o.tube((s * .05, .215, 0), (s * .05, .247, 0), .007, "dark", seg=6) for s in (-1, 1)]; [o.box(s * .09 - .015, .095, .052, s * .09 + .015, .13, .062, "steel", bev=.002) for s in (-1, 1)]; out("l_medkit", o.make("medkit"))
def tupi():
    """Vest na nakatupi sa lupa: likod sa ilalim, harap sa ibabaw, nakaikot ang mga strap"""
    for lv, c in ((1, (.62, .50, .33)), (2, (.24, .27, .16)), (3, (.075, .078, .085))):
        o = Obj(); th = (.030, .038, .046)[lv - 1]; hx, hz = .170, .150; dk = lambda k: tuple(x * k for x in c)
        def unan(y0, y1, hx, hz, dx, dz, a, c, seed):
            # malambot na parihabang unan: lumiliit sa may leeg (-z), nakalaylay ang mga gilid
            U, V = 14, 12; ca, sa = math.cos(a), math.sin(a)
            def P(u, v, top):
                sq = lambda t: math.copysign(1 - (1 - abs(t)) ** 2.6, t); x, z = sq(u / U * 2 - 1), sq(v / V * 2 - 1); e = max(0, 1 - abs(x) ** 12) ** .5 * max(0, 1 - abs(z) ** 12) ** .5; w = hx * (1 - .22 * max(0, -z - .35) ** 1.2); m = (y0 + y1) / 2; h = (y1 - y0) / 2; wave = .003 * math.sin(4.1 * x + seed) * math.cos(3.3 * z + seed * 2); X, Z = x * w, z * hz; return (X * ca + Z * sa + dx, m + (h * e if top else -h * e) + wave * e, -X * sa + Z * ca + dz)
            o.grid([[P(u, v, True) for u in range(U + 1)] for v in range(V + 1)], "burlap", c, .5, flip=True); o.grid([[P(u, v, False) for u in range(U + 1)] for v in range(V + 1)], "burlap", dk(.7), .5); return P
        unan(.0, th, hx, hz, 0, 0, .0, dk(.86), 1.); T = unan(th + .004, th * 2 + .010, hx * .97, hz * .95, .006, .004, .06, c, 2.5); top = th * 2 + .010
        for s_ in (-1, 1):   # tirante: galing sa ilalim, paikot sa tupi, nakalapat sa ibabaw
            x = s_ * .088; Q = [(.012, -.10), (.006, -hz + .004)] + [(top / 2 - math.cos(t) * (top / 2 + .004), -hz + .006 - math.sin(t) * .034) for t in np.linspace(.15, math.pi - .15, 8)] + [(top + .006, -hz + .03), (top + .008, -.06), (top + .005, .02 + .012 * s_)]
            for d, m, k in ((.0, "burlap", .92), (-.007, "burlap", .5)): o.grid([[(x - .029 + .010 * s_ * i / 13, y + (d if y > top / 2 else -d), z), (x + .010 * s_ * i / 13, y + d * 1 + .003, z), (x + .029 + .010 * s_ * i / 13, y + (d if y > top / 2 else -d), z)] for i, (y, z) in enumerate(Q)], m, dk(k), .5, flip=d < 0)
            o.box(x + s_ * .008 - .022, top + .006, -.012, x + s_ * .008 + .022, top + .016, .014, "dark", bev=.003)
        for z in ((.085,) if lv < 3 else (.075, .118)):   # strap sa tagiliran, nakapulupot
            w = .019; R = [(-hx * .99 - .004, .006), (-hx - .010, top / 2), (-hx * .97, top + .002), (-.06, top + .010), (.06, top + .010), (hx * .98, top + .002), (hx + .010, top / 2), (hx * .99 + .004, .006)]
            o.grid([[(x, y, z - w), (x, y + .002, z), (x, y, z + w)] for x, y in R], "burlap", dk(.62) if lv > 1 else (.12, .11, .10), .4, flip=True); o.box(-.030, top + .008, z - w - .004, .030, top + .021, z + w + .004, "dark", bev=.004)
        for i in range((0, 3, 4)[lv - 1]):   # bulsa
            n = (0, 3, 4)[lv - 1]; x = (i - (n - 1) / 2) * .074; z = -.035 if lv == 2 else -.045; o.box(x - .032, top - .004, z - .055, x + .032, top + .030, z + .055, "burlap", dk(.92), .5, .009); o.box(x - .033, top + .006, z + .012, x + .033, top + .034, z + .058, "burlap", dk(.74), .5, .007)
        if lv > 1: o.box(-.045, top + .004, .118 if lv == 2 else .135, .045, top + .009, .142 if lv == 2 else .149, "burlap", dk(1.5), .3, .001)
        out(f"vest{lv}_tupi", o.make("vest", False))
def sulat(o, s, at, h, yaw=0., c=(.85, .84, .76), m="paint"):
    """Stencil sa gilid; yaw 0 = nakaharap sa +z"""
    cu = bpy.data.curves.new("t", "FONT"); cu.body = s; cu.size = h * 1.4; cu.resolution_u = 2; cu.align_x = "CENTER"; cu.align_y = "CENTER"; cu.font = bpy.data.fonts.load(ROOT + "/assets/fonts/display.ttf"); q = bpy.data.objects.new("t", cu); bpy.context.scene.collection.objects.link(q); bpy.context.view_layer.update(); me = bpy.data.meshes.new_from_object(q.evaluated_get(bpy.context.evaluated_depsgraph_get())); b = len(o.v); ca, sa = math.cos(yaw), math.sin(yaw)
    for v in me.vertices: x, y = v.co.x, v.co.y; o.v.append((at[0] + x * ca, at[1] + y, at[2] - x * sa)); o.c.append((*c, 1))
    for f in me.polygons: o.f.append(tuple(b + i for i in f.vertices)); o.m.append(m); o.sm.append(False); o.uv.append([(me.vertices[i].co.x, me.vertices[i].co.y) for i in f.vertices])
    bpy.data.objects.remove(q)
def krates():
    """Supply crate: krate0 nakalapag sa isla, krate1 galing sa eroplano; _b = bukas. krate_p = parachute"""
    G, W_, R, K = (.30, .35, .20), (.80, .68, .48), (.62, .07, .05), (.16, .17, .17)
    def katawan(o, hx, hz, y0, y1, c, bukas, m="planks", t=1.3, w=.030):
        """Kahon; may laman at walang takip kapag bukas"""
        if not bukas: o.box(-hx, y0, -hz, hx, y1, hz, m, c, t, .012); return
        for s_ in (-1, 1): o.box(-hx, y0, s_ * hz - w * (s_ > 0), hx, y1, s_ * hz + w * (s_ < 0), m, c, t, .008); o.box(s_ * hx - w * (s_ > 0), y0, -hz + w, s_ * hx + w * (s_ < 0), y1, hz - w, m, c, t, .008)
        o.box(-hx + w, y0, -hz + w, hx - w, y0 + (y1 - y0) * .42, hz - w, "burlap", (.50, .42, .26), .5, .02)
    for b in (0, 1):
        # maliit: mahabang kahon na kahoy na may lubid at bakal
        o = Obj(); hx, hz, y1 = .60, .32, .56; [o.box(x - .045, 0, -hz + .01, x + .045, .05, hz - .01, "wood", W_, 1., .006) for x in (-.40, .40)]; katawan(o, hx, hz, .05, y1, G, b)
        for x in (-.42, .42): [o.box(x - .035, .045, s_ * (hz + .012) - .013, x + .035, y1 + .004, s_ * (hz + .012) + .013, "wood", tuple(v * .85 for v in G), 1., .004) for s_ in (-1, 1)]
        for s_ in (-1, 1):
            for z_ in (-1, 1): o.box(s_ * hx - .022 + .012 * s_, .05, z_ * hz - .022 + .008 * z_, s_ * hx + .022 + .012 * s_, y1, z_ * hz + .022 + .008 * z_, "steel", K, 1., .004)
            P = [Vector((s_ * (hx + .02), .36 - .10 * math.sin(math.pi * i / 8), -.10 + .20 * i / 8)) + Vector((s_ * .035 * math.sin(math.pi * i / 8), 0, 0)) for i in range(9)]; [o.tube(p, q, .013, "burlap", (.70, .58, .36), 7, t=.3) for p, q in zip(P, P[1:])]; o.box(s_ * (hx + .012) - .010, .33, -.14, s_ * (hx + .012) + .010, .40, .14, "wood", tuple(v * .85 for v in G), 1., .004)
        for x in (-.22, .22): o.box(x - .028, y1 - .075, hz + .002, x + .028, y1 + .02, hz + .018, "steel", K, 1., .004)
        sulat(o, "KAMPILAN", (0, .335, hz + .003), .105); sulat(o, "GAMIT PANLABAN", (0, .200, hz + .003), .052); sulat(o, "KAMPILAN", (0, .335, -hz - .003), .105, math.pi); sulat(o, "GAMIT PANLABAN", (0, .200, -hz - .003), .052, math.pi)
        L = Obj(); L.box(-hx - .02, 0, -hz - .02, hx + .02, .055, hz + .02, "planks", G, 1.3, .010); [L.box(x - .035, .05, -hz - .022, x + .035, .072, hz + .022, "wood", tuple(v * .85 for v in G), 1., .004) for x in (-.42, .42)]
        if b:   # takip: nakasandal sa likod
            a = 1.18; ca, sa = math.cos(a), math.sin(a); L.v = [(x, .05 + (z + hz) * sa + y * ca * .0 - y * ca, -hz - .10 - (z + hz) * ca - y * sa) for x, y, z in L.v]
            [o.box(x0, .27, z0, x0 + .30, .40, z0 + .22, "paint", (.20, .25, .13), .8, .01) for x0, z0 in ((-.50, -.24), (-.15, -.20), (.18, -.25))]
        else: L.v = [(x, y + y1, z) for x, y, z in L.v]
        k = len(o.v); o.v += L.v; o.c += L.c; o.f += [tuple(i + k for i in f) for f in L.f]; o.m += L.m; o.sm += L.sm; o.uv += L.uv; out("krate0" + "_b" * b, o.make("krate"))
        # malaki: papag, bakal na kanto, pulang strap at trapal
        o = Obj(); hx, hz, y0, y1 = .76, .58, .13, 1.12; [o.box(-hx - .03, .0, z - .055, hx + .03, .085, z + .055, "wood", W_, 1., .008) for z in (-.48, 0, .48)]; [o.box(x - .07, .085, -hz - .03, x + .07, .13, hz + .03, "wood", W_, 1., .006) for x in np.linspace(-.70, .70, 6)]; katawan(o, hx, hz, y0, y1, G, b, w=.045)
        for s_ in (-1, 1):
            for z_ in (-1, 1): o.box(s_ * hx - .035 + .014 * s_, y0, z_ * hz - .035 + .014 * z_, s_ * hx + .035 + .014 * s_, y1 + .005, z_ * hz + .035 + .014 * z_, "steel", K, 1., .006)
            [o.box(-hx, y - .035, s_ * (hz + .010) - .014, hx, y + .035, s_ * (hz + .010) + .014, "wood", tuple(v * .82 for v in G), 1., .005) for y in (y0 + .05, y1 - .05)]
            sulat(o, "SUPPLY", (0, .735, s_ * (hz + .004)), .250, 0 if s_ > 0 else math.pi); sulat(o, "KAMPILAN AIR DROP", (0, .505, s_ * (hz + .004)), .082, 0 if s_ > 0 else math.pi); sulat(o, "INGAT SA PAGBUKAS", (0, .350, s_ * (hz + .004)), .056, 0 if s_ > 0 else math.pi, (.90, .62, .12))
        for x in (-.52, .52):
            for s_ in (-1, 1): o.box(x - .040, y0 - .03, s_ * (hz + .030) - .006, x + .040, y1 + .02, s_ * (hz + .030) + .006, "burlap", R, .4, .003); o.box(x - .052, .60, s_ * (hz + .040) - .012, x + .052, .68, s_ * (hz + .040) + .012, "steel", (.5, .5, .5), 1., .004)
            if not b: o.box(x - .040, y1 + .055, -hz - .034, x + .040, y1 + .070, hz + .034, "burlap", R, .4, .003)
        L = Obj(); L.box(-hx - .03, 0, -hz - .03, hx + .03, .055, hz + .03, "planks", G, 1.3, .010); L.box(-.34, .054, -.30, .34, .064, .30, "burlap", R, .5, .003); sulat_ = len(L.v)
        if b:
            a = 1.10; ca, sa = math.cos(a), math.sin(a); L.v = [(x, .05 + (z + hz) * sa - y * ca, -hz - .22 - (z + hz) * ca - y * sa) for x, y, z in L.v]
            [o.box(x0, .58, z0, x0 + w_, .58 + h_, z0 + .34, "paint", c, .8, .012) for x0, z0, w_, h_, c in ((-.66, -.46, .44, .22, (.20, .25, .13)), (-.18, -.44, .40, .16, (.52, .40, .20)), (.26, -.46, .40, .26, (.20, .25, .13)), (-.62, .06, .36, .16, (.52, .40, .20)), (-.20, .08, .42, .20, (.60, .08, .06)), (.28, .06, .38, .16, (.20, .25, .13)))]
            [o.tube((-.55 + .22 * i, .80 + .02 * (i % 2), -.30), (-.45 + .22 * i, .80, .34), .040, "paint", (.20, .24, .13), 14, .012) for i in range(5)]
        else: L.v = [(x, y + y1, z) for x, y, z in L.v]
        k = len(o.v); o.v += L.v; o.c += L.c; o.f += [tuple(i + k for i in f) for f in L.f]; o.m += L.m; o.sm += L.sm; o.uv += L.uv; out("krate1" + "_b" * b, o.make("krate"))
    # bilog na parachute, 18 hati
    o = Obj(); N, S, RR, H = 18, 5, 4.6, 7.4; rows = []
    for i in range(13):
        t = i / 12; el = math.pi / 2 * (1 - t) ** .92; r = RR * math.cos(el * .985) if i else .26; r *= 1 - .10 * max(0, t - .8) / .2; y = H + 2.7 * math.sin(el) - .25 * max(0, t - .85) / .15; row = []
        for j in range(N * S): a = j / (N * S) * math.tau; e = abs(math.sin(j / S * math.pi)); row.append((r * (1 + .055 * e * t) * math.sin(a), y + .20 * e * math.sin(math.pi * min(1, t * 1.05)) * t - .16 * (1 - e) * max(0, t - .9) * 10 * .5, r * (1 + .055 * e * t) * math.cos(a)))
        rows.append(row)
    o.grid(rows, "chute", close=True, col=lambda i, j: ((.72, .07, .05) if (j // S) % 2 else (.93, .91, .85)) if i < 11 else (.10, .16, .34))
    for k in range(N): a = k / N * math.tau; p = rows[-1][k * S]; sx, sz = (1 if math.sin(a) >= 0 else -1), (1 if math.cos(a) >= 0 else -1); o.tube(p, (sx * .10, 2.9, sz * .10), .010, "dark", seg=3, caps=False)
    for sx in (-1, 1):
        for sz in (-1, 1): o.tube((sx * .10, 2.9, sz * .10), (sx * .70, 1.16, sz * .52), .016, "burlap", (.62, .07, .05), 5, caps=False)
    o.tube((0, 2.82, 0), (0, 2.98, 0), .16, "steel", K, 12); out("krate_p", o.make("chute", False))
reset(); A = sys.argv[1:] or ["plane", "chute", "benda", "wear", "loot", "tupi", "krates"]
if "plane" in A: plane()
if "chute" in A: chute()
if "benda" in A: benda()
if "wear" in A: [wear(n, [n]) for n in ([x[5:] for x in A if x.startswith("wear=")] or ["lakan", "dagitab", "bantay", "panday", "tala", "amihan", "liwayway", "bituin", "kidlat", "sinag"])]
if "loot" in A: loot()
if "tupi" in A: tupi()
if "krates" in A: krates()
