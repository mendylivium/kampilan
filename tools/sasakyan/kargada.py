"""Pickup at truck -> assets/models/{pickup,trak}.glb at assets/textures/{pickup,trak}*_*.jpg. Sariling disenyo, walang tunay na tatak.
python3 tools/sasakyan/kargada.py [pickup] [trak] [pinta]   Blender axes: +Y harap, +X kanan, +Z taas; pareho ang sukat sa crates/shared/src/ride.rs"""
import os, sys
D = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [os.path.join(D, "..", "blender"), D]
import pinta
from pinta import Papel, PUTI, ITIM, C, math
SWK = (8, 1826, 170, 102); ITIMK = (.020, .020, .024)
PICKUP = dict(yb=-2.75, yf=2.75, z0=.3, z1=1.9, w=1.0, R=(0, 0, 1700, 495), L=(0, 503, 1700, 495), TL=(0, 1006, 1400, 448), tl=(-.76, .76, .70, 1.186), HL=(0, 1462, 1100, 356), hl=(-.95, .95, .54, 1.155), F=(1408, 1006, 540, 432), B=(1408, 1446, 540, 372), sw=SWK)
TRAK = dict(yb=-2.6, yf=2.6, z0=.3, z1=2.2, w=1.05, R=(0, 0, 1370, 495), L=(0, 503, 1370, 495), TL=(0, 1006, 1400, 330), tl=(-1.0, 1.0, .90, 1.371), HL=(0, 1344, 1100, 474), hl=(-.97, .97, .50, 1.336), F=(1408, 1006, 540, 432), B=(1408, 1446, 540, 372), sw=SWK)
# m = kaha, d = pangalawa, hi = letra; rim; d2 = guhit
PICKUPS = [dict(no=n, k=(m, d, hi, (.02, .02, .03)), rim=r_, d2=d2) for n, m, d, hi, r_, d2 in (
    ("KMP 143", (.80, .27, .015), (.030, .030, .034), (.97, .96, .93), (.035, .035, .04), (.55, .56, .58)), ("KMP 214", (.030, .032, .036), (.030, .030, .034), (.97, .96, .93), (.035, .035, .04), (.70, .24, .03)), ("KMP 520", (.80, .81, .82), (.030, .030, .034), (.62, .03, .06), (.10, .10, .11), (.55, .56, .58)))]
TRAKS = [dict(no=n, k=(m, d, hi, (.02, .02, .03)), rim=(.62, .63, .65), d2=d2, pam=pam) for n, m, d, hi, d2, pam in (
    ("KMP 818", (.80, .81, .81), (.16, .16, .17), (.03, .09, .30), (.62, .05, .05), "MENDIOLA HAULING"), ("KMP 606", (.03, .16, .40), (.16, .16, .17), (.96, .95, .92), (.95, .72, .10), "SAN PEDRO GULAY"), ("KMP 377", (.05, .30, .16), (.16, .16, .17), (.97, .92, .55), (.95, .72, .10), "BIYAHENG NORTE"))]


def ilaw_(f, e, col, glow=None): f.path(e); f.fill(col); glow and f.glow(e, glow)
def paint_pickup(L):
    P = Papel(L["k"]); M = PICKUP; m, d, hi, _ = L["k"]; dk = tuple(v * .72 for v in m); W = (.95, .98, 1.)
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(M[key], M["yb"], M["yf"], M["z0"], M["z1"], flip); s.box(M["yb"], M["yf"], M["z0"], M["z1"], m, 0)
        # mga pinto: tahi, guhit ng liwanag sa ibaba
        for a in (.96, -.08, -.80): s.seam([(a, .54), (a - (.02 if a > .9 else 0), 1.15)], .008); s.path([(a - .005, .54), (a - .005, 1.15), (a + .005, 1.15), (a + .005, .54)]); s.fill(dk, .8)
        s.seam([(.96, .54), (-.80, .54)], .008); s.path([(1.02, .70), (-.78, .66), (-.78, .645), (.98, .685)]); s.fill(dk, .55); s.path([(2.0, 1.03), (-2.5, 1.06), (-2.5, 1.05), (2.0, 1.02)]); s.fill(dk, .45)
        s.box(-1.33, -1.13, .97, 1.10, m, .02); s.seam([(-1.33, .97), (-1.13, .97), (-1.13, 1.10), (-1.33, 1.10), (-1.33, .97)], .006); s.text("4x4", -2.22, .99, .060, "Bungee", d, .22, skew=.18)
    f = P.panel(M["F"], -1., 1., .3, 1.9); f.box(-1., 1., .3, 1.9, m, 0); b = P.panel(M["B"], -1., 1., .3, 1.9); b.box(-1., 1., .3, 1.9, m, 0)
    # harap: malapad na anim na gilid na ihawan na may pulot-pukyutan, bilugang ilaw sa loob ng itim na kahon
    x0, x1, z0, z1 = M["hl"]; h = P.panel(M["HL"], x0, x1, z0, z1); h.box(x0, x1, z0, z1, m, 0); gr = [(-.52, .985), (-.46, 1.045), (.46, 1.045), (.52, .985), (.42, .760), (-.42, .760)]; h.path([(x * 1.05, .90 + (z - .90) * 1.14) for x, z in gr]); h.fill(ITIMK); c = P.c
    c.save(); h.path(gr); c.clip()
    for i in range(-14, 15):
        for j in range(-5, 6): x, z = i * .044 + (j % 2) * .022, .90 + j * .036; c.new_path(); [c.line_to(h.X(x + math.sin(a) * .021), h.Z(z + math.cos(a) * .021)) for a in (k * math.pi / 3 for k in range(6))]; c.close_path(); c.set_source_rgb(.12, .12, .125); c.set_line_width(.006 * h.u); c.stroke()
    c.restore(); h.box(-.30, .30, .872, .928, ITIMK, .012); h.text("KAMPILAN", 0, .900, .040, "Bungee", (.78, .79, .81), .54)
    for q in (-1, 1):
        a = [(q * .57, 1.050), (q * .945, 1.070), (q * .945, .800), (q * .60, .830)]; h.path(a); h.fill(ITIMK); c.new_path(); c.arc(h.X(q * .755), h.Z(.940), .078 * h.u, 0, 7); h.fill((.30, .31, .33)); c.new_path(); c.arc(h.X(q * .755), h.Z(.940), .058 * h.u, 0, 7); h.fill((.92, .94, .96)); e = [(q * .755 + math.cos(k * math.tau / 18) * .058, .940 + math.sin(k * math.tau / 18) * .058) for k in range(18)]; h.glow(e, W)
        ilaw_(h, [(q * .60, 1.040), (q * .935, 1.058), (q * .935, 1.040), (q * .60, 1.022)], (.95, .97, 1.), W); ilaw_(h, [(q * .865, .985), (q * .925, .990), (q * .925, .880), (q * .865, .885)], (.85, .36, .05))
        h.box(*sorted((q * .60, q * .90)), .60, .70, ITIMK, .03); c.new_path(); c.arc(h.X(q * .75), h.Z(.65), .034 * h.u, 0, 7); h.fill((.85, .86, .84))
    h.box(-.50, .50, .57, .72, ITIMK, .02); [h.box(-.48, .48, .585 + i * .034, .597 + i * .034, (.10, .10, .105), .002) for i in range(4)]; h.plate(0, .645, .36, L["no"])
    # pintuan sa likod: missyoubibi, magkadikit
    x0, x1, z0, z1 = M["tl"]; t = P.panel(M["TL"], x0, x1, z0, z1); t.box(x0, x1, z0, z1, m, 0); t.seam([(-.735, .72), (.735, .72), (.735, 1.17), (-.735, 1.17), (-.735, .72)], .010); t.path([(-.735, .835), (.735, .835), (.735, .825), (-.735, .825)]); t.fill(dk, .6)
    t.box(-.14, .14, 1.085, 1.140, ITIMK, .018); t.text("missyoubibi", 0, .965, .135, "Lobster", hi, 1.22, shade=tuple(v * .35 for v in m), ow=.010); t.box(-.18, .18, .738, .815, (.97, .80, .08), .008); t.text(L["no"], 0, .776, .052, "Anton", ITIM, .30); t.text("4x4", .62, .775, .040, "Bungee", d, .16, skew=.18)
    P.rim = L["rim"]; P.dalawa = d; P.pinta = .24; return P


