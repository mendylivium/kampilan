"""Mga bahagi ng sundalo: katawan (MakeHuman), damit (cloth sim), bota, vest, helmet, gamit. Blender axes: +Y pasulong, +X kanan."""
import sys, os, math; sys.path.insert(0, os.path.dirname(__file__))
from human import *
from mathutils.bvhtree import BVHTree
from mathutils import noise as mn
V = Vector; TAU = math.tau
def bvh(o): dg = bpy.context.evaluated_depsgraph_get(); return BVHTree.FromObject(o, dg)
def ev(o): apply_mods(o); return o
def subsurf(o, n): m = o.modifiers.new("s", "SUBSURF"); m.levels = m.render_levels = n; return ev(o)
def smooth(o, it, f=.5, grp=None):
    m = o.modifiers.new("s", "SMOOTH"); m.iterations = it; m.factor = f
    if grp: m.vertex_group = grp
    return ev(o)
def remesh(o, v): m = o.modifiers.new("r", "REMESH"); m.mode = "VOXEL"; m.voxel_size = v; return ev(o)
def decimate(o, n):
    t = sum(len(p.vertices) - 2 for p in o.data.polygons)
    if t > n: m = o.modifiers.new("d", "DECIMATE"); m.ratio = n / t; ev(o)
    return o
def shade(o, a=180):
    for p in o.data.polygons: p.use_smooth = True
    o.data.set_sharp_from_angle(angle=math.radians(a)); return o
def offset(o, f):
    me = o.data; n = [v.normal.copy() for v in me.vertices]
    for v, k in zip(me.vertices, n): v.co += k * (f(v.co) if callable(f) else f)
    return o
def bump(x, c, w): return math.exp(-((x - c) / w) ** 2)

class Body:
    """Katawan na nakatayo nang tuwid ang mga paa; .bones = 16 buto ng laro."""
    def __init__(s, targets=SOLDIER, height=1.785, curl=(1, 1)):
        h = s.h = Human(targets, height); s.skin = h.mesh("body", "body", "skin"); s.tights = h.mesh("helper-tights", "tights", "camo"); s.eyes = [h.mesh(f"helper-{k}-eye", "eye_" + k, "eye") for k in "lr"]; rig = s.rig = h.rig(); all_ = [s.skin, s.tights, *s.eyes]; [bind(o, rig) for o in all_]
        for sd, k in ((1, "R"), (-1, "L")): pose(rig, {f"upperleg01.{k}": [((0, 1, 0), 4.6 * sd), ((0, 0, 1), 3 * sd)], f"foot.{k}": ((0, 1, 0), -4.2 * sd)})
        s.fingers(rig, "R", curl[0]); s.fingers(rig, "L", curl[1]); s.j = {n: (rig.pose.bones[n].head.copy(), rig.pose.bones[n].tail.copy()) for n in h.bones}; [ev(o) for o in all_]
        z = min(v.co.z for v in s.skin.data.vertices); s.z0 = z; [o.data.transform(Matrix.Translation((0, 0, -z))) for o in all_]; s.j = {n: (a - V((0, 0, z)), b - V((0, 0, z))) for n, (a, b) in s.j.items()}; bpy.data.objects.remove(rig)
    def fingers(s, rig, k, c):
        """Kapit: kurba ng mga daliri sa sariling axis ng bawat buto (x = pagbaluktot)."""
        if not c: return
        for f, a in ((2, (38, 62, 40)), (3, (46, 66, 42)), (4, (52, 66, 42)), (5, (56, 62, 40))):
            for i, d in enumerate(a):
                pb = rig.pose.bones[f"finger{f}-{i + 1}.{k}"]; h0, t0 = pb.head.copy(), pb.tail.copy(); w = rig.pose.bones[f"wrist.{k}"]; palm = s.palm(rig, k); d0 = (t0 - h0).normalized(); ax = d0.cross(palm).normalized(); pose(rig, {pb.name: (tuple(ax), d * c)})
        for i, d in ((1, 14), (2, 22), (3, 26)):
            pb = rig.pose.bones[f"finger1-{i}.{k}"]; d0 = (pb.tail - pb.head).normalized(); tgt = rig.pose.bones[f"finger3-2.{k}"].head - pb.head; ax = d0.cross(tgt).normalized(); pose(rig, {pb.name: (tuple(ax), d * c)})
    def palm(s, rig, k):
        """Direksyon na nakaharap ang palad (kung saan bumabaluktot ang mga daliri)."""
        p = lambda n: rig.pose.bones[n + "." + k].head; a = p("finger2-1") - p("wrist"); b = p("finger5-1") - p("wrist"); n = a.cross(b).normalized(); return n if k == "R" else -n
MAP = dict(pelvis="root pelvis spine05", spine="spine04 spine03", chest="spine02 spine01 breast clavicle neck01", arm="upperarm01 upperarm02", fore="lowerarm01 lowerarm02", thigh="upperleg01 upperleg02", shin="lowerleg01 lowerleg02", foot="foot toe", hand="wrist metacarpal finger")
def bone16(n):
    b, _, sd = n.partition("."); k = {"R": "_r", "L": "_l"}.get(sd, "")
    for t, names in MAP.items():
        if any(b.startswith(x) for x in names.split()): return [(t + (k if t in ("arm", "fore", "thigh", "shin", "foot", "hand") else ""), 1.)]
    if b == "shoulder01": return [("arm" + k, .55), ("chest", .45)]
    return [("head", 1.)]
