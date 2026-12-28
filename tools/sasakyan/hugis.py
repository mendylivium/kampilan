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
                labas = n[k] * c[k] > 0 if s.name != "trike" else (n[k] * (c - V((.52, -.2, 0)))[k] > 0 if c.x > -.1 else k == 1 and n.y > 0)
                if k == 0 and labas: r = S["R" if n.x > 0 else "L"]; a = [((q.y - S["yb"]) / (S["yf"] - S["yb"]), q.z) for q in P]; a = a if n.x > 0 else [(1 - u, z) for u, z in a]
                elif k == 1 and labas: w = dict(jeep=1.1, jeepb=1.1, trike=1.25, motor=.45)[s.name]; r = S["F" if n.y > 0 else "B"]; a = [((q.x + w) / (2 * w), q.z) for q in P]; a = [(1 - u, z) for u, z in a] if n.y > 0 else a
                if r: b = [(r[0] + u * r[2], r[1] + (S["z1"] - z) / (S["z1"] - S["z0"]) * r[3]) for u, z in a]
                else: t = "main" if s.name == "motor" else "galva"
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
    def gulong(s, name, at, r, w, hub="main", spokes=0, mags=False, rotor=.135):
        """Isang gulong bilang sariling node, gitna sa zero"""
        keep, s.parts = s.parts, []; h = w / 2; t = r * (.21 if mags else .30)
        o = lathe([(r - t, -h * .8), (r - t * .35, -h), (r - .02, -h * .86), (r, -h * .5), (r, h * .5), (r - .02, h * .86), (r - t * .35, h), (r - t, h * .8)], "dark", 26 if not spokes else 24); bm = bmesh.new(); bm.from_mesh(o.data); [bmesh.ops.delete(bm, geom=[f for f in bm.faces if len(f.verts) > 8], context="FACES_ONLY")]; bm.to_mesh(o.data); bm.free(); o.data.transform(Matrix.Rotation(math.pi / 2, 4, "Y")); s.add(o, "goma")
        if mags:   # aloy na rim, limang tadyang, at rotor ng preno
            s.lathe([(r - t + .004, -h * .8), (r - t + .004, h * .8), (r - t - .016, h * .8), (r - t - .026, 0), (r - t - .016, -h * .8)], (0, 0, 0), "X", "upuan", 32, True); s.add(cyl((-h * .8, 0, 0), (h * .8, 0, 0), .032, "dark", seg=12), "loob"); [s.lathe([(rot - .034, 0), (rot, 0), (rot, .004), (rot - .034, .004)], (h * .95, 0, 0), "X", "chrome", 28, True) for rot in (rotor,)]; [s.tube([(h * .95 + .002, math.cos(a) * .03, math.sin(a) * .03), (h * .95 + .002, math.cos(a + .5) * (rotor - .03), math.sin(a + .5) * (rotor - .03))], .006, "loob", 5) for a in [i * math.tau / 5 for i in range(5)]]
            for i in range(5):   # nakahating tadyang
                for sg in (-1, 1): q = plate([(-.011, .02), (.011, .02), (sg * .046 + .008, r - t - .010), (sg * .046 - .008, r - t - .010)], .018, "dark", bevel=.003, seg=1); q.data.transform(Matrix.Rotation(i * math.tau / 5, 4, "X")); s.add(q, "upuan")
        for d in () if mags else (1, -1):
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


def sulok(q, off, n=7, dulo=-2.36, simula=.50):
    """Landas sa plano mula sa hamba ng pinto, paikot sa sulok, hanggang gilid (sa harap ng gulong sa likod)"""
    c, r = (.70, -3.08), .295 + off; p = [(simula, -3.375 - off), (.62, -3.375 - off)] + [(c[0] + math.cos(math.radians(-90 + 90 * i / n)) * r, c[1] + math.sin(math.radians(-90 + 90 * i / n)) * r) for i in range(n + 1)] + ([(c[0] + r, (c[1] + dulo) / 2), (c[0] + r, dulo)] if dulo > -3.0 else []); return [(q * x, y) for x, y in p]