def paint_trak(L):
    P = Papel(L["k"]); M = TRAK; m, d, hi, _ = L["k"]; d2 = L["d2"]; dk = tuple(v * .70 for v in m); W = (.95, .98, 1.); c = P.c
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(M[key], M["yb"], M["yf"], M["z0"], M["z1"], flip); s.box(M["yb"], M["yf"], M["z0"], M["z1"], m, 0)
        s.seam([(1.02, .72), (1.02, 2.0)], .008); s.seam([(2.26, .98), (2.26, 1.42)], .008); s.seam([(1.02, .72), (1.24, .72)], .008); s.path([(1.02, 1.07), (2.40, 1.07), (2.40, 1.045), (1.02, 1.045)]); s.fill(d2, .9); s.text("KARGA", 1.60, 1.16, .085, "Bungee", hi, .44, skew=.15)
        # tabla ng kargahan: tatlong panel, bisagra, pangalan
        for a in (.80, -.28, -1.36, -2.44): s.seam([(a, .97), (a, 1.36)], .012); s.path([(a - .010, .97), (a - .010, 1.36), (a + .010, 1.36), (a + .010, .97)]); s.fill(dk, .7)
        [s.seam([(-2.44, z), (.80, z)], .010, True) for z in (1.06, 1.27)]; q = L["pam"].rsplit(" ", 1); s.text(q[0], -.82, 1.218, .088, "Alfa Slab One", hi, .96); s.text(q[1], -.82, 1.112, .088, "Alfa Slab One", hi, .96); s.rivets(-2.40, .985, .76, .985, .18)
        for i in range(8): a = -2.4 + i * .41; s.path([(a, .915), (a + .20, .915), (a + .20, .945), (a, .945)]); s.fill((.75, .04, .04) if i % 2 else (.93, .93, .90))
    f = P.panel(M["F"], -1.05, 1.05, .3, 2.2); f.box(-1.05, 1.05, .3, 2.2, m, 0); b = P.panel(M["B"], -1.05, 1.05, .3, 2.2); b.box(-1.05, 1.05, .3, 2.2, m, 0)
    # harap: itim na sinturon sa ilalim ng salamin, parihabang ilaw na may bilog, kahel na hudyat sa kanto
    x0, x1, z0, z1 = M["hl"]; h = P.panel(M["HL"], x0, x1, z0, z1); h.box(x0, x1, z0, z1, m, 0); h.path([(-.74, 1.30), (.74, 1.30), (.66, 1.13), (-.66, 1.13)]); h.fill((.055, .055, .06)); h.text("ANAHAW", 0, 1.215, .070, "Bungee", (.80, .81, .83), .62)
    h.box(-.50, .50, .875, 1.00, ITIMK, .03); [h.box(-.47, .47, .890 + i * .027, .903 + i * .027, (.33, .33, .34), .003) for i in range(4)]
    for q in (-1, 1):
        h.box(*sorted((q * .56, q * .955)), .795, 1.005, (.10, .10, .11), .03)
        for x in (.655, .785): c.new_path(); c.arc(h.X(q * x), h.Z(.90), .058 * h.u, 0, 7); h.fill((.42, .43, .45)); c.new_path(); c.arc(h.X(q * x), h.Z(.90), .046 * h.u, 0, 7); h.fill((.90, .92, .92)); h.glow([(q * x + math.cos(k * math.tau / 16) * .046, .90 + math.sin(k * math.tau / 16) * .046) for k in range(16)], W)
        ilaw_(h, [(q * .855, .985), (q * .945, .985), (q * .945, .815), (q * .855, .815)], (.88, .38, .05))
    h.box(x0, x1, .50, .755, (.20, .205, .21), 0); h.plate(0, .63, .40, L["no"]); [h.box(*sorted((q * .60, q * .82)), .585, .665, (.86, .87, .84), .015) for q in (-1, 1)]
    x0, x1, z0, z1 = M["tl"]; t = P.panel(M["TL"], x0, x1, z0, z1); t.box(x0, x1, z0, z1, m, 0); [t.seam([(-.98, z), (.98, z)], .010, True) for z in (1.06, 1.27)]; t.text("INGAT SA LIKOD", 0, 1.165, .115, "Alfa Slab One", hi, 1.5)
    for i in range(10): a = -.95 + i * .19; t.path([(a, .925), (a + .095, .925), (a + .095, .965), (a, .965)]); t.fill((.75, .04, .04) if i % 2 else (.93, .93, .90))
    P.rim = L["rim"]; P.dalawa = d; P.pinta = .40; return P