def bones16(j):
    B = {"pelvis": (j["spine05"][0], j["spine04"][0], None), "spine": (j["spine04"][0], j["spine02"][0], "pelvis"), "chest": (j["spine02"][0], j["neck01"][0], "spine"), "head": (j["neck02"][0], j["head"][1], "chest")}
    for k, q in (("R", "r"), ("L", "l")):
        g = lambda n: j[f"{n}.{k}"][0]; B |= {f"arm_{q}": (g("upperarm01"), g("lowerarm01"), "chest"), f"fore_{q}": (g("lowerarm01"), g("wrist"), f"arm_{q}"), f"hand_{q}": (g("wrist"), g("finger3-1"), f"fore_{q}"), f"thigh_{q}": (g("upperleg01"), g("lowerleg01"), "pelvis"), f"shin_{q}": (g("lowerleg01"), g("foot"), f"thigh_{q}"), f"foot_{q}": (g("foot"), g("toe1-1"), f"shin_{q}")}
    return B
def uniform(b, frames=30, slack=.12, levels=2):
    """Damit na may totoong tupi: pinalaking tela na pinatakbo sa cloth solver sa ibabaw ng katawan."""
    o = b.tights; o.data = o.data.copy(); bm = bmesh.new(); bm.from_mesh(o.data); wr = [b.j[f"wrist.{k}"][0] for k in "LR"]
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.calc_center_median().z < .19], context="FACES"); bm.to_mesh(o.data); bm.free()
    def grow(p):
        z = p.z; arm = abs(p.x) > .22 and z > 1.0
        if arm: return .010
        return .012 + .016 * bump(z, .68, .22) + 0.010 * bump(z, .36, .12) + .014 * bump(z, .2, .07) + .004 * bump(z, 1.1, .15)
    offset(o, grow); smooth(o, 2); subsurf(o, levels); col = b.skin.copy(); col.data = b.skin.data.copy(); bpy.context.scene.collection.objects.link(col); cm = col.modifiers.new("c", "COLLISION"); cm.settings.thickness_outer = .004; cm.settings.cloth_friction = 30
    pin = o.vertex_groups.new(name="pin"); bm = bmesh.new(); bm.from_mesh(o.data); edge = {v.index for v in bm.verts if v.is_boundary}; bm.free()
    for v in o.data.vertices:
        z = v.co.z; w = 1. if v.index in edge else 0.
        w = max(w, bump(z, 1.015, .022) if abs(v.co.x) < .24 else 0, 1 if z < .205 else max(0, 1 - (z - .205) / .04), 1 if z > 1.5 else 0, .8 * max(0, min(1, (z - 1.40) / .05)) if abs(v.co.x) < .17 else 0)
        for q in wr: w = max(w, 1 - min(1, max(0, ((v.co - q).length - .05) / .03)))
        if w > .02: pin.add([v.index], min(w, 1), "REPLACE")
    c = o.modifiers.new("cloth", "CLOTH"); s = c.settings; s.quality = 7; s.mass = .25; s.tension_stiffness = 22; s.compression_stiffness = 22; s.shear_stiffness = 9; s.bending_stiffness = .35; s.tension_damping = 8; s.air_damping = 2; s.vertex_group_mass = "pin"; s.pin_stiffness = 1; s.shrink_min = -slack; s.shrink_max = -slack
    c.collision_settings.use_collision = True; c.collision_settings.distance_min = .004; c.collision_settings.collision_quality = 3; c.collision_settings.use_self_collision = False; c.point_cache.frame_start = 1; c.point_cache.frame_end = frames; S = bpy.context.scene; S.frame_start = 1; S.frame_end = frames; S.gravity = (0, 0, -2.6)
    for f in range(1, frames + 1): S.frame_set(f)
    ev(o); bpy.data.objects.remove(col); return smooth(o, 1, .35)

# ---------- pangkalahatang hugis
def new(bm, name, material, bone=None, a=180): o = obj_from_bm(bm, name, material, a); o["bone"] = bone or ""; return o
def bone(o, b): o["bone"] = b; return o
def soft(size, material, r=.012, puff=0., bone=None, n=(7, 5, 7), sag=.0, seed=0):
    """Kahong malambot ang kanto; puff = umbok sa harap (+Y); sag = kusot ng tela."""
    h = V(size) / 2; bm = bmesh.new(); r = min(r, *(x * .98 for x in h)); W = {}
    def vert(p):
        k = tuple(round(x, 5) for x in p)
        if k in W: return W[k]
        q = V((p[0] * h.x, p[1] * h.y, p[2] * h.z)); i = V([max(-(h[a] - r), min(h[a] - r, q[a])) for a in range(3)]); d = q - i; q = i + d.normalized() * r if d.length > 1e-7 else q
        if p[1] > .5: q.y += puff * (1 - p[0] ** 2) * (1 - p[2] ** 2)
        if sag: q += V((mn.noise(q * 32 + V((seed, 0, 0))), mn.noise(q * 27 + V((0, seed, 5))), mn.noise(q * 30 + V((3, 0, seed))))) * sag
        W[k] = bm.verts.new(q); return W[k]
    c = lambda t: math.sin(t * math.pi / 2)   # mas siksik sa kanto
    for ax in range(3):
        u, v = [i for i in range(3) if i != ax]
        for sd in (-1, 1):
            for i in range(n[u]):
                for j in range(n[v]):
                    f = []
                    for a, b in ((0, 0), (1, 0), (1, 1), (0, 1)): p = [0, 0, 0]; p[ax] = sd; p[u] = c(-1 + 2 * (i + a) / n[u]); p[v] = c(-1 + 2 * (j + b) / n[v]); f.append(vert(p))
                    bm.faces.new(f if (sd > 0) ^ (ax == 1) else f[::-1])
    return new(bm, "soft", material, bone)
