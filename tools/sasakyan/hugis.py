"""Hugis ng jeepney at tricycle -> assets/models/{jeep,trike}.glb. Blender axes: +Y harap, +X kanan, +Z taas.
Mga node: "katawan" at mga gulong "g0".. na may sariling gitna (umiikot sa X; ang mga nasa harap ay lumiliko sa Z)."""
import os, sys, json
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
                if s.name in ("tank", "hukay", "dozer") and k == 2: r = S["T"]; b = None; w2 = 1.7 if s.name == "dozer" else 1.6; a = [((q.y - S["yb"]) / (S["yf"] - S["yb"]), S["z1"] - (q.x + w2) / (2 * w2) * (S["z1"] - S["z0"])) for q in P]
                elif k == 0 and labas: r = S["R" if n.x > 0 else "L"]; a = [((q.y - S["yb"]) / (S["yf"] - S["yb"]), q.z) for q in P]; a = a if n.x > 0 else [(1 - u, z) for u, z in a]
                elif k == 1 and labas: w = dict(jeep=1.1, jeepb=1.1, trike=1.25, motor=.45, scoot=.45, ebike=.55, tank=1.6, hukay=1.6, dozer=1.7).get(s.name) or S["w"]; r = S["F" if n.y > 0 else "B"]; a = [((q.x + w) / (2 * w), q.z) for q in P]; a = [(1 - u, z) for u, z in a] if n.y > 0 else a
                if r: b = [(r[0] + u * r[2], r[1] + (S["z1"] - z) / (S["z1"] - S["z0"]) * r[3]) for u, z in a]
                else: t = "main" if s.name in ("motor", "scoot", "ebike", "tank", "hukay", "dozer", "trak", "pickup") else "galva"
            elif how in ("hl", "tl"):   # mga ilaw: diretsong tama ng larawan mula sa harap (hl) o likod (tl)
                x0, x1, z0, z1 = S[how]; r = S[how.upper()]; cl = lambda v: min(.995, max(.005, v)); b = [(r[0] + (cl((x1 - q.x) / (x1 - x0)) if how == "hl" else cl((q.x - x0) / (x1 - x0))) * r[2], r[1] + cl((z1 - q.z) / (z1 - z0)) * r[3]) for q in P]
            elif how == "bubong":
                if n.z > .15 or k != 2: r = S["T"]; b = [(r[0] + (q.y - S["yb"]) / (S["yf"] - S["yb"]) * r[2], r[1] + min(1, max(0, (q.x + 1.25) / 2.5)) * r[3]) for q in P]
                else: t = "loob"
            if r is None:
                x0, y0, W, H = pinta.swbox(S, pinta.SWATCH.index(t)); x0, y0, W, H = x0 + 10, y0 + 10, W - 20, H - 20; f, g = ((1, 2), (0, 2), (0, 1))[k]; u0, v0 = min(q[f] for q in P), min(q[g] for q in P); d = max(max(q[f] for q in P) - u0, max(q[g] for q in P) - v0, .8); b = [(x0 + (q[f] - u0) / d * W, y0 + (q[g] - v0) / d * min(W, H)) for q in P]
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
    def mukha(s, pts, f, how, kapal=.02, hati=2, mag=.05):
        """Balat na sumusunod sa kurbang y = f(x, z); pts = gilid sa (x, z); may lalim na kapal papasok"""
        bm = bmesh.new(); vs = [bm.verts.new((x, 0, z)) for x, z in pts]; bm.faces.new(vs); bmesh.ops.triangulate(bm, faces=bm.faces[:], ngon_method="EAR_CLIP")
        for _ in range(hati):
            e = [e for e in bm.edges if e.calc_length() > mag]
            if e: bmesh.ops.subdivide_edges(bm, edges=e, cuts=1); bmesh.ops.triangulate(bm, faces=[g for g in bm.faces if len(g.verts) > 3]); bmesh.ops.beautify_fill(bm, faces=bm.faces[:], edges=[e for e in bm.edges if not e.is_boundary])
        for v in bm.verts: v.co.y = f(v.co.x, v.co.z)
        sg = 1 if kapal > 0 else -1; x = bmesh.ops.extrude_edge_only(bm, edges=[e for e in bm.edges if e.is_boundary])
        for v in x["geom"]:
            if isinstance(v, bmesh.types.BMVert): v.co.y -= kapal
        o = obj_from_bm(bm, "m", "dark", 34, uv=False)
        if sum(p.normal.y * p.area for p in o.data.polygons) * sg < 0: o.data.flip_normals()
        return s.add(o, how)
    def butas(s, labas, mga, x, w, how):
        """Lapat na bakal sa plano ng YZ na may mga butas"""
        bm = bmesh.new(); E = []
        for q in [labas] + mga: vs = [bm.verts.new((x, y, z)) for y, z in q]; E += [bm.edges.new((vs[i], vs[(i + 1) % len(vs)])) for i in range(len(vs))]
        bmesh.ops.triangle_fill(bm, use_beauty=True, use_dissolve=False, edges=E); g = bmesh.ops.extrude_face_region(bm, geom=bm.faces[:]); bmesh.ops.translate(bm, vec=(w, 0, 0), verts=[v for v in g["geom"] if isinstance(v, bmesh.types.BMVert)])
        return s.add(obj_from_bm(bm, "b", "dark", 30, uv=False), how)
    def disko(s, x, R, n=48):
        """Disc ng preno: singsing na may walong malaking butas, walong paikot na hiwa at mga pares ng butas; apat na baluktot na braso at gitnang singsing"""
        P = lambda r, a: (math.cos(a) * r * R, math.sin(a) * r * R); C = lambda r, a, c, k=6: [(P(r, a)[0] + math.cos(i * math.tau / k) * c * R, P(r, a)[1] + math.sin(i * math.tau / k) * c * R) for i in range(k)]; K = []
        for i in range(8):
            b = i * math.tau / 8; D = lambda L: [P(r, b + math.radians(d)) for d, r in L]
            K += [C(.93, b, .026), C(.825, b + .035, .026), D([(7, .90), (9, .945), (17, .945), (22, .935), (22.5, .86), (20, .78), (17, .80), (15, .845), (9, .85)]), D([(28, .79), (30, .765), (33, .81), (36, .87), (39.5, .915), (39, .945), (35, .93), (32, .87)])]
        s.butas([P(1, i * math.tau / n) for i in range(n)], [[P(.735 - (.02 if i % 8 in (0, 1) else 0), i * math.tau / 32) for i in range(32)]] + K, x, .0045, "bakal")
        s.butas([P(.40, i * math.tau / 32) for i in range(32)], [[P(.25, i * math.tau / 24) for i in range(24)]] + [C(.33, i * math.tau / 4 + .1, .04, 8) for i in range(4)] + [[P(r, i * math.tau / 4 + .1 + math.radians(d)) for r, d in ((.30, 18), (.36, 18), (.365, 45), (.36, 72), (.30, 72), (.295, 45))] for i in range(4)], x - .001, .0045, "galva")
        for i in range(4): a = i * math.tau / 4 + .1; m = [(.38, .12), (.50, .085), (.62, .06), (.76, .04)]; q = [P(r_, a + (r_ - .38) * .55 + w_ * 1.0) for r_, w_ in m] + [P(r_, a + (r_ - .38) * .55 - w_ * 1.0) for r_, w_ in m[::-1]]; s.butas(q, [], x + .0005, .0035, "galva")
    def gulong(s, name, at, r, w, hub="main", spokes=0, mags=False, rotor=.135, panig=1, tadyang=5):
        """Isang gulong bilang sariling node, gitna sa zero"""
        keep, s.parts = s.parts, []; h = w / 2; t = r * (.21 if mags else .30)
        o = lathe([(r - t, -h * .8), (r - t * .35, -h), (r - .02, -h * .86), (r, -h * .5), (r, h * .5), (r - .02, h * .86), (r - t * .35, h), (r - t, h * .8)], "dark", 26 if not spokes else 24); bm = bmesh.new(); bm.from_mesh(o.data); [bmesh.ops.delete(bm, geom=[f for f in bm.faces if len(f.verts) > 8], context="FACES_ONLY")]; bm.to_mesh(o.data); bm.free(); o.data.transform(Matrix.Rotation(math.pi / 2, 4, "Y")); s.add(o, "goma")
        if mags:   # aloy na rim, limang tadyang, at rotor ng preno
            s.lathe([(r - t + .004, -h * .8), (r - t + .004, h * .8), (r - t - .016, h * .8), (r - t - .026, 0), (r - t - .016, -h * .8)], (0, 0, 0), "X", "upuan", 32, True); s.add(cyl((-h * .8, 0, 0), (h * .8, 0, 0), .032, "dark", seg=12), "loob"); s.disko(h * .95 if panig > 0 else -h * .95 - .0045, rotor) if rotor else None
            for i in range(tadyang):   # nakahating tadyang
                for sg in (-1, 1): q = plate([(-.011, .02), (.011, .02), (sg * .046 + .008, r - t - .010), (sg * .046 - .008, r - t - .010)], .018, "dark", bevel=.003, seg=1); q.data.transform(Matrix.Rotation(i * math.tau / tadyang, 4, "X")); s.add(q, "upuan")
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
        b = join(s.parts, "katawan"); tatlo(b); me = b.data.copy(); lo = bpy.data.objects.new("malayo", me); bpy.context.scene.collection.objects.link(lo); q = lo.modifiers.new("d", "DECIMATE"); q.ratio = .16 if s.name[0] in "jt" else .30; bpy.context.view_layer.objects.active = lo; bpy.ops.object.select_all(action="DESELECT"); lo.select_set(True); bpy.ops.object.modifier_apply(modifier="d"); lo.data.validate(); wheels = wheels + [lo]; export(f"{MODELS}/{s.name}.glb", [b] + wheels); print(s.name, sum(len(p.vertices) - 2 for o in [b] + wheels for p in o.data.polygons), "tatsulok", [round(v, 2) for v in b.dimensions])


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
    s.box((-.105, .435, .955), (.105, .485, .985), "loob", .010); s.box((-.10, .495, .70), (.10, .555, .735), "loob", .010); s.tube([(0, .44, .98), (0, .525, .71)], .026, "loob", 8)
    A = [math.radians(18 + 128 * i / 13) for i in range(14)]; s.loft([[V((x, .64 + math.cos(a) * (.322 + dz + (.010 if i in (0, 13) else 0)), .29 + math.sin(a) * (.322 + dz))) for i, a in enumerate(A)] for x, dz in ((-.060, -.030), (-.050, .0), (-.018, .016), (.018, .016), (.050, .0), (.060, -.030))], "skin", thick=.006, smooth=30)
    # ulo: malaking lente na hugis kalasag, ilaw sa gilid na may kahel, maliit na V sa itaas, at itim na visor
    X = lambda z, T: next((a[1] + (b[1] - a[1]) * (z - a[0]) / (b[0] - a[0]) for a, b in zip(T, T[1:]) if z <= b[0]), T[-1][1])
    ff = lambda x, z: X(max(z, .70), ((.70, .640), (.735, .668), (.775, .684), (.83, .683), (.905, .652), (.955, .610), (1.01, .545))) - 4.6 * x * x
    kal = lambda p: p + [(-x, z) for x, z in p[::-1] if x > .0005]
    gilid = kal([(0, .985), (.05, .992), (.100, .990), (.152, 1.000), (.160, .972), (.146, .905), (.124, .842), (.106, .775), (.074, .722), (.034, .700), (0, .697)])
    s.mukha(gilid, lambda x, z: ff(x, z) - .010, "skin", .012, 3, .035)
    R = lambda k, y, dz: [V((x * k, (ff(x, z) - .020) * (1 - t) + y * t, (z - .87) * k + .87 + dz)) for x, z in gilid for t in (1. if y else 0.,)]
    s.loft([R(1., 0, 0), [V((x * 1.04, ff(x, z) - .055, (z - .87) * 1.02 + .872)) for x, z in gilid], [V((x * .92, .47 - .25 * abs(x), (z - .87) * .92 + .885)) for x, z in gilid], [V((x * .62, .39, (z - .87) * .66 + .90)) for x, z in gilid]], "skin", close=True, smooth=30)
    s.mukha(kal([(0, .903), (.080, .905), (.092, .866), (.086, .828), (.076, .780), (.050, .746), (.026, .730), (0, .728)]), lambda x, z: ff(x, z) + .012 - 1.2 * x * x, "hl", .026)
    s.mukha([(.095, .908), (.100, .842), (.130, .882), (.150, .976), (.133, .965)], lambda x, z: ff(x, z) + .006, "hl", .02); s.mukha([(-x, z) for x, z in [(.095, .908), (.100, .842), (.130, .882), (.150, .976), (.133, .965)]][::-1], lambda x, z: ff(x, z) + .006, "hl", .02)
    s.mukha(kal([(0, .945), (.024, .959), (.040, .959), (.031, .934), (0, .912)]), lambda x, z: ff(x, z) + .004, "hl", .014)
    vv = lambda x, z: .622 - (z - .955) * .92 - 2.6 * x * x
    s.mukha(kal([(0, .955), (.022, .969), (.050, .969), (.062, .955), (.082, .992), (.098, .985), (.088, 1.060), (.066, 1.098), (.030, 1.112), (0, 1.114)]), vv, "dalawa", .014); s.mukha(kal([(0, 1.040), (.018, 1.048), (.018, 1.062), (0, 1.072)]), lambda x, z: vv(x, z) + .0015, "kintab", .002, 0)
    for q in Q:   # tangkay ng signal light sa ilalim ng ilaw, itim na baba
        s.tube([(q * .05, .600, .705), (q * .13, .605, .712)], .009, "loob", 6); s.lathe([(.012, -.034), (.024, -.012), (.025, .010), (.021, .020)], (q * .150, .610, .713), "Y", "loob", 12); s.lathe([(.022, .018), (.020, .032), (.010, .042), (.001, .044)], (q * .150, .610, .713), "Y", "amber", 12)
    s.loft([[V((a * w, y, z)) for a, z in ((-1, z0), (-1, z1), (1, z1), (1, z0))] for y, w, z0, z1 in ((.56, .060, .690, .715), (.635, .066, .686, .706), (.690, .030, .694, .704))], "loob", close=True)
    s.box((-.055, .385, 1.005), (.055, .415, 1.050), "loob", .010); s.box((-.042, .382, 1.012), (.042, .386, 1.040), "led", .0)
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
    s.loft([[V((a * w, y, z0 + b * (z1 - z0))) for a, b in ((-.35, .0), (-.95, .12), (-1, .80), (-.6, 1), (.6, 1), (1, .80), (.95, .12), (.35, .0))] for y, w, z0, z1 in ((-.04, .092, .610, .735), (-.18, .108, .625, .765), (-.40, .112, .675, .815), (-.62, .096, .740, .865), (-.82, .066, .800, .905), (-.94, .030, .850, .920))], "skin", close=True, smooth=28)
    s.loft([[V((a * w, y, z + b * .032)) for a, b in ((-1, -1), (-1, .2), (-.6, 1), (.6, 1), (1, .2), (1, -1))] for y, w, z in ((.06, .055, .765), (.0, .082, .772), (-.18, .118, .782), (-.32, .122, .790), (-.38, .112, .826), (-.54, .106, .846), (-.72, .084, .880), (-.80, .055, .895))], "goma", close=True, smooth=60)
    for q in Q: s.tube([(q * .090, -.60, .845), (q * .105, -.76, .905), (q * .085, -.92, .950), (q * .03, -.965, .955)], .011, "loob", 8)
    s.tube([(-.03, -.965, .955), (.03, -.965, .955)], .011, "loob", 8); s.loft([[V((a * w, y, z)) for a, z in ((-1, .905), (-.6, .925), (.6, .925), (1, .905), (.5, .862), (-.5, .862))] for y, w in ((-.90, .055), (-.965, .040))], "ledpula", close=True)
    s.plate(0, [(-.74, .74), (-.88, .80), (-1.06, .565), (-1.035, .555), (-.87, .70), (-.76, .68)], .075, "goma", .006); s.box((-.10, -1.066, .55), (.10, -1.058, .65), "skin", .0)
    for q in Q: s.tube([(q * .03, -.965, .69), (q * .10, -.985, .695)], .006, "goma", 5); s.loft([[V((q * (.12 + a * .030), y, .697 + b * .012)) for a, b in ((-1, -1), (-1, 1), (1, .6), (1, -.6))] for y in (-1.00, -.965)], "amber", close=True)
    # makina
    s.box((-.090, -.12, .225), (.090, .15, .40), "loob", .03); s.lathe([(.086, 0), (.092, .010), (.082, .030), (.05, .038)], (.088, -.03, .315), "X", "loob", 20); s.lathe([(.040, 0), (.040, .006), (.001, .008)], (.126, -.03, .315), "X", "chrome", 14); s.lathe([(.070, 0), (.078, .012), (.068, .028), (.04, .034)], (-.088, .03, .315), "-X", "loob", 18); [s.lathe([(.007, 0), (.006, .008)], (.108 * q, -.03 + math.cos(a) * .078, .315 + math.sin(a) * .078), "X" if q > 0 else "-X", "chrome", 6) for q in Q for a in [i * math.tau / 7 for i in range(7)]]
    for i in range(6): z = .395 + i * .020; y = .12 + i * .012; s.box((-.066, y - .066, z), (.066, y + .066, z + .009), "galva", .003)
    s.box((-.060, .11, .51), (.060, .25, .60), "loob", .014); s.box((-.045, -.10, .42), (.045, .04, .54), "goma", .015); [s.tube([(x, -.60, z), (x, -.10, z + .01)], .004, "goma", 4) for x in (-.055,) for z in (.255, .325)]
    # tambutso: maikli at pataas, may pilak na panangga
    s.tube([(.02, .245, .52), (.03, .315, .44), (.05, .30, .28), (.085, .17, .195), (.110, -.02, .190), (.125, -.20, .230)], .018, "loob", 10); a, b = V((.128, -.19, .225)), V((.165, -.80, .490)); C_ = lambda t0, t1, r0, r1, how, o=(0, 0, 0): s.add(cyl(a.lerp(b, t0) + V(o), a.lerp(b, t1) + V(o), r0, "dark", r2=r1, seg=18, bevel=0), how)
    C_(0, .22, .024, .050, "chrome"); C_(.22, .80, .054, .056, "loob"); C_(.80, .97, .056, .040, "chrome"); C_(.96, .985, .027, .027, "goma"); C_(.05, .62, .030, .054, "galva", (.014, -.002, -.006))
    A = [math.radians(35 + 105 * i / 9) for i in range(10)]; s.loft([[V((x, -.62 + math.cos(a_) * (.315 + dz), .29 + math.sin(a_) * (.315 + dz))) for a_ in A] for x, dz in ((-.055, -.02), (-.045, .008), (.045, .008), (.055, -.02))], "loob", thick=.006); s.tube([(-.10, -.02, .24), (-.17, .10, .06), (-.20, .13, .02)], .009, "loob", 6)
    s.tapos([s.gulong("g0", (0, .64, .29), .29, .080, mags=True, rotor=.140), s.gulong("g1", (0, -.62, .29), .29, .105, mags=True, rotor=.105)])


