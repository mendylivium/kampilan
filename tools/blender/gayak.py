"""Gayak ng mga tauhan: hubog ng katawan ayon sa lahi, edad at bigat; balbas at semi-kalbo; sombrero, salamin, guwantes, tuhuran, sinturon, bupanda.
Ang mga "balot" ay kinokopya mula sa damit o balat kaya kasabay nilang gumagalaw ito; ang matitigas na gamit ay nakakabit sa iisang buto."""
import sys, os; sys.path.insert(0, os.path.dirname(__file__))
from mhfit import *; import random
V3 = Vector; TAU = math.tau
def hugis(sex, race, age=0., muscle=0., weight=0., ideal=.45):
    """Mga target ng MakeHuman. race = dict(asian=, african=, caucasian=); age 0 bata - 1 matanda; muscle at weight -1 hanggang 1"""
    T = {}; add = lambda k, v: v and T.__setitem__(k, T.get(k, 0) + v); s = {"m": "male", "f": "female"}[sex]; t = sum(race.values()); tri = lambda x: (("min", max(0, -x)), ("average", 1 - abs(x)), ("max", max(0, x)))
    for a, ka in (("young", 1 - age), ("old", age)):
        for r, k in race.items(): add(f"macrodetails/{r}-{s}-{a}", k / t * ka)
        for m, km in tri(muscle):
            for w, kw in tri(weight): add(f"macrodetails/universal-{s}-{a}-{m}muscle-{w}weight", km * kw * ka)
        add(f"macrodetails/proportions/{s}-{a}-averagemuscle-averageweight-idealproportions", ideal * ka)
    return T
def link(me, name, material):
    if not me.materials: me.materials.append(mat(material))
    o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o); [setattr(p, "use_smooth", True) for p in me.polygons]; return o
def isocut(bm, f):
    """Hatiin ang mga tatsulok sa f = 0 at alisin ang labas (f < 0)"""
    bmesh.ops.triangulate(bm, faces=bm.faces); val = {v: f(v.co) for v in bm.verts}
    for v, x in val.items():
        if abs(x) < 1e-6: val[v] = 1e-6
    new = set()
    for e in list(bm.edges):
        a, b = e.verts
        if val[a] * val[b] < 0: v = bmesh.utils.edge_split(e, a, val[a] / (val[a] - val[b]))[1]; val[v] = 0.; new.add(v)
    for q in list(bm.faces):
        v = [x for x in q.verts if x in new]
        if len(v) == 2 and not any(v[1] in e.verts for e in v[0].link_edges): bmesh.utils.face_split(q, v[0], v[1])
    bmesh.ops.delete(bm, geom=[q for q in bm.faces if sum(val.get(v, 0) for v in q.verts) < 0], context="FACES"); bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
def balot(src, f, off, material, name="balot", rim=True, relax=0, sub=0, bump=None):
    """Kopya ng bahagi ng `src` kung saan f(co) > 0, inilabas nang `off` metro, may kapal ang gilid."""
    me = src.data.copy(); o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o)
    for g in src.vertex_groups: o.vertex_groups.new(name=g.name)
    bm = bmesh.new(); bm.from_mesh(me); isocut(bm, f)
    if sub: bmesh.ops.subdivide_edges(bm, edges=bm.edges[:], cuts=sub, use_grid_fill=True); bmesh.ops.triangulate(bm, faces=bm.faces)
    for _ in range(relax): bmesh.ops.smooth_vert(bm, verts=[v for v in bm.verts if not v.is_boundary], factor=.5, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    bm.normal_update(); N_ = {v: v.normal.copy() for v in bm.verts}; base = {v: v.co.copy() for v in bm.verts}; B = [e for e in bm.edges if e.is_boundary]
    for v in bm.verts: k = off(v.co) if callable(off) else off; v.co = v.co + N_[v] * (k + (bump(base[v]) if bump else 0))
    if rim and B:
        r = bmesh.ops.extrude_edge_only(bm, edges=B)["geom"]; nv = [v for v in r if isinstance(v, bmesh.types.BMVert)]
        for v in nv:
            m = min((w for e in v.link_edges for w in [e.other_vert(v)] if w in base), key=lambda w: (w.co - v.co).length); v.co = base[m] - N_[m] * .002
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces) if False else None
    for q in bm.faces: q.material_index = 0; q.smooth = True
    bm.to_mesh(me); bm.free(); me.materials.clear(); me.materials.append(mat(material)); return o