def likod(s, q):
    """Isang panig ng likod: bilog na sulok, patong-patong na bakal, limang nakausling bara, at hawakan sa pinto"""
    B = lambda z0, z1, off, d=-3.05, how="skin", o1=None: s.loft([[V((x, y, z)) for x, y in sulok(q, o, dulo=d)] for z, o in ((z0, off), (z1, off if o1 is None else o1))], how, thick=.012, smooth=50)
    B(.60, 1.86, 0.); B(1.095, 1.12, .0, -2.40, "chrome", .05); B(1.12, 1.265, .05, -2.40); B(1.265, 1.30, .05, -2.40, "chrome", .0)   # sinturon na may karatula
    B(1.045, 1.07, .0, -2.42, "chrome", .028); B(1.07, 1.095, .028, -2.42, "chrome", .0)
    B(.64, .80, .035, -2.46); B(.80, .825, .035, -2.46, "chrome", .0); B(.40, .64, .02, -2.34)
    for i in range(5): s.tube([(x, y, .425 + i * .046) for x, y in sulok(q, .062 - .006 * abs(i - 2), 6, -2.32)], .019, "chrome", 7)   # mga tadyang ng bumper
    # limang bara: nakausli sa sulok, papalapit sa tapaludo sa dulo
    for i in range(5):
        z = .835 + i * .050; p = sulok(q, .150 - .010 * abs(i - 2), 7, -2.95); s.tube([(q * .505, -3.40, z + .01), (q * .52, -3.47, z + .008)] + [(x, y, z) for x, y in p[1:]] + [(q * (1.115 - .008 * i), -2.72, z - .016 * i), (q * 1.035, -2.44, z - .052 * i + .07), (q * .995, -2.34 + .01 * i, z - .058 * i + .09)], .0145, "chrome", 7)
    s.ilaw((q * .74, -3.41, .955), .05, -1); s.box((min(q * .66, q * .82), -3.425, .685), (max(q * .66, q * .82), -3.41, .765), "skin", .003)
    # hawakan ng mga sumasabit: dalawang mataas na tubo sa tabi ng pinto
    s.tube([(q * .52, -3.39, 1.36), (q * .53, -3.52, 1.42), (q * .53, -3.60, 1.34), (q * .53, -3.62, 1.0), (q * .53, -3.62, .60), (q * .53, -3.60, .44)], .020, "chrome", 9); s.tube([(q * .50, -3.39, 1.78), (q * .50, -3.50, 1.74), (q * .50, -3.50, 1.44), (q * .50, -3.39, 1.38)], .016, "chrome", 8)
    s.tube([(q * .40, -3.30, 1.93), (q * .40, -3.46, 1.88), (q * .90, -3.40, 1.88)], .014)
    # pulang tubo sa ilalim, at lodo na may ngipin
    s.tube([(q * .90, -3.44, .345), (q * .99, -3.32, .345), (q * 1.02, -3.10, .35), (q * 1.02, -2.42, .37)], .034, "pula", 9)
    n = 9; t = [V((q * (.62 + .40 * i / n), -3.47 + .05 * (i / n) ** 2, .12 + (.045 if i % 2 else 0) - .02 * i / n)) for i in range(n + 1)]; s.loft([[V((p.x, p.y, .40)) for p in t], t], "goma", thick=.008, smooth=20); s.box((min(q * .64, q * 1.0), -3.485, .22), (max(q * .64, q * 1.0), -3.472, .24), "chrome", .0)