def salamin(s, q, y=.40, x=.265, z=1.19, matulis=False):
    """Salamin sa manibela: tangkay, itim na likod, makintab na harap"""
    O = ((-1, -.3), (-.55, .75), (.5, 1), (1, .35), (.75, -.75), (-.3, -1)) if matulis else ((-1, -.2), (-.8, .6), (-.2, 1), (.5, .95), (1, .4), (.95, -.4), (.5, -.95), (-.4, -.9))
    s.tube([(q * (x - .070), y + .01, z - .17), (q * (x - .065), y + .008, z - .10), (q * (x - .015), y + .004, z - .035)], .006, "goma", 6); s.loft([[V((q * (x + a * .058 * k), y + d + abs(a) * .006, z + b * .040 * k)) for a, b in O] for d, k in ((.024, .55), (.010, 1.), (-.004, 1.))], "loob", close=True)
    s.loft([[V((q * (x + a * .051), y - .0055 + abs(a) * .006, z + b * .034)) for a, b in O], [V((q * x, y - .0055, z)) for _ in O]], "bakal", close=False)


def scoot():
    """Touch 150: scooter na patag ang tapakan"""
    reset(); s = Hugis(pinta.SCOOT, "scoot"); Q = (-1, 1); lo = lambda *v: (min(v), max(v)); kal = lambda p: p + [(-x, z) for x, z in p[::-1] if x > .0005]
    X = lambda z, T: next((a[1] + (b[1] - a[1]) * (z - a[0]) / (b[0] - a[0]) for a, b in zip(T, T[1:]) if z <= b[0]), T[-1][1])
    side = lambda q, pts, x, w=.012, how="skin", tilt=0., ty=0., y0=.4: s.loft([[V((q * (x + dx + tilt * (z - .5) + ty * (y - y0)), y, z)) for y, z in pts] for dx in (0, w)], how, close=True, smooth=25)
    # mukha: ilong na matulis, dalawang lente sa ibaba, LED na paakyat sa gilid
    ff = lambda x, z: X(max(z, .53), ((.53, .628), (.56, .650), (.635, .690), (.665, .680), (.74, .622), (.84, .535), (.95, .440), (.99, .405))) - (2.3 + 2.2 * max(0, z - .70)) * x * x
    G = kal([(0, .978), (.050, .972), (.082, .925), (.122, .845), (.180, .772), (.224, .728), (.212, .685), (.158, .642), (.126, .566), (.072, .540), (0, .536)])
    s.mukha(G, ff, "skin", .010, 3, .035); s.loft([[V((x, ff(x, z) - .008, z)) for x, z in G], [V((x * 1.02, ff(x, z) - .06, (z - .75) * .99 + .75)) for x, z in G], [V((x * .90, .33 + (z - .75) * .1, (z - .75) * .92 + .75)) for x, z in G]], "skin", close=True, smooth=30)
    s.mukha([(.004, .632), (.122, .644), (.108, .556), (.062, .544), (.004, .544)], lambda x, z: ff(x, z) + .006, "hl", .014); s.mukha([(-.004, .632), (-.004, .544), (-.062, .544), (-.108, .556), (-.122, .644)], lambda x, z: ff(x, z) + .006, "hl", .014)
    for q in Q: L = [(q * .050, .652), (q * .146, .680), (q * .209, .7125), (q * .207, .692), (q * .188, .664), (q * .138, .640), (q * .052, .640)]; s.mukha(L if q > 0 else L[::-1], lambda x, z: ff(x, z) + .005, "hl", .012)
    s.mukha(kal([(0, .958), (.034, .955), (.050, .915), (.030, .76), (0, .70)]), lambda x, z: ff(x, z) + .006, "kintab", .010, 3, .03)   # makintab na gitna
    # panangga sa binti: hiwang palabas sa gilid, at loob na nakaharap sa sakay
    for q in Q:
        side(q, [(.545, .690), (.42, .750), (.310, .775), (.268, .70), (.240, .55), (.212, .42), (.190, .335), (.34, .305), (.415, .370), (.440, .470), (.525, .560), (.600, .610)], .160, .020, "skin", .05, -.24)
        side(q, [(.52, .575), (.46, .50), (.435, .400), (.385, .400), (.385, .520), (.44, .590)], .168, .020, "dalawa", .05, -.24)   # hiwa ng hangin
        side(q, [(.36, .345), (.10, .350), (-.03, .372), (-.16, .455), (-.33, .490), (-.36, .400), (-.20, .320), (.02, .262), (.24, .250), (.36, .290)], .158, .020, "skin", .0)   # palda sa ilalim ng tapakan
        s.tube([(q * .172, .30, .345), (q * .172, .02, .352), (q * .160, -.10, .405)], .010, "goma", 6)
    s.loft([[V((a * w, y - .012 * (1 - abs(a)), z)) for a in (-1, -.55, 0, .55, 1)] for w, y, z in ((.185, .175, .335), (.198, .215, .45), (.200, .250, .62), (.178, .290, .80), (.120, .325, .925), (.075, .345, .975))], "dalawa", thick=.012, smooth=50)
    s.box((-.045, .245, .66), (.045, .262, .74), "kintab", .006); s.lathe([(.014, 0), (.014, .006), (.004, .008)], (.075, .272, .80), "-Y", "bakal", 10)
    # tapakan na may goma
    s.box((-.170, -.06, .300), (.170, .30, .348), "dalawa", .012); [s.box((-.150 if q < 0 else .055, .00 + i * .045, .347), (-.055 if q < 0 else .150, .022 + i * .045, .353), "goma", .001) for q in Q for i in range(5)]; s.loft([[V((a * w, y, z)) for a, z in ((-1, z0), (-.7, z1), (.7, z1), (1, z0))] for y, w, z0, z1 in ((.22, .050, .34, .385), (.05, .055, .34, .390), (-.08, .075, .34, .470))], "dalawa", close=True, smooth=45)
    # katawan sa ilalim ng upuan hanggang buntot
    sec = lambda y, w, z0, z1: [V((a * w, y, z0 + b * (z1 - z0))) for a, b in ((-.45, 0), (-.98, .16), (-1, .50), (-.93, .80), (-.72, 1), (.72, 1), (.93, .80), (1, .50), (.98, .16), (.45, 0))]
    s.loft([sec(*v) for v in ((-.055, .100, .360, .660), (-.10, .128, .375, .705), (-.20, .150, .410, .735), (-.36, .160, .470, .755), (-.54, .152, .560, .790), (-.72, .126, .655, .820), (-.86, .090, .735, .845), (-.935, .050, .785, .855))], "skin", close=True, smooth=32)
    lap = lambda y: X(-y, ((.055, .100), (.10, .128), (.20, .150), (.36, .160), (.54, .152), (.72, .126), (.86, .090), (.935, .050)))
    for q in Q: T_ = ((-.07, .505, .470), (-.18, .530, .500), (-.30, .565, .540), (-.42, .603, .580), (-.55, .648, .626), (-.72, .720, .700), (-.88, .795, .784)); s.loft([[V((q * (lap(y) + e), y, z)) for z, e in ((b, -.004), (b, .009), (a, .009), (a, -.004))] for y, a, b in T_], "dalawa", close=True, smooth=30)
    # upuan na dalawang antas
    s.loft([[V((a * w, y, z + b * .036)) for a, b in ((-1, -1), (-1.02, .1), (-.62, .95), (0, 1.05), (.62, .95), (1.02, .1), (1, -1))] for y, w, z in ((.005, .060, .705), (-.045, .098, .738), (-.14, .128, .748), (-.26, .150, .749), (-.38, .150, .758), (-.44, .142, .785), (-.55, .134, .800), (-.70, .112, .815), (-.80, .080, .826), (-.84, .045, .828))], "goma", close=True, smooth=60)
    for q in Q: s.tube([(q * .110, -.70, .830), (q * .125, -.80, .868), (q * .105, -.93, .905), (q * .045, -.985, .912)], .0115, "loob", 8)
    s.tube([(-.05, -.985, .912), (.05, -.985, .912)], .0115, "loob", 8)
    # likod na ilaw, plaka, tapaludo
    gg = lambda x, z: -(.962 - (z - .80) * .10) + 4.2 * x * x
    s.mukha(kal([(0, .856), (.060, .852), (.124, .840), (.127, .800), (.110, .764), (.050, .753), (0, .752)]), gg, "tl", -.030); s.loft([[V((x * k, y, (z - .8) * k + .8)) for x, z in kal([(0, .866), (.060, .862), (.132, .848), (.136, .798), (.116, .754), (.050, .742), (0, .741)])] for y, k in ((-.915, 1.), (-.86, .86))], "dalawa", close=True, smooth=30)
    s.plate(0, [(-.80, .72), (-.93, .750), (-1.065, .47), (-1.045, .455), (-.95, .60), (-.84, .56)], .070, "goma", .006); s.box((-.112, -1.072, .462), (.112, -1.064, .578), "skin", .0)
    for q in Q: s.tube([(q * .03, -.965, .655), (q * .09, -.985, .660)], .006, "goma", 5); s.loft([[V((q * (.112 + a * .028), y, .662 + b * .012)) for a, b in ((-1, -1), (-1, 1), (1, .6), (1, -.6))] for y in (-1.00, -.968)], "amber", close=True)
    A = [math.radians(48 + 95 * i / 9) for i in range(10)]; s.loft([[V((x, -.62 + math.cos(a_) * (.300 + dz), .275 + math.sin(a_) * (.300 + dz))) for a_ in A] for x, dz in ((-.060, -.02), (-.048, .008), (.048, .008), (.060, -.02))], "loob", thick=.006)
    # tinidor, tapaludo at preno
    for q in Q: s.tube([(q * .072, .470, .70), (q * .074, .560, .50), (q * .074, .625, .335), (q * .074, .655, .262)], .021, "loob", 9); s.tube([(q * .072, .400, .88), (q * .072, .475, .69)], .015, "bakal", 8)
    s.box((.050, .555, .300), (.086, .625, .385), "loob", .010); s.tube([(0, .34, 1.0), (0, .45, .74)], .026, "loob", 8)
    A = [math.radians(8 + 138 * i / 15) for i in range(16)]; K_ = lambda i: .25 + .75 * min(1, i / 4); s.loft([[V((x * K_(i), .66 + math.cos(a) * (.300 + dz + (.020 if i == 0 else 0)), .265 + math.sin(a) * (.300 + dz))) for i, a in enumerate(A)] for x, dz in ((-.074, -.045), (-.066, -.004), (-.030, .020), (0, .026), (.030, .020), (.066, -.004), (.074, -.045))], "skin", thick=.006, smooth=34)
    # manibela at takip nito, panukat
    s.loft([[V((a * w, y, z0 + b * (z1 - z0))) for a, b in ((-.5, 0), (-1, .35), (-.9, .8), (-.45, 1), (.45, 1), (.9, .8), (1, .35), (.5, 0))] for y, w, z0, z1 in ((.315, .085, .965, 1.045), (.36, .155, .955, 1.060), (.41, .150, .950, 1.075), (.455, .090, .955, 1.050), (.485, .040, .968, 1.010))], "skin", close=True, smooth=34)
    s.mukha(kal([(0, 1.128), (.040, 1.118), (.070, 1.075), (.078, 1.035), (.040, .990), (0, .978)]), lambda x, z: .500 - (z - .98) * .72 - 3.2 * x * x, "kintab", .012); s.loft([[V((a * .072, .345 + .06 * t, 1.040 + .036 * t + .010 * k)) for t, k in ((0, 0), (1, 0), (1, -1), (0, -1))] for a in (-1, 1)], "usok", close=True); s.loft([[V((a * .052, .3525 + .045 * t, 1.0465 + .027 * t)) for a in (-1, 1)] for t in (0, 1)], "led", thick=.001)
    for q in Q:
        s.tube([(q * .12, .385, 1.005), (q * .22, .372, 1.010), (q * .345, .318, .990)], .011, "loob", 8); s.tube([(q * .235, .367, 1.008), (q * .355, .314, .988)], .0175, "goma", 10); s.lathe([(.019, 0), (.019, .014), (.010, .018)], (q * .36, .311, .987), "X" if q > 0 else "-X", "bakal", 10); s.tube([(q * .19, .420, 1.00), (q * .25, .440, 1.00), (q * .345, .390, .985)], .005, "bakal", 5); s.box((lo(q * .18, q * .225)[0], .365, .990), (lo(q * .18, q * .225)[1], .405, 1.032), "loob", .008); salamin(s, q, .395, .270, 1.205)
    # makina at CVT sa kaliwa, tambutso sa kanan, shock
    s.loft([[V((-.052 - w * dx, y, z)) for y, z in ((-.14, .245), (-.10, .330), (-.18, .395), (-.34, .385), (-.56, .365), (-.70, .325), (-.725, .265), (-.66, .205), (-.50, .195), (-.24, .205))] for dx, w in ((0, 1), (.085, 1), (.100, .97))], "loob", close=True, smooth=28); [s.lathe([(r_, 0), (r_ * .94, .010), (r_ * .5, .012)], (-.150, y, z), "-X", "usok", 18) for r_, y, z in ((.070, -.20, .305), (.062, -.60, .270))]; [s.lathe([(.007, 0), (.006, .008)], (-.150, y, z), "-X", "bakal", 6) for y, z in ((-.14, .26), (-.27, .375), (-.42, .375), (-.52, .355), (-.40, .205), (-.28, .215), (-.67, .335))]
    s.box((-.055, -.30, .225), (.085, .00, .385), "loob", .03); s.box((-.045, -.06, .28), (.045, .10, .37), "galva", .02); s.lathe([(.055, 0), (.050, .018), (.03, .022)], (.085, -.17, .30), "X", "loob", 16)
    s.tube([(-.095, -.60, .315), (-.105, -.50, .600)], .020, "loob", 8); s.tube([(-.095, -.585, .36), (-.103, -.52, .55)], .030, "pula", 10); s.tube([(.080, -.62, .275), (.085, -.30, .30)], .016, "loob", 7)
    s.tube([(.02, .06, .31), (.05, .04, .225), (.085, -.12, .195), (.110, -.27, .215)], .016, "bakal", 9); a, b = V((.128, -.25, .222)), V((.160, -.86, .375)); C_ = lambda t0, t1, r0, r1, how, o=(0, 0, 0): s.add(cyl(a.lerp(b, t0) + V(o), a.lerp(b, t1) + V(o), r0, "dark", r2=r1, seg=18, bevel=0), how)
    C_(0, .16, .026, .056, "loob"); C_(.16, .86, .060, .064, "loob"); C_(.86, .97, .064, .046, "loob"); C_(.955, .975, .026, .026, "goma"); C_(.22, .74, .050, .054, "bakal", (.020, -.002, .006)); C_(.28, .50, .052, .054, "usok", (.0225, -.002, .007))
    s.tube([(-.09, .00, .255), (-.15, .10, .08), (-.17, .13, .03)], .009, "loob", 6); s.tube([(-.07, -.10, .22), (-.09, -.26, .15), (.09, -.26, .15), (.07, -.10, .22)], .010, "loob", 6)
    for q in Q: s.tube([(q * .11, -.42, .400), (q * .20, -.42, .405)], .012, "goma", 8)
    s.tapos([s.gulong("g0", (0, .66, .265), .265, .085, mags=True, rotor=.118), s.gulong("g1", (0, -.62, .275), .275, .105, mags=True, rotor=None)])