def ribbon(pts, nrm, w, t, material, bone=None, closed=False, bev=.0):
    """Sinturon/strap sa kahabaan ng mga punto."""
    bm = bmesh.new(); R = []; n = len(pts)
    for i in range(n):
        d = (V(pts[(i + 1) % n if closed else min(i + 1, n - 1)]) - V(pts[i - 1 if closed else max(i - 1, 0)])).normalized(); N = V(nrm[i]); N = (N - d * N.dot(d)).normalized(); s = d.cross(N); p = V(pts[i]); R.append([bm.verts.new(p + s * a * w / 2 + N * b * t) for a, b in ((-1, 0), (1, 0), (1, .7), (.86, 1), (-.86, 1), (-1, .7))])
    for i in range(n if closed else n - 1):
        a, b = R[i], R[(i + 1) % n]; [bm.faces.new((a[k], a[(k + 1) % 6], b[(k + 1) % 6], b[k])) for k in range(6)]
    if not closed: bm.faces.new(R[0][::-1]); bm.faces.new(R[-1])
    return new(bm, "ribbon", material, bone, 40)
def tube(pts, r, material, bone=None, seg=8):
    bm = bmesh.new(); R = []; n = len(pts); up = V((.3, .2, 1))
    for i in range(n): d = (V(pts[min(i + 1, n - 1)]) - V(pts[max(i - 1, 0)])).normalized(); a = d.cross(up).normalized(); b = d.cross(a); rr = r[i] if hasattr(r, "__len__") else r; R.append([bm.verts.new(V(pts[i]) + (a * math.cos(k / seg * TAU) + b * math.sin(k / seg * TAU)) * rr) for k in range(seg)])
    for a, b in zip(R, R[1:]): [bm.faces.new((a[k], a[(k + 1) % seg], b[(k + 1) % seg], b[k])) for k in range(seg)]
    bm.faces.new(R[0][::-1]); bm.faces.new(R[-1]); return new(bm, "tube", material, bone)
def bez(*p, n=10):
    def f(t):
        q = [V(x) for x in p]
        while len(q) > 1: q = [a.lerp(b, t) for a, b in zip(q, q[1:])]
        return q[0]
    return [f(i / n) for i in range(n + 1)]
def move(o, m): o.data.transform(m); o.data.update(); return o
def frame(p, n, up=(0, 0, 1)):
    """Matrix: +Y ng bagay = n, +Z = pataas"""
    y = V(n).normalized(); x = y.cross(V(up)).normalized(); z = x.cross(y); return Matrix.Translation(V(p)) @ Matrix((x, y, z)).transposed().to_4x4()
def cast(T, o, d, miss=None): h = T.ray_cast(V(o), V(d).normalized(), 3.); return (h[0], h[1]) if h[0] else miss
def shell(T, c, rows, nt, lim, off, t, material, bone=None, folds=None, it=6, a0=0., a1=TAU, name="shell", up=0.):
    """Balot sa paligid ng z axis: rows = taas (0..1) -> z sa pamamagitan ng lim(theta, v)."""
    import numpy as np; full = a1 - a0 > 6.2; nn = nt if full else nt + 1; R = np.zeros((rows + 1, nn)); Z = np.zeros_like(R); A = [a0 + (a1 - a0) * k / nt for k in range(nn)]
    for i in range(rows + 1):
        for k, a in enumerate(A):
            z = lim(a, i / rows); d = V((math.cos(a), math.sin(a), up)); h = cast(T, V((c[0], c[1], z)) + d * 1.2, -d); R[i, k] = (h[0] - V((c[0], c[1], z))).length if h else np.nan; Z[i, k] = z
    m = np.nanmean(R); R = np.where(np.isnan(R), m, R)
    for _ in range(it): r0 = R; R = (R + np.roll(R, 1, 1) + np.roll(R, -1, 1) + np.vstack([R[:1], R[:-1]]) + np.vstack([R[1:], R[-1:]])) / 5; R = np.maximum(R, r0 - .004) if full else R
    bm = bmesh.new(); G = []
    for i in range(rows + 1): G.append([bm.verts.new(V((c[0], c[1], Z[i, k])) + V((math.cos(a), math.sin(a), up)) * (R[i, k] + off + (folds(a, i / rows) if folds else 0))) for k, a in enumerate(A)])
    for i in range(rows):
        for k in range(nn if full else nn - 1): q = (k + 1) % nn; bm.faces.new((G[i][k], G[i][q], G[i + 1][q], G[i + 1][k]))
    o = new(bm, name, material, bone); 
    if t: m = o.modifiers.new("s", "SOLIDIFY"); m.thickness = t; m.offset = 1; ev(o); shade(o, 50)
    return o
def panel(T, sgn, w, z0, z1, off, t, material, bone=None, nu=16, nv=18, it=30, yref=0.):
    """Plate carrier: hugis ng dibdib na pinakinis. w(v) = kalahating lapad."""
    import numpy as np; Y = np.zeros((nv + 1, nu + 1)); X = np.zeros_like(Y)
    for i in range(nv + 1):
        for k in range(nu + 1): x = (k / nu * 2 - 1) * w(i / nv); z = z0 + (z1 - z0) * i / nv; h = cast(T, (x, sgn * 1.5, z), (0, -sgn, 0)); X[i, k] = x; Y[i, k] = h[0].y * sgn if h else 0
    for _ in range(it): p = np.pad(Y, 1, mode="edge"); Y = np.maximum((p[1:-1, 1:-1] * 2 + p[:-2, 1:-1] + p[2:, 1:-1] + p[1:-1, :-2] + p[1:-1, 2:]) / 6, Y - .0015)
    bm = bmesh.new(); G = [[bm.verts.new((X[i, k], sgn * (Y[i, k] + off), z0 + (z1 - z0) * i / nv)) for k in range(nu + 1)] for i in range(nv + 1)]
    for i in range(nv):
        for k in range(nu): f = (G[i][k], G[i][k + 1], G[i + 1][k + 1], G[i + 1][k]); bm.faces.new(f if sgn < 0 else f[::-1])
    me = bpy.data.meshes.new("panel"); bm.normal_update(); bm.to_mesh(me); bm.free(); me.materials.append(mat(material)); o = bpy.data.objects.new("panel", me); bpy.context.scene.collection.objects.link(o); o["bone"] = bone or ""
    m = o.modifiers.new("s", "SOLIDIFY"); m.thickness = t; m.offset = 1; b = o.modifiers.new("b", "BEVEL"); b.width = .0075; b.segments = 3; b.angle_limit = math.radians(50); ev(o); return shade(o, 60)

