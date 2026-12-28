"""Hugis ng jeepney at tricycle -> assets/models/{jeep,trike}.glb. Blender axes: +Y harap, +X kanan, +Z taas.
Mga node: "katawan" at mga gulong "g0".. na may sariling gitna (umiikot sa X; ang mga nasa harap ay lumiliko sa Z)."""
import os, sys
D = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.join(D, "..", "blender"), D]
from common import *
import pinta
V = Vector


def tatlo(o): bm = bmesh.new(); bm.from_mesh(o.data); bmesh.ops.triangulate(bm, faces=bm.faces[:]); bmesh.ops.dissolve_degenerate(bm, edges=bm.edges[:], dist=1e-5); bm.to_mesh(o.data); bm.free()


class Hugis:
    def __init__(s, spec, name): s.spec, s.name, s.parts = spec, name, []
    def add(s, o, how="skin"): s.uv(o, how); s.parts.append(o); return o
    def uv(s, o, how):
        """skin = ipinta ayon sa panig na nakaharap; kung hindi, pangalan ng swatch"""
        S, N = s.spec, pinta.N; me = o.data; l = me.uv_layers.get("UVMap") or me.uv_layers.new(name="UVMap"); me.uv_layers.active = l; sx, sy, sw, sh = S["sw"]
        for p in me.polygons:
            P = [me.vertices[i].co for i in p.vertices]; n, c = p.normal, p.center; k = max(range(3), key=lambda i: abs(n[i])); t = how; r = None
            if how == "skin":
                labas = n[k] * c[k] > 0 if s.name == "jeep" else (n[k] * (c - V((.52, -.2, 0)))[k] > 0 if c.x > -.1 else k == 1 and n.y > 0)
                if k == 0 and labas: r = S["R" if n.x > 0 else "L"]; a = [((q.y - S["yb"]) / (S["yf"] - S["yb"]), q.z) for q in P]; a = a if n.x > 0 else [(1 - u, z) for u, z in a]
                elif k == 1 and labas: w = 1.1 if s.name == "jeep" else 1.25; r = S["F" if n.y > 0 else "B"]; a = [((q.x + w) / (2 * w), q.z) for q in P]; a = [(1 - u, z) for u, z in a] if n.y > 0 else a
                if r: b = [(r[0] + u * r[2], r[1] + (S["z1"] - z) / (S["z1"] - S["z0"]) * r[3]) for u, z in a]
                else: t = "galva"
            elif how == "bubong":
                if n.z > .15 or k != 2: r = S["T"]; b = [(r[0] + (q.y - S["yb"]) / (S["yf"] - S["yb"]) * r[2], r[1] + min(1, max(0, (q.x + 1.25) / 2.5)) * r[3]) for q in P]
                else: t = "loob"
            if r is None:
                i = pinta.SWATCH.index(t); x0, y0 = sx + (i % 4) * (sw + 8) + 10, sy + (i // 4) * (sh + 8) + 10; W, H = sw - 20, sh - 20; f, g = ((1, 2), (0, 2), (0, 1))[k]; u0, v0 = min(q[f] for q in P), min(q[g] for q in P); d = max(max(q[f] for q in P) - u0, max(q[g] for q in P) - v0, .8); b = [(x0 + (q[f] - u0) / d * W, y0 + (q[g] - v0) / d * min(W, H)) for q in P]
            for li, (u, v) in zip(p.loop_indices, b): l.data[li].uv = (u / N, 1 - v / N)
        o.data.materials.clear(); o.data.materials.append(mat(s.name))
    # ---- mga hugis ----
    def plate(s, x, pts, w, how="skin", bevel=.008): return s.add(plate(pts, w, "dark", x=x, bevel=bevel, seg=1), how)
    def box(s, a, b, how="skin", bevel=.01): return s.add(box(a, b, "dark", bevel=bevel, seg=1), how)
    def tube(s, pts, r, how="chrome", seg=8):
        """Baluktot na tubo"""
        pts = [V(p) for p in pts]; bm = bmesh.new(); R = []; up = V((.13, .2, 1)).normalized()
        for i, p in enumerate(pts):
            d = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized(); u = d.cross(up).normalized(); w = d.cross(u); R.append([bm.verts.new(p + (u * math.cos(k / seg * math.tau) + w * math.sin(k / seg * math.tau)) * r) for k in range(seg)])
        for a, b in zip(R, R[1:]): [bm.faces.new((a[k], a[(k + 1) % seg], b[(k + 1) % seg], b[k])) for k in range(seg)]
        bm.faces.new(R[0][::-1]); bm.faces.new(R[-1]); return s.add(obj_from_bm(bm, "t", "dark", uv=False), how)
    def loft(s, secs, how="skin", close=False, thick=0., smooth=40):
        """Balat sa pagitan ng magkakasunod na hugis (listahan ng punto)"""
        bm = bmesh.new(); R = [[bm.verts.new(p) for p in q] for q in secs]; n = len(secs[0])
        for a, b in zip(R, R[1:]):
            for k in range(n if close else n - 1): bm.faces.new((a[k], a[(k + 1) % n], b[(k + 1) % n], b[k]))
        if close: bm.faces.new(R[0][::-1]); bm.faces.new(R[-1])
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        if thick: bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=thick)
        return s.add(obj_from_bm(bm, "l", "dark", smooth, uv=False), how)
    def lathe(s, prof, at, axis, how, seg=20, bukas=False):
        o = lathe(prof, "dark", seg, axis="Z")
        if bukas: bm = bmesh.new(); bm.from_mesh(o.data); bmesh.ops.delete(bm, geom=[f for f in bm.faces if len(f.verts) > 8 and f.calc_area() > prof[0][0] ** 2 * 1.5], context="FACES_ONLY"); bm.to_mesh(o.data); bm.free()
        M = {"X": Matrix.Rotation(math.pi / 2, 4, "Y"), "-X": Matrix.Rotation(-math.pi / 2, 4, "Y"), "Y": Matrix.Rotation(-math.pi / 2, 4, "X"), "-Y": Matrix.Rotation(math.pi / 2, 4, "X"), "Z": Matrix.Identity(4)}[axis]; o.data.transform(Matrix.Translation(at) @ M); return s.add(o, how)
    def arch(s, y, r0, x0, x1, z=.38, how="skin", a0=-8, a1=188, flare=.05, n=14, drop=0.):
        """Tapaludo: balat sa ibabaw ng gulong mula x0 hanggang x1"""
        A = [math.radians(a0 + (a1 - a0) * i / n) for i in range(n + 1)]; return s.loft([[V((x, y + math.cos(a) * r, z + math.sin(a) * r)) for a in A] for x, r in ((x0, r0), (x1 - math.copysign(.05, x1 - x0), r0), (x1, r0 - flare))], how, thick=.012)
    def gulong(s, name, at, r, w, hub="main", spokes=0):
        """Isang gulong bilang sariling node, gitna sa zero"""
        keep, s.parts = s.parts, []; h = w / 2; t = r * .30
        o = lathe([(r - t, -h * .8), (r - t * .35, -h), (r - .02, -h * .86), (r, -h * .5), (r, h * .5), (r - .02, h * .86), (r - t * .35, h), (r - t, h * .8)], "dark", 26 if not spokes else 24); bm = bmesh.new(); bm.from_mesh(o.data); [bmesh.ops.delete(bm, geom=[f for f in bm.faces if len(f.verts) > 8], context="FACES_ONLY")]; bm.to_mesh(o.data); bm.free(); o.data.transform(Matrix.Rotation(math.pi / 2, 4, "Y")); s.add(o, "goma")
        for d in (1, -1):
            if spokes: s.lathe([(r - t + .004, -.012), (r - t + .004, .012), (r - t - .022, .012), (r - t - .022, -.012)], (d * h * .45, 0, 0), "X", "chrome", 24) if d > 0 else None
            else:
                q = [(r - t + .002, h * .80), (r - t - .02, h * .84), (r - t - .035, h * .3), (r * .30, h * .1), (r * .26, h * .55), (r * .10, h * .62)]; s.lathe(q, (0, 0, 0), "X" if d > 0 else "-X", hub, 22, True)
                for i in range(6): a = i * math.tau / 6; s.add(cyl((d * h * .1, math.cos(a) * r * .40, math.sin(a) * r * .40), (d * h * .35, math.cos(a) * r * .40, math.sin(a) * r * .40), .018, "dark", seg=6, bevel=0), "chrome")
        if spokes:
            s.add(cyl((-h * .9, 0, 0), (h * .9, 0, 0), .035, "dark", seg=10), "chrome")
            for i in range(spokes): a = i * math.tau / spokes; b = a + .35 * (-1) ** i; s.add(cyl((h * .7 * (-1) ** i, math.cos(a) * .03, math.sin(a) * .03), (0, math.cos(b) * (r - t), math.sin(b) * (r - t)), .003, "dark", seg=3, bevel=0), "chrome")
        o = join(s.parts, name); tatlo(o); o.location = at; s.parts = keep; return o
    def ilaw(s, at, r, d=1): s.lathe([(r * .7, -.10), (r * 1.12, -.02), (r * 1.15, .025), (r, .03)], at, "Y" if d > 0 else "-Y", "chrome", 18); s.lathe([(r, .02), (r * .8, .045), (r * .4, .06), (.001, .064)], at, "Y" if d > 0 else "-Y", "ilaw" if d > 0 else "pula", 18)
    def tapos(s, wheels):
        b = join(s.parts, "katawan"); tatlo(b); me = b.data.copy(); lo = bpy.data.objects.new("malayo", me); bpy.context.scene.collection.objects.link(lo); q = lo.modifiers.new("d", "DECIMATE"); q.ratio = .16; bpy.context.view_layer.objects.active = lo; bpy.ops.object.select_all(action="DESELECT"); lo.select_set(True); bpy.ops.object.modifier_apply(modifier="d"); wheels = wheels + [lo]; export(f"{MODELS}/{s.name}.glb", [b] + wheels); print(s.name, sum(len(p.vertices) - 2 for o in [b] + wheels for p in o.data.polygons), "tatsulok", [round(v, 2) for v in b.dimensions])