def bigkis(o, W):
    """Weights ng matigas na gamit: {buto: timbang} o function(co) -> dict"""
    o.vertex_groups.clear()
    for v in o.data.vertices:
        for b, k in (W(v.co) if callable(W) else W).items(): (o.vertex_groups.get(b) or o.vertex_groups.new(name=b)).add([v.index], k, "REPLACE")
    if not o.data.uv_layers: box = bmesh.new(); box.from_mesh(o.data); box_uv(box, .4); box.to_mesh(o.data); box.free()
    o.data.uv_layers[0].name = "UVMap"; return o
def grid(P, material, name="g", close_u=False, close_v=False):
    n, m = len(P), len(P[0]); bm = bmesh.new(); vs = [[bm.verts.new(p) for p in r] for r in P]; l = bm.loops.layers.uv.new("UVMap")
    for i in range(n if close_u else n - 1):
        for j in range(m if close_v else m - 1):
            q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]; c = [vs[a % n][b % m] for a, b in q]
            if len({v for v in c}) < 4 or len({tuple(round(x, 6) for x in v.co) for v in c}) < 3: continue
            try: f = bm.faces.new(c)
            except ValueError: continue
            for lp, (a, b) in zip(f.loops, q): lp[l].uv = (b / m, a / n)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); me = bpy.data.meshes.new(name); bm.to_mesh(me); bm.free(); return link(me, name, material)
def tubo(pts, r, material, seg=10, close=False, name="t", flat=1.):
    """Tubo sa kahabaan ng mga punto; flat < 1 = sapad"""
    P = [V3(p) for p in pts]; n = len(P); R = []; up = V3((0, 0, 1))
    for i in range(n):
        d = (P[(i + 1) % n] - P[i - 1]) if close else (P[min(i + 1, n - 1)] - P[max(i - 1, 0)]); d.normalize(); a = d.cross(up)
        if a.length < .05: a = d.cross(V3((0, 1, 0)))
        a.normalize(); b = a.cross(d).normalized(); k = r(i / max(n - 1, 1)) if callable(r) else r; R.append([P[i] + (a * math.cos(t) * k * flat + b * math.sin(t) * k) for t in (TAU * j / seg for j in range(seg))])
    if not close: R = [[P[0]] * seg] + R + [[P[-1]] * seg]
    return grid(R, material, name, close_u=close, close_v=True)
def kahon(c, s, material, rot=None, bev=.006, name="k"):
    o = box([-x / 2 for x in s], [x / 2 for x in s], material, bev, 3, name); o.data.transform(Matrix.Translation(c) @ (rot or Matrix.Identity(3)).to_4x4()); return o
def pinto(o, co, off=.0): return o
def paligid(co, z, dz, n=48, y0=0., pad=0.):
    """Balangkas ng katawan sa taas na z (matambok): listahan ng (x, y)"""
    P = co[np.abs(co[:, 2] - z) < dz][:, :2]; A = np.linspace(0, TAU, n, endpoint=False); D = np.stack([np.sin(A), np.cos(A)], 1); H = (P @ D.T).max(0) + pad   # support function
    out = []
    for i in range(n):  # sagutan ng dalawang magkatabing tangent
        a, b = i, (i + 1) % n; M = np.array([D[a], D[b]]); out.append(np.linalg.solve(M, [H[a], H[b]]))
    return [tuple(p) for p in out]
def verts(objs): return np.array([v.co[:] for o in objs for v in o.data.vertices])
# ---------------------------------------------------------------- ulo
class Ulo:
    def __init__(s, h, body):
        s.h = h; s.e = V3(h.bones["eye.R"][0]); s.e.x = abs(s.e.x); hd = V3(h.bones["head"][0]); s.head = hd; co = h.co[:13380]; m = co[co[:, 2] > hd.z + .03]; s.top = m[:, 2].max(); up = m[m[:, 2] > s.e.z + .035]; s.x = np.abs(up[:, 0]).max(); s.y0, s.y1 = up[:, 1].min(), up[:, 1].max(); s.cy = (s.y0 + s.y1) / 2; s.ry = (s.y1 - s.y0) / 2; s.body = body
    def dome(s, z0, z1, pad, top, n=36, k=9, p=2.3):
        """Mga singsing ng simboryo ng sombrero: mula gilid (function ng anggulo; 0 = harap) hanggang tuktok"""
        R = []
        for i in range(k + 1):
            t = i / k; r = []
            for j in range(n):
                a = TAU * j / n; f = math.cos(a); e0 = z0 * max(f, 0) + z1 * max(-f, 0) + (z0 + z1) / 2 * (1 - abs(f)); q = (1 - t ** p) ** (1 / p) if t < 1 else 0; r.append(V3((math.sin(a) * (s.x + pad) * q, s.cy + math.cos(a) * (s.ry + pad) * q, e0 + (top - e0) * t)))
            R.append(r)
        return R