def jeepb():
    """Ikalawang disenyo: bilog na sulok at mga nakausling bara sa likod"""
    reset(); s = Hugis(pinta.JEEP, "jeepb"); X = .98
    s.box((-X, -3.35, .56), (X, 1.25, .63), "loob"); s.box((-.42, -3.3, .40), (.42, 2.9, .52), "goma", .02)   # sahig at kaha
    for q in (-1, 1):
        x = q * X
        s.plate(x, [(-3.06, .64), (-2.36, .64)] + [(-1.75 + math.cos(math.radians(a)) * .50, .38 + math.sin(math.radians(a)) * .50) for a in range(150, 29, -15)] + [(-1.14, .64), (.40, .64), (.40, 1.30), (-3.06, 1.30)], .035)
        s.plate(x, [(-3.06, 1.30), (-2.13, 1.30), (-2.13, 1.84), (-3.06, 1.84)], .035); s.plate(x, [(-.32, 1.30), (.40, 1.30), (.33, 1.84), (-.32, 1.84)], .035)
        for y in (-1.38, -1.34): s.box((x - .02, y - .02, 1.30), (x + .02, y + .02, 1.84), "chrome", .004) if y == -1.38 else None
        s.plate(x, [(-3.10, 1.84), (1.12, 1.84), (1.12, 2.0), (-3.10, 2.0)], .05)   # alulod
        s.plate(x, [(.40, .64), (1.30, .64), (1.30, .78), (.48, .80)], .035); s.plate(x, [(1.16, .64), (1.46, .64), (1.40, 1.36), (1.24, 1.36)], .035)   # pinto at unahan
        s.box((min(x, x - q * .02), -2.13, 1.44), (max(x, x - q * .02), -.32, 1.46), "chrome", .004); s.box((min(x, x - q * .02), -2.13, 1.60), (max(x, x - q * .02), -.32, 1.615), "chrome", .003)   # hawakan sa bintana
        s.tube([(x + q * .035, -2.13, 1.835), (x + q * .06, -1.4, 1.80), (x + q * .035, -.32, 1.835)], .035, "goma", 8)   # nakarolyong trapal
        s.box((min(x - q * .05, x + q * .10), -1.15, .42), (max(x - q * .05, x + q * .10), 1.25, .62), "skin", .015); s.box((min(x, x + q * .14), -1.1, .38), (max(x, x + q * .14), 1.2, .43), "chrome", .01)
        s.arch(-1.75, .60, x - q * .02, x + q * .15, a0=-22, a1=200, flare=.10, n=18); s.arch(1.95, .56, q * .54, q * 1.04, how="main", a0=2, a1=160); s.box((min(q * .54, q * 1.04), .98, .60), (max(q * .54, q * 1.04), 1.44, .66), "main", .01)
        # upuan
        s.box((min(q * .52, q * .94), -3.05, .98), (max(q * .52, q * .94), -.36, 1.08), "upuan", .03); s.box((min(q * .54, q * .92), -3.04, .63), (max(q * .54, q * .92), -.38, .98), "loob"); s.box((min(q * .88, q * .955), -3.0, 1.12), (max(q * .88, q * .955), -2.45, 1.5), "upuan", .02)
        s.box((q * .47 - .24, .18, .86), (q * .47 + .24, .62, .98), "upuan", .03); s.box((q * .47 - .24, .08, .96), (q * .47 + .24, .19, 1.52), "upuan", .03); s.box((q * .47 - .2, .2, .63), (q * .47 + .2, .6, .86), "loob")
        s.tube([(q * .40, -3.25, 1.93), (q * .40, -.4, 1.93)], .014); [s.tube([(q * .40, y, 1.93), (q * .40, y, 2.06)], .010) for y in (-3.1, -1.8, -.5)]
        # salamin at braso
        s.tube([(q * .96, 1.30, 1.80), (q * 1.12, 1.42, 1.82), (q * 1.22, 1.46, 1.72), (q * 1.22, 1.46, 1.36)], .014); s.box((q * 1.22 - .085, 1.45, 1.44), (q * 1.22 + .085, 1.48, 1.70), "loob", .02); s.box((q * 1.22 - .07, 1.444, 1.46), (q * 1.22 + .07, 1.452, 1.68), "chrome", .0)
        # ilaw sa harap
        s.ilaw((q * .47, 2.60, .93), .105); s.lathe([(.05, -.02), (.055, .02), (.04, .04)], (q * .74, 2.50, .92), "Y", "pula", 12)
        likod(s, q); s.tube([(q * .56, 1.42, 1.18), (q * .30, 2.35, 1.17)], .012)
        s.lathe([(.012, -.16), (.018, .05), (.035, .12), (.06, .16), (.055, .162)], (q * .30, 2.10, 1.27), "Y", "chrome", 12)   # torotot
    # bubong: pakurba ang ibabaw, bilog ang likod
    A = [-1.02, -.98, -.82, -.55, -.2, .2, .55, .82, .98, 1.02]; R = lambda x: .20 * (1 - (abs(x) / 1.02) ** 3.2)
    s.loft([[V((x * k, y, 1.99 + R(x) * h)) for x in A] for y, k, h in ((-3.41, .97, .02), (-3.39, .99, .45), (-3.30, 1., .80), (-3.1, 1., .97), (-1.2, 1., 1.05), (1.0, 1., 1.))], "bubong", thick=.03)
    # nakausling labi ng bubong sa likod, at arko ng pinto
    L_ = lambda q, how: s.loft([[V((x * k, y + .30 * (abs(x) / 1.02) ** 4, z + R(x) * h)) for x in A] for y, k, z, h in q], how, thick=.018); L_(((-3.34, 1.02, 1.835, .05), (-3.505, 1.03, 1.838, .08), (-3.53, 1.035, 1.86, .12), (-3.525, 1.035, 1.965, .42)), "skin"); L_(((-3.525, 1.035, 1.965, .42), (-3.46, 1.02, 1.99, .74), (-3.28, 1., 1.995, .86)), "bubong")
    a_ = [(-.50, .64), (-.50, 1.52)] + [(-.50 + .22 - math.cos(math.radians(t)) * .22, 1.56 + math.sin(math.radians(t)) * .22) for t in range(0, 91, 15)]; a_ += [(-x, z) for x, z in a_[::-1]]; b_ = [(x * 1.02 if abs(x) > .49 else x, max(z, z if z < 1.5 else 1.86)) for x, z in a_]
    s.loft([[V((x, -3.385, z)) for x, z in a_], [V((x, -3.385, z)) for x, z in b_]], "skin", thick=.02); s.tube([(x, -3.40, z) for x, z in a_], .016)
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
    # estribo: tapakan ng mga sumasabit, pulang balangkas at guhit na pula at puti
    s.box((-.52, -3.42, .56), (.52, -3.04, .635), "loob"); s.box((-.90, -3.24, .56), (.90, -3.04, .635), "loob"); s.box((-.80, -3.92, .405), (.80, -3.40, .44), "loob", .006); s.box((-.82, -3.94, .325), (.82, -3.905, .435), "skin", .004); [s.box((min(q * .80, q * .835), -3.94, .32), (max(q * .80, q * .835), -3.42, .445), "pula", .006) for q in (-1, 1)]
    [s.box((-.78, y, .438), (.78, y + .012, .448), "chrome", .0) for y in (-3.86, -3.78, -3.70, -3.62, -3.54)]; [s.tube([(q * .44, -3.90, .33), (q * .44, -3.40, .30), (q * .44, -3.1, .42)], .022, "pula", 6) for q in (-1, 1)]
    s.lathe([(.36, -.09), (.38, -.04), (.38, .04), (.36, .09), (.24, .10), (.22, .03), (.05, .03)], (-1.06, 1.02, 1.02), "-X", "goma", 22) if False else None
    s.tube([(.60, -1.0, .34), (.60, -2.3, .32), (.60, -2.62, .32)], .032, "goma", 8)   # tambutso: lata at bukang dulo na nakausli sa likod
    s.lathe([(.034, 0), (.09, .05), (.09, .52), (.045, .58)], (.60, -2.62, .32), "-Y", "chrome", 16); s.tube([(.60, -3.18, .30), (.61, -3.60, .25), (.62, -3.92, .22)], .042, "chrome", 12); s.lathe([(.042, 0), (.046, .06), (.068, .15), (.071, .155), (.064, .15), (.040, .04)], (.62, -3.90, .222), "-Y", "chrome", 14); s.lathe([(.040, .0), (.001, .002)], (.62, -3.945, .222), "-Y", "goma", 12)
    s.tube([(-.86, -1.75, .38), (.86, -1.75, .38)], .06, "goma", 8); s.tube([(-.86, 1.95, .38), (.86, 1.95, .38)], .04, "goma", 8); [s.tube([(-X, y, 1.985), (X, y, 1.985)], .018, "loob", 6) for y in (-2.4, -1.4, -.3, .6)]
    s.tube([(.75, 1.5, 1.88), (.77, 1.5, 3.1)], .004, "chrome", 4)
    s.tapos([s.gulong("g0", (-.86, 1.95, .38), .38, .22), s.gulong("g1", (.86, 1.95, .38), .38, .22), s.gulong("g2", (-.88, -1.75, .38), .38, .24), s.gulong("g3", (.88, -1.75, .38), .38, .24)])