def jeep():
    reset(); s = Hugis(pinta.JEEP, "jeep"); X = .98
    s.box((-X, -3.35, .56), (X, 1.25, .63), "loob"); s.box((-.42, -3.3, .40), (.42, 2.9, .52), "goma", .02)   # sahig at kaha
    for q in (-1, 1):
        x = q * X
        s.plate(x, [(-3.32, .64), (-2.36, .64)] + [(-1.75 + math.cos(math.radians(a)) * .50, .38 + math.sin(math.radians(a)) * .50) for a in range(150, 29, -15)] + [(-1.14, .64), (.40, .64), (.40, 1.30), (-3.32, 1.30)], .035)
        s.plate(x, [(-3.32, 1.30), (-2.42, 1.30), (-2.42, 1.84), (-3.32, 1.84)], .035); s.plate(x, [(-.32, 1.30), (.40, 1.30), (.33, 1.84), (-.32, 1.84)], .035)
        for y in (-1.38, -1.34): s.box((x - .02, y - .02, 1.30), (x + .02, y + .02, 1.84), "chrome", .004) if y == -1.38 else None
        s.plate(x, [(-3.36, 1.84), (1.12, 1.84), (1.12, 2.0), (-3.36, 2.0)], .05)   # alulod
        s.plate(x, [(.40, .64), (1.30, .64), (1.30, .78), (.48, .80)], .035); s.plate(x, [(1.16, .64), (1.46, .64), (1.40, 1.36), (1.24, 1.36)], .035)   # pinto at unahan
        s.box((min(x, x - q * .02), -2.42, 1.44), (max(x, x - q * .02), -.32, 1.46), "chrome", .004)   # hawakan sa bintana
        s.tube([(x + q * .035, -2.42, 1.835), (x + q * .06, -1.4, 1.80), (x + q * .035, -.32, 1.835)], .035, "goma", 8)   # nakarolyong trapal
        s.box((min(x - q * .05, x + q * .10), -1.15, .42), (max(x - q * .05, x + q * .10), 1.25, .62), "skin", .015); s.box((min(x, x + q * .14), -1.1, .38), (max(x, x + q * .14), 1.2, .43), "chrome", .01)
        s.arch(-1.75, .56, x - q * .02, x + q * .13); s.arch(1.95, .56, q * .54, q * 1.04, how="main", a0=2, a1=160); s.box((min(q * .54, q * 1.04), .98, .60), (max(q * .54, q * 1.04), 1.44, .66), "main", .01)
        # upuan
        s.box((min(q * .52, q * .94), -3.2, .98), (max(q * .52, q * .94), -.36, 1.08), "upuan", .03); s.box((min(q * .54, q * .92), -3.18, .63), (max(q * .54, q * .92), -.38, .98), "loob"); s.box((min(q * .88, q * .955), -3.2, 1.12), (max(q * .88, q * .955), -2.45, 1.5), "upuan", .02)
        s.box((q * .47 - .24, .18, .86), (q * .47 + .24, .62, .98), "upuan", .03); s.box((q * .47 - .24, .08, .96), (q * .47 + .24, .19, 1.52), "upuan", .03); s.box((q * .47 - .2, .2, .63), (q * .47 + .2, .6, .86), "loob")
        s.tube([(q * .40, -3.25, 1.93), (q * .40, -.4, 1.93)], .014); [s.tube([(q * .40, y, 1.93), (q * .40, y, 2.06)], .010) for y in (-3.1, -1.8, -.5)]
        # salamin at braso
        s.tube([(q * .96, 1.30, 1.80), (q * 1.12, 1.42, 1.82), (q * 1.22, 1.46, 1.72), (q * 1.22, 1.46, 1.36)], .014); s.box((q * 1.22 - .085, 1.45, 1.44), (q * 1.22 + .085, 1.48, 1.70), "loob", .02); s.box((q * 1.22 - .07, 1.444, 1.46), (q * 1.22 + .07, 1.452, 1.68), "chrome", .0)
        # ilaw sa harap
        s.ilaw((q * .47, 2.60, .93), .105); s.lathe([(.05, -.02), (.055, .02), (.04, .04)], (q * .74, 2.50, .92), "Y", "pula", 12)
        s.ilaw((q * .82, -3.42, .78), .055, -1); s.ilaw((q * .82, -3.42, .62), .045, -1)
        s.tube([(q * .44, -3.34, 1.98), (q * .44, -3.52, 1.80), (q * .44, -3.52, .90), (q * .44, -3.36, .70)], .018); s.plate(q * .90, [(-2.36, .12), (-2.30, .12), (-2.27, .55), (-2.33, .55)], .30, "goma", .004)
        s.box((min(q * .60, q * 1.0), -3.36, .64), (max(q * .60, q * 1.0), -3.31, 1.84)); s.tube([(q * .56, 1.42, 1.18), (q * .30, 2.35, 1.17)], .012)
        s.lathe([(.012, -.16), (.018, .05), (.035, .12), (.06, .16), (.055, .162)], (q * .30, 2.10, 1.27), "Y", "chrome", 12)   # torotot
    # bubong: pakurba ang ibabaw, bilog ang likod
    A = [-1.02, -.98, -.82, -.55, -.2, .2, .55, .82, .98, 1.02]; R = lambda x: .20 * (1 - (abs(x) / 1.02) ** 3.2)
    s.loft([[V((x * k, y, 1.99 + R(x) * h)) for x in A] for y, k, h in ((-3.41, .97, .02), (-3.39, .99, .45), (-3.30, 1., .80), (-3.1, 1., .97), (-1.2, 1., 1.05), (1.0, 1., 1.))], "bubong", thick=.03)
    s.box((-1.0, -3.46, 1.82), (1.0, -3.40, 2.10))   # noo sa likod
    s.loft([[V(p) for p in ((-1.03, y0, 1.88), (1.03, y0, 1.88), (1.03, y1, 2.42), (-1.03, y1, 2.42))] for y0, y1 in ((.92, .98), (1.62, 1.54))], close=True, smooth=20)
    # salamin sa harap: hamba at dalawang sandok
    s.box((-.99, 1.34, 1.22), (.99, 1.40, 1.46)); s.box((-.99, 1.30, 1.80), (.99, 1.38, 1.89), "main"); [s.plate(x, [(1.33, 1.44), (1.40, 1.44), (1.37, 1.84), (1.30, 1.84)], w, "main") for x, w in ((-.95, .09), (.95, .09), (0, .03))]; s.box((-.97, 1.18, 1.15), (.97, 1.40, 1.23), "loob"); s.box((-.90, 1.20, .64), (.90, 1.26, 1.16), "loob")
    [s.tube([(x, 1.42, 1.45), (x + .18, 1.40, 1.66)], .008, "goma", 5) for x in (-.7, .25)]
    # manibela (kaliwa ang driver)
    s.tube([(-.47 + math.cos(a) * .19, .80 + math.sin(a) * .075, 1.24 + math.sin(a) * .175) for a in [i * math.tau / 18 for i in range(19)]], .013, "goma", 6); s.tube([(-.47, .80, 1.24), (-.47, 1.18, 1.08)], .016, "loob"); s.tube([(-.65, .80, 1.24), (-.29, .80, 1.24)], .010, "chrome", 5); s.tube([(-.10, .78, .64), (-.13, .74, 1.02)], .012); s.lathe([(.001, -.03), (.03, 0), (.001, .03)], (-.13, .74, 1.04), "Z", "pula", 8)
    # nguso: hood at ihawan
    s.loft([[V(p) for p in ((-w, y, .66), (-w, y, z - .10), (-w * .86, y, z - .02), (0, y, z + .02), (w * .86, y, z - .02), (w, y, z - .10), (w, y, .66))] for y, w, z in ((1.26, .74, 1.25), (1.7, .62, 1.24), (2.48, .50, 1.20))], thick=.02); s.box((-.52, 2.40, .56), (.52, 2.52, 1.15)); s.plate(0, [(2.40, 1.12), (2.55, 1.14), (2.48, 1.24), (2.30, 1.22)], .66, "chrome"); s.box((-.33, 2.50, .60), (.33, 2.56, 1.15)); [s.box((-.24 + i * .06, 2.555, .66), (-.205 + i * .06, 2.57, .86), "chrome", .003) for i in range(9)]
    [s.plate(q * .52, [(2.30, .60), (2.56, .62), (2.52, 1.10), (2.30, 1.12)], .22) for q in (-1, 1)]
    s.box((-.98, 2.72, .46), (.98, 2.98, .70), "main", .025); s.box((-1.02, 2.70, .44), (1.02, 3.04, .48), "main", .01); s.box((-.24, 2.975, .47), (.24, 2.99, .63)); [s.box((q * .45 - .05, 2.4, .46), (q * .45 + .05, 2.75, .56), "loob") for q in (-1, 1)]; s.tube([(-.36, 2.86, .70), (-.36, 2.88, .84), (.36, 2.88, .84), (.36, 2.86, .70)], .016)
    s.box((-.50, -3.62, .30), (.50, -3.32, .35), "chrome", .01); s.box((-1.0, -3.52, .42), (1.0, -3.34, .60), "skin", .03); s.box((-.99, -3.40, .56), (.99, -3.30, .64), "loob")
    s.lathe([(.36, -.09), (.38, -.04), (.38, .04), (.36, .09), (.24, .10), (.22, .03), (.05, .03)], (-1.06, 1.02, 1.02), "-X", "goma", 22) if False else None
    s.tube([(.60, -1.0, .34), (.60, -2.3, .32), (.60, -2.62, .32)], .032, "goma", 8)   # tambutso: lata at bukang dulo na nakausli sa likod
    s.lathe([(.034, 0), (.09, .05), (.09, .52), (.045, .58)], (.60, -2.62, .32), "-Y", "chrome", 16); s.tube([(.60, -3.18, .32), (.61, -3.42, .31), (.62, -3.56, .28)], .042, "chrome", 12); s.lathe([(.042, 0), (.046, .06), (.068, .15), (.071, .155), (.064, .15), (.040, .04)], (.62, -3.54, .285), "-Y", "chrome", 14); s.lathe([(.040, .0), (.001, .002)], (.62, -3.585, .285), "-Y", "goma", 12)
    s.tube([(-.86, -1.75, .38), (.86, -1.75, .38)], .06, "goma", 8); s.tube([(-.86, 1.95, .38), (.86, 1.95, .38)], .04, "goma", 8); [s.tube([(-X, y, 1.985), (X, y, 1.985)], .018, "loob", 6) for y in (-2.4, -1.4, -.3, .6)]
    s.tube([(.75, 1.5, 1.88), (.77, 1.5, 3.1)], .004, "chrome", 4)
    s.tapos([s.gulong("g0", (-.86, 1.95, .38), .38, .22), s.gulong("g1", (.86, 1.95, .38), .38, .22), s.gulong("g2", (-.88, -1.75, .38), .38, .24), s.gulong("g3", (.88, -1.75, .38), .38, .24)])