# ---------- mga gamit
def boots(b):
    out = []
    for s, k, L in ((1, "r", "R"), (-1, "l", "L")):
        o = b.skin.copy(); o.data = b.skin.data.copy(); bpy.context.scene.collection.objects.link(o); bm = bmesh.new(); bm.from_mesh(o.data); bmesh.ops.delete(bm, geom=[v for v in bm.verts if v.co.z > .245 or v.co.x * s < 0 or abs(v.co.x) > .4], context="VERTS"); bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0); bm.to_mesh(o.data); bm.free(); o.data.materials.clear(); o.data.materials.append(mat("boot")); o.vertex_groups.clear()
        offset(o, lambda p: .0125 + .006 * bump(p.z, .03, .03)); remesh(o, .0055); smooth(o, 14, .5)
        for v in o.data.vertices: v.co.z = max(v.co.z, .012); v.co.z += .0
        offset(o, .003); T = bvh(o); xs = [v.co for v in o.data.vertices if v.co.z < .045]; cy0, cy1 = min(v.y for v in xs), max(v.y for v in xs)
        def edge(y): q = [v.x for v in xs if abs(v.y - y) < .012]; return (min(q), max(q)) if q else None
        bm = bmesh.new(); ring = []; n = 22; rows = [(cy0 + .004 + (cy1 - cy0 - .008) * (0.5 - .5 * math.cos(math.pi * i / n))) for i in range(n + 1)]; Lf, Rt = [], []
        for y in rows:
            e = edge(y) or (0, 0); Lf.append(V((e[0] - .003, y, 0))); Rt.append(V((e[1] + .003, y, 0)))
        pts = Rt + Lf[::-1]; heel = cy0 + .085; zb = lambda y: 0.
        lay = [(-.006, 0.), (0., .004), (.001, .022), (-.003, .03)]; G = []
        c = sum(pts, V()) / len(pts)
        for d, z in lay: G.append([bm.verts.new(p + (p - c).normalized() * d + V((0, 0, z + (.010 * max(0, min(1, (p.y - heel) / .01)) * max(0, min(1, (heel + .055 - p.y) / .02)) if z < .002 else 0)))) for p in pts])
        m = len(pts)
        for a, q in zip(G, G[1:]): [bm.faces.new((a[i], a[(i + 1) % m], q[(i + 1) % m], q[i])) for i in range(m)]
        bm.faces.new(G[0][::-1]); bm.faces.new(G[-1]); out += [bone(shade(o), "@leg"), new(bm, "sole", "rubber", f"foot_{k}", 45)]
        cx = (b.j[f"foot.{L}"][0].x); lace = []
        for i in range(8):
            t = i / 7; z = .085 + t * .13; y0 = cast(T, (cx, .6, z), (0, -1, 0))
            if not y0: continue
            for sd in (1, -1):
                P = []
                for q in range(6): x = cx + sd * (-.021 + .042 * q / 5); hh = cast(T, (x, .7, z + .016 * q / 5), (0, -1, -.15)); P.append((hh[0] + hh[1] * .003) if hh else V((x, y0[0].y, z)))
                lace.append(tube(P, .0021, "lace", "@leg", 6))
        out += lace; P, N = [], []
        for q in range(28): a = q / 28 * TAU; h = cast(T, V((cx, b.j[f"foot.{L}"][0].y - .012, .232)) + V((math.cos(a), math.sin(a), 0)) * .5, (-math.cos(a), -math.sin(a), 0)); (P.append(h[0] - h[1] * .004), N.append(h[1])) if h else 0
        out.append(ribbon(P, N, .028, .008, "nylon_dark", f"shin_{k}", True))
    return out
def gloves(b, material="glove"):
    out = []
    for s, k, L in ((1, "r", "R"), (-1, "l", "L")):
        w = b.j[f"wrist.{L}"][0]; f = b.j[f"finger3-1.{L}"][0]; d = (f - w).normalized(); o = b.skin.copy(); o.data = b.skin.data.copy(); bpy.context.scene.collection.objects.link(o); bm = bmesh.new(); bm.from_mesh(o.data)
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if v.co.x * s < .3 or (v.co - w).dot(d) < -.035], context="VERTS"); bm.to_mesh(o.data); bm.free(); o.data.materials.clear(); o.data.materials.append(mat(material)); offset(o, .0024); o["bone"] = f"hand_{k}"; o.vertex_groups.clear(); subsurf(o, 1); out.append(o)
        kn = [b.j[f"finger{i}-1.{L}"][0] for i in (2, 3, 4, 5)]; T = bvh(o); a = (kn[0] - kn[3]).normalized(); up = d.cross(a) * (1 if s > 0 else -1); c = sum(kn, V()) / 4
        if up.dot(b.back(L)) < 0: up = -up
        for i, q in enumerate(kn): p = q + up * .012 - d * .004; m = frame(p, up, d); out.append(move(soft((.0185, .008, .026), "polymer", .004, .003, f"hand_{k}", (4, 2, 5)), m))
        out.append(move(soft((.062, .005, .032), "nylon_dark", .0025, .001, f"hand_{k}", (6, 2, 4)), frame(c + up * .0135 - d * .042, up, d)))
        P, N = [], []
        for q in range(20): t = q / 20 * TAU; r = (a * math.cos(t) + up * math.sin(t)); h = cast(T, w - d * .008 + r * .2, -r); (P.append(h[0]), N.append(h[1])) if h else 0
        out.append(ribbon(P, N, .03, .004, "nylon_dark", f"hand_{k}", True))
    return out