def itago(hair, U, f):
    """Alisin ang buhok na nasa ilalim ng sombrero"""
    bm = bmesh.new(); bm.from_mesh(hair.data); isocut(bm, lambda c: -f(c)); bm.to_mesh(hair.data); bm.free()
def sombrero(U, kind, m, hair, m2=None):
    e = U.e.z; out = []
    if kind == "cap":
        z0, z1 = e + .052, e + .012; D = U.dome(z0, z1, .010, U.top + .016, p=2.5); out.append(grid(D, m, close_v=True)); r = []
        for q, dy, dz, w in ((.985, -.012, .004, .97), (1.0, .018, .000, 1.), (1.0, .046, -.007, .97), (.97, .066, -.014, .90), (.965, .069, -.017, .885), (.95, .060, -.018, .87), (.98, .018, -.005, .97), (.97, -.012, -.001, .96)):
            row = []
            for j in range(17): t = (j / 16 - .5) * 2; a = t * 1.12; ext = max(0, 1 - abs(t) ** 2.6); row.append(V3((math.sin(a) * (U.x + .010) * w, U.cy + math.cos(a) * (U.ry + .010) * .99 + (dy * ext if dy > 0 else dy), z0 + dz * (1 if dy <= 0 else ext) - .024 * t * t * (1 if dy > 0 else .5) + .003)))
            r.append(row)
        out.append(grid(r, m2 or m)); out.append(kahon(V3((0, U.cy, U.top + .017)), (.014, .014, .006), m2 or m, bev=.003)); f = lambda c: c.z - (z0 + (z1 - z0) * min(max((U.cy + U.ry - c.y) / (2 * U.ry), 0), 1)) - .004
    elif kind == "bucket":
        z0, z1 = e + .050, e + .026; D = U.dome(z0, z1, .012, U.top + .014, p=3.4); out.append(grid(D, m, close_v=True)); R = []
        for ex, dz in ((.010, .002), (.030, -.014), (.058, -.034), (.060, -.037), (.056, -.036), (.028, -.018), (.006, -.003)):
            row = []
            for j in range(36): a = TAU * j / 36; f_ = math.cos(a); z_ = z0 * max(f_, 0) + z1 * max(-f_, 0) + (z0 + z1) / 2 * (1 - abs(f_)); wob = .004 * math.sin(3 * a + 1) + .003 * math.sin(5 * a); row.append(V3((math.sin(a) * (U.x + .012 + ex), U.cy + math.cos(a) * (U.ry + .012 + ex), z_ + dz * (1 + .25 * math.sin(2 * a)) + (wob if ex > .02 else 0))))
            R.append(row)
        out.append(grid(R, m, close_v=True)); B = U.dome(z0 + .006, z1 + .006, .0145, U.top + .5, k=1, p=2); out.append(grid([B[0], [v + V3((0, 0, .022)) for v in B[0]]], m2 or m, close_v=True)); f = lambda c: c.z - z1 - .006
    elif kind == "band":
        def ring(pad, z): return [V3((math.sin(a) * (U.x + pad), U.cy + math.cos(a) * (U.ry + pad), z(math.cos(a)))) for a in (TAU * j / 40 for j in range(40))]
        z = lambda f_: e + .062 + .010 * f_; H = .021; pad = hair if isinstance(hair, float) else .007; out.append(grid([ring(pad - .008, lambda f_: z(f_) - H), ring(pad, lambda f_: z(f_) - H), ring(pad + .003, lambda f_: z(f_) - H * .6), ring(pad + .003, lambda f_: z(f_) + H * .6), ring(pad - .002, lambda f_: z(f_) + H), ring(pad - .012, lambda f_: z(f_) + H)], m, close_v=True)); [setattr(o, 'name', 'hat') for o in out]; return out
    elif kind == "panyo":   # bandana na nakatali sa likod
        z0, z1 = e + .058, e + .004; D = U.dome(z0, z1, .008, U.top + .012, k=10, n=40, p=2.2); rnd = random.Random(4)
        for i, r in enumerate(D):
            for j, v in enumerate(r): v.z += .0025 * math.sin(j * 1.9 + i * 1.3) * (i > 0); v.xy = V3((v.x, v.y - U.cy)).xy * (1 + .010 * math.sin(j * 2.7 - i * .9)) + V3((0, U.cy)).xy
        out.append(grid(D, m, close_v=True)); k = V3((0, U.y0 - .012, z1 + .010)); out.append(kahon(k, (.026, .020, .022), m, bev=.007))
        for s in (-1, 1): out.append(tubo([k, k + V3((s * .018, -.012, -.025)), k + V3((s * .030, -.014, -.065)), k + V3((s * .034, -.006, -.105))], lambda t: .013 * (1 - .4 * t), m, 8, flat=.25))
        f = lambda c: c.z - (z0 + (z1 - z0) * min(max((U.cy + U.ry - c.y) / (2 * U.ry), 0), 1)) - .002
    if hair is not None: itago(hair, U, f)
    for o in out: o.name = 'hat'
    return out