def trike():
    """Motor sa kaliwa (x = -.60), sidecar sa kanan"""
    reset(); s = Hugis(pinta.TRIKE, "trike"); m = -.60; M = lambda x, y, z: (m + x, y, z)
    # motor: balangkas, makina, tangke, upuan
    s.tube([M(0, .52, .92), M(0, .42, .60), M(0, .25, .30), M(0, -.25, .28)], .022, "goma"); s.tube([M(0, .50, .90), M(0, .05, .78), M(0, -.45, .74), M(0, -.85, .80)], .022, "goma")
    for q in (-1, 1): s.tube([M(q * .10, .56, 1.02), M(q * .10, .70, .62), M(q * .10, .86, .30)], .024); s.tube([M(q * .09, -.15, .36), M(q * .11, -.62, .30)], .020, "goma"); s.tube([M(q * .13, -.60, .33), M(q * .13, -.50, .74)], .030, "chrome"); s.tube([M(q * .12, .58, 1.03), M(q * .28, .48, 1.09), M(q * .38, .36, 1.05)], .013); s.tube([M(q * .29, .47, 1.09), M(q * .40, .345, 1.045)], .021, "goma"); s.tube([M(q * .30, .5, 1.1), M(q * .36, .52, 1.26)], .006); s.box((m + q * .38 - .05, .515, 1.24), (m + q * .38 + .05, .53, 1.33), "loob", .01); s.tube([M(q * .10, -.02, .30), M(q * .28, -.02, .29)], .015, "goma"); s.lathe([(.035, -.01), (.045, .03), (.03, .05)], M(q * .17, .66, .93), "Y", "pula", 10)
    s.loft([[V(M(a * w, y, z + b * h)) for a, b in ((-1, -.5), (-.95, .35), (-.5, .9), (0, 1), (.5, .9), (.95, .35), (1, -.5))] for y, w, z, h in ((-.08, .07, .80, .06), (.0, .12, .83, .11), (.18, .14, .86, .13), (.36, .11, .88, .11), (.44, .05, .88, .06))], "main", close=True); s.lathe([(.03, 0), (.03, .012), (.001, .014)], M(0, .2, .985), "Z", "chrome", 10)
    s.loft([[V(M(a * w, y, z + b * .05)) for a, b in ((-1, -1), (-1, .5), (-.6, 1), (.6, 1), (1, .5), (1, -1))] for y, w, z in ((-.02, .09, .80), (-.12, .13, .82), (-.45, .14, .83), (-.80, .12, .86))], "upuan", close=True); s.plate(m, [(-.80, .70), (-.98, .80), (-1.0, .92), (-.80, .84)], .14, "main"); s.ilaw(M(0, -.99, .86), .04, -1)
    s.box((m - .11, -.15, .30), (m + .11, .20, .48), "loob", .03); s.lathe([(.075, 0), (.085, .02), (.085, .16), (.07, .18), (.03, .2)], M(0, .13, .46), "Z", "galva", 12); [s.lathe([(.10, 0), (.10, .008)], M(0, .13, .49 + i * .025), "Z", "chrome", 14) for i in range(5)]; s.lathe([(.09, .0), (.10, .03), (.07, .05)], M(.10, .02, .39), "X", "chrome", 14); s.lathe([(.09, .0), (.10, .03), (.07, .05)], M(-.10, .02, .39), "-X", "chrome", 14)
    s.tube([M(-.06, .20, .56), M(-.10, .32, .45), M(-.15, .15, .26), M(-.16, -.3, .26)], .018); s.tube([M(-.16, -.3, .26), M(-.18, -.95, .36)], .038)
    s.arch(.88, .335, m - .06, m + .06, .29, "chrome", 25, 165, .01, 10); s.arch(-.62, .335, m - .07, m + .07, .29, "main", 35, 175, .01, 10); s.ilaw(M(0, .66, .98), .085); s.box((m - .09, .60, .84), (m + .09, .68, .93), "main", .02)
    # bubong at panangga ng driver: x -0.98..-0.22; sa pintura ay nasa kabilang panig ng larawan
    s.plate(m, [(.70, 1.0), (.73, 1.0), (.62, 1.28), (.59, 1.28)], .76, bevel=.004); s.plate(m, [(.50, 1.60), (.53, 1.60), (.45, 1.80), (.42, 1.80)], .76, bevel=.004); [s.plate(m + q * .355, [(.60, 1.27), (.63, 1.27), (.52, 1.62), (.49, 1.62)], .05, "main", .003) for q in (-1, 1)]
    A = [-.42, -.36, -.18, .0, .18, .36, .42]; s.loft([[V(M(x * k, y, 1.80 + (.09 * (1 - (abs(x) / .42) ** 2.5)) * h)) for x in A] for y, k, h in ((.50, 1., .7), (.40, 1.02, 1.), (-.6, 1.02, 1.), (-.72, 1., .6))], "bubong", thick=.018)
    [s.tube([M(q * .36, y0, z0), M(q * .38, y1, 1.80)], .012) for q in (-1, 1) for y0, z0, y1 in ((.60, 1.02, .42), (-.80, .80, -.62))]; [s.tube([M(q * .36, -.80, .80), M(q * .10, -.82, .80)], .012) for q in (-1, 1)]
    # sidecar: x .02..1.02
    x0, x1 = .02, 1.02; s.box((x0, -.98, .36), (x1, .62, .41), "loob"); s.tube([(x0 - .02, .55, .34), (m, .30, .34)], .022, "goma"); s.tube([(x0 - .02, -.55, .34), (m, -.40, .34)], .022, "goma"); s.tube([(x0, -.75, .70), (m, -.72, .72)], .018, "goma")
    fr = [(.62, .40), (.78, .46), (.74, .92), (.60, .96), (.60, .40)]; s.plate((x0 + x1) / 2, fr, x1 - x0, bevel=.012); s.plate((x0 + x1) / 2, [(.44, 1.44), (.475, 1.44), (.44, 1.64), (.41, 1.64)], x1 - x0, bevel=.004); [s.plate(x, [(.60, .95), (.64, .95), (.48, 1.46), (.44, 1.46)], .05, "main", .003) for x in (x0 + .03, x1 - .03)]
    for x in (x0, x1): s.plate(x, [(-.98, .40), (.62, .40), (.62, .76), (.40, .78), (.30, .74), (-.55, .74), (-.60, .80), (-.60, 1.44), (-1.0, 1.44)], .025, bevel=.004); s.plate(x, [(-1.04, 1.44), (.46, 1.44), (.42, 1.62), (-1.04, 1.62)], .03, bevel=.004)
    s.plate((x0 + x1) / 2, [(-1.0, .40), (-.975, .40), (-1.0, 1.62), (-1.025, 1.62)], x1 - x0, bevel=.003)
    A = [-.54, -.50, -.3, .0, .3, .50, .54]; c = (x0 + x1) / 2; s.loft([[V((c + x * k, y, 1.62 + .10 * (1 - (abs(x) / .54) ** 2.6) * h)) for x in A] for y, k, h in ((.56, .98, .5), (.44, 1., 1.), (-.9, 1., 1.), (-1.1, .98, .5))], "bubong", thick=.018)
    s.box((x0 + .04, -.94, .66), (x1 - .04, -.42, .76), "upuan", .03); s.box((x0 + .04, -.97, .78), (x1 - .04, -.88, 1.36), "upuan", .03); s.box((x0 + .05, -.92, .41), (x1 - .05, -.45, .66), "loob"); s.box((x0 + .10, .25, .60), (x1 - .30, .45, .66), "upuan", .02)
    s.arch(-.38, .36, x1 + .01, x1 + .20, .29, "main", 5, 178, .03, 12); s.tube([(x1, -.38, .29), (x1 + .11, -.38, .29)], .025, "goma")
    s.tube([(x0 - .02, .60, .42), (x0, .92, .36), (x1, .92, .36), (x1 + .04, .55, .40)], .020); s.tube([(x0 + .04, .90, .36), (x0 + .04, .92, .52), (x1 - .04, .92, .52), (x1 - .04, .90, .36)], .014); [s.tube([(x, .92, .36), (x, .92, .52)], .009) for x in (.35, .52, .70)]
    s.ilaw((x0 + .10, .76, 1.02), .06); s.lathe([(.04, -.01), (.05, .02), (.035, .045)], (x1 - .06, .74, 1.0), "Y", "pula", 12); s.lathe([(.07, -.02), (.085, .02), (.075, .05), (.001, .055)], (x1 - .02, .46, 1.72), "Y", "ilaw", 14); [s.tube([(x, -.2, 1.70), (x + dx, -.25, 2.5)], .003, "chrome", 4) for x, dx in ((.2, -.03), (.5, .02), (.62, .05))]
    s.ilaw((x0 + .10, -1.03, .55), .04, -1); s.ilaw((x1 - .10, -1.03, .55), .04, -1); s.box((x0 + .02, -1.16, .38), (x1 - .02, -1.0, .41), "chrome", .008)
    s.tapos([s.gulong("g0", (m, .88, .29), .29, .075, spokes=14), s.gulong("g1", (m, -.62, .29), .29, .085, spokes=14), s.gulong("g2", (x1 + .10, -.38, .29), .29, .085, spokes=14)])


if __name__ == "__main__":
    for n in sys.argv[1:] or ("jeep", "trike"): globals()[n]()