def jeep():
    """Unang disenyo ng jeep"""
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
    s.box((-.80, -3.92, .405), (.80, -3.50, .44), "loob", .006); s.box((-.82, -3.945, .38), (.82, -3.91, .445), "chrome", .008); [s.box((q * .60 - .03, -3.90, .36), (q * .60 + .03, -3.36, .41), "chrome", .006) for q in (-1, 1)]; s.box((-1.0, -3.52, .42), (1.0, -3.34, .60), "skin", .03); s.box((-.99, -3.40, .56), (.99, -3.30, .64), "loob")
    s.lathe([(.36, -.09), (.38, -.04), (.38, .04), (.36, .09), (.24, .10), (.22, .03), (.05, .03)], (-1.06, 1.02, 1.02), "-X", "goma", 22) if False else None
    s.tube([(.60, -1.0, .34), (.60, -2.3, .32), (.60, -2.62, .32)], .032, "goma", 8)   # tambutso: lata at bukang dulo na nakausli sa likod
    s.lathe([(.034, 0), (.09, .05), (.09, .52), (.045, .58)], (.60, -2.62, .32), "-Y", "chrome", 16); s.tube([(.60, -3.18, .30), (.61, -3.60, .25), (.62, -3.92, .22)], .042, "chrome", 12); s.lathe([(.042, 0), (.046, .06), (.068, .15), (.071, .155), (.064, .15), (.040, .04)], (.62, -3.90, .222), "-Y", "chrome", 14); s.lathe([(.040, .0), (.001, .002)], (.62, -3.945, .222), "-Y", "goma", 12)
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