def ebike():
    """TROPA EV: apat na gulong, apat na upuan, bubong at basket sa likod"""
    reset(); s = Hugis(pinta.EBIKE, "ebike"); Q = (-1, 1); lo = lambda *v: (min(v), max(v)); kur = lambda x: .55 * abs(x) ** 3
    arko = lambda y, r_=.285, a0=8, a1=172, n=12: [(y + math.cos(math.radians(a0 + (a1 - a0) * i / n)) * r_, .23 + math.sin(math.radians(a0 + (a1 - a0) * i / n)) * r_) for i in range(n + 1)]
    side = lambda q, pts, x, w=.012, how="skin": s.butas(pts, [], q * x if q > 0 else -x - w, w, how)
    # harap: ilong, hood, gilid na may arko ng gulong
    Pf = [(1.150, .335), (1.185, .420), (1.212, .560), (1.208, .700), (1.170, .820), (1.090, .885), (.960, .925), (.80, .970), (.700, 1.000)]; W_ = (-.50, -.485, -.44, -.34, -.18, 0, .18, .34, .44, .485, .50); dz = lambda x, z: z - (.030 * max(0, abs(x) - .40) / .10 if z > .8 else 0)
    H_ = lambda a, b, how: s.loft([[V((x, y - kur(x) * (1 if y > 1 else .5), dz(x, z))) for y, z in Pf[a:b]] for x in W_], how, thick=.012, smooth=40)
    H_(0, 2, "skin"); H_(1, 7, "hl"); H_(6, 9, "skin")
    for q in Q:
        side(q, [(.592, .345), (.60, .955), (.700, .972)] + [(y - .035 - (.034 if y > 1 else 0), z - .030) for y, z in Pf[7:5:-1]] + [(y - .069, z - (.030 if z > .8 else 0)) for y, z in Pf[5:0:-1]] + arko(.86, a0=35, a1=158), .455, .045, "skin")
        s.loft([[V((q * x, .86 + math.cos(math.radians(a)) * .285, .23 + math.sin(math.radians(a)) * .285)) for a in range(0, 181, 15)] for x in (.30, .47)], "loob", thick=.006); s.loft([[V((q * x, .86 + math.cos(math.radians(a)) * (.285 + e), .23 + math.sin(math.radians(a)) * (.285 + e))) for a in range(4, 177, 14)] for x, e in ((.495, .0), (.515, .004), (.515, .024), (.500, .026))], "dalawa", thick=.004)
    # bumper na itim na tubo
    s.tube([(-.50, 1.10, .425), (-.47, 1.235, .425), (-.38, 1.290, .425), (0, 1.310, .425), (.38, 1.290, .425), (.47, 1.235, .425), (.50, 1.10, .425)], .018, "kintab", 9); s.tube([(-.40, 1.16, .325), (-.34, 1.255, .325), (0, 1.275, .325), (.34, 1.255, .325), (.40, 1.16, .325)], .015, "kintab", 8); [s.tube([(x, 1.283 - abs(x) * .03, .435), (x, 1.262 - abs(x) * .03, .32), (x, 1.10, .29)], .012, "kintab", 7) for x in (-.24, 0, .24)]
    s.box((-.17, 1.206, .462), (.17, 1.214, .592), "skin", .0) if False else None
    # sahig, sill, at panel sa paanan
    s.box((-.46, -.52, .255), (.46, .66, .318), "dalawa", .012); [s.box((lo(q * .455, q * .500)[0], -.55, .235), (lo(q * .455, q * .500)[1], .60, .335), "loob", .014) for q in Q]; [s.box((-.40, -.44 + i * .075, .317), (.40, -.40 + i * .075, .323), "goma", .001) for i in range(13)]
    s.loft([[V((x, y, z)) for x in (-.455, -.2, .2, .455)] for y, z in ((.600, .31), (.655, .55), (.640, .80), (.585, .900), (.585, .975), (.70, 1.000))], "dalawa", thick=.014, smooth=30); s.box((.08, .575, .72), (.40, .640, .86), "loob", .012); s.box((-.34, .568, .905), (-.16, .590, .965), "kintab", .006); s.box((-.325, .566, .912), (-.175, .569, .958), "led", .0)
    # manibela sa kaliwa
    c, d, u = V((-.25, .345, 1.020)), V((0, .58, -.62)).normalized(), V((0, .62, .58)).normalized() ; e1 = V((1, 0, 0)); e2 = d.cross(e1).normalized()
    n = 22; pt = [c + (e1 * math.cos(i * math.tau / n) + e2 * math.sin(i * math.tau / n)) * .165 for i in range(n)]; s.tube(pt + [pt[0], pt[1]], .013, "goma", 8); s.tube([c + d * .02, c + d * .30, c + d * .48], .020, "loob", 8); s.add(cyl(c - d * .008, c + d * .035, .046, "dark", seg=14), "loob"); [s.tube([c + d * .015, c + (e1 * math.cos(a) + e2 * math.sin(a)) * .160], .009, "loob", 6) for a in (0, math.pi, -math.pi / 2 if e2.z > 0 else math.pi / 2)]
    s.box((-.31, .545, .335), (-.24, .575, .43), "goma", .008); s.box((-.20, .550, .335), (-.14, .580, .41), "goma", .008)
    # hamba ng windshield at bubong
    fr = [(.685, .990), (.560, 1.260), (.445, 1.500), (.370, 1.635)]
    for q in Q:
        s.loft([[V((q * (x + a * .024), y + b * .026, z + b * .012)) for a, b in ((-1, -1), (-1, 1), (1, 1), (1, -1))] for (y, z), x in zip(fr, (.470, .468, .464, .460))], "dalawa", close=True, smooth=30)
        s.tube([(q * .465, -1.185, 1.66), (q * .472, -1.215, 1.40), (q * .472, -1.205, 1.00), (q * .465, -1.170, .70)], .021, "dalawa", 9)
        s.tube([(q * .475, .585, 1.215), (q * .555, .600, 1.235)], .008, "goma", 6); s.loft([[V((q * (.585 + a * .062 * k), .600 + d_, 1.245 + b * .085 * k)) for a, b in ((-1, -.8), (-1, .8), (-.7, 1), (.7, 1), (1, .8), (1, -.8), (.7, -1), (-.7, -1))] for d_, k in ((.030, .7), (.012, 1), (-.010, 1))], "dalawa", close=True, smooth=30); s.box((lo(q * .533, q * .637)[0], .5885, 1.175), (lo(q * .533, q * .637)[1], .590, 1.315), "bakal", .0)
    [s.loft([[V((x, y + b * .024, z + b * .012 + c_)) for b, c_ in ((-1, 0), (1, 0), (1, h_), (-1, h_))] for x in (-.47, .47)], "dalawa", close=True) for y, z, h_ in ((.680, .985, .045), (.400, 1.560, .075))]
    s.tube([(-.30, .667, 1.045), (-.10, .565, 1.260), (.02, .553, 1.285)], .005, "goma", 5); s.box((-.05, .37, 1.50), (.07, .385, 1.55), "loob", .006)
    sb = lambda e, k: [(.445 + e, 1.615 - e * .3), (.36, 1.690 + e), (.20, 1.735 + e), (-.10, 1.752 + e), (-.60, 1.752 + e), (-1.00, 1.740 + e), (-1.18, 1.705 + e), (-1.255 - e, 1.640), (-1.275 - e, 1.565), (-1.272 - e, 1.505)]; XB = (-.505, -.49, -.42, -.2, 0, .2, .42, .49, .505); s.loft([[V((x, y, z - (.040 if abs(x) > .5 else .012 if abs(x) > .45 else 0))) for y, z in sb(.0, 0)] for x in XB], "dalawa", thick=.030, smooth=50)
    [s.tube([(-.46, y, 1.700), (0, y, 1.715), (.46, y, 1.700)], .012, "loob", 7) for y in (-.2, -.75)]; [s.tube([(x, -.22, 1.70), (x, -.225, 1.58)], .010, "amber", 6) for x in (-.18, .18)]; [s.loft([[V((x + math.cos(i * math.tau / 10) * .026, y_, 1.548 + math.sin(i * math.tau / 10) * .032)) for i in range(10)] for y_ in (-.231, -.219)], "goma", close=True) for x in (-.18, .18)]
    # pulang ilaw sa likod ng bubong
    s.loft([[V((x * k, y, z)) for x, z in ((-.21, 1.618), (-.235, 1.590), (-.20, 1.556), (.20, 1.556), (.235, 1.590), (.21, 1.618))] for y, k in ((-1.262, 1.), (-1.292, .96))], "kintab", close=True); s.loft([[V((x, y, z)) for x, z in ((-.19, 1.606), (-.21, 1.590), (-.185, 1.568), (.185, 1.568), (.21, 1.590), (.19, 1.606))] for y in (-1.285, -1.296)], "ledpula", close=True); s.box((-.13, -1.299, 1.582), (.13, -1.294, 1.592), "kintab", .0)
    # upuan sa harap: puting kahon ng baterya, kutson, sandalan, hawakan
    s.loft([[V((x, y, z)) for x, y in ((-w, y0), (-w, y1), (w, y1), (w, y0))] for w, y0, y1, z in ((.400, -.190, .150, .318), (.415, -.205, .165, .50), (.430, -.215, .185, .650))], "skin", close=True); s.box((-.30, -.226, .37), (.30, -.195, .60), "dalawa", .008); s.box((-.435, -.225, .650), (.435, .195, .672), "loob", .006)
    def upo(y, z=.675, w=.43, sandal=None):
        for q in Q: a, b = lo(q * .010, q * w); s.loft([[V((a + (b - a) * u, y + v_, z + h_)) for u, v_ in ((.0, -.2), (0, .19), (.06, .225), (.94, .225), (1, .19), (1, -.2), (.94, -.235), (.06, -.235))] for h_ in (0, .075)] + [[V((a + (b - a) * (.5 + (u - .5) * .86), y + v_ * .86, z + .105)) for u, v_ in ((.0, -.2), (0, .19), (.06, .225), (.94, .225), (1, .19), (1, -.2), (.94, -.235), (.06, -.235))]], "goma", close=True, smooth=50)
        yb = sandal; O = lambda k, m=.12: [(x, z_) for x, z_ in ((-w * k, .93), (-w * k, 1.24), (-w * k + m * .5, 1.30), (-w * k + m * 1.3, 1.325), (w * k - m * 1.3, 1.325), (w * k - m * .5, 1.30), (w * k, 1.24), (w * k, .93), (w * k - m * .5, .895), (-w * k + m * .5, .895))]; t_ = lambda z_: -(z_ - .9) * .12
        s.loft([[V((x * k, yb + d_ + t_(z_), (z_ - 1.1) * k + 1.1)) for x, z_ in O(1.)] for d_, k in ((.075, .90), (.055, .99), (.012, 1.))], "goma", close=True, smooth=50); s.loft([[V((x * k, yb + d_ + t_(z_), (z_ - 1.1) * k + 1.1)) for x, z_ in O(1.)] for d_, k in ((.012, 1.01), (-.012, 1.01), (-.022, .97))], "skin", close=True, smooth=40)
        for q in Q: s.tube([(q * .33, yb + .02, .68), (q * .33, yb - .005, .92), (q * .33, yb - .030, 1.10)], .014, "dalawa", 7); s.tube([(q * .452, yb + .02, .69), (q * .458, yb + .03, .90), (q * .458, yb + .09, .965), (q * .458, yb + .30, .965), (q * .455, yb + .38, .93), (q * .450, yb + .40, .69)], .015, "dalawa", 8); s.tube([(q * .458, yb + .09, .972), (q * .458, yb + .31, .972)], .022, "goma", 8)
    upo(.015, .672, .43, -.285); upo(-.865, .700, .43, -1.150)
    # likod na katawan
    for q in Q:
        side(q, [(-.520, .335), (-.545, .620), (-.60, .700), (-1.200, .690), (-1.225, .640), (-1.232, .400), (-1.150, .300)] + arko(-.86)[::-1][0:], .440, .060, "skin")
        s.loft([[V((q * x, -.86 + math.cos(math.radians(a)) * .285, .23 + math.sin(math.radians(a)) * .285)) for a in range(0, 181, 15)] for x in (.30, .47)], "loob", thick=.006); s.loft([[V((q * x, -.86 + math.cos(math.radians(a)) * (.285 + e), .23 + math.sin(math.radians(a)) * (.285 + e))) for a in range(4, 177, 14)] for x, e in ((.495, .0), (.515, .004), (.515, .024), (.500, .026))], "dalawa", thick=.004)
    s.loft([[V((x, y, z)) for y, z in ((-.545, .32), (-.560, .62), (-.60, .700))] for x in (-.45, .45)], "skin", thick=.012); s.box((-.45, -1.20, .685), (.45, -.59, .702), "loob", .004)
    s.loft([[V((x, y + kur(x) * .35, z)) for y, z in ((-1.255, .455), (-1.258, .60), (-1.250, .690), (-1.225, .725), (-1.17, .728))] for x in (-.50, -.42, -.2, 0, .2, .42, .50)], "tl", thick=.010, smooth=40); s.loft([[V((x, y + kur(x) * .35, z)) for y, z in ((-1.20, .325), (-1.240, .37), (-1.255, .455))] for x in (-.50, -.2, .2, .50)], "skin", thick=.010); s.box((-.172, -1.268, .498), (.172, -1.260, .642), "skin", .0)
    s.tube([(-.50, -1.235, .425), (-.45, -1.285, .425), (.45, -1.285, .425), (.50, -1.235, .425)], .014, "kintab", 8); [s.tube([(q * .215, -1.250, .76), (q * .215, -1.285, .72), (q * .215, -1.288, .40), (q * .215, -1.20, .30)], .013, "kintab", 7) for q in Q]
    # basket na alambre sa likod
    x1, y0, y1, z0, z1 = .46, -1.215, -1.455, .790, 1.030; W2 = lambda p, r_=.0042: s.tube(p, r_, "bakal", 4)
    for z, k, r_ in ((z0, .90, .005), (z0 + .08, .933, .004), (z0 + .16, .966, .004), (z1, 1., .008)): W2([(-x1 * k, y0, z), (-x1 * k, y1 * k + y0 * (1 - k), z), (x1 * k, y1 * k + y0 * (1 - k), z), (x1 * k, y0, z)], r_)
    for i in range(17): x = -1 + i / 8; W2([(x * x1 * .90, y0 - .01, z0), (x * x1 * .90, y1 * .90 + y0 * .10, z0), (x * x1, y1, z1)], .0032)
    for q in Q: [W2([(q * x1 * .90, y0 + (y1 - y0) * t * .9, z0), (q * x1, y0 + (y1 - y0) * t, z1)], .0032) for t in (.05, .28, .52, .76)]; s.tube([(q * .30, -1.21, .705), (q * .30, -1.235, .785), (q * .30, -1.40, .785)], .010, "dalawa", 6)
    # ilalim: ehe, motor, bakal
    s.tube([(-.40, -.86, .23), (.40, -.86, .23)], .028, "loob", 8); s.lathe([(.075, -.09), (.085, -.07), (.085, .07), (.075, .09)], (.08, -.86, .235), "X", "bakal", 16); s.tube([(-.40, .86, .23), (.40, .86, .23)], .020, "loob", 8); [s.box((lo(q * .26, q * .31)[0], -1.15, .24), (lo(q * .26, q * .31)[1], 1.10, .285), "loob", .008) for q in Q]
    s.tapos([s.gulong(f"g{i}", (x, y, .23), .23, .135, mags=True, rotor=None, tadyang=6) for i, (x, y) in enumerate(((-.47, .86), (.47, .86), (-.47, -.86), (.47, -.86)))])