def salamin(U, kind, frame, lens):
    """Salamin sa mata: bilog, parisukat, o pang-araw"""
    e = U.e; out = []; y = e.y + .033; w, hh, pw, th = dict(bilog=(.0225, .0215, 2., .0014), kanto=(.0255, .0185, 3.6, .0020), araw=(.0290, .0200, 3.2, .0017))[kind]; cx = e.x + .0015; z = e.z - (.002 if kind != "araw" else .004)
    def loop(s, k=1., dy=0.):
        P = []
        for j in range(28): a = TAU * j / 28; c, q = math.cos(a), math.sin(a); g = (abs(c) ** pw + abs(q) ** pw) ** (-1 / pw); X = c * g * w * k; Z = q * g * hh * k; P.append(V3((s * cx + X, y + dy - .010 * ((s * X + cx) / .055) ** 2 * (1.6 if kind == "araw" else 1), z + Z + (.0 if kind != "araw" else -.0015 * s * X / .02))))
        return P
    for s in (-1, 1):
        L_ = loop(s); out.append(tubo(L_, th, frame, 6, close=True)); c = sum(L_, V3()) / len(L_); I = loop(s, .97); lens and out.append(grid([I, [c + (p - c) * .5 + V3((0, .0012, 0)) for p in I], [c + V3((0, .0016, 0))] * len(I)], lens, close_v=True))
        a = V3((s * (cx + w * .98), y - .012, z + .006)); ear = V3((s * (U.x - .004), e.y - .085, e.z + .004)); out.append(tubo([a, a + V3((s * .004, -.010, 0)), V3((s * (U.x + .001), e.y - .030, e.z + .006)), ear, ear + V3((-s * .004, -.018, -.022))], .0019, frame, 5, flat=.7))
    out.append(tubo([V3((-cx + w * .96, y - .0005, z + .004)), V3((0, y + .003, z + .008)), V3((cx - w * .96, y - .0005, z + .004))], th * 1.1, frame, 6)); return out
def balahibo(U, body, f, haba, name="balbas", patong=3):
    """Maikling balahibo: ilang patong ng balat na may butas-butas na larawan (dulong kanan sa baba ng atlas ng buhok)"""
    out = []
    for k in range(patong):
        o = balot(body, lambda c, k=k: f(c) - .0022 * k, lambda c: .0006 + haba * (k + 1) / patong * min(1, max(0, f(c)) / .012), "hair", name, rim=False); l = o.data.uv_layers[0].data; W, H, mw, mh = .050, .030, .008, .006
        for p in o.data.polygons:
            uv = [(math.atan2(o.data.vertices[i].co.x, o.data.vertices[i].co.y - U.cy) * .085 + .01 * k * 0, o.data.vertices[i].co.z) for i in p.vertices]; u0 = uv[0][0]; uv = [(u + (TAU * .085 if u - u0 < -.2 else -TAU * .085 if u - u0 > .2 else 0), v) for u, v in uv]; cu, cv = sum(u for u, _ in uv) / len(uv), sum(v for _, v in uv) / len(uv); fu, fv = math.floor(cu / W) * W, math.floor(cv / H) * H
            for i, (u, v) in zip(p.loop_indices, uv): a = min(max((u - fu + mw) / (W + 2 * mw), 0), 1); b = min(max((v - fv + mh) / (H + 2 * mh), 0), 1); l[i].uv = (.75 + a * .25, 1 - .5 - (k + 1 - b) * .5 / 3)
        out.append(o)
    return out
def balahibo_tex(A, dye, dami=1.):
    """Iguhit ang tatlong patong ng balahibo sa atlas A (2048, BGRA float); paulit-ulit ang disenyo bawat 5 x 3 sm"""
    W, H, mw, mh = .050, .030, .008, .006; pw, ph = 512, 341; sx, sy = pw / (W + 2 * mw), ph / (H + 2 * mh); rnd = np.random.default_rng(3); n = int(1700 * dami); P = rnd.random((n, 2)) * (W, H); tone = .5 + 1.6 * rnd.random(n) ** 2; ln = rnd.random(n); c = np.array(dye[::-1], np.float32) / 255
    for k in range(3):
        im = np.zeros((ph, pw, 4), np.float32); im[..., :3] = c
        for (x, y), t, q in zip(P, tone, ln):
            if q < (0, .22, .55)[k]: continue
            for ox in (-W, 0, W):
                for oy in (-H, 0, H):
                    u, v = (x + ox + mw) * sx, ph - (y + oy + mh) * sy
                    if -6 < u < pw + 6 and -6 < v < ph + 6: r = (1.7, 1.4, 1.1)[k]; cv2.ellipse(im, ((float(u), float(v)), (r * 1.9, r * 7), float((q - .5) * 60)), (*[float(z * t) for z in c], 1.), -1)
        y0 = 1024 + int(k * 1024 / 3); A[y0:y0 + ph, 1536:2048] = im