def _back(s, L): j = s.j; a = j[f"finger2-1.{L}"][0] - j[f"wrist.{L}"][0]; q = j[f"finger5-1.{L}"][0] - j[f"wrist.{L}"][0]; n = a.cross(q).normalized(); return -n if L == "R" else n
Body.back = _back
def torso(cloth):
    """BVH ng damit na walang braso, para sa mga nakapulupot sa katawan"""
    bm = bmesh.new(); bm.from_mesh(cloth.data); bmesh.ops.delete(bm, geom=[f for f in bm.faces if (lambda c: c.z > 1.0 and abs(c.x) > .215 + max(0, c.z - 1.33) * .3)(f.calc_center_median())], context="FACES"); t = BVHTree.FromBMesh(bm); bm.free(); return t
def around(T, c, n, r=.3):
    """Mga punto sa paligid ng binti; hindi tumatawid sa kabilang binti."""; c = V(c)
    P, N = [], []
    for i in range(n):
        a = i / n * TAU; d = V((math.cos(a), math.sin(a), 0)); q = min(r, abs(c.x) / max(1e-4, -d.x * math.copysign(1, c.x)) * .97) if d.x * c.x < 0 else r; h = cast(T, V(c) + d * q, -d)
        if h: P.append(h[0]); N.append(V((h[1].x, h[1].y, 0)).normalized())
    for _ in range(3): P = [(P[i - 1] + P[i] * 2 + P[(i + 1) % len(P)]) / 4 for i in range(len(P))]
    return [p + q * .0055 for p, q in zip(P, N)], N