def motor():
    """Rider 150: sporty na underbone; x = 0 ang gitna"""
    reset(); s = Hugis(pinta.MOTOR, "motor"); Q = (-1, 1); lo = lambda *v: (min(v), max(v))
    sec = lambda y, w, z0, z1, k=.5: [V((a * w, y, z0 + b * (z1 - z0))) for a, b in ((-k, 0), (-1, .30), (-.96, .70), (-.55, 1), (.55, 1), (.96, .70), (1, .30), (k, 0))]
    side = lambda q, pts, x, w=.012, how="skin", tilt=0.: s.loft([[V((q * (x + dx + tilt * (z - .5)), y, z)) for y, z in pts] for dx in (0, w)], how, close=True, smooth=25)
    # tinidor at tapaludo sa harap
    for q in Q:
        s.tube([(q * .078, .455, .99), (q * .078, .53, .72), (q * .078, .565, .57)], .0165, "chrome", 10); s.tube([(q * .078, .545, .645), (q * .078, .60, .44), (q * .078, .64, .285)], .025, "loob", 10); s.box((*lo(q * .055, q * .10)[:1], .615, .255), (lo(q * .055, q * .10)[1], .675, .325), "loob", .010)
        # manibela, silinyador, preno, salamin na matulis
        s.tube([(q * .078, .45, .985), (q * .15, .435, 1.005), (q * .25, .385, 1.005), (q * .345, .325, .99)], .011, "loob", 8); s.tube([(q * .235, .392, 1.006), (q * .355, .320, .988)], .0175, "goma", 10); s.lathe([(.019, 0), (.019, .014), (.010, .018)], (q * .36, .317, .987), "X" if q > 0 else "-X", "chrome", 10)
        s.tube([(q * .19, .435, 1.00), (q * .25, .455, 1.00), (q * .345, .405, .985)], .005, "loob", 5); s.box((lo(q * .18, q * .225)[0], .385, .985), (lo(q * .18, q * .225)[1], .425, 1.035), "loob", .008)
        s.tube([(q * .20, .41, 1.03), (q * .205, .405, 1.09), (q * .245, .40, 1.155)], .006, "goma", 6); s.loft([[V((q * (.265 + a * .062 * k), .395 + d + abs(a) * .006, 1.190 + b * .036 * k)) for a, b in ((-1, -.3), (-.55, .75), (.5, 1), (1, .35), (.75, -.75), (-.3, -1))] for d, k in ((.022, .55), (.010, 1.), (-.004, 1.))], "loob", close=True); s.loft([[V((q * (.265 + a * .054), .3895 + abs(a) * .006, 1.190 + b * .030)) for a, b in ((-1, -.3), (-.55, .75), (.5, 1), (1, .35), (.75, -.75), (-.3, -1))] for _ in (0,)] + [[V((q * .265, .3895, 1.19)) for _ in range(6)]], "chrome", close=False)
        s.loft([[V((q * (.105 + a * .030), y, .865 + b * .012)) for a, b in ((-1, -1), (-1, 1), (1, .6), (1, -.6))] for y in (.50, .545)], "pula", close=True)   # signal light
    s.box((-.105, .435, .955), (.105, .485, .985), "loob", .010); s.box((-.10, .495, .70), (.10, .555, .735), "loob", .010); s.tube([(0, .44, .98), (0, .525, .71)], .026, "loob", 8)
    A = [math.radians(18 + 128 * i / 13) for i in range(14)]; s.loft([[V((x, .64 + math.cos(a) * (.322 + dz + (.010 if i in (0, 13) else 0)), .29 + math.sin(a) * (.322 + dz))) for i, a in enumerate(A)] for x, dz in ((-.060, -.030), (-.050, .0), (-.018, .016), (.018, .016), (.050, .0), (.060, -.030))], "skin", thick=.006, smooth=30)
    # ulo: matulis na takip, malinaw na ilaw, maliit na windscreen
    s.loft([[V((a * w, y + ys * b, z0 + b * (z1 - z0))) for a, b in ((-.35, 0), (-.85, .22), (-1, .55), (-.62, 1), (.62, 1), (1, .55), (.85, .22), (.35, 0))] for y, ys, w, z0, z1 in ((.36, .0, .070, .90, 1.015), (.43, -.02, .125, .80, 1.05), (.52, -.05, .130, .755, 1.045), (.60, -.10, .100, .745, .985), (.645, -.13, .055, .755, .91))], "skin", close=True, smooth=22)
    s.loft([[V((a * w, y, z)) for a, y, z in ((-1, .585, .895), (-.55, .645, .775), (0, .662, .752), (.55, .645, .775), (1, .585, .895), (.45, .605, .915), (0, .618, .895), (-.45, .605, .915))] for w in (.080, .088)] , "ilaw", close=False) if False else None
    for q in Q: s.loft([[V((q * x, y + o, z)) for x, y, z in ((.010, .668, .770), (.045, .652, .775), (.088, .598, .868), (.104, .560, .915), (.052, .600, .905), (.010, .628, .872))] for o in (-.03, .008)], "ilaw", close=True, smooth=20)
    s.box((-.012, .625, .76), (.012, .672, .875), "loob", .004); s.loft([[V((x * w, y, z)) for x in (-1, -.5, 0, .5, 1)] for w, y, z in ((.082, .565, 1.000), (.072, .505, 1.060), (.050, .455, 1.095))], "loob", thick=.006); s.box((-.055, .385, 1.005), (.055, .415, 1.045), "loob", .010); s.box((-.042, .382, 1.012), (.042, .386, 1.038), "ilaw", .0)
    # gulugod ng kaha: mula ulo pababa sa ilalim ng upuan
    s.loft([sec(y, w, z0, z1, .7) for y, w, z0, z1 in ((.46, .050, .74, .90), (.38, .070, .66, .855), (.24, .082, .60, .785), (.10, .090, .57, .745), (-.05, .092, .58, .745), (-.16, .090, .62, .75))], "loob", close=True, smooth=35); s.lathe([(.028, 0), (.032, .010), (.022, .020), (.001, .022)], (0, .16, .765), "Z", "chrome", 14)
    for q in Q:
        # pakpak sa gilid, talim pababa, at takip sa ilalim ng makina
        side(q, [(.465, .845), (.40, .855), (.22, .775), (.02, .725), (-.12, .705), (-.06, .650), (.10, .640), (.20, .655), (.34, .700), (.43, .770)], .088, .018, "skin", .10)
        side(q, [(.20, .665), (.335, .690), (.345, .610), (.285, .520), (.265, .420), (.315, .300), (.415, .150), (.370, .140), (.215, .215), (.165, .330), (.150, .460), (.115, .580), (.08, .650)], .098, .014, "skin", .05)
        side(q, [(.375, .142), (.225, .215), (.10, .235), (-.04, .230), (-.05, .205), (.10, .165), (.30, .135)], .072, .036, "skin", .0)
        side(q, [(.36, .700), (.42, .765), (.41, .60), (.375, .520), (.345, .610)], .080, .010, "loob", .05)
        side(q, [(-.05, .640), (.08, .640), (.05, .560), (-.06, .470), (-.24, .455), (-.27, .52), (-.22, .640)], .086, .012, "loob", .03); [s.lathe([(.007, 0), (.005, .005)], (q * .104, y, z), "X" if q > 0 else "-X", "chrome", 8) for y, z in ((.02, .60), (-.20, .50), (-.20, .61))]
        # balangkas, tapakan, shock
        s.tube([(q * .070, .35, .70), (q * .080, .16, .60), (q * .085, -.08, .50), (q * .085, -.14, .32)], .018, "loob", 8); s.tube([(q * .085, -.10, .52), (q * .085, -.45, .72), (q * .06, -.86, .85)], .014, "loob", 7); s.tube([(q * .075, -.12, .335), (q * .085, -.35, .315), (q * .078, -.64, .29)], .022, "loob", 8)
        s.tube([(q * .08, .00, .275), (q * .23, .00, .270)], .009, "chrome", 6); s.tube([(q * .150, .00, .273), (q * .235, .00, .273)], .016, "goma", 8); s.plate(q * .098, [(-.17, .33), (-.13, .30), (-.33, .385), (-.35, .42)], .010, "loob", .003); s.tube([(q * .10, -.34, .400), (q * .21, -.34, .400)], .013, "goma", 8)
    s.tube([(0, -.13, .42), (0, -.24, .62)], .030, "upuan", 10); s.tube([(0, -.11, .38), (0, -.26, .66)], .012, "chrome", 8)
    # radiator
    s.box((-.088, .345, .46), (.088, .375, .665), "loob", .006); [s.box((-.078, .374, .475 + i * .012), (.078, .379, .480 + i * .012), "galva", .0) for i in range(15)]
    # buntot at upuan
    s.loft([[V((a * w, y, z0 + b * (z1 - z0))) for a, b in ((-.35, .05), (-.95, .40), (-1, .75), (-.6, 1), (.6, 1), (1, .75), (.95, .40), (.35, .05))] for y, w, z0, z1 in ((-.04, .092, .610, .735), (-.18, .108, .625, .765), (-.40, .112, .675, .815), (-.62, .096, .740, .865), (-.82, .066, .800, .905), (-.94, .030, .850, .920))], "skin", close=True, smooth=28)
    s.loft([[V((a * w, y, z + b * .032)) for a, b in ((-1, -1), (-1, .2), (-.6, 1), (.6, 1), (1, .2), (1, -1))] for y, w, z in ((.06, .055, .765), (.0, .082, .772), (-.18, .118, .782), (-.32, .122, .790), (-.38, .112, .826), (-.54, .106, .846), (-.72, .084, .880), (-.80, .055, .895))], "goma", close=True, smooth=60)
    for q in Q: s.tube([(q * .090, -.60, .845), (q * .105, -.76, .905), (q * .085, -.92, .950), (q * .03, -.965, .955)], .011, "loob", 8)
    s.tube([(-.03, -.965, .955), (.03, -.965, .955)], .011, "loob", 8); s.loft([[V((a * w, y, z)) for a, z in ((-1, .905), (-.6, .925), (.6, .925), (1, .905), (.5, .862), (-.5, .862))] for y, w in ((-.90, .055), (-.965, .040))], "pula", close=True)
    s.plate(0, [(-.74, .74), (-.88, .80), (-1.06, .565), (-1.035, .555), (-.87, .70), (-.76, .68)], .075, "goma", .006); s.box((-.10, -1.066, .55), (.10, -1.058, .65), "skin", .0)
    for q in Q: s.tube([(q * .03, -.965, .69), (q * .10, -.985, .695)], .006, "goma", 5); s.loft([[V((q * (.12 + a * .030), y, .697 + b * .012)) for a, b in ((-1, -1), (-1, 1), (1, .6), (1, -.6))] for y in (-1.00, -.965)], "pula", close=True)
    # makina
    s.box((-.090, -.12, .225), (.090, .15, .40), "loob", .03); s.lathe([(.086, 0), (.092, .010), (.082, .030), (.05, .038)], (.088, -.03, .315), "X", "loob", 20); s.lathe([(.040, 0), (.040, .006), (.001, .008)], (.126, -.03, .315), "X", "chrome", 14); s.lathe([(.070, 0), (.078, .012), (.068, .028), (.04, .034)], (-.088, .03, .315), "-X", "loob", 18); [s.lathe([(.007, 0), (.006, .008)], (.108 * q, -.03 + math.cos(a) * .078, .315 + math.sin(a) * .078), "X" if q > 0 else "-X", "chrome", 6) for q in Q for a in [i * math.tau / 7 for i in range(7)]]
    for i in range(6): z = .395 + i * .020; y = .12 + i * .012; s.box((-.066, y - .066, z), (.066, y + .066, z + .009), "galva", .003)
    s.box((-.060, .11, .51), (.060, .25, .60), "loob", .014); s.box((-.045, -.10, .42), (.045, .04, .54), "goma", .015); [s.tube([(x, -.60, z), (x, -.10, z + .01)], .004, "goma", 4) for x in (-.055,) for z in (.255, .325)]
    # tambutso: maikli at pataas, may pilak na panangga
    s.tube([(.02, .245, .52), (.03, .315, .44), (.05, .30, .28), (.085, .17, .195), (.110, -.02, .190), (.125, -.20, .230)], .018, "loob", 10); a, b = V((.128, -.19, .225)), V((.165, -.80, .490)); C_ = lambda t0, t1, r0, r1, how, o=(0, 0, 0): s.add(cyl(a.lerp(b, t0) + V(o), a.lerp(b, t1) + V(o), r0, "dark", r2=r1, seg=18, bevel=0), how)
    C_(0, .22, .024, .050, "chrome"); C_(.22, .80, .054, .056, "loob"); C_(.80, .97, .056, .040, "chrome"); C_(.96, .985, .027, .027, "goma"); C_(.05, .62, .030, .054, "galva", (.014, -.002, -.006))
    A = [math.radians(35 + 105 * i / 9) for i in range(10)]; s.loft([[V((x, -.62 + math.cos(a_) * (.315 + dz), .29 + math.sin(a_) * (.315 + dz))) for a_ in A] for x, dz in ((-.055, -.02), (-.045, .008), (.045, .008), (.055, -.02))], "loob", thick=.006); s.tube([(-.10, -.02, .24), (-.17, .10, .06), (-.20, .13, .02)], .009, "loob", 6)
    s.tapos([s.gulong("g0", (0, .64, .29), .29, .080, mags=True, rotor=.140), s.gulong("g1", (0, -.62, .29), .29, .105, mags=True, rotor=.105)])


if __name__ == "__main__":
    for n in sys.argv[1:] or ("jeep", "jeepb", "trike", "motor"): globals()[n]()