import cv2
# ---------------------------------------------------------------- katawan
def sinturon(co, z, m, buckle, B, w=.036, pad=.002, bulsa=(), slope=0.):
    """Sinturon na may bulsa: bulsa = [(anggulo, lapad, taas, kapal, materyal)]; anggulo 0 = harap, positibo = kanan ng tauhan"""
    P = paligid(co, z, .03, 48, pad=pad); W = {"pelvis": .82, "spine": .18}; Q = lambda e, dz: [V3((x * (1 + e / math.hypot(x, y)), y * (1 + e / math.hypot(x, y)), z + dz + slope * y)) for x, y in P]
    out = [bigkis(grid([Q(-.006, -w / 2), Q(0, -w / 2), Q(.0035, -w * .38), Q(.0035, w * .38), Q(0, w / 2), Q(-.006, w / 2)], m, close_v=True), W)]
    def at(a):
        d = V3((math.sin(a), math.cos(a), 0)); k = max(range(len(P)), key=lambda i: V3((*P[i], 0)).normalized().dot(d)); p = V3((*P[k], z)); q = V3((*P[(k + 1) % len(P)], z)) - V3((*P[k - 1], z)); nrm = V3((q.y, -q.x, 0)).normalized(); nrm = nrm if nrm.dot(d) > 0 else -nrm; return p, nrm
    def rot(n): x = n.cross(V3((0, 0, 1))).normalized(); return Matrix((x, n, V3((0, 0, 1)))).transposed()
    if buckle: p, n = at(0.); out.append(bigkis(kahon(p + n * .005, (.052, .010, w * 1.12), buckle, rot(n), .003), W))
    for a, lw, ht, th, mm in bulsa:
        p, n = at(a); c = p + n * (.004 + th / 2) + V3((0, 0, w * .35 - ht / 2)); out.append(bigkis(kahon(c, (lw, th, ht), mm, rot(n), min(.008, th * .3)), W)); out.append(bigkis(kahon(c + V3((0, 0, ht * .30)) + n * .002, (lw * 1.03, th * 1.04, ht * .42), mm, rot(n), min(.006, th * .3)), W))
    return out
def biyas(B, a, b): p, q = B[a][0], B[b][0]; d = (q - p); return p, d.normalized(), d.length
def guwantes(body, B, m, daliri=True, haba=.03):
    """Guwantes: hanggang gitna ng daliri kung daliri=True"""
    out = []
    for s in "rl":
        w = B[f"hand_{s}"][0]; d = (B[f"f31_{s}"][0] - B[f"fore_{s}"][0]).normalized(); tips = [(B[f"f{k}2_{s}"][0].lerp(B[f"f{k}2_{s}"][1], .30), (B[f"f{k}2_{s}"][1] - B[f"f{k}2_{s}"][0]).normalized(), B[f"f{k}1_{s}"][0]) for k in range(1, 6)]
        def f(c, w=w, d=d, tips=tips):
            if (c - w).length > .26: return -1.
            x = (c - w).dot(d) + haba
            if daliri:
                j = min(range(5), key=lambda i: (c - (tips[i][0] + tips[i][1] * max(-.05, min(.05, (c - tips[i][0]).dot(tips[i][1]))))).length); x = min(x, -(c - tips[j][0]).dot(tips[j][1]))
            return x
        out.append(balot(body, f, .0022, m, "guwantes"))
    return out
def braso(body, B, m, sides="r", a=.0, b=1., off=.002):
    """Manggas o benda sa braso, mula a hanggang b ng bisig (siko = 0, pulso = 1)"""
    out = []
    for s in sides:
        p, d, l = biyas(B, f"fore_{s}", f"hand_{s}"); q = B[f"arm_{s}"][0]; e = (p - q).normalized(); L_ = (p - q).length
        def f(c, p=p, d=d, l=l, q=q, e=e, L_=L_):
            t = (c - p).dot(d); r = ((c - p) - d * t).length
            if t < 0: u = (c - p).dot(e); r = ((c - p) - e * u).length; t = min(u, t) if u < 0 else 0
            return -1. if r > .11 else min(t - a * l, b * l - t)
        out.append(balot(body, f, off, m, "manggas"))
    return out