# ------------------------------------------------------------------ hugis
def hugis():
    from hugis import Hugis, V, silya, bmesh, bpy, reset, cyl, lathe, plate, mat, obj_from_bm, join
    import hugis as HG
    Q = (-1, 1); lo = lambda a, b: (min(a, b), max(a, b))
    class Kar(Hugis):
        def gilid(s, labas, mga, X, how="skin", hati=3, mag=.16, kapal=.03):
            """Tagiliran (y, z) na may mga butas, nakakurba ayon sa x = X(y, z); parehong panig"""
            for q in Q:
                bm = bmesh.new(); E = []
                for p in [labas] + mga: vs = [bm.verts.new((0, y, z)) for y, z in p]; E += [bm.edges.new((vs[i], vs[(i + 1) % len(vs)])) for i in range(len(vs))]
                bmesh.ops.triangle_fill(bm, use_beauty=True, use_dissolve=False, edges=E)
                for _ in range(hati):
                    e = [e for e in bm.edges if e.calc_length() > mag]
                    if e: bmesh.ops.subdivide_edges(bm, edges=e, cuts=1); bmesh.ops.triangulate(bm, faces=[g for g in bm.faces if len(g.verts) > 3]); bmesh.ops.beautify_fill(bm, faces=bm.faces[:], edges=[e for e in bm.edges if not e.is_boundary])
                for v in bm.verts: v.co.x = q * X(v.co.y, v.co.z)
                x = bmesh.ops.extrude_edge_only(bm, edges=[e for e in bm.edges if e.is_boundary])
                for v in x["geom"]:
                    if isinstance(v, bmesh.types.BMVert): v.co.x -= q * kapal
                bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); o = obj_from_bm(bm, "gl", "dark", 32, uv=False)
                if sum(p.normal.x * p.area for p in o.data.polygons if abs(p.normal.x) > .5) * q < 0: o.data.flip_normals()
                s.add(o, how)
        def bintana(s, secs):
            """Totoong salamin: hiwalay na materyal"""
            bm = bmesh.new(); R = [[bm.verts.new(p) for p in q] for q in secs]
            for a, b in zip(R, R[1:]): [bm.faces.new((a[k], a[k + 1], b[k + 1], b[k])) for k in range(len(a) - 1)]
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); o = obj_from_bm(bm, "salamin", "glass", 40, uv=False); o.data.uv_layers.get("UVMap") or o.data.uv_layers.new(name="UVMap"); o.data.materials.clear(); o.data.materials.append(mat("glass")); s.parts.append(o)
        def upuan(s, x, y, z, w=.24, likod=.60):
            s.box((x - w, y - .22, z - .13), (x + w, y + .26, z), "goma", .05); s.loft([[V((x + a * w * k, y - .26 - (h - z) * .16 + b, h)) for a, b in ((-1, 0), (-1, .10), (1, .10), (1, 0))] for h, k in ((z - .04, 1.), (z + likod * .7, 1.), (z + likod, .85))], "goma", close=True, smooth=50); s.box((x - .11, y - .40, z + likod + .02), (x + .11, y - .32, z + likod + .17), "goma", .03)
        def manibela(s, c, a, r=.185):
            c = V(c); d, u = V((0, math.cos(a), -math.sin(a))), V((0, math.sin(a), math.cos(a))); e = V((1, 0, 0)); n = 22; pt = [c + (e * math.cos(i * math.tau / n) + u * math.sin(i * math.tau / n)) * r for i in range(n)]; s.tube(pt + [pt[0], pt[1]], .014, "goma", 8); s.tube([c, c + d * .32], .022, "loob", 8); s.add(cyl(c - d * .01, c + d * .035, .055, "dark", seg=14), "loob"); [s.tube([c, c + (e * math.cos(b) + u * math.sin(b)) * (r - .01)], .010, "loob", 6) for b in (0, math.pi, -math.pi / 2)]
        def rim(s, name, at, r, w, tad, how="upuan", dalawa=False):
            """Gulong na may makapal na goma, tadyang na rim (tad > 0) o bakal na rim ng truck (tad = 0)"""
            keep, s.parts = s.parts, []; h = w / 2; t = r * (.30 if tad else .32); g = lathe([(r - t, -h * .86), (r - t * .4, -h), (r - .03, -h * .92), (r, -h * .62), (r, h * .62), (r - .03, h * .92), (r - t * .4, h), (r - t, h * .86)], "dark", 30); bm = bmesh.new(); bm.from_mesh(g.data); bmesh.ops.delete(bm, geom=[f for f in bm.faces if len(f.verts) > 8], context="FACES_ONLY"); bm.to_mesh(g.data); bm.free(); g.data.transform(HG.Matrix.Rotation(math.pi / 2, 4, "Y")); s.add(g, "goma"); q = r - t
            for i in range(30): a = i * math.tau / 30; b = math.cos(a), math.sin(a); s.box((-h * .60 * (1 if i % 2 else -.05), -.012, r - .004), (h * .60 * (.05 if i % 2 else 1), .012, r + .006), "goma", 0); s.parts[-1].data.transform(HG.Matrix.Rotation(a, 4, "X"))
            for m in Q:
                if tad:
                    s.lathe([(q + .004, h * .84), (q - .014, h * .86), (q - .022, h * .55), (q - .03, -h * .2)], (0, 0, 0), "X" if m > 0 else "-X", how, 30, True); s.lathe([(q - .025, h * .12), (.05, h * .10)], (0, 0, 0), "X" if m > 0 else "-X", "loob", 24, True)
                    for i in range(tad):
                        for sg in (-1, 1): p = plate([(-.016, .035), (.016, .035), (sg * .034 + .013, q - .016), (sg * .034 - .013, q - .016)], .020, "dark", bevel=.003, seg=1); p.data.transform(HG.Matrix.Translation((m * h * .62, 0, 0)) @ HG.Matrix.Rotation(i * math.tau / tad, 4, "X")); s.add(p, how)
                    s.add(cyl((m * h * .45, 0, 0), (m * h * .74, 0, 0), .052, "dark", seg=16), how)
                else:
                    s.lathe([(q + .004, h * .84), (q - .02, h * .86), (q - .035, h * .25), (q * .80, h * .02), (q * .55, h * (.42 if not dalawa else -.05)), (.075, h * (.46 if not dalawa else 0))], (0, 0, 0), "X" if m > 0 else "-X", how, 30, True); s.lathe([(.075, h * .40), (.070, h * .70), (.05, h * .76), (.001, h * .77)], (0, 0, 0), "X" if m > 0 else "-X", "bakal", 18)
                    for i in range(6): a = i * math.tau / 6; s.add(cyl((m * h * .3, math.cos(a) * q * .56, math.sin(a) * q * .56), (m * h * .55, math.cos(a) * q * .56, math.sin(a) * q * .56), .013, "dark", seg=6, bevel=0), "bakal")
                    [s.add(cyl((m * h * .02, math.cos(a) * q * .82, math.sin(a) * q * .82), (m * h * .09, math.cos(a) * q * .82, math.sin(a) * q * .82), .024, "dark", seg=8, bevel=0), "loob") for a in (i * math.tau / 8 for i in range(8))]
            o = join(s.parts, name); HG.tatlo(o); o.location = at; s.parts = keep; return o
    arko = lambda y, z, r, a0, a1, n=14: [(y + math.cos(math.radians(a0 + (a1 - a0) * i / n)) * r, z + math.sin(math.radians(a0 + (a1 - a0) * i / n)) * r) for i in range(n + 1)]

    def pickup():
        """Double cab na pickup: apat sa loob, apat sa kargahan"""
        reset(); s = Kar(PICKUP, "pickup"); F, B = 1.62, -1.55; ZG = .39
        def X(y, z):
            x = .900 + .035 * math.sin(max(0, min(1, (z - .45) / .75)) * math.pi) - .10 * max(0, z - 1.02) / .14 * .5
            return x - (.16 * ((y - 1.95) / .60) ** 2 if y > 1.95 else 0) - (.05 * ((-y - 2.2) / .40) ** 2 if y < -2.2 else 0)
        low = [(-2.60, .66)] + [(-2.08, .60)] + arko(B, .40, .50, 158, 12) + [(-1.00, .50), (1.06, .50)] + arko(F, .40, .50, 168, 22) + [(2.20, .62), (2.395, .66)]
        s.gilid(low + [(2.395, 1.02), (2.33, 1.055), (1.90, 1.115), (1.06, 1.165), (-.80, 1.165), (-.84, 1.18), (-2.60, 1.18)], [], X)
        for y in (F, B):
            for q in Q:
                A = [math.radians(a) for a in range(-6, 188, 11)]; s.loft([[V((q * x, y + math.cos(a) * (.495 + e), .40 + math.sin(a) * (.495 + e))) for a in A] for x, e in ((.885, .0), (.965, .002), (.975, .022), (.968, .062), (.935, .078), (.885, .080))], "kintab", smooth=35)
                s.loft([[V((q * x, y + math.cos(a) * .50, .40 + math.sin(a) * .50)) for a in A] for x in (.52, .91)], "loob", thick=.006)
        # hood na may dalawang umbok
        dz = lambda x: .038 * (1 - (abs(x) / .90) ** 2.4) + (.016 if .40 < abs(x) < .62 else .008 if abs(x) <= .40 else 0); XS = (-.90, -.86, -.74, -.63, -.61, -.41, -.39, -.18, 0, .18, .39, .41, .61, .63, .74, .86, .90)
        s.loft([[V((x * (1 - (.12 if y > 2.2 else .05 * max(0, y - 1.8))), y - .22 * abs(x) ** 3 * max(0, (y - 1.9) / .56), z + dz(x) * k)) for x in XS] for y, z, k in ((1.02, 1.150, 1), (1.40, 1.135, 1), (1.90, 1.098, 1), (2.28, 1.055, .8), (2.46, 1.010, .3))], "skin", smooth=30)
        # mukha, bumper at skid
        f = lambda x, z: 2.515 - .20 * abs(x) ** 3 - .10 * max(0, z - .95) / .12 * .5; s.mukha([(-.86, .70), (-.80, .57), (.80, .57), (.86, .70), (.86, 1.02), (.80, 1.045), (-.80, 1.045), (-.86, 1.02)], f, "hl", .06, 3, .16)
        s.loft([[V((x, 2.56 - .20 * abs(x) ** 3 - a, z)) for x in (-.93, -.86, -.70, -.35, 0, .35, .70, .86, .93)] for z, a in ((.750, .06), (.742, .0), (.700, -.015), (.690, .03))], "kintab", smooth=30); s.loft([[V((x, 2.56 - .22 * abs(x) ** 3 - a, z)) for x in (-.80, -.5, 0, .5, .80)] for z, a in ((.575, .03), (.545, -.01), (.44, .02), (.40, .14))], "dalawa", smooth=40); s.loft([[V((x, 2.60 - .22 * abs(x) ** 3 - a, z)) for x in (-.42, -.2, 0, .2, .42)] for z, a in ((.535, .02), (.52, 0), (.43, .03))], "bakal", thick=.012)
        PB = [(-.905, 2.13), (-.925, 2.26), (-.90, 2.36), (-.80, 2.45), (-.5, 2.535), (0, 2.56), (.5, 2.535), (.80, 2.45), (.90, 2.36), (.925, 2.26), (.905, 2.13)]; s.loft([[V((x * (1 - a * .25), y - a, z)) for x, y in PB] for z, a in ((.70, .03), (.69, 0), (.56, .0), (.46, .06))], "dalawa", smooth=40)
        # kabina: hamba, bubong, salamin
        WZ = [(1.165, .875), (1.30, .845), (1.50, .785), (1.70, .715)]
        def XC(y, z):
            for (a, p), (b, r) in zip(WZ, WZ[1:]):
                if z <= b: return p + (r - p) * max(0, z - a) / (b - a)
            return .715
        s.gilid([(1.10, 1.150), (.90, 1.32), (.62, 1.52), (.36, 1.695), (.10, 1.735), (-.50, 1.74), (-.78, 1.69), (-.83, 1.60), (-.83, 1.150)], [[(.86, 1.195), (.40, 1.560), (.24, 1.655), (-.02, 1.675), (-.02, 1.195)], [(-.12, 1.195), (-.12, 1.678), (-.48, 1.675), (-.60, 1.62), (-.68, 1.40), (-.70, 1.195)]], XC, "skin", 2, .20, .05)
        [s.box((lo(q * .735, q * .872)[0], -.115, 1.18), (lo(q * .735, q * .872)[1], -.025, 1.70), "kintab", .005) if False else s.loft([[V((q * (XC(0, z) + .004), y, z)) for y in (-.12, -.02)] for z in (1.185, 1.35, 1.50, 1.685)], "kintab", thick=.008) for q in Q]
        for q in Q: s.tube([(q * .888, .90, 1.178), (q * .888, -.72, 1.178)], .009, "kintab", 6)
        XR = (-.715, -.70, -.62, -.35, 0, .35, .62, .70, .715); s.loft([[V((x, y, z + .030 * (1 - (abs(x) / .715) ** 3))) for x in XR] for y, z in ((.375, 1.690), (.20, 1.732), (-.10, 1.752), (-.50, 1.750), (-.80, 1.700))], "skin", thick=.022, smooth=40)
        s.bintana([[V((x * k, y - .10 * (x) ** 2 * .6, z)) for x in (-1, -.6, -.2, .2, .6, 1)] for y, z, k in ((1.135, 1.165, .80), (.76, 1.43, .735), (.385, 1.690, .665))]); s.bintana([[V((x, y, z)) for x in (-.70, 0, .70)] for y, z in ((-.835, 1.20), (-.82, 1.66))])
        for q in Q:
            s.tube([(q * .690, .36, 1.735), (q * .690, .20, 1.790), (q * .690, -.60, 1.800), (q * .690, -.76, 1.745)], .017, "kintab", 8); s.box((lo(q * .905, q * 1.055)[0], .74, 1.21), (lo(q * .905, q * 1.055)[1], .84, 1.37), "kintab", .035); s.tube([(q * .87, .82, 1.20), (q * .95, .80, 1.25)], .018, "kintab", 7); s.box((lo(q * .92, q * 1.04)[0], .735, 1.23), (lo(q * .92, q * 1.04)[1], .742, 1.35), "chrome", .0)
            for y in (.08, -.66): s.box((lo(q * .925, q * .955)[0], y, 1.015), (lo(q * .925, q * .955)[1], y + .17, 1.045), "kintab", .010)
            s.tube([(q * .93, 1.00, .44), (q * .955, .90, .415), (q * .955, -.90, .415), (q * .93, -1.00, .44)], .040, "loob", 8); s.box((lo(q * .90, q * .99)[0], -.84, .448), (lo(q * .90, q * .99)[1], .86, .458), "bakal", .003)
        s.tube([(.10, .20, 1.77), (.10, .06, 1.90)], .006, "goma", 5); s.box((.07, .17, 1.765), (.13, .24, 1.785), "goma", .008)
        # sahig, dashboard, upuan, manibela sa kaliwa
        s.box((-.86, -.83, .44), (.86, 1.12, .50), "loob", .01); s.box((-.84, -.86, .48), (.84, -.80, 1.18), "loob", .01); s.loft([[V((x, y, z)) for x in (-.80, -.4, 0, .4, .80)] for y, z in ((1.10, .50), (.86, .56), (.72, .82), (.68, 1.02), (.76, 1.13), (1.08, 1.16))], "loob", smooth=30); s.box((-.09, -.10, .48), (.09, .72, .70), "loob", .03); s.box((.02, .655, .98), (.30, .665, 1.10), "kintab", .005); s.manibela((-.40, .53, 1.005), .45)
        for x in (-.40, .40): s.upuan(x, .10, .80); s.upuan(x * 1.02, -.52, .82, .30, .52)
        for q in Q: s.loft([[V((q * .855, y, z)) for y in (-.80, .95)] for z in (.50, 1.15)], "loob", thick=.01)
        # kargahan: sahig, gilid sa loob, takip ng gulong, bakod na itim, sports bar
        s.box((-.84, -2.56, .66), (.84, -.86, .72), "loob", .006); [s.box((-.80, -2.52, .720), (-.78 + 1.58, -.90, .721), "loob", 0) for _ in (0,)]; [s.box((x - .035, -2.52, .72), (x + .035, -.90, .732), "loob", .004) for x in (-.6, -.4, -.2, 0, .2, .4, .6)]
        for q in Q:
            s.loft([[V((q * .835, y, z)) for y in (-2.56, -.86)] for z in (.70, 1.18)], "loob", thick=.012); s.loft([[V((q * x, B + math.cos(a) * .50, .40 + math.sin(a) * .50)) for a in (math.radians(v) for v in range(38, 143, 13))] for x in (.62, .84)], "loob", thick=.012); s.plate(q * .63, [(B - .395, .72), (B - .30, .82), (B, .905), (B + .30, .82), (B + .395, .72)], .014, "loob", .002)
            s.loft([[V((q * x, y, z)) for y in (-2.60, -1.8, -.86)] for x, z in ((.905, 1.165), (.910, 1.205), (.880, 1.222), (.815, 1.215), (.810, 1.165))], "goma", smooth=40)
            s.plate(q * .800, [(-.84, 1.20), (-.84, 1.735), (-1.00, 1.745), (-1.14, 1.70), (-1.42, 1.215)], .085, "goma", .015); s.plate(q * .848, [(-.95, 1.36), (-.95, 1.60), (-1.03, 1.60), (-1.15, 1.36)], .010, "kintab", .002)
        s.loft([[V((x, -.93 + math.cos(a) * .085, 1.715 + math.sin(a) * .036)) for a in (i * math.tau / 10 for i in range(10))] for x in (-.80, .80)], "goma", close=True, smooth=50); s.box((-.20, -1.012, 1.700), (.20, -1.004, 1.730), "ledpula", .002)
        # pintuan sa likod, mga ilaw, bumper
        g = lambda x, z: -(2.615 + .012 * math.sin((z - .70) / .48 * math.pi) - .02 * abs(x) ** 3); s.mukha([(-.745, .705), (.745, .705), (.745, 1.18), (-.745, 1.18)], g, "tl", -.045, 2, .30); s.box((-.745, -2.585, .70), (.745, -2.560, 1.18), "loob", .004); s.box((-.75, -2.64, 1.175), (.75, -2.52, 1.205), "goma", .010); s.box((-.13, -2.640, 1.09), (.13, -2.622, 1.135), "kintab", .006)
        for q in Q:
            a, b = lo(q * .755, q * .905); s.loft([[V((q * x, y, z)) for x, y in ((.755, -2.612), (.86, -2.600), (.905, -2.555), (.915, -2.42))] for z in (.72, .78, 1.16)], "kintab", thick=.012); s.loft([[V((q * x, y, z)) for x, y in ((.768, -2.620), (.858, -2.608), (.905, -2.566))] for z in (1.02, 1.145)], "ledpula", thick=.006); s.loft([[V((q * x, y, z)) for x, y in ((.768, -2.620), (.858, -2.608), (.905, -2.566))] for z in (.76, .87)], "ledpula", thick=.006)
            s.loft([[V((q * x, y, z)) for x, y in ((.775, -2.618), (.850, -2.607))] for z in (.89, .945)], "led", thick=.004); s.loft([[V((q * x, y, z)) for x, y in ((.775, -2.618), (.850, -2.607))] for z in (.955, 1.005)], "amber", thick=.004); s.box((lo(q * .60, q * .72)[0], -2.30, .30), (lo(q * .60, q * .72)[1], -2.28, .52), "goma", .004)
        s.loft([[V((x, -y - .02 * (1 - abs(x) ** 2), z)) for x in (-.93, -.88, -.6, -.3, .3, .6, .88, .93)] for y, z in ((2.52, .700), (2.70, .695), (2.72, .640), (2.70, .56))], "kintab", smooth=30); s.loft([[V((x, -y, z)) for x in (-.88, -.3, .3, .88)] for y, z in ((2.70, .585), (2.735, .570), (2.735, .535), (2.68, .515))], "bakal", smooth=30); s.box((-.90, -2.60, .52), (.90, -2.44, .69), "loob", .01)
        # ilalim: hamba, ehe, tambutso
        for q in Q: s.box((lo(q * .34, q * .44)[0], -2.50, .42), (lo(q * .34, q * .44)[1], 2.30, .54), "loob", .01)
        s.tube([(-.72, B, ZG), (.72, B, ZG)], .050, "loob", 10); s.tube([(-.72, F, ZG), (.72, F, ZG)], .038, "loob", 8); s.lathe([(.001, -.13), (.10, -.10), (.14, 0), (.10, .10), (.001, .13)], (.10, B, ZG), "Y", "loob", 16); s.tube([(.10, B + .1, ZG), (.05, .4, .47)], .032, "bakal", 8); s.tube([(.50, .30, .42), (.54, -.9, .40), (.62, -1.9, .40), (.66, -2.52, .38)], .032, "bakal", 8); s.box((-.30, -.2, .38), (.32, 1.9, .56), "loob", .03)
        s.tapos([s.rim(f"g{i}", (x, y, ZG), ZG, .27, 6) for i, (x, y) in enumerate(((-.79, F), (.79, F), (-.79, B), (.79, B)))])

    def trak():
        """Cab-over na truck na may bukas na kargahan: dalawa sa loob, anim sa likod"""
        reset(); s = Kar(TRAK, "trak"); F, B = 1.55, -1.45; ZG = .38
        WX = lambda y, z: .945 - .012 * max(0, z - 1.3) / .75 * 4 - (.05 * ((y - 2.15) / .25) ** 2 if y > 2.15 else 0)
        YF = lambda z: 2.42 - (0 if z < 1.32 else (z - 1.32) * .42)
        s.gilid([(1.00, .70)] + arko(F, .38, .47, 137, 24)[0:] + [(2.05, .50), (2.36, .50), (2.38, .80), (2.36, 1.30), (YF(1.6) - .06, 1.60), (YF(1.96) - .06, 1.96), (2.02, 2.06), (1.20, 2.08), (1.00, 2.02)], [[(1.16, 1.36), (1.16, 1.90), (1.98, 1.90), (2.14, 1.40), (2.05, 1.28), (1.55, 1.30), (1.45, 1.36)]], WX, "skin", 2, .22, .05)
        for q in Q:
            A = [math.radians(a) for a in range(8, 150, 13)]; s.loft([[V((q * x, F + math.cos(a) * (.468 + e), .38 + math.sin(a) * (.468 + e))) for a in A] for x, e in ((.93, 0), (.965, .002), (.968, .022), (.93, .034))], "dalawa"); s.loft([[V((q * x, F + math.cos(a) * .47, .38 + math.sin(a) * .47)) for a in A] for x in (.50, .94)], "loob", thick=.006); s.box((lo(q * .80, q * .955)[0], 1.02, .50), (lo(q * .80, q * .955)[1], 1.16, .56), "loob", .01); s.box((lo(q * .70, q * .95)[0], 2.00, .46), (lo(q * .70, q * .95)[1], 2.28, .52), "loob", .01)
            s.tube([(q * .955, 1.06, 1.09), (q * .965, 1.06, 1.09)], .02, "kintab", 6); s.box((lo(q * .948, q * .972)[0], 1.06, 1.02), (lo(q * .948, q * .972)[1], 1.20, 1.055), "kintab", .008)
            s.tube([(q * .93, 2.24, 1.92), (q * 1.12, 2.40, 1.90), (q * 1.14, 2.41, 1.45), (q * .94, 2.33, 1.36)], .012, "goma", 7); s.box((lo(q * 1.06, q * 1.24)[0], 2.36, 1.46), (lo(q * 1.06, q * 1.24)[1], 2.42, 1.82), "goma", .03); s.box((lo(q * 1.075, q * 1.225)[0], 2.354, 1.485), (lo(q * 1.075, q * 1.225)[1], 2.361, 1.795), "chrome", 0)
        XB = (-.945, -.92, -.84, -.5, 0, .5, .84, .92, .945); by = lambda x: -.07 * (abs(x) / .945) ** 4
        s.loft([[V((x, YF(z) + by(x), z)) for x in XB] for z in (.755, .90, 1.10, 1.335)], "hl", thick=.02, smooth=30); s.loft([[V((x, 2.47 + by(x) * .8 - a, z)) for x in (-.97, -.92, -.6, 0, .6, .92, .97)] for z, a in ((.760, .06), (.755, 0), (.62, -.012), (.52, 0), (.49, .08))], "hl", smooth=30)
        s.loft([[V((x * k, y, z + .035 * (1 - (abs(x) / .945) ** 4))) for x in XB] for y, z, k in ((YF(2.0) - .02, 2.000, .985), (2.02, 2.065, .985), (1.60, 2.085, .985), (1.10, 2.075, .985), (.985, 2.02, .985))], "skin", thick=.02, smooth=40); s.loft([[V((x, .985, z)) for x in (-.93, 0, .93)] for z in (.68, 1.50)], "skin", thick=.02); s.loft([[V((x, .985, z)) for x in (-.93, 0, .93)] for z in (1.92, 2.05)], "skin", thick=.02); [s.box((lo(q * .74, q * .935)[0], .975, 1.48), (lo(q * .74, q * .935)[1], 1.0, 1.95), "skin", .004) for q in Q]
        s.bintana([[V((x * (1 - (z - 1.33) * .035), YF(z) + by(x) * 1.2 + .004, z)) for x in (-.905, -.6, -.2, .2, .6, .905)] for z in (1.335, 1.66, 1.985)]); s.bintana([[V((x, .980, z)) for x in (-.74, 0, .74)] for z in (1.50, 1.92)])
        for q in Q: s.loft([[V((q * x, YF(z) + by(x) + e, z)) for x, e in ((.885, .006), (.915, .008), (.945, -.01), (.945, -.07))] for z in (1.335, 1.66, 1.99)], "skin", thick=.012)
        [s.tube([(x, 2.452, 1.35), (x + .10, YF(1.42) + .02, 1.42), (x + .44, YF(1.47) + .012, 1.47)], .007, "goma", 5) for x in (-.62, .04)]; s.box((-.86, 1.74, 2.12) if False else (-.30, 1.62, 2.10), (.30, 1.72, 2.13), "amber", .01)
        # loob ng kabina
        s.box((-.90, 1.00, .70), (.90, 2.34, .76), "loob", .01); s.box((-.62, 1.02, .74), (.62, 1.74, .98), "loob", .03); s.loft([[V((x, y, z)) for x in (-.88, 0, .88)] for y, z in ((2.36, .76), (2.22, .80), (2.08, 1.05), (2.08, 1.22), (2.20, 1.31), (2.38, 1.325))], "loob", smooth=30); s.manibela((-.44, 1.90, 1.36), .95, .205); s.upuan(-.44, 1.42, 1.18, .25, .56); s.upuan(.40, 1.42, 1.18, .40, .56)
        # kargahan: sahig na tabla, headboard, mababang bakod na bakal
        y0, y1, z0, z1, w = -2.50, .84, .97, 1.36, 1.0
        s.box((-w, y0, .885), (w, y1, .970), "loob", .008); [s.box((-w + .06 + i * .235, y0 + .04, .970), (-w + .06 + i * .235 + .215, y1 - .04, .982), "usok" if i % 3 == 1 else "upuan" if False else "loob", .004) for i in range(8)]
        for q in Q: s.loft([[V((q * x, y, z)) for y in (y0, -1.36, -.28, y1)] for x, z in ((w - .03, z0), (w + .005, z0), (w + .012, 1.06), (w + .002, 1.07), (w + .002, 1.26), (w + .012, 1.27), (w + .012, z1), (w - .03, z1))], "skin", close=False, smooth=20); s.loft([[V((q * (w - .032), y, z)) for y in (y0, y1)] for z in (z0, z1)], "loob", thick=.004); [s.box((lo(q * (w - .035), q * (w + .022))[0], y - .03, .93), (lo(q * (w - .035), q * (w + .022))[1], y + .03, z1 + .012), "bakal", .006) for y in (y0 + .03, -1.36, -.28, y1 - .03)]; [s.box((lo(q * (w + .01), q * (w + .035))[0], y - .05, 1.10), (lo(q * (w + .01), q * (w + .035))[1], y + .05, 1.13), "bakal", .005) for y in (-1.9, .28)]
        s.loft([[V((x, y0 - e, z)) for x in (-w, 0, w)] for e, z in ((-.03, z0), (.005, z0), (.012, 1.06), (.002, 1.07), (.002, 1.26), (.012, 1.27), (.012, z1), (-.03, z1))], "tl", smooth=20); s.loft([[V((x, y0 + .032, z)) for x in (-w, w)] for z in (z0, z1)], "loob", thick=.004)
        [s.tube([(x, y1 - .02, .97), (x, y1 - .02, 1.98)], .030, "loob", 8) for x in (-.93, .93)]; s.tube([(-.93, y1 - .02, 1.98), (.93, y1 - .02, 1.98)], .030, "loob", 8); [s.tube([(-.93, y1 - .02, z), (.93, y1 - .02, z)], .020, "loob", 6) for z in (1.42, 1.60, 1.79)]; [s.tube([(x, y1 - .02, 1.36), (x, y1 - .02, 1.98)], .013, "loob", 6) for x in (-.55, -.18, .18, .55)]; s.box((-.98, y1 - .05, .97), (.98, y1, 1.37), "skin", .008)
        # ilalim: hamba, tangke, ehe, reserba, tapaludo at ilaw sa likod
        for q in Q:
            s.box((lo(q * .34, q * .43)[0], -2.42, .66), (lo(q * .34, q * .43)[1], 1.2, .82), "loob", .01); s.box((lo(q * .55, q * .95)[0], -2.02, .30), (lo(q * .55, q * .95)[1], -2.00, .62), "goma", .003); s.box((lo(q * .62, q * .97)[0], y0 - .035, .74), (lo(q * .62, q * .97)[1], y0 + .01, .87), "loob", .01); a, b = lo(q * .74, q * .855); s.box((a, y0 - .045, .755), (b, y0 - .033, .855), "ledpula", .004); a, b = lo(q * .865, q * .955); s.box((a, y0 - .045, .755), (b, y0 - .033, .855), "amber", .004); a, b = lo(q * .64, q * .73); s.box((a, y0 - .045, .755), (b, y0 - .033, .855), "led", .004); s.tube([(q * .97, .55, .52), (q * .97, -.92, .52)], .022, "bakal", 7); s.tube([(q * .97, .55, .74), (q * .97, -.92, .74)], .022, "bakal", 7); [s.tube([(q * .97, y, .52), (q * .97, y, .90)], .016, "bakal", 6) for y in (.55, -.18, -.92)]
        [s.box((-.96 + .0, y - .05, .82), (.96, y + .05, .888), "loob", .006) for y in (-2.2, -1.45, -.7, .05, .7)]; s.box((.50, -.55, .44), (.90, .35, .78), "bakal", .05); s.box((-.90, -.10, .46), (-.52, .45, .78), "loob", .03); s.tube([(-.70, B, ZG), (.70, B, ZG)], .062, "loob", 10); s.tube([(-.72, F, ZG), (.72, F, ZG)], .045, "loob", 8); s.lathe([(.001, -.16), (.13, -.12), (.17, 0), (.13, .12), (.001, .16)], (0, B, ZG), "Y", "loob", 16); s.tube([(0, B + .1, ZG + .04), (0, .9, .62)], .038, "bakal", 8); s.box((-.36, .6, .46), (.36, 1.9, .78), "loob", .04); s.box((-.85, y0 - .02, .50), (.85, y0 + .04, .58), "bakal", .01); s.box((-.17, y0 - .032, .60), (.17, y0 - .022, .70), "main", .003)
        W4 = [(-.80, F, .20, False), (.80, F, .20, False), (-.74, B, .36, True), (.74, B, .36, True)]; s.tapos([s.rim(f"g{i}", (x, y, ZG), ZG, w_, 0, "upuan", d_) for i, (x, y, w_, d_) in enumerate(W4)])
    return dict(pickup=pickup, trak=trak)


if __name__ == "__main__":
    A = sys.argv[1:]; sino = [n for n in ("pickup", "trak") if n in A] or ["pickup", "trak"]
    for n, f, sp, LL in (("pickup", paint_pickup, PICKUP, PICKUPS), ("trak", paint_trak, TRAK, TRAKS)):
        if n in sino:
            for i, L in enumerate(LL): pinta.tapos(f(L), sp, f"{n}{i}" if i else n, i == 0); print(n, i, flush=True)
    if "pinta" not in A: H = hugis(); [H[n]() for n in sino]