def tank():
    """TANKE KALABAW: katawan at uod; hiwalay na node ang turret ("tore") at kanyon ("kanyon")"""
    reset(); s = Hugis(pinta.TANK, "tank"); Q = (-1, 1); lo = lambda *v: (min(v), max(v))
    def bx(x0, x1, y0, y1, z0, z1, how="skin", bv=.012): return s.box((min(x0, x1), y0, z0), (max(x0, x1), y1, z1), how, bv)
    # katawan: ibaba, at itaas na may nakahilig na harap
    s.plate(0, [(-2.55, .40), (-2.82, .98), (2.78, .98), (2.30, .40)], 1.84, "skin", .02)
    s.plate(0, [(-2.86, .96), (-2.86, 1.38), (-2.66, 1.48), (1.50, 1.48), (2.86, 1.02), (2.82, .92)], 3.02, "skin", .02)
    s.plate(0, [(-1.35, 1.47), (-1.35, 1.52), (1.18, 1.52), (1.30, 1.47)], 1.9, "skin", .008)
    for q in Q:
        for i in range(5): y = -2.52 + i * 1.02; bx(q * 1.50, q * 1.555, y, y + .99, .60, 1.12, "skin", .012); [s.lathe([(.022, 0), (.016, .012)], (q * 1.555, y + dy, 1.04), "X" if q > 0 else "-X", "bakal", 6) for dy in (.10, .89)]
        # uod: ikot sa mga gulong
        f, b_ = (2.42, .76, .33), (-2.42, .74, .34); pt = [(1.85 - i * .37, .035) for i in range(11)] + [(b_[0] + math.cos(math.radians(a)) * b_[2], b_[1] + math.sin(math.radians(a)) * b_[2]) for a in range(235, 80, -17)] + [(-1.7 + i * .68, 1.02 + .03 * (i % 2)) for i in range(6)] + [(f[0] + math.cos(math.radians(a)) * f[2], f[1] + math.sin(math.radians(a)) * f[2]) for a in range(98, -62, -17)]
        n = len(pt); x0, x1 = lo(q * .97, q * 1.44); L = []
        for i in range(n + 1): p = V((0, *pt[i % n])); d = (V((0, *pt[(i + 1) % n])) - V((0, *pt[i - 1 if i else n - 1]))).normalized(); o = V((0, d.z, -d.y)) * .034; L.append([V((x0, 0, 0)) + p + o, V((x1, 0, 0)) + p + o, V((x1, 0, 0)) + p - o, V((x0, 0, 0)) + p - o])
        s.loft(L, "goma", close=False, smooth=20); s.loft([[l[3], l[0]] for l in L], "goma", smooth=20)
        # mga ngipin ng uod: isang piraso lang; ang client ang nagpaparami at nagpapagalaw nito sa landas
        if q > 0: ngipin = kabit(s, pt, x0 + .01, x1 - .01, ((-.055, .030), (-.044, .066), (.044, .066), (.055, .030)))
        # gulong na pang-ibabaw, sprocket at idler
        for y, z, r in ((b_[0], b_[1], .25), (f[0], f[1], .24)): s.lathe([(r, -.17), (r, .17), (r * .75, .19), (.08, .16), (.07, .21), (.001, .215)], (q * 1.205, y, z), "X" if q > 0 else "-X", "upuan", 18)
        for y in (-1.4, .0, 1.4): s.add(cyl((q * 1.02, y, .93), (q * 1.36, y, .93), .075, "dark", seg=10), "upuan")
        # tapaludo, ilaw, tow hook, kahon
        bx(q * .95, q * 1.50, 2.62, 3.02, .98, 1.02, "skin", .008); bx(q * .95, q * 1.50, -3.02, -2.80, 1.00, 1.04, "skin", .008); s.loft([[V((x, y, z)) for x in (q * .97, q * 1.48)] for y, z in ((3.02, 1.0), (3.05, .74))], "goma", thick=.012)
        s.lathe([(.085, -.10), (.105, .0), (.105, .02), (.085, .03)], (q * 1.12, 2.44, 1.24), "Y", "loob", 14); s.lathe([(.084, .028), (.05, .045), (.001, .05)], (q * 1.12, 2.44, 1.24), "Y", "led", 14); s.box((q * 1.12 - .13, 2.36, 1.12), (q * 1.12 + .13, 2.42, 1.38), "loob", .01) if False else None
        s.tube([(q * .55, 2.68, .82), (q * .55, 2.82, .84), (q * .55, 2.84, .72), (q * .55, 2.66, .70)], .026, "bakal", 7); s.tube([(q * .55, -2.70, .82), (q * .55, -2.88, .82), (q * .55, -2.88, .70), (q * .55, -2.66, .70)], .026, "bakal", 7)
        bx(q * 1.10, q * 1.50, -1.15, .55, 1.48, 1.66, "skin", .02); [bx(q * 1.495, q * 1.51, -.95 + i * .55, -.82 + i * .55, 1.52, 1.60, "bakal", .003) for i in range(3)]; bx(q * 1.24, q * 1.48, -2.80, -2.86 if False else -2.62, 1.12, 1.22, "ledpula", .006)
        bx(q * 1.16, q * 1.44, .75, 1.12, 1.48, 1.60, "skin", .015)
    # likod: rehas ng makina, tambutso, jerrycan
    for i in range(13): s.box((-.86, -2.60 + i * .085, 1.485), (.86, -2.545 + i * .085, 1.515), "loob", .004)
    s.box((-.92, -2.66, 1.47), (.92, -1.45, 1.492), "loob", .004); [s.add(cyl((q * .55, -2.80, 1.16), (q * .55, -3.02, 1.22), .07, "dark", seg=12), "loob") for q in Q]; [bx(-.30 + i * .32, -.02 + i * .32, -3.02, -2.86, 1.05, 1.42, "dalawa", .03) for i in range(2)]
    s.tube([(-.75, 2.30, 1.23), (-.35, 2.42, 1.20), (.35, 2.42, 1.20), (.75, 2.30, 1.23)], .020, "bakal", 7)   # kable
    for x in (-.42, .42): s.lathe([(.25, 0), (.25, .035), (.21, .05), (.001, .052)], (x, 1.05, 1.52), "Z", "skin", 16); bx(x - .11, x + .11, 1.30, 1.38, 1.50, 1.58, "kintab", .008)   # hatch ng driver
    s.box((-.5, 2.02, 1.18), (.5, 2.08, 1.36), "skin", .012)   # panangga ng alon
    hull = s.parts; s.parts = []
    # ---- turret
    o = V((0, .10, 1.88)); base = [(-.50, 1.16), (.50, 1.16), (1.06, .30), (1.10, -.70), (.82, -1.12), (-.82, -1.12), (-1.10, -.70), (-1.06, .30)]; R = lambda k, z, dy=0.: [V((x * k, y * k + dy + .10, z)) for x, y in base]
    s.loft([R(.80, 1.52), R(1.0, 1.66), R(1.0, 1.86), R(.84, 2.22, -.03), R(.70, 2.27, -.04)], "skin", close=True, smooth=24); s.lathe([(.86, -.42), (.86, -.33)], (0, .10, 1.88), "Z", "loob", 28)
    for x, y, r in ((-.42, -.12, .27),):   # saradong hatch ng kumander
        s.lathe([(r + .05, -.06), (r + .05, .03), (r, .06), (r, .09), (r * .8, .115), (.001, .12)], (x, y, 2.26), "Z", "skin", 20); [s.box((x + math.cos(a) * (r + .06) - .035, y + math.sin(a) * (r + .06) - .035, 2.25), (x + math.cos(a) * (r + .06) + .035, y + math.sin(a) * (r + .06) + .035, 2.32), "kintab", .006) for a in [i * math.tau / 7 for i in range(7)]]
    # bukas na hatch ng gunner: singsing na umiikot, madilim na loob, at takip na nakatiklop sa likod
    x, y, r = .40, -.22, .31; s.lathe([(r + .055, -.10), (r + .055, .045), (r + .030, .065), (r, .065), (r - .012, .045), (r - .012, -.10)], (x, y, 2.26), "Z", "skin", 32, True); s.lathe([(r - .010, -.03), (r - .010, -.022), (.001, -.020)], (x, y, 2.26), "Z", "loob", 28)
    s.lathe([(r + .036, .062), (r + .036, .088), (r + .012, .088), (r + .012, .062)], (x, y, 2.26), "Z", "bakal", 32, True)
    for i in range(10): a = i * math.tau / 10 + .2; s.box((x + math.cos(a) * (r + .045) - .022, y + math.sin(a) * (r + .045) - .022, 2.24), (x + math.cos(a) * (r + .045) + .022, y + math.sin(a) * (r + .045) + .022, 2.312), "kintab", .005)
    # takip: nakatiklop palikod, halos nakahiga sa bubong
    c0, c1 = V((x, y - r - .05, 2.34)), V((x, y - r - .05 - .50, 2.46)); m = (c0 + c1) / 2; u = (c1 - c0).normalized(); n = V((0, u.z, -u.y)); n = n if n.z > 0 else -n
    s.add(cyl(m - n * .020, m + n * .020, .262, "dark", seg=28, bevel=.010), "skin"); s.add(cyl(m + n * .019, m + n * .026, .215, "dark", seg=28), "loob"); [s.box((x + q * .11 - .025, y - r - .09, 2.27), (x + q * .11 + .025, y - r - .02, 2.36), "bakal", .008) for q in (1, -1)]
    for q in Q:
        for i in range(4): a = V((q * (1.00 + .02 * i), .30 - i * .13, 1.92)); s.add(cyl(a, a + V((q * .15, .10, .12)), .042, "dark", seg=10), "loob")   # bomba ng usok
        s.tube([(q * 1.06, -.15, 1.98), (q * 1.14, -.15, 2.02), (q * 1.12, -.60, 2.02), (q * 1.02, -.60, 1.98)], .013, "bakal", 6)
        s.tube([(q * .70, -1.02, 1.72), (q * .72, -1.52, 1.72), (0, -1.54, 1.72)], .014, "bakal", 6); s.tube([(q * .70, -1.02, 2.02), (q * .72, -1.52, 2.02), (0, -1.54, 2.02)], .014, "bakal", 6); [s.tube([(q * x, y, 1.72), (q * x, y, 2.02)], .010, "bakal", 5) for x, y in ((.72, -1.52), (.36, -1.535), (.71, -1.28))]
    s.box((-.66, -1.48, 1.72), (-.05, -1.08, 1.98), "dalawa", .06); s.box((.02, -1.46, 1.72), (.62, -1.10, 1.92), "loob", .06); s.add(cyl((-.60, -1.28, 2.03), (.55, -1.28, 2.03), .085, "dark", seg=12), "dalawa")   # mga bag at rolyo
    s.tube([(-.78, -.80, 2.18), (-.80, -.84, 3.05), (-.82, -.90, 3.75)], .007, "goma", 5); s.lathe([(.04, 0), (.03, .10)], (-.78, -.80, 2.16), "Z", "loob", 8); s.box((.12, .34, 2.24), (.42, .60, 2.42), "skin", .02); s.box((.16, .598, 2.28), (.38, .606, 2.38), "kintab", .0)
    tore = join(s.parts, "tore"); tatlo(tore); tore.data.transform(Matrix.Translation(-o)); tore.location = o; s.parts = []
    # ---- braso ng machine gun: umiikot sa singsing ng hatch (gitna = gitna ng hatch, sa taas ng singsing)
    b = V((.40, -.22, 2.34)); s.box((b.x - .10, b.y + .29, b.z - .035), (b.x + .10, b.y + .40, b.z + .020), "bakal", .008); s.tube([(b.x, b.y + .345, b.z), (b.x, b.y + .400, b.z + .075), (b.x, b.y + .520, b.z + .105), (b.x, b.y + .560, b.z + .150), (b.x, b.y + .560, b.z + .295)], .021, "bakal", 10)
    s.tube([(b.x, b.y + .350, b.z + .01), (b.x, b.y + .555, b.z + .115)], .012, "bakal", 8); [s.add(cyl((b.x + q * .085, b.y + .345, b.z - .02), (b.x + q * .085, b.y + .345, b.z + .045), .024, "dark", seg=14), "kintab") for q in (1, -1)]
    braso = join(s.parts, "siko"); tatlo(braso); braso.data.transform(Matrix.Translation(-b)); braso.location = b; s.parts = []
    # ---- kanyon
    g = V((0, 1.02, 1.88)); s.loft([[V((x * k, y, 1.88 + z * k)) for x, z in ((-.30, -.17), (-.33, .02), (-.24, .19), (.24, .19), (.33, .02), (.30, -.17))] for y, k in ((.92, 1.), (1.20, 1.), (1.34, .62))], "skin", close=True, smooth=26)
    C_ = lambda y0, y1, r, how="skin", r2=None: s.add(cyl((0, y0, 1.88), (0, y1, 1.88), r, "dark", r2=r2, seg=18, bevel=.002), how)
    C_(1.30, 2.05, .092, r2=.080); C_(2.05, 2.55, .118); C_(2.55, 3.86, .072, r2=.066); C_(3.86, 4.07, .088, "loob"); C_(4.066, 4.074, .052, "kintab"); [s.box((-.10, y, 1.83), (.10, y + .05, 1.93), "kintab", .004) for y in (3.91, 3.99)]; s.add(cyl((.20, 1.25, 1.90), (.20, 1.50, 1.90), .020, "dark", seg=8), "loob")
    baril = join(s.parts, "kanyon"); tatlo(baril); baril.data.transform(Matrix.Translation(-g)); baril.location = g; s.parts = hull
    W = []
    for q in Q:
        for i in range(6):
            y = 1.72 - i * .69; keep, s.parts = s.parts, []; k = 1 if q > 0 else -1; s.lathe([(.27, -.17), (.325, -.17), (.325, -.03), (.27, -.03), (.27, .03), (.325, .03), (.325, .17), (.26, .17)], (0, 0, 0), "X", "goma", 22, True); s.lathe([(.27, .165), (.24, .13), (.12, .10), (.095, .175), (.001, .18)], (0, 0, 0), "X" if q > 0 else "-X", "upuan", 22); s.add(cyl((-.02 * k, 0, 0), (.02 * k, 0, 0), .27, "dark", seg=22, bevel=0), "upuan"); [s.lathe([(.016, 0), (.012, .012)], (k * .118, math.cos(a) * .165, math.sin(a) * .165), "X" if q > 0 else "-X", "bakal", 6) for a in [j * math.tau / 8 for j in range(8)]]
            w = join(s.parts, f"g{len(W)}"); tatlo(w); w.location = (q * 1.205, y, .395); s.parts = keep; W.append(w)
    s.tapos(W + [tore, baril, braso, ngipin])