def tuhuran(pants, B, m, m2, sides="rl"):
    out = []
    for s in sides:
        k = B[f"shin_{s}"][0]; C = verts([pants]); X = C[(np.abs(C[:, 2] - k.z) < .03) & (np.abs(C[:, 0] - k.x) < .11)]; y1 = X[:, 1].max(); cx = (X[:, 0].min() + X[:, 0].max()) / 2; f = lambda c, r=1.: 1 - ((c.x - cx) / (.066 * r)) ** 4 - ((c.z - k.z) / (.088 * r)) ** 4 if c.y > y1 - .075 and abs(c.x - cx) < .1 else -1.
        out.append(balot(pants, lambda c: f(c) * .02, lambda c: .010 + .010 * max(0, f(c)) ** .5, m, "tuhuran", relax=6)); g = lambda c: (1 - ((c.x - cx) / .048) ** 4 - ((c.z - k.z) / .058) ** 4) * .02 if c.y > y1 - .06 and abs(c.x - cx) < .1 else -1.; out.append(balot(pants, g, lambda c: .021 + .35 * max(0, g(c)), m2, "takip", relax=10))
        for dz in (-.050, .050):   # tali
            r = lambda c, z=k.z + dz: .011 - abs(c.z - z) if abs(c.x - cx) < .12 else -1.; out.append(balot(pants, r, .0045, m, "tali"))
    return out
def holster(pants, B, m, m2, s="r"):
    p, d, l = biyas(B, f"thigh_{s}", f"shin_{s}"); c = p + d * l * .42; C = verts([pants]); sg = 1 if c.x > 0 else -1; q = C[(np.abs(C[:, 2] - c.z) < .02) & (C[:, 0] * sg > 0)]; x = (q[:, 0] * sg).max() * sg; W = {f"thigh_{s}": 1.}; o = V3((x + sg * .016, c.y, c.z)); tilt = Matrix.Rotation(-sg * .10, 3, "Y")
    out = [bigkis(kahon(o, (.030, .085, .150), m, tilt, .010), W), bigkis(kahon(o + V3((sg * .004, .012, .085)), (.026, .040, .055), m2, tilt @ Matrix.Rotation(.35, 3, "X"), .008), W), bigkis(kahon(o + V3((sg * .012, 0, -.01)), (.014, .060, .035), m, tilt, .004), W)]
    for dz in (.035, -.045): out.append(balot(pants, lambda c_, z=c.z + dz: .013 - abs(c_.z - z) if c_.x * sg > .0 else -1., .004, m, "tali"))
    return out
def bupanda(h, m, B, laki=1., n=3, buhol=True):
    """Makapal na telang nakaikot sa leeg"""
    nk = B["neck"][0]; up = (B["head"][0] - nk); co = h.co[:13380]; out = []; W = lambda c: {"neck": .45, "chest": .55} if c.z > nk.z + .01 else {"chest": 1.}
    for i in range(n):
        t = .04 + .30 * i / max(n - 1, 1); c = nk + up * t; S = co[(np.abs(co[:, 2] - c.z) < .012) & (np.abs(co[:, 0]) < .085)]; rx = np.abs(S[:, 0]).max() + (.016 + .010 * (n - 1 - i)) * laki; y0, y1 = S[:, 1].min(), min(S[:, 1].max(), c.y + .058);   # huwag isama ang baba
        cy, ry = (y0 + y1) / 2, (y1 - y0) / 2 + (.020 + .008 * (n - 1 - i)) * laki; P = [V3((math.sin(a) * rx, cy + math.cos(a) * ry, c.z - (.026 * math.cos(a) if math.cos(a) > 0 else .012 * math.cos(a)) * (1.4 - .2 * i) + .006 * math.sin(2 * a + i * 2))) for a in (TAU * j / 40 for j in range(40))]
        o = tubo(P, lambda u, i=i: (.021 + .004 * math.sin(u * 31 + i * 2) + .003 * math.sin(u * 53)) * laki, m, 12, close=True, flat=.8 if laki > .7 else .5); out.append(bigkis(o, W))
    if buhol:   # tatsulok sa dibdib
        S = co[(np.abs(co[:, 0]) < .09) & (co[:, 1] > nk.y)]; front = lambda x, z: max((q[1] for q in S[(np.abs(S[:, 2] - z) < .015) & (np.abs(S[:, 0] - x) < .02)]), default=nk.y + .08); G_ = []
        for i in range(8): t = i / 7; z = nk.z + .025 - .15 * t; G_.append([V3((x, min(front(x, z), nk.y + .056 + .8 * (nk.z + .025 - z)) + .028 - .006 * t + .004 * math.sin(x * 90 + i), z)) for x in ((j / 8 - .5) * 2 * .092 * (1 - t) ** .8 for j in range(9))])
        out.append(bigkis(grid(G_, m), {"chest": 1.}))
    return out