def vest(b, cloth, team):
    """Plate carrier na may MOLLE, lalagyan ng magasin, radyo, tourniquet, at likod."""
    g = "molle" if team == "alpha" else "molle_b"; w2 = "strap" if team == "alpha" else "strap_b"; T = bvh(cloth); TT_ = torso(cloth); out = []; W = lambda v: .148 if v < .58 else .148 - .062 * ((v - .58) / .42) ** .8
    fr = panel(TT_, 1, W, 1.115, 1.425, .006, .026, g, "chest"); bk = panel(TT_, -1, W, 1.10, 1.445, .006, .028, g, "chest"); out += [fr, bk]
    Y = lambda a: 1.125 + 0 * a
    out.append(shell(TT_, (0, -.018), 5, 60, lambda a, v: 1.118 + .125 * v, .006, .011, g, "chest", it=14))
    for x in (-.088, .088):   # strap sa balikat
        P, N = [], []
        for i in range(19): a = math.radians(-8 + 196 * i / 18); d = V((0, math.cos(a), math.sin(a))); h = cast(T, V((x, -.012, 1.385)) + d * .6, -d); (P.append(h[0] + h[1] * .003), N.append(h[1])) if h else 0
        for _ in range(8): P = [P[0]] + [(P[i - 1] + P[i] * 2 + P[i + 1]) / 4 for i in range(1, len(P) - 1)] + [P[-1]]; N = [N[0]] + [(N[i - 1] + N[i] * 2 + N[i + 1]).normalized() for i in range(1, len(N) - 1)] + [N[-1]]
        P = [p + n * .005 for p, n in zip(P, N)]; out.append(ribbon(P, N, .056, .016, g, "chest")); out.append(ribbon(P[2:-2], N[2:-2], .026, .020, w2, "chest"))
    F, B = bvh(fr), bvh(bk)
    def on(TT, sg, x, z): h = cast(TT, (x, sg * 1, z), (0, -sg, 0)); n = V((h[1].x * .7, h[1].y, h[1].z * .3)).normalized(); return h[0], n
    for i, x in enumerate((-.082, 0, .082)):   # tatlong magasin
        p, n = on(F, 1, x, 1.185); m = frame(p + n * .015, n); out += [move(soft((.074, .034, .135), g, .009, .003, "chest", (7, 4, 8), .0016, i), m), move(soft((.06, .022, .06), "polymer", .004, 0, "chest", (5, 3, 4)), m @ Matrix.Translation((0, -.002, .085)) @ Matrix.Rotation(.08 * (i - 1), 4, "Y"))]
        for q in range(4): out.append(move(soft((.0615, .0235, .0025), "polymer", .001, 0, "chest", (3, 2, 1)), m @ Matrix.Translation((0, -.002, .076 + q * .009)) @ Matrix.Rotation(.08 * (i - 1), 4, "Y")))
        out.append(ribbon([m @ V((0, .0195, -.055)), m @ V((0, .0205, 0)), m @ V((0, .0195, .062)), m @ V((0, .010, .115)), m @ V((0, -.012, .118))], [m.to_3x3() @ V(v) for v in ((0, 1, 0), (0, 1, 0), (0, 1, .1), (0, .6, .8), (0, 0, 1))], .016, .0022, w2, "chest"))
        out.append(move(soft((.024, .006, .018), "polymer", .002, 0, "chest", (3, 2, 3)), m @ Matrix.Translation((0, .0235, .03))))
    p, n = on(F, 1, .055, 1.345); m = frame(p + n * .011, n); out += [move(soft((.098, .026, .082), g, .010, .004, "chest", (7, 3, 6), .0016, 7), m), move(soft((.099, .012, .036), g, .005, .003, "chest", (7, 3, 4), .001, 8), m @ Matrix.Translation((0, .012, .026))), move(soft((.07, .003, .026), "patch_a" if team == "alpha" else "patch_b", .001, 0, "chest", (4, 1, 2)), m @ Matrix.Translation((0, .0195, .026)))]
    p, n = on(F, 1, -.084, 1.325); m = frame(p + n * .018, n); out += [move(soft((.058, .036, .115), "polymer", .006, .001, "chest", (5, 4, 7)), m), move(soft((.064, .042, .072), g, .008, .001, "chest", (5, 4, 5), .001, 9), m @ Matrix.Translation((0, 0, -.026)))]; q = m @ V((-.016, -.004, .055)); out += [tube([q, q + V((-.004, -.01, .03))], .007, "polymer", "chest"), tube(bez(q, q + V((-.01, -.03, .10)), q + V((-.03, -.05, .23)), n=8), .0032, "rubber", "chest", 6)]
    q0 = m @ V((.014, 0, .055)); hs = V((-.09, .03, 1.655)); out.append(tube(bez(q0, q0 + V((.01, .02, .06)), V((-.09, -.05, 1.52)), n=12), .0028, "rubber", "chest", 6))   # kable
    p, n = on(F, 1, .125, 1.265); m = frame(p + n * .006, n); out += [move(soft((.03, .02, .11), "strap_o", .008, .002, "chest", (4, 3, 6), .002, 3), m), move(tube([V((0, .012, -.05)), V((0, .012, .05))], .0055, "polymer", "chest"), m)]   # tourniquet
    # likod: hydration pack at mga lalagyan
    p, n = on(B, -1, 0, 1.325); m = frame(p + n * .034, n); out += [move(soft((.225, .078, .215), g, .034, .012, "chest", (12, 6, 11), .004, 11), m), move(soft((.17, .03, .10), g, .014, .006, "chest", (9, 3, 6), .003, 12), m @ Matrix.Translation((0, .045, -.045)))]
    for x in (-.075, .075): out.append(ribbon([m @ V((x, .046 - .02 * (t * 2 - 1) ** 4, -.115 + .235 * t)) for t in [i / 10 for i in range(11)]], [n] * 11, .02, .0025, w2, "chest"))
    for x in (-.09, .09): p, n = on(B, -1, x, 1.155); out.append(move(soft((.08, .04, .085), g, .012, .004, "chest", (6, 4, 6), .002, 13 + int(x * 100)), frame(p + n * .018, n)))
    for s in (1, -1):   # gilid
        h = cast(T, (s * .8, -.02, 1.18), (-s, 0, 0)); n = V((s, 0, 0)); out.append(move(soft((.10, .036, .115), g, .011, .003, "chest", (6, 4, 7), .002, 20 + s), frame(h[0] + n * .032, n)))
    # sinturon
    P, N = [], []
    for i in range(48): a = i / 48 * TAU; d = V((math.cos(a), math.sin(a), 0)); h = cast(T, V((0, -.02, 1.0)) + d * .6, -d); P.append(h[0] + V((0, 0, .004 * math.sin(a * 2)))); N.append(V((h[1].x, h[1].y, 0)).normalized())
    for _ in range(4): P = [(P[i - 1] + P[i] * 2 + P[(i + 1) % 48]) / 4 for i in range(48)]
    out += [ribbon([p + n * .003 for p, n in zip(P, N)], N, .054, .009, g, "pelvis", True), ribbon([p + n * .011 for p, n in zip(P, N)], N, .038, .004, w2, "pelvis", True)]; BT = bvh(out[-1])
    h = cast(BT, (0, 1, 1.0), (0, -1, 0)); out.append(move(soft((.062, .012, .044), "metal_k", .004, 0, "pelvis", (5, 2, 4)), frame(h[0] + V((0, .004, 0)), (0, 1, 0))))
    for a, sz, k in ((150, (.09, .05, .12), 1), (205, (.11, .055, .13), 2), (330, (.075, .045, .10), 3), (255, (.12, .05, .10), 4), (35, (.05, .04, .10), 5)): r = math.radians(a); d = V((math.cos(r), math.sin(r), 0)); h = cast(BT, V((0, -.02, 1.0)) + d * .7, -d); out.append(move(soft(sz, g, .012, .004, "pelvis", (6, 4, 7), .0025, 30 + k), frame(h[0] + d * (sz[1] * .42) - V((0, 0, .028)), d)))
    # holster at pistola sa kanang hita, strap sa hita
    for z in (.80, .72):
        P, N = around(T, (.105, .0, z), 28)
        out.append(ribbon(P, N, .032, .004, w2, "thigh_r", True))
    h = cast(T, (.7, .0, .79), (-1, 0, 0)); m = frame(h[0] + V((.014, .0, 0)), (1, 0, 0)); out += [move(soft((.074, .036, .17), "polymer", .009, .003, "thigh_r", (6, 4, 8)), m), move(soft((.034, .026, .085), "polymer", .006, 0, "thigh_r", (4, 3, 5)), m @ Matrix.Translation((.018, .004, .118)) @ Matrix.Rotation(-.25, 4, "Y")), move(soft((.10, .008, .12), "polymer", .003, 0, "thigh_r", (5, 2, 5)), m @ Matrix.Translation((0, -.016, .02))), ribbon([h[0] + V((.012, -.02, .06)), h[0] + V((.03, -.015, .12)), V((h[0].x + .012, -.01, .985))], [V((1, 0, 0))] * 3, .04, .004, w2, "thigh_r")]
    # knee pads
    for s, k, L in ((1, "r", "R"), (-1, "l", "L")):
        kj = b.j[f"lowerleg01.{L}"][0]; c = V((kj.x, kj.y, kj.z - .005)); bm = bmesh.new(); nu, nv = 14, 14; G = []
        for i in range(nv + 1):
            r = []
            for q in range(nu + 1):
                a = math.radians(90) + (q / nu * 2 - 1) * math.radians(66) * (1 - .22 * abs(i / nv * 2 - 1) ** 3); z = c.z - .076 + .152 * i / nv; d = V((math.cos(a), math.sin(a), 0)); hh = cast(T, V((c.x, c.y, z)) + d * .3, -d); rr = (hh[0] - V((c.x, c.y, z))).length if hh else .07; r.append((d, z, rr))
            G.append(r)
        mr = max(x[2] for r in G for x in r); vs = [[bm.verts.new(V((c.x, c.y, z)) + d * (mr * .45 + rr * .55 + .006 + .012 * (1 - (q / nu * 2 - 1) ** 2) * (1 - (i / nv * 2 - 1) ** 2))) for q, (d, z, rr) in enumerate(r)] for i, r in enumerate(G)]
        [bm.faces.new((vs[i][q], vs[i][q + 1], vs[i + 1][q + 1], vs[i + 1][q])) for i in range(nv) for q in range(nu)]; o = new(bm, "knee", "headset", f"shin_{k}"); mm = o.modifiers.new("s", "SOLIDIFY"); mm.thickness = .009; mm.offset = -1; bv = o.modifiers.new("b", "BEVEL"); bv.width = .003; bv.segments = 2; bv.angle_limit = 1; ev(o); shade(o, 50); out.append(o)
        for dz in (-.055, .058):
            P, N = around(T, (c.x, c.y, c.z + dz), 26)
            out.append(ribbon(P, N, .026, .0035, w2, f"shin_{k}" if dz < 0 else f"thigh_{k}", True))
    # bulsa ng pantalon
    for s, k in ((1, "r"), (-1, "l")):
        for z, y in ((.665, -.01),):
            h = cast(T, (s * .7, y, z), (-s, 0, 0)); n = V((s, .05, 0)); m = frame(h[0] + n * .004, n); out += [move(soft((.155, .022, .165), "camo", .008, .008, f"thigh_{k}", (9, 3, 9), .005, 50 + s), m), move(soft((.16, .010, .055), "camo", .004, .003, f"thigh_{k}", (9, 2, 4), .003, 60 + s), m @ Matrix.Translation((0, .013, .066)))]
    # patch sa braso
    for s, k in ((1, "r"), (-1, "l")): a, e = b.j["upperarm01." + k.upper()][0], b.j["lowerarm01." + k.upper()][0]; c = a.lerp(e, .42); h = cast(T, c + V((s * .3, 0, .22)), V((-s * .3, 0, -.22))); out.append(move(soft((.058, .003, .04), "patch_a" if team == "alpha" else "patch_b", .001, 0, f"arm_{k}", (4, 1, 3)), frame(h[0], h[1], (e - a) * -1)))
    return out