def kabit(s, pt, x0, x1, hugis):
    """Isang ngipin ng uod (harap = +Y, labas = +Z) na ang gitna ay nasa pinagmulan; ang landas ay papunta sa assets/uod.json"""
    f = ROOT + "/assets/uod.json"; J = json.load(open(f)) if os.path.exists(f) else {}; J[s.name] = dict(x=round((x0 + x1) / 2, 4), pts=[[round(a, 4), round(b, 4)] for a, b in pt]); json.dump(J, open(f, "w"), separators=(",", ":"), sort_keys=True)
    base, s.parts = s.parts, []; w = (x1 - x0) / 2; s.loft([[V((x, y, z)) for y, z in hugis] for x in (-w, w)], "bakal", close=True, smooth=10); n = join(s.parts, "kabit"); tatlo(n); s.parts = base; return n


def riles(s, q, x0, x1, f, b, taas, gitna=5):
    """Uod: ikot ng goma at bakal na ngipin sa pagitan ng dalawang gulong (y, z, r); q = panig"""
    pt = [(f[0] - .5 - i * (f[0] - b[0] - 1.) / 8, .035) for i in range(9)] + [(b[0] + math.cos(math.radians(a)) * b[2], b[1] + math.sin(math.radians(a)) * b[2]) for a in range(250, 80, -17)] + [(b[0] + (i + 1) * (f[0] - b[0]) / 6, taas + .02 * (i % 2)) for i in range(5)] + [(f[0] + math.cos(math.radians(a)) * f[2], f[1] + math.sin(math.radians(a)) * f[2]) for a in range(98, -78, -17)]
    n = len(pt); x0, x1 = min(q * x0, q * x1), max(q * x0, q * x1); L = []
    for i in range(n + 1): p = V((0, *pt[i % n])); d = (V((0, *pt[(i + 1) % n])) - V((0, *pt[i - 1 if i else n - 1]))).normalized(); o = V((0, d.z, -d.y)) * .030; L.append([V((x0, 0, 0)) + p + o, V((x1, 0, 0)) + p + o, V((x1, 0, 0)) + p - o, V((x0, 0, 0)) + p - o])
    s.loft(L, "loob", close=False, smooth=20); s.loft([[l[3], l[0]] for l in L], "loob", smooth=20)
    if q > 0: s.ngipin = kabit(s, pt, x0, x1, ((-.085, .026), (-.085, .045), (.0425, .045), (.0527, .085), (.068, .085), (.085, .026)))
    ax = "X" if q > 0 else "-X"; xm = q * (abs(x0) + abs(x1)) / 2
    for y, z, r in (f, b): s.lathe([(r - .05, -.10), (r - .05, .10), (r * .70, .13), (r * .30, .12), (r * .28, .18), (.001, .185)], (xm, y, z), ax, "main", 18)
    for i in range(gitna): y = b[0] + .42 + i * (f[0] - b[0] - .84) / (gitna - 1); s.lathe([(.13, -.13), (.13, .13), (.06, .15), (.001, .16)], (xm, y, .20), ax, "upuan", 12)
    a, c = sorted((q * (abs(xm) - .10), q * (abs(xm) + .10))); s.box((a, b[0] + .15, .28), (c, f[0] - .15, .62), "main", .03)