def headset_leeg(h, m, m2, B):
    nk = B["neck"][0]; W = {"chest": .8, "neck": .2}; z = nk.z + .040; y = nk.y + .01; P = [V3((math.sin(a) * .088, y - .005 + math.cos(a) * .085, z + .014 * math.cos(a) * -1)) for a in np.linspace(math.radians(52), math.radians(308), 22)]; out = [bigkis(tubo(P, .0075, m, 8, flat=.7), W)]
    for s, p in ((1, P[0]), (-1, P[-1])):
        d = V3((s * .55, .55, -.25)).normalized(); out.append(bigkis(cyl(p - d * .004, p + d * .020, .033, m, seg=22, bevel=.004), W)); out.append(bigkis(cyl(p - d * .016, p - d * .002, .031, m2, seg=22, bevel=.005), W)); out.append(bigkis(cyl(p + d * .020, p + d * .0225, .020, m2, seg=18, bevel=.001), W))
    return out
def strap(top, B, m, w=.022, s=1, off=.004, buckle=None):
    """Pahilis na strap sa dibdib at likod, mula balikat hanggang balakang"""
    a = B[f"sho_{'l' if s > 0 else 'r'}"][0]; hp = B["pelvis"][0]; nk = B["neck"][0]; sx = 1 if a.x > 0 else -1; p0 = V3((sx * (abs(a.x) * .62), 0, nk.z - .01)); p1 = V3((-sx * .15, 0, hp.z + .05)); d = (p1 - p0).normalized(); n = V3((d.z, 0, -d.x)); f = lambda c: w - abs((V3((c.x, 0, c.z)) - p0).dot(n)) if -.03 < (V3((c.x, 0, c.z)) - p0).dot(d) < (p1 - p0).length else -1.; return [balot(top, f, off, m, "strap", relax=4)]

# ---- maiikling kasuotan
def pinakamalaki(o):
    """Itira lang ang pirasong nasa gitna ng katawan (tanggal ang naputol na braso)"""
    bm = bmesh.new(); bm.from_mesh(o.data); seen = set(); L = []
    for v0 in bm.verts:
        if v0 in seen: continue
        q, st = [v0], [v0]; seen.add(v0)
        while st:
            for e in st.pop().link_edges:
                for v in e.verts:
                    if v not in seen: seen.add(v); st.append(v); q.append(v)
        L.append(q)
    L.sort(key=lambda q: abs(sum(v.co.x for v in q) / len(q)) - len(q) * 1e-6); bmesh.ops.delete(bm, geom=[v for q in L[1:] for v in q], context="VERTS"); bm.to_mesh(o.data); bm.free(); return o