def headgear(b, cloth, team):
    out = []; T = bvh(b.skin); eye = b.j["eye.R"][0]; ez = eye.z; top = max(v.co.z for v in b.skin.data.vertices); st = "strap" if team == "alpha" else "strap_b"
    if team != "alpha":
        # salamin: isang pirasong lente na nakakurba sa mukha
        lens = shell(T, (0, .045), 6, 26, lambda a, v: ez + .001 + (.040 * v - .021) * (1 - .45 * abs(math.cos(a)) ** 2.2) + .015 * bump(a, math.pi / 2, .15) * (1 - v), .0105, .0022, "lens" if team == "alpha" else "lens_b", "head", it=24, a0=math.radians(24), a1=math.radians(156)); out.append(lens); LT = bvh(lens)
        P, N = [], []
        for i in range(27): a = math.radians(24 + 132 * i / 26); d = V((math.cos(a), math.sin(a), 0)); h = cast(LT, V((0, .045, ez + .001 + .0185 * (1 - .45 * abs(math.cos(a)) ** 2.2))) + d * .3, -d); (P.append(h[0]), N.append(d)) if h else 0
        out.append(ribbon(P, N, .0045, .0028, "polymer", "head"))
        for s in (1, -1):
            P = []; a0 = P0 = None; h = cast(LT, V((0, .045, ez + .015)) + V((s * math.cos(math.radians(26)), math.sin(math.radians(26)), 0)) * .3, -V((s * math.cos(math.radians(26)), math.sin(math.radians(26)), 0))); p0 = h[0] if h else V((s * .07, .09, ez)); P = [p0, V((s * .078, .05, ez + .012)), V((s * .080, .0, ez + .010))]; out.append(ribbon(P, [V((s, 0, 0))] * 3, .008, .003, "polymer", "head"))
    if team == "alpha":
        cut = lambda a: ez + .038 + .004 * math.sin(a) - .058 * max(0, -math.sin(a)) ** 1.6 + .012 * bump(math.sin(a), .05, .35)
        c = V((0, .012, ez + .03)); nt, rows = 56, 16; import numpy as np; R = np.zeros((rows + 1, nt)); D = {}
        for i in range(rows + 1):
            for k in range(nt):
                a = k / nt * TAU; lo = math.atan2(cut(a) - c.z, .112); ph = lo + (math.pi / 2 - lo) * i / rows * .985; d = V((math.cos(a) * math.cos(ph), math.sin(a) * math.cos(ph), math.sin(ph))); h = cast(T, c + d * .6, -d); R[i, k] = min((h[0] - c).length, .135) if h else .1; D[i, k] = d
        for _ in range(40): r0 = R; R = np.maximum((R * 2 + np.roll(R, 1, 1) + np.roll(R, -1, 1) + np.vstack([R[:1], R[:-1]]) + np.vstack([R[1:], R[-1:]])) / 6, r0 - .0012)
        bm = bmesh.new(); G = [[bm.verts.new(c + D[i, k] * (R[i, k] + .021)) for k in range(nt)] for i in range(rows + 1)]; [bm.faces.new((G[i][k], G[i][(k + 1) % nt], G[i + 1][(k + 1) % nt], G[i + 1][k])) for i in range(rows) for k in range(nt)]; bm.faces.new(G[-1]); o = new(bm, "helmet", "cover" if team == "alpha" else "cover_b", "head"); m = o.modifiers.new("s", "SOLIDIFY"); m.thickness = .009; m.offset = -1; bv = o.modifiers.new("b", "BEVEL"); bv.width = .003; bv.segments = 2; bv.angle_limit = .9; ev(o); shade(o, 60); out.append(o); H = bvh(o)
        edge = [c + D[0, k] * (R[0, k] + .0195) for k in range(nt)]; out.append(tube(edge + [edge[0]], .0042, "rubber", "head", 6))
        f = cast(H, (0, 1, ez + .083), (0, -1, 0)); m = frame(f[0], (0, f[1].y, f[1].z)); out += [move(soft((.046, .009, .040), "polymer", .003, .001, "head", (5, 2, 5)), m @ Matrix.Translation((0, .003, 0))), move(soft((.026, .010, .022), "metal_k", .002, 0, "head", (4, 2, 4)), m @ Matrix.Translation((0, .0085, -.003)))]
        for s in (1, -1):
            P, N = [], []
            for i in range(13): a = math.radians(48 - 100 * i / 12); d = V((s * math.cos(a), math.sin(a), 0)); h = cast(H, V((0, .012, ez + .066)) + d * .4, -d); P.append(h[0]); N.append(V((h[1].x, h[1].y, h[1].z * .4)).normalized())
            out.append(ribbon(P, N, .021, .008, "polymer", "head")); h = cast(T, (s * .4, -.004, ez - .004), (-s, 0, 0)); e = V((s * .085, .024, ez - .010)); m = frame(e, (s, .06, 0)); out += [move(soft((.066, .034, .084), "headset", .015, .004, "head", (8, 5, 9)), m), move(soft((.044, .010, .058), "polymer", .006, .001, "head", (6, 2, 7)), m @ Matrix.Translation((0, .0185, 0))), move(soft((.074, .016, .092), "rubber", .012, 0, "head", (8, 3, 9)), m @ Matrix.Translation((0, -.016, 0)))]; out.append(tube([m @ V((0, .012, .035)), V((s * .110, .014, ez + .058))], .0036, "metal_k", "head"))
            J = lambda y, z: cast(T, (s * .4, y, z), (-s, 0, 0)); q = [V((s * .092, .040, ez + .046)), *(h[0] + V((s * .004, 0, 0)) for h in (J(.052, ez - .01), J(.054, ez - .05), J(.062, ez - .085)) if h), V((s * .02, .098, ez - .124))]; q = [x for x in q]; out.append(ribbon(bez(*q, n=12), [V((s, .25, -.1 - .7 * i / 12)) for i in range(13)], .014, .0025, st, "head"))
        ch = cast(T, (0, .4, ez - .108), (0, -1, 0)); chin = ch[0] if ch else V((0, .12, ez - .11)); out.append(move(soft((.042, .010, .020), "rubber", .005, .002, "head", (6, 3, 4)), frame(chin + V((0, .001, .002)), (0, .8, -.6))))
        m = V((-.100, .050, ez - .036)); mt = cast(T, (-.028, .4, ez - .070), (0, -1, 0)); out += [tube(bez(m, m + V((-.004, .05, -.025)), mt[0] + V((-.01, .022, 0)), n=10), .0026, "polymer", "head", 6), move(soft((.012, .012, .02), "rubber", .005, 0, "head", (4, 4, 4)), Matrix.Translation(mt[0] + V((0, .016, 0))))]   # mic
        h = cast(H, (0, -.02, 3), (0, 0, -1)); out.append(move(soft((.03, .012, .05), "polymer", .005, .001, "head", (4, 3, 5)), frame(h[0], h[1], (0, 1, 0)))); h = cast(H, (0, -1, ez + .045), (0, 1, 0)); out.append(move(soft((.075, .026, .05), "molle", .010, .003, "head", (6, 3, 5), .001, 40), frame(h[0] + h[1] * .008, (0, h[1].y, h[1].z))))
        fold = lambda a, v: .004 * mn.noise(V((math.cos(a) * 3, math.sin(a) * 3, v * 7))) + .006 * max(0, 1 - abs(mn.noise(V((math.cos(a) * 1.6, math.sin(a) * 1.6, v * 5 + 4)))) * 3) * v * (1 - v) * 3; JT = bvh(cloth)
        nk = b.j["neck01"][0]; out.append(shell(T, (0, nk.y), 14, 48, lambda a, v: nk.z - .055 + .02 * max(0, -math.sin(a)) + (.085 - .02 * max(0, math.sin(a))) * v, .009, 0, "gaiter", "@neck", fold, 8))
    else:
        import props as P_; hat = P_.lib("fishermans_hat"); d = P_.size(hat); o = P_.put(hat, (0, .046, ez + .020), 0, (1.13, 1.10, 1.08)); o["bone"] = "head"; out.append(o); o.data.materials.clear(); o.data.materials.append(mat("hat"))
        # shemagh: takip ang baba at ilong
        def fold(a, v): q = V((math.cos(a) * 2.2, math.sin(a) * 2.2, 0)); n1 = 1 - abs(mn.noise(q * 1.1 + V((0, 0, v * 6)))) * 2.4; n2 = 1 - abs(mn.noise(q * 2 + V((5, 1, v * 11)))) * 2.4; return .015 * max(0, n1) ** 1.6 * (1.1 - .7 * v) + .004 * max(0, n2) ** 1.5 + .022 * (1 - v) ** 1.5
        nk = b.j["neck01"][0]; out.append(shell(T, (0, .035), 34, 84, lambda a, v: nk.z - .065 - .035 * max(0, math.sin(a)) + ((ez - .018 - nk.z + .065 + .035 * max(0, math.sin(a))) - .012 * (1 - max(0, math.sin(a)))) * v, .0105, 0, "shemagh", "@neck", fold, 10)); smooth(out[-1], 3, .5)
        h = ez - .004
        for s in (1, -1): e = V((s * .083, .024, ez - .010)); m = frame(e, (s, .06, 0)); out += [move(soft((.05, .02, .066), "headset", .010, .003, "head", (7, 4, 8)), m)]
    return out