def ilagay(s, name, o):
    """Pagsamahin ang mga piyesa bilang hiwalay na node na ang gitna ay nasa o"""
    n = join(s.parts, name); tatlo(n); n.data.transform(Matrix.Translation(-V(o))); n.location = V(o); s.parts = []; return n


def silya(s, x, y, z):
    """Upuan ng operator, mga pingga, at sahig ng kabina"""
    s.box((x - .24, y - .24, z), (x + .24, y + .24, z + .14), "goma", .04); s.box((x - .23, y - .32, z + .12), (x + .23, y - .20, z + .72), "goma", .05); s.box((x - .16, y - .16, z - .30), (x + .16, y + .16, z), "loob", .01)
    for q in (-1, 1): s.box((x + q * .30 - .05, y - .12, z + .10), (x + q * .30 + .05, y + .26, z + .20), "loob", .02); s.tube([(x + q * .30, y + .20, z + .18), (x + q * .30, y + .26, z + .44)], .014, "bakal", 6); s.lathe([(.030, -.03), (.034, .02), (.001, .05)], (x + q * .30, y + .265, z + .46), "Z", "loob", 8)


def hukay():
    """ANAHAW 200 na backhoe. Mga node: "tore" (umiikot na katawan), "kanyon" (bisig), "siko", "pala"; nakaunat paharap ang braso sa anggulong 0"""
    reset(); s = Hugis(pinta.HUKAY, "hukay"); Q = (-1, 1)
    for q in Q: riles(s, q, .74, 1.24, (1.15, .40, .355), (-1.15, .40, .355), .76)
    s.box((-.78, -.62, .34), (.78, .62, .72), "loob", .05); s.lathe([(.62, -.13), (.62, .10), (.56, .12), (.001, .125)], (0, 0, .85), "Z", "bakal", 28)
    for q in Q: s.box((min(q * .5, q * .8), -.9, .40), (max(q * .5, q * .8), .9, .62), "main", .03)
    base = s.parts; s.parts = []; c = (0, 0, .98)
    # ---- umiikot na katawan
    s.box((-1.20, -1.62, .98), (1.20, 1.06, 1.12), "skin", .02); s.box((-1.20, -1.50, 1.12), (1.20, -.25, 1.95), "skin", .05)
    P = [(-1.46, 1.0), (-1.80, 1.06), (-1.97, 1.30), (-1.97, 1.62), (-1.82, 1.86), (-1.46, 1.92)]; s.loft([[V((x * k, y + (.10 if abs(x) > 1.1 else 0), z)) for y, z in P] for x, k in ((-1.19, 1), (-.95, 1), (.95, 1), (1.19, 1))], "skin", close=True, smooth=30)
    s.box((.36, -.25, 1.12), (1.20, .76, 1.56), "skin", .03); s.box((.44, -.15, 1.56), (1.12, .66, 1.575), "loob", .002); s.box((-.9, -1.30, 1.95), (.9, -.45, 1.975), "loob", .004); [s.box((-.82, -1.24 + i * .095, 1.972), (.82, -1.20 + i * .095, 1.992), "bakal", .003) for i in range(9)]
    s.tube([(.70, -.62, 1.94), (.70, -.62, 2.40), (.70, -.72, 2.52)], .050, "loob", 10); s.tube([(.70, -.62, 2.0), (.70, -.62, 2.30)], .072, "bakal", 10)
    # kabina: bukas ang mga gilid para kita ang nagmamaneho
    x0, x1, y0, y1, z0, z1 = -1.20, -.30, -.20, 1.12, 1.12, 2.72
    s.box((x0, y0, z0), (x0 + .05, y1, z0 + .36), "skin", .01); s.box((x1 - .05, y0, z0), (x1, y1, z0 + .36), "skin", .01); s.box((x0, y1 - .06, z0), (x1, y1, z0 + .34), "skin", .01)
    for x, y in ((x0, y0), (x0, y1 - .08), (x1 - .07, y0), (x1 - .07, y1 - .08)): s.box((x, y, z0 + .3), (x + .07, y + .08, z1), "skin", .012)
    s.box((x0 + .01, .42, z0 + .3), (x0 + .05, .48, z1), "loob", .006); s.box((x0 - .02, y0 - .03, z1), (x1 + .02, y1 + .05, z1 + .09), "skin", .035); s.box((x0 + .06, y0 + .01, z0 + .36), (x1 - .06, y0 + .04, z1 - .02), "loob", .004); s.box((x0 + .07, y1 - .05, z1 - .10), (x1 - .07, y1 + .01, z1), "loob", .008)
    silya(s, -.75, .28, 1.47); s.tube([(-.92, .84, 1.14), (-.92, .90, 1.40)], .012, "bakal", 6); s.tube([(-.58, .84, 1.14), (-.58, .90, 1.40)], .012, "bakal", 6)
    for x in (x0 + .16, x1 - .16): s.box((x - .07, y1 + .05, z1 - .04), (x + .07, y1 + .10, z1 + .06), "led", .01)
    s.lathe([(.055, 0), (.055, .09), (.03, .12), (.001, .125)], (x1 - .16, y0 + .15, z1 + .09), "Z", "amber", 12)
    s.tube([(1.14, -.20, 1.95), (1.14, -.20, 2.28), (1.14, -1.40, 2.28), (1.14, -1.40, 1.95)], .016, "bakal", 6); s.tube([(1.14, -.80, 1.95), (1.14, -.80, 2.28)], .013, "bakal", 6); s.tube([(x0 - .03, .95, z0 + .1), (x0 - .06, .95, z0 + .2), (x0 - .06, .95, 2.2), (x0 - .01, .95, 2.3)], .012, "bakal", 6)
    for x in (-.14, .34): s.plate(x, [(.42, 1.10), (.46, 1.62), (.72, 1.78), (.92, 1.72), (1.02, 1.42), (1.04, 1.10)], .06, "skin", .01)
    for q in Q: s.box((min(q * .72, q * 1.02), -1.985, 1.18), (max(q * .72, q * 1.02), -1.96, 1.26), "ledpula", .004)
    tore = ilagay(s, "tore", c)
    # ---- bisig: may baluktot sa gitna, may dalawang silindro
    a = V((.10, .80, 1.60)); X = lambda y, z: (y + a.y, z + a.z); s.plate(a.x, [X(-.13, -.10), X(-.13, .12), X(1.20, .60), X(1.62, .62), X(3.05, .15), X(3.12, .02), X(3.05, -.11), X(1.58, .16), X(1.28, .15), X(.10, -.16)], .32, "skin", .02); W = lambda x, y, z: (a.x + x, a.y + y, a.z + z)
    for q in Q:
        s.tube([W(q * .23, .02, -.40), W(q * .23, .72, -.02)], .062, "main", 10); s.tube([W(q * .23, .70, -.03), W(q * .23, 1.38, .34)], .034, "chrome", 8); s.add(cyl(W(q * .17, 1.38, .34), W(q * .29, 1.38, .34), .065, "dark", seg=12), "bakal"); s.add(cyl(W(q * .14, 0, 0), W(q * .22, 0, 0), .11, "dark", seg=14), "bakal"); s.add(cyl(W(q * .14, 3.0, 0), W(q * .20, 3.0, 0), .10, "dark", seg=14), "bakal")
    s.tube([W(0, 1.30, .68), W(0, 2.20, .56)], .066, "main", 10); s.tube([W(0, 2.18, .562), W(0, 2.70, .50)], .036, "chrome", 8); s.box(W(-.06, 1.20, .56), W(.06, 1.36, .74), "bakal", .01); [s.tube([W(q * .11, .10, .16), W(q * .11, 1.15, .62), W(q * .11, 1.70, .64), W(q * .11, 2.9, .26)], .015, "goma", 5) for q in Q]
    s.box(W(.165, 1.32, .30), W(.25, 1.46, .42), "led", .012); bisig = ilagay(s, "kanyon", a)
    # ---- siko
    a = V((.10, .80, 1.0)); s.plate(a.x, [X(-.52, .20), X(-.50, .36), X(-.36, .40), X(.12, .22), X(1.98, .10), X(2.06, 0), X(1.98, -.09), X(.05, -.19), X(-.12, -.12)], .24, "main", .02)
    s.tube([W(0, -.02, .34), W(0, .95, .27)], .056, "main", 10); s.tube([W(0, .93, .27), W(0, 1.52, .235)], .031, "chrome", 8)
    for q in Q: s.box((a.x + q * .14 - .018, a.y + 1.48, a.z + .02), (a.x + q * .14 + .018, a.y + 1.58, a.z + .27), "bakal", .01); s.box((a.x + q * .16 - .015, a.y + 1.50, a.z + .20), (a.x + q * .16 + .015, a.y + 2.06, a.z + .26), "bakal", .01); s.add(cyl(W(q * .12, 2.0, 0), W(q * .20, 2.0, 0), .075, "dark", seg=12), "bakal")
    siko = ilagay(s, "siko", a)
    # ---- pala: nakatingin ang bunganga sa ilalim (-z), ngipin sa dulo
    a = V((.10, .80, 1.0)); H = [(-.10, .08), (.02, .30), (.24, .43), (.50, .44), (.74, .32), (.90, .10), (.97, -.14)]
    s.loft([[V(W(x, y, z)) for y, z in H] for x in (-.46, .46)], "loob", thick=.028, smooth=40)
    for q in Q: s.plate(a.x + q * .455, [X(*p) for p in H] + [X(.80, -.20), X(.10, -.24), X(-.10, -.10)], .028, "loob", .004); s.box((a.x + q * .15 - .02, a.y - .12, a.z - .10), (a.x + q * .15 + .02, a.y + .20, a.z + .30), "bakal", .01)
    for i in range(5): x = -.40 + i * .20; s.loft([[V(W(x + u * w, y, z + v * h)) for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for y, z, w, h in ((.88, -.05, .045, .035), (1.02, -.18, .040, .030), (1.13, -.30, .018, .010))], "bakal", close=True, smooth=20)
    s.box(W(-.47, .86, -.16), W(.47, .99, -.10), "bakal", .01); s.add(cyl(W(-.19, 0, 0), W(.19, 0, 0), .06, "dark", seg=12), "bakal"); pala = ilagay(s, "pala", a)
    s.parts = base; s.tapos([tore, bisig, siko, pala, s.ngipin])


def dozer():
    """ANAHAW D60 na bulldozer. Node na "kanyon" = talim at mga bisig nito, umiikot sa bisagra sa gilid ng uod"""
    reset(); s = Hugis(pinta.DOZER, "dozer"); Q = (-1, 1)
    for q in Q: riles(s, q, .74, 1.26, (1.28, .46, .41), (-1.28, .50, .45), .92, 6); s.box((min(q * .66, q * 1.28), -1.55, 1.03), (max(q * .66, q * 1.28), .75, 1.09), "skin", .02); s.box((min(q * .60, q * .76), -1.2, .45), (max(q * .60, q * .76), 1.2, .70), "loob", .02)
    s.box((-.62, -1.65, .42), (.62, 1.72, .95), "loob", .05)
    # hood, ihawan, tambutso
    s.plate(0, [(.04, .90), (.04, 1.72), (1.55, 1.66), (1.74, 1.54), (1.78, .72), (1.70, .62)], 1.14, "skin", .03); s.box((-.48, 1.765, .78), (.48, 1.80, 1.46), "loob", .01); [s.box((-.46, 1.79, .82 + i * .105), (.46, 1.815, .855 + i * .105), "bakal", .004) for i in range(6)]
    s.tube([(.28, .95, 1.66), (.28, .95, 2.36), (.28, .86, 2.50)], .052, "loob", 10); s.tube([(.28, .95, 1.80), (.28, .95, 2.16)], .078, "bakal", 10); s.lathe([(.11, 0), (.11, .20), (.13, .21), (.13, .27), (.001, .30)], (-.26, .85, 1.66), "Z", "loob", 14)
    for q in Q: s.box((q * .40 - .09, 1.70, 1.50), (q * .40 + .09, 1.80, 1.62), "led", .015); s.tube([(q * .54, .30, 1.70), (q * .54, .30, 1.84), (q * .54, 1.40, 1.80), (q * .54, 1.40, 1.66)], .014, "bakal", 6)
    # kabina: apat na poste at bubong
    s.box((-.86, -1.05, .95), (.86, .06, 1.12), "loob", .02); s.box((-.62, -.10, 1.10), (.62, .04, 1.66), "skin", .03); s.box((-.50, -.13, 1.40), (.50, -.09, 1.62), "loob", .01); [s.lathe([(.05, 0), (.045, .012), (.001, .014)], (x, -.13, 1.52), "-Y", "kintab", 12) for x in (-.3, -.12, .06, .24)]
    for x in (-.86, .77):
        for y in (-1.10, -.08): s.box((x, y, 1.08), (x + .09, y + .11, 2.66), "skin", .015)
    s.box((-.95, -1.22, 2.66), (.95, .14, 2.76), "skin", .04); s.box((-.80, -1.08, 2.62), (.80, 0, 2.665), "loob", .01); [s.box((q * .60 - .09, .13, 2.60), (q * .60 + .09, .19, 2.71), "led", .012) for q in Q]; s.lathe([(.055, 0), (.055, .09), (.03, .12), (.001, .125)], (-.6, -1.0, 2.76), "Z", "amber", 12)
    for z in (1.75, 2.2): s.tube([(-.82, -1.05, z), (.82, -1.05, z)], .02, "bakal", 6)
    silya(s, 0, -.55, 1.45)
    # likod: tangke at pangkaskas
    s.box((-.84, -1.66, 1.06), (.84, -1.12, 1.76), "skin", .07); s.box((-.55, -1.95, .62), (.55, -1.60, .82), "main", .03); s.box((-.72, -2.10, .56), (.72, -1.92, .78), "main", .03)
    for x in (-.55, 0, .55): s.plate(x, [(-2.06, .92), (-1.94, .92), (-1.96, .30), (-1.84, .12), (-1.98, .14), (-2.10, .34)], .07, "bakal", .008)
    for q in Q: s.tube([(q * .34, -1.62, 1.02), (q * .34, -1.96, .76)], .045, "chrome", 8); s.box((q * .70 - .06, -1.675, 1.60), (q * .70 + .06, -1.655, 1.68), "ledpula", .004)
    base = s.parts; s.parts = []; o = (0, .20, .62)
    # ---- talim
    H = [(2.46, .05), (2.33, .20), (2.25, .42), (2.23, .66), (2.29, .90), (2.42, 1.10), (2.50, 1.22)]
    s.loft([[V((x, y, z)) for y, z in H] for x in (-1.60, -.8, 0, .8, 1.60)], "skin", thick=.05, smooth=60); s.box((-1.62, 2.40, .02), (1.62, 2.475, .15), "bakal", .008)
    for q in Q:
        s.plate(q * 1.60, [(2.50, .04), (2.52, 1.22), (2.36, 1.24), (2.14, .80), (2.14, .30), (2.30, .06)], .045, "main", .006); s.tube([(q * 1.36, .20, .62), (q * 1.36, 1.20, .50), (q * 1.36, 2.24, .38)], .085, "main", 10); s.add(cyl((q * 1.27, .20, .62), (q * 1.46, .20, .62), .13, "dark", seg=14), "bakal"); s.tube([(q * 1.34, 1.15, .52), (q * 1.10, 2.26, .86)], .04, "chrome", 8)
        s.tube([(q * .42, 1.66, 1.20), (q * .46, 2.0, 1.02)], .055, "main", 10); s.tube([(q * .46, 2.0, 1.02), (q * .50, 2.28, .84)], .032, "chrome", 8)
    for x in (-.9, -.3, .3, .9): s.plate(x, [(2.24, .30), (2.10, .42), (2.10, .84), (2.27, .96)], .05, "loob", .004)
    talim = ilagay(s, "kanyon", o); s.parts = base; s.tapos([talim, s.ngipin])


if __name__ == "__main__":
    for n in sys.argv[1:] or ("jeep", "jeepb", "trike", "motor", "scoot", "ebike", "tank", "hukay", "dozer"): globals()[n]()