def tube(h, B, m, lo, hi, m2=None):
    """Tube top: makinis at nakaunat na tela sa paligid ng katawan. -> (mga piraso, f(co) > 0 kung natatakpan ang balat)"""
    from mathutils.kdtree import KDTree
    bb = h.mesh("body", "skin", "skin"); f = lambda c: min(hi + .03 - c.z, c.z - lo + .03) if abs(c.x) < .26 else -1.
    o = pinakamalaki(balot(bb, f, 0., m, "tube", rim=False)); gb = {x.index for x in o.vertex_groups if x.name.startswith(('upperarm', 'lowerarm', 'shoulder'))}; V = np.array([v.co[:] for v in o.data.vertices]); VT = V[[sum(x.weight for x in v.groups if x.group in gb) < .30 for v in o.data.vertices]]; V_ = VT; cy = (V[:, 1].min() + V[:, 1].max()) / 2; NA, NZ = 88, 34; Z = np.linspace(lo, hi, NZ); R = np.zeros((NZ, NA)); aa = np.linspace(-math.pi, math.pi, NA, endpoint=False)
    for i, z in enumerate(Z):   # balot (hull) ng katawan sa bawat taas
        P = V_[np.abs(V_[:, 2] - z) < .016][:, :2] - (0, cy); H = cv2.convexHull(P.astype(np.float32))[:, 0]
        for j, a in enumerate(aa): d = np.array((math.sin(a), math.cos(a))); n_ = np.roll(H, -1, 0) - H; N_ = np.stack((n_[:, 1], -n_[:, 0]), 1); c_ = (N_ * H).sum(1); N_ = N_ * np.sign(c_)[:, None]; c_ = np.abs(c_); q = N_ @ d; R[i, j] = (c_[q > 1e-9] / q[q > 1e-9]).min()
    W3 = np.concatenate([R] * 3, 1); S_ = cv2.GaussianBlur(W3, (0, 0), 4., borderType=cv2.BORDER_REPLICATE)[:, NA:2 * NA]; R = S_ + .006
    # hanay ng tela: tupi sa loob, laylayan, katawan, laylayan, tupi sa loob
    low = lambda a: .012 * max(0, -math.cos(a)); at = lambda k, z, e: [V3((math.sin(a) * (R[k, j] + e), cy + math.cos(a) * (R[k, j] + e), z - low(a) * (z - lo) / (hi - lo))) for j, a in enumerate(aa)]; rip = lambda j, z: 0
    hemw = .014; body = [at(0, lo + .006, -.009), at(0, lo, -.002), at(0, lo + .002, .001), at(0, lo + hemw, .001), at(0, lo + hemw + .002, -.0005)] + [at(i, Z[i], -.0005) for i in range(NZ) if lo + hemw + .004 < Z[i] < hi - hemw - .004] + [at(NZ - 1, hi - hemw - .002, -.0005), at(NZ - 1, hi - hemw, .001), at(NZ - 1, hi - .002, .001), at(NZ - 1, hi, -.002), at(NZ - 1, hi - .006, -.009)]
    def gawa(G_, mm, nm): return bigkis(grid(G_, mm, nm, close_v=True), W)
    g = {x.index: x.name for x in o.vertex_groups}; T = KDTree(len(V)); [T.insert(v.co, i) for i, v in enumerate(o.data.vertices)]; T.balance()
    def W(c):
        d = {}
        for q, i, r in T.find_n(c, 8):
            for x in o.data.vertices[i].groups: d[g[x.group]] = d.get(g[x.group], 0) + x.weight / (r + .004)
        t = sum(d.values()); return {k: x / t for k, x in d.items() if x / t > .02}
    out = [gawa(body, m, "tube")] if not m2 else [gawa(body[4:-4], m, "tube"), gawa(body[:5], m2, "tahi"), gawa(body[-5:], m2, "tahi")]
    for q in out:   # palabas ang mga mukha
        if sum((p.center - V3((0, cy, p.center.z))).dot(p.normal) for p in q.data.polygons) < 0: q.data.flip_normals()
    [bpy.data.objects.remove(q) for q in (bb, o)]
    def takip(c):
        a = math.atan2(c.x, c.y - cy); j = int(round((a + math.pi) / TAU * NA)) % NA; k = min(max(int(round((c.z - lo) / (hi - lo) * (NZ - 1))), 0), NZ - 1); return min(hi - low(a) - c.z, c.z - lo) if math.hypot(c.x, c.y - cy) < R[k, j] + .016 and hi + .02 > c.z else -1.
    return out, takip
def shorts(pants, B, k, luwag=.10):
    """Putulin ang pantalon sa k ng hita (0 = singit, 1 = tuhod), luwagan ang laylayan, at itupi papasok"""
    ax = {s: biyas(B, f"thigh_{s}", f"shin_{s}") for s in "rl"}; cut = ax["r"][0].z - (ax["r"][0].z - B["shin_r"][0].z) * k; z0 = ax["r"][0].z - .06; bm = bmesh.new(); bm.from_mesh(pants.data); isocut(bm, lambda c: c.z - cut - .06 * abs(c.x) + .010)
    def gitna(c): p, d, l = ax["r" if c.x * ax["r"][0].x > 0 else "l"]; return p + d * ((c.z - p.z) / d.z)
    for v in bm.verts:
        t = max(0., min(1., (z0 - v.co.z) / max(.03, z0 - cut)))
        if t > 0: g = gitna(v.co); d = V3((v.co.x - g.x, v.co.y - g.y, 0)); v.co += d * luwag * t ** 1.3 * (1 if d.x * v.co.x > 0 else .35)
    r = bmesh.ops.extrude_edge_only(bm, edges=[e for e in bm.edges if e.is_boundary and max(v.co.z for v in e.verts) < cut + .05])["geom"]
    for v in [v for v in r if isinstance(v, bmesh.types.BMVert)]: g = gitna(v.co); d = V3((v.co.x - g.x, v.co.y - g.y, 0)); v.co = v.co - d * (luwag / (1 + luwag) + .05) + V3((0, 0, .010))
    for q in bm.faces: q.smooth = True
    bm.to_mesh(pants.data); bm.free(); return cut
def laylayan(pants, cut, w=.022, m="pants"): return balot(pants, lambda c: min(cut + .06 * abs(c.x) - .010 + w - c.z, 1.) if c.z < cut + .06 else -1., .0022, m, "laylayan")
