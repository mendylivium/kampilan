"""Lahat ng palamuti ng mapa: decals, halaman, trusses, yero, mga gusali sa labas. Blender axes (y = -z ng laro)."""
import sys, os, math, random; sys.path.insert(0, os.path.dirname(__file__))
from common import *
import props as PR
from mathutils import noise as mn
sys.path.insert(0, os.path.join(ROOT, "tools", "texgen"))
R = random.Random(9); AW, AH = 2048, 4096
import re
CELLS = eval(re.search(r"CELLS = (dict\(.*?\))\ndef", open(os.path.join(ROOT, "tools/texgen/decals.py")).read(), re.S).group(1))

class Cards:
    """Isang malaking mesh ng parisukat na may sariling UV, normal at kulay."""
    def __init__(s, material): s.m, s.v, s.f, s.uv, s.n, s.c = material, [], [], [], [], []
    def quad(s, p, uv, n=None, c=((1, 1, 1),) * 4):
        k = len(s.v); s.v += [tuple(q) for q in p]; s.f.append((k, k + 1, k + 2, k + 3)); s.uv += uv; q = n or (Vector(p[1]) - Vector(p[0])).cross(Vector(p[3]) - Vector(p[0])).normalized(); s.n += (q if isinstance(q, list) else [tuple(q)] * 4); s.c += list(c)
    def build(s, name):
        me = bpy.data.meshes.new(name); me.from_pydata(s.v, [], s.f); u = me.uv_layers.new(name="UVMap"); u.data.foreach_set("uv", [x for q in s.uv for x in q]); me.materials.append(mat(s.m))
        ca = me.color_attributes.new("Color", "FLOAT_COLOR", "POINT"); ca.data.foreach_set("color", [x for q in s.c for x in (*q, 1)])
        for p in me.polygons: p.use_smooth = True
        me.normals_split_custom_set_from_vertices(s.n); o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o); return o
DEC, PUD, FOL = Cards("decals"), Cards("puddle"), Cards("foliage")
def cell_uv(x0, y0, x1, y1, W, H): return [(x0 / W, 1 - y1 / H), (x1 / W, 1 - y1 / H), (x1 / W, 1 - y0 / H), (x0 / W, 1 - y0 / H)]
_z = [0]
def decal(name, c, normal, w, h, rot=0., k=1., lift=.004):
    """c = gitna; normal = 'x+','x-','y+','y-','z+'"""
    cc, r, cw, ch = CELLS[name]; uv = cell_uv(cc * 512 + 3, r * 512 + 3, (cc + cw) * 512 - 3, (r + ch) * 512 - 3, AW, AH); n = {"x": Vector((1, 0, 0)), "y": Vector((0, 1, 0)), "z": Vector((0, 0, 1))}[normal[0]] * (1 if normal[1] == "+" else -1)
    up = Vector((0, 1, 0)) if normal[0] == "z" else Vector((0, 0, 1)); rt = up.cross(n); q = Matrix.Rotation(rot, 3, n); up, rt = q @ up, q @ rt; _z[0] += 1; o = Vector(c) + n * (lift + (_z[0] % 9) * .0006)
    DEC.quad([o - rt * w / 2 - up * h / 2, o + rt * w / 2 - up * h / 2, o + rt * w / 2 + up * h / 2, o - rt * w / 2 + up * h / 2], uv, n, ((k, k, k),) * 4)
def puddle(x, y, s, rot): i = R.randrange(4); u, v = (i % 2) * .5, (i // 2) * .5; q = Matrix.Rotation(rot, 3, "Z"); a = Vector((s, 0, 0)) @ q; b = Vector((0, s * .8, 0)) @ q; o = Vector((x, y, .0035)); PUD.quad([o - a - b, o + a - b, o + a + b, o - a + b], [(u, v), (u + .5, v), (u + .5, v + .5), (u, v + .5)], (0, 0, 1))
def fuv(i, j, w=1): return cell_uv(i * 512 + 4, j * 512 + 4, (i + w) * 512 - 4, (j + 1) * 512 - 4, 2048, 1024)
def grass(x, y, h, kind=0, z=0.):
    for k in range(3):
        a = R.random() * .6 + k * 1.047; d = Vector((math.cos(a), math.sin(a), 0)) * h * .55; l = Vector((R.uniform(-.12, .12), R.uniform(-.12, .12), 0)) * h; o = Vector((x, y, z - .01)); t = R.uniform(.75, 1.12)
        FOL.quad([o - d, o + d, o + d + l + Vector((0, 0, h)), o - d + l + Vector((0, 0, h))], fuv(kind, 0), Vector((0, 0, 1)), ((t * .5,) * 3, (t * .5,) * 3, (t, t, t * .95), (t, t, t * .95)))
def vine(c, n, w, h):
    n = Vector(n); rt = Vector((0, 0, 1)).cross(n); c = Vector(c); t = R.uniform(.7, 1)
    for k in range(2): o = c + n * (.03 + .07 * k) + rt * R.uniform(-.3, .3); ww = w * (1 - .15 * k); FOL.quad([o - rt * ww / 2 - Vector((0, 0, h)), o + rt * ww / 2 - Vector((0, 0, h)) + n * .05, o + rt * ww / 2, o - rt * ww / 2], fuv(3, 0), (n + Vector((0, 0, .7))).normalized(), ((t,) * 3,) * 4)
def strip(o, d, L, w, droop, uv, segs=6, fold=.35, k0=.6, lift=.9):
    """Dahong nakayuko: dalawang hanay ng parisukat na may tupi sa gitna."""
    d = Vector((d[0], d[1], 0)).normalized(); s = d.cross(Vector((0, 0, 1))); (u0, v0), _, (u1, v1), _ = uv; P = []; p = Vector(o); a = lift
    for i in range(segs + 1): P.append(p.copy()); p = p + (d * math.cos(a) + Vector((0, 0, math.sin(a)))) * L / segs; a -= droop / segs * (1 + i * .25)
    for i in range(segs):
        a0, a1 = u0 + (u1 - u0) * i / segs, u0 + (u1 - u0) * (i + 1) / segs; vm = (v0 + v1) / 2; b0, b1 = k0 + (1 - k0) * i / segs, k0 + (1 - k0) * (i + 1) / segs
        for sg, ve in ((1, v0), (-1, v1)): e = s * sg * w / 2 - Vector((0, 0, w * fold * .5)); n = (Vector((0, 0, 1)) + d * .25 + s * sg * .3).normalized(); q = [P[i], P[i + 1], P[i + 1] + e, P[i] + e]; FOL.quad(q, [(a0, vm), (a1, vm), (a1, ve), (a0, ve)], n, ((b0,) * 3, (b1,) * 3, (b1,) * 3, (b0,) * 3))
def palm(x, y, h):
    o = []; p = Vector((x, y, -.5)); a = R.random() * 6.28; lean = R.uniform(.02, .16)
    for i in range(7): q = p + Vector((math.cos(a) * lean * (7 - i) * .3, math.sin(a) * lean * (7 - i) * .3, (h + .5) / 7)); o.append(cyl(p, q, .19 - .012 * i, "bark", r2=.178 - .012 * i, seg=10, bevel=0)); p = q
    for k in range(20): b = k * 2.4 + R.uniform(-.2, .2); t = k / 20; strip(p, (math.cos(b), math.sin(b)), R.uniform(2.9, 3.7), 1.25, 1.5 + t * .5, fuv(0, 1, 2), 6, .5, .55, 1.15 - 1.5 * t)
    for k in range(5): b = k * 1.25; o.append(lathe([(.02, -.13), (.1, -.07), (.115, 0), (.09, .08), (.02, .12)], "coconut", 8)); o[-1].data.transform(Matrix.Translation(p + Vector((math.cos(b) * .2, math.sin(b) * .2, -.18))))
    return o
def banana(x, y, h):
    o = [cyl((x, y, -.5), (x, y, h * .5), .13, "foliage_stem", r2=.08, seg=9, bevel=0)]
    for k in range(9): b = k * 2.4; strip((x, y, h * .48), (math.cos(b), math.sin(b)), h * R.uniform(.55, .72), .95, 1.9, fuv(2, 1, 2), 6, .3, .6, 1.25 - k * .07)
    return o
def tree(x, y, h, r):
    o = [cyl((x, y, -.5), (x, y, h * .55), .2, "bark", r2=.13, seg=10, bevel=0)]; c = Vector((x, y, h * .74))
    for k in range(6): b = k * 1.05; q = c + Vector((math.cos(b) * r * .6, math.sin(b) * r * .6, R.uniform(-.1, .35) * h * .3)); o.append(cyl((x, y, h * R.uniform(.38, .54)), q, .07, "bark", r2=.03, seg=6, bevel=0))
    for k in range(150):
        d = Vector((R.gauss(0, 1), R.gauss(0, 1), R.gauss(0, 1))).normalized(); rr = R.uniform(.55, 1); p = c + Vector((d.x * r * rr, d.y * r * rr, d.z * h * .27 * rr)); s = R.uniform(.6, .95); q = (d + Vector((R.uniform(-.8, .8), R.uniform(-.8, .8), R.uniform(-.8, .8)))).to_track_quat("Z", "Y"); u, v = q @ Vector((s, 0, 0)), q @ Vector((0, s, 0)); n = (d + Vector((0, 0, .45))).normalized(); t = max(.35, min(1.1, .45 + .4 * rr * (1 + d.z) * .8)); f = fuv(2, 0); FOL.quad([p - u - v, p + u - v, p + u + v, p - u + v], f, n, ((t, t, t * .92),) * 4)
    return o
def sheet(x0, x1, y0, y1, z, m="corrugated", pitch=.19, amp=.026, slope=0.):
    """Yero na totoong kulot; dalawang mukha."""
    n = int((x1 - x0) / pitch) * 6; ny = max(1, round((y1 - y0) / 1.6)); o = []
    for side in (0, 1):
        bm = bmesh.new(); g = [[bm.verts.new((x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * j / ny, z - side * .006 + amp * math.sin(i / 6 * 2 * math.pi) + slope * (y1 - y0) * j / ny)) for j in range(ny + 1)] for i in range(n + 1)]
        for i in range(n):
            for j in range(ny): f = (g[i][j], g[i + 1][j], g[i + 1][j + 1], g[i][j + 1]); bm.faces.new(f if side == 0 else f[::-1])
        bm.normal_update(); me = bpy.data.meshes.new("s"); box_uv(bm, 1.2); bm.to_mesh(me); bm.free(); me.materials.append(mat("sheet")); [setattr(p, "use_smooth", True) for p in me.polygons]; q = bpy.data.objects.new("s", me); bpy.context.scene.collection.objects.link(q); o.append(q)
    return o
def ibeam(a, b, h=.16, w=.1, m="steel"):
    """I-beam sa kahabaan ng x o y"""
    ax = 0 if abs(b[0] - a[0]) > abs(b[1] - a[1]) else 1; z = a[2]; o = []
    for (hw, z0, z1) in ((w / 2, 0, .014), (.006, .014, h - .014), (w / 2, h - .014, h)):
        lo, hi = ([a[0], a[1] - hw, z + z0], [b[0], b[1] + hw, z + z1]) if ax == 0 else ([a[0] - hw, a[1], z + z0], [b[0] + hw, b[1], z + z1]); o.append(box(lo, hi, m, 0))
    return o
def bar(a, b, r=.022, m="steel", seg=4): return cyl(a, b, r, m, seg=seg, bevel=0)
def both(f): f(1); f(-1)

FAR = []
def warehouse():
    o = []; Yy = 7.62
    for x in (-10.2, -8.1, -5.0, -1.5, 1.5, 5.0, 8.1, 10.2):   # trusses
        for z, h in ((5.80, .10), (5.28, .08)): o += ibeam((x, -Yy, z), (x, Yy, z), h, .11)
        n = 12
        for k in range(n):
            y0, y1 = -Yy + 2 * Yy * k / n, -Yy + 2 * Yy * (k + 1) / n; ym = (y0 + y1) / 2; o += [bar((x, y0, 5.33), (x, ym, 5.82)), bar((x, ym, 5.82), (x, y1, 5.33))]
    for y in (-6.4, -4.2, -2.1, 0, 2.1, 4.2, 6.4): o.append(box((-11.2, y - .03, 5.9), (11.2, y + .03, 5.985), "steel", 0))
    def side(s):
        P = lambda x0, y0, z0, x1, y1, z1: ((min(x0 * s, x1 * s), min(y0 * s, y1 * s), z0), (max(x0 * s, x1 * s), max(y0 * s, y1 * s), z1)); B = lambda *a, m="concrete", b=.012: o.append(box(*P(*a), m, b, 1))
        # kanlurang mukha (x=-11): pinto y -2..2
        for y0, y1 in ((-8.05, -2.12), (2.12, 8.05)): B(-11.06, y0, 0, -10.99, y1, .34)
        B(-11.08, -2.45, 3.2, -10.98, 2.45, 3.56); B(-11.1, -8.12, 5.62, -10.98, 8.12, 5.98)
        for y in (-7.8, -4.0, 4.0 - .2, 7.8): B(-11.07, y - .24, .3, -10.99, y + .24, 5.7, m="brick", b=0)
        for y in (-2.06, 2.0): B(-11.05, y, 0, -10.55, y + .06, 3.2, m="steel", b=.006)
        B(-11.05, -2.06, 3.15, -10.55, 2.06, 3.2, m="steel", b=.006); B(-11.09, -6.32, 1.05, -10.55, -4.28, 1.15); B(-11.07, -6.4, 2.4, -10.98, -4.2, 2.56)
        # gilid (y=+8 sa Blender para sa s=1): mga pinto at bintana ayon sa bodega.json (z=-8 -> y=+8)
        for x0, x1 in ((-11.06, 1.9), (4.5, 11.06)): B(x0, 7.99, 0, x1, 8.06, .34)
        B(1.7, 7.98, 2.6, 4.7, 8.07, 2.84); B(-11.12, 7.98, 5.62, 11.12, 8.1, 5.98)
        for x in (-9.6, -4.4, -.6, 5.6, 10.3): B(x - .24, 7.99, .3, x + .24, 8.07, 5.7, m="brick", b=0)
        for x in (1.94, 4.4): B(x, 7.55, 0, x + .06, 8.05, 2.6, m="steel", b=.006)
        for x0 in (-8.5, 6.5):
            B(x0 - .1, 7.97, 3.78, x0 + 3.1, 8.1, 3.9); B(x0 - .1, 7.98, 5.1, x0 + 3.1, 8.07, 5.24)
            for k in range(5): xx = x0 + k * .75; B(xx - .018, 7.76, 3.9, xx + .018, 7.8, 5.1, m="steel", b=0)
            for z in (4.3, 4.7): B(x0, 7.765, z - .015, x0 + 3, 7.795, z + .015, m="steel", b=0)
        # kanal, downspout, aircon, kahon ng kuryente
        g = (lambda y: [(y * s, 0)]); o.append(cyl((-11.6 * s, 8.52 * s, 5.98), (11.6 * s, 8.52 * s, 5.98), .075, "steel", seg=10, bevel=0))
        for x in (-10.8, 10.75): o.append(cyl((x * s, 8.16 * s, .15), (x * s, 8.16 * s, 5.95), .048, "steel", seg=10, bevel=0)); o.append(cyl((x * s, 8.16 * s, 5.9), (x * s, 8.5 * s, 6.0), .048, "steel", seg=10, bevel=0))
        ac = PR.lib("exterior_aircon_unit", lambda n: n.endswith("unit" if s > 0 else "rusted"), 2000, name="ac%d" % s)
        for x in (-3.4, 8.9): FAR.append(PR.put(ac, ((x + .43) * s, 8.24 * s, 2.62), math.pi if s > 0 else 0, 1.1))
        FAR.append(PR.put(PR.lib("power_box_01", lambda n: True, 2200), (-11.13 * s, 3.05 * s, 1.1), -math.pi / 2 * s, 1.55)); o.append(cyl((-11.1 * s, 3.05 * s, 1.85), (-11.1 * s, 3.05 * s, 5.6), .022, "steel", seg=8, bevel=0))
        for y in (-2.75, 2.75): FAR.append(PR.put(PR.lib("industrial_wall_lamp", None, 1500), (-11.08 * s, y * s, 2.55), -math.pi / 2 * s, .95))
        for x in (-10.4, 10.4): FAR.append(PR.put(PR.lib("security_camera_01", None, 1800), (x * s, 8.36 * s, 4.7), math.pi if s > 0 else 0, 1.25))
        # loob: tubo sa dingding
        for z, r in ((2.62, .035), (2.74, .022)): o.append(cyl((-10.52 * s, 2.3 * s, z), (-10.52 * s, 7.5 * s, z), r, "steel", seg=8, bevel=0))
        for x in (-9.4, 9.8): o.append(cyl((x * s, -7.56 * s, .1), (x * s, -7.56 * s, 5.3), .045, "rail" if x > 0 else "steel", seg=10, bevel=0))
        f = "x-" if s > 0 else "x+"; decal("bodega", (-11.12 * s, 0, 4.55), f, 4.3, 1.95, lift=.045); B(-11.15, -2.12, 3.68, -11.09, 2.12, 5.42, m="steel", b=.01)
        fy = "y+" if s > 0 else "y-"; decal("graf1", (-7.0 * s, 8.0 * s, 1.55), fy, 3.4, 1.6); decal("posters", (.8 * s, 8.0 * s, 1.5), fy, 1.3, 1.3); decal("ingat", (5.05 * s, 8.0 * s, 1.75), fy, .62, .62); decal("num7", (7.6 * s, 8.0 * s, 2.1), fy, 1.7, 1.7)
        for x in (-10.4, -5.4, -1.2, 5.9, 9.4): decal("drip", (x * s, 8.0 * s, 4.7), fy, 2.2, 1.7, 0, .9)
        for x0 in (-7, 8): decal("leak", (x0 * s, 8.0 * s, 3.1), fy, .9, 1.4)
        for y in (-6.8, -3.2, 3.4, 6.6): decal("drip", (-11 * s, y * s, 4.75), f, 2., 1.7); 
        for x in (-8.6, -3, 7.5): decal("moss", (x * s, 8.062 * s, .3), fy, 3.4, .62)
        for y in (-5.4, 5.2): decal("moss", (-11.062 * s, y * s, .3), f, 3.4, .62)
        gi = "x+" if s > 0 else "x-"; decal("drip", (-10.6 * s, 5 * s, 4.6), gi, 3.6, 1.9); decal("bawal", (-10.6 * s, -3.1 * s, 1.75), gi, .85, .85); decal("graf2", (-3 * s, -7.6 * s, 1.5), fy, 3.4, 1.6)
        FAR.append(PR.put(PR.lib("rollershutter_door", lambda n: n.endswith("graffiti") == (s < 0), name="rs%d" % s), (9.2 * s, 7.46 * s, 0), 0 if s > 0 else math.pi, 1.0))
        for x0, x1 in ((-11.45, -7.6), (-5.6, -1.0)): 
            a, b = sorted((x0 * s, x1 * s)); o.extend(sheet(a, b, -8.55, 8.55, 6.12))
            for xx in ((x1,) if x0 < -11 else (x0, x1)): o.append(box((xx * s - .02, -5, 6.0), (xx * s + .02, 5, 6.24), "steel", 0))
        for x0, x1 in ((-7.6, -5.6),): a, b = sorted((x0 * s, x1 * s)); o.extend(sheet(a, b, -8.55, -5, 6.12)); o.extend(sheet(a, b, 5, 8.55, 6.12))
        a, b = sorted((0, -1. * s)); [o.extend(sheet(a, b, y0, y1, 6.12)) for y0, y1 in ((-8.55, -5), (5, 8.55))]
        o.append(box((min(-11.47 * s, -11.42 * s), -8.55, 5.98), (max(-11.47 * s, -11.42 * s), 8.55, 6.17), "steel", 0))
    both(side); return o

def perimeter():
    o = []; X, Yp, H = 32., 24., 5.
    for s in (1, -1):
        o.append(box((-X - .1, min(Yp * s - .07 * s, (Yp + 1.05) * s), H), (X + .1, max(Yp * s - .07 * s, (Yp + 1.05) * s), H + .14), "concrete", .015, 1)); o.append(box((min((X - .07) * s, (X + 1.05) * s), -Yp + .07, H), (max((X - .07) * s, (X + 1.05) * s), Yp - .07, H + .14), "concrete", .015, 1))
        for k in range(17): x = -X + 4 * k; o.append(box((x - .2, min(Yp * s, (Yp - .08) * s), 0), (x + .2, max(Yp * s, (Yp - .08) * s), H), "concrete", .012, 1))
        for k in range(13): y = -Yp + 4 * k; o.append(box((min(X * s, (X - .08) * s), y - .2, 0), (max(X * s, (X - .08) * s), y + .2, H), "concrete", .012, 1))
        # tarangkahan sa likod ng spawn
        o.append(box((min((X - .06) * s, X * s), -3.1, 0), (max((X - .06) * s, X * s), 3.1, 4.1), "sheet", 0)); [o.append(box((min((X - .13) * s, X * s), y - .07, 0), (max((X - .13) * s, X * s), y + .07, 4.2), "steel", .01, 1)) for y in (-3.1, 0, 3.1)]; [o.append(box((min((X - .11) * s, X * s), -3.1, z), (max((X - .11) * s, X * s), 3.1, z + .1), "steel", .01, 1)) for z in (.1, 2., 4.05)]
        gf = "x-" if s > 0 else "x+"; decal("bawal", ((X - .062) * s, 1.5, 2.9), gf, 1.1, 1.1); decal("hatch", ((X - .062) * s, -1.55, .9), gf, 2.6, 1.5)
        f = "y-" if s > 0 else "y+"
        for i, (n, x, z, w, h) in enumerate((("graf2", -10, 1.9, 5.2, 2.5), ("graf1", 6, 1.8, 4.6, 2.2), ("posters", 14.1, 1.6, 1.5, 1.5), ("num7", -22, 2.4, 2.4, 2.4), ("bodega", 22, 2.7, 3.6, 1.7), ("posters", -17.8, 1.6, 1.5, 1.5))): decal(n, (x * s, Yp * s, z), f, w, h)
        for k in range(16): decal("drip", (-30 + k * 4 + R.uniform(-.6, .6), Yp * s, 4.2), f, 3., R.uniform(1.4, 2.4), 0, R.uniform(.8, 1)); decal("moss", (-30 + k * 4, Yp * s, .5), f, 3.6, R.uniform(.7, 1.3))
        for k in range(12): 
            y = -22 + k * 4
            if abs(y) > 3.5: decal("drip", (X * s, y + R.uniform(-.6, .6), 4.2), gf, 3., R.uniform(1.4, 2.4)); decal("moss", (X * s, y, .5), gf, 3.6, R.uniform(.7, 1.3))
        for k in range(11): x = R.uniform(-30, 30); vine((x, (Yp + .02) * s, H + .16), (0, -s, 0), R.uniform(2.2, 3.4), R.uniform(1.8, 3.2))
        for k in range(6): y = R.choice((-1, 1)) * R.uniform(6, 22); vine(((X + .02) * s, y, H + .16), (-s, 0, 0), R.uniform(2.2, 3.4), R.uniform(1.8, 3.2))
    return o
def wire_fence():
    """Barbed wire sa ibabaw ng pader."""
    o = []; bm = bmesh.new(); r, w = .24, .009
    def coil(a, b):
        a, b = Vector(a), Vector(b); L = (b - a).length; d = (b - a) / L; s = d.cross(Vector((0, 0, 1))); n = int(L / .30 * 12); prev = None
        for i in range(n + 1):
            t = i / 12 * 2 * math.pi; c = a + d * L * i / n; e = s * math.cos(t) + Vector((0, 0, 1)) * math.sin(t); p = c + e * r; ring = [bm.verts.new(p + e * w * x + d * w * y) for x, y in ((1, 0), (-.5, .87), (-.5, -.87))]
            if prev: [bm.faces.new((prev[k], prev[(k + 1) % 3], ring[(k + 1) % 3], ring[k])) for k in range(3)]
            prev = ring
    for s in (1, -1): coil((-32.4, 24.5 * s, 5.42), (32.4, 24.5 * s, 5.42)); coil((32.5 * s, -24.2, 5.42), (32.5 * s, 24.2, 5.42))
    o.append(obj_from_bm(bm, "coil", "steel", 180))
    for s in (1, -1):
        for k in range(17): x = -32 + 4 * k; o.append(bar((x, 24.5 * s, 5.1), (x, 24.5 * s, 5.75), .02))
        for k in range(13): y = -24 + 4 * k; o.append(bar((32.5 * s, y, 5.1), (32.5 * s, y, 5.75), .02))
    return o
def ground(blocked):
    """blocked(x, y, r) -> bool sa Blender axes"""
    for s in (1, -1):
        for x in range(-30, 31, 4):
            if not blocked(x, 9.6 * s, .1): decal("yline", (x, 22.9 * s, 0), "z+", 4., 1.1)
        for y in (-13, 13): decal("arrow", (-23 * s, y, 0), "z+", 1.5, 2.6, -math.pi / 2 * s)
        decal("hatch", (-12.6 * s, 0, 0), "z+", 2.6, 3.9); decal("hatch", (3.2 * s, 9.2 * s, 0), "z+", 2.4, 2.); decal("num7", (-27 * s, 0, 0), "z+", 3.2, 3.2, -math.pi / 2 * s)
        for x, y in ((-18, 20.4), (7, 11.6), (27, 3.5)): FAR.append(PR.put(PR.lib("water_manhole_cover", None, 1400), (x * s, y * s, -.052), 1.1 * x, 1.15))
        for x, y, r in ((-24, 7, .2), (-6, 17.6, .05), (17, 14.2, -.1), (25, 20, 1.4), (-15.5, 11, 1.5)): decal("tire", (x * s, y * s, 0), "z+", 6.5, 2.2, r + R.uniform(-.1, .1))
        for x, y, z in ((-22.5, 9.6, 1.9), (-9.6, 16.8, 1.6), (1.4, 21.3, 2.1), (8.6, 17.2, 1.5), (18.2, 20.6, 2.2), (-28, 18.4, 1.8), (20.2, 5.4, 1.6), (-14.6, 3.6, 1.35)): puddle(x * s, y * s, z, R.random() * 6)
    for n, c, sz in (("oil", 34, (.9, 2.4)), ("crack", 46, (1.4, 3.2)), ("litter", 74, (.9, 1.9))):
        for _ in range(c): x, y, w = R.uniform(-31, 31), R.uniform(-23, 23), R.uniform(*sz); decal(n, (x, y, 0), "z+", w, w, R.random() * 6.3, R.uniform(.8, 1.1))
    o = []; bm = bmesh.new(); k = 0
    edges = [(R.uniform(-31.6, 31.6), s * R.uniform(23.35, 23.85), 0) for s in (1, -1) for _ in range(150)] + [(s * R.uniform(31.3, 31.8), R.uniform(-23.6, 23.6), 0) for s in (1, -1) for _ in range(110)] + [(R.uniform(-11, 11), s * R.uniform(8.12, 8.45), 1) for s in (1, -1) for _ in range(70)] + [(s * R.uniform(11.12, 11.4), R.uniform(-8, 8), 1) for s in (1, -1) for _ in range(46)]
    for x, y, b in edges:
        if blocked(x, y, .04) or (b and ((abs(x) > 11 and abs(y) < 2.2) or (abs(y) > 8 and 1.8 < x * (1 if y > 0 else -1) < 4.7))) or (abs(x) > 31 and abs(y) < 3.3): continue
        if mn.noise(Vector((x * .35, y * .35, 3))) > -.12: grass(x, y, R.uniform(.22, .62) * (.7 if b else 1), R.random() < .55)
    for _ in range(420):
        x, y = R.uniform(-31.5, 31.5), R.uniform(-23.7, 23.7)
        if abs(x) < 11 and abs(y) < 8 or blocked(x, y, .02): continue
        if blocked(x, y, .22): grass(x, y, R.uniform(.12, .32), 1)
        else: s = R.uniform(.012, .035); bmesh.ops.create_icosphere(bm, subdivisions=1, radius=s, matrix=Matrix.Translation((x, y, s * .3)) @ Matrix.Diagonal((1, R.uniform(.6, 1), R.uniform(.4, .8), 1)))
    o.append(obj_from_bm(bm, "bato", "concrete", 30)); return o
def container_decals(p, rot, flip, color, size):
    L, H, W = size; x, y, z = p; long = "y" if rot % 2 == 0 else "x"
    for s in (1, -1):
        c = (x, y + s * (W / 2 - .006), z + H * .60) if long == "y" else (x + s * (W / 2 - .006), y, z + H * .60); decal("line", c, long + ("+" if s > 0 else "-"), 3.3, 1.5, lift=.008)
        off = 2.1 * (1 if long == "y" else 1); d = (c[0] + off, c[1], z + H * .66) if long == "y" else (c[0], c[1] + off, z + H * .66); decal("cont_id", d, long + ("+" if s > 0 else "-"), 1.05, 1.05, lift=.008); e = (c[0] - 2.2, c[1], z + H * .3) if long == "y" else (c[0], c[1] - 2.2, z + H * .3); decal("leak", e, long + ("+" if s > 0 else "-"), .9, 1.3, lift=.009)
KIT = dict(brick=("modular_factory_facade", "p_factory_brick", ("centered_large_01", "centered_medium_01", "centered_double_01"), "cornice02_standard_standard_01"), plaster=("modular_urban_apartments_facade", "p_urban_apartments_plaster", ("centered_double_03", "centered_large_03", "centered_small_03"), "cornice_standard_standard_01"))
def module(kit, w):
    n = "wall_window_" + w; k = "window_" + w; return PR.lib(kit, lambda q: q == n, center=False, planar=True, name=n), PR.lib(kit, lambda q: q == k, 360, center=False, name=k)
def building(x0, y0, x1, y1, h, m, inner):
    """Gusali sa labas; inner = mukha na nakaharap sa mapa, gawa sa mga modular na scan"""
    kit, wall, wins, corn = KIT[m]; TILE.setdefault(wall, 3); ax = inner[0]; s = 1 if inner[1] == "+" else -1; fl = int(h // 3.1); d = .16
    X0, Y0, X1, Y1 = x0, y0, x1, y1
    if ax == "y": Y1, Y0 = (y1 - d, y0) if s > 0 else (y1, y0 + d)
    else: X1, X0 = (x1 - d, x0) if s > 0 else (x1, x0 + d)
    o = [grid_box((X0, Y0, -.5), (X1, Y1, h), wall, 2.5), box((x0 - .15, y0 - .15, h), (x1 + .15, y1 + .15, h + .35), "concrete", .02, 1), box((x0 + .2, y0 + .2, h + .2), (x1 - .2, y1 - .2, h + .36), "floor", 0)]
    a0, a1 = (x0, x1) if ax == "y" else (y0, y1); f = (y1 if s > 0 else y0) if ax == "y" else (x1 if s > 0 else x0); n = max(1, round((a1 - a0) / 3)); w = (a1 - a0) / n; rot = {"y-": 0, "y+": math.pi, "x-": -math.pi / 2, "x+": math.pi / 2}[inner]; zs = h / fl
    Q = lambda a, z: (a, f, z) if ax == "y" else (f, a, z); w0 = R.choice(wins)
    for i in range(n):
        for k in range(fl):
            wl, wn = module(kit, w0 if R.random() < .8 else R.choice(wins)); a = a0 + (i + .5) * w; rt = Matrix.Rotation(rot, 3, "Z") @ Vector((1.5 * w / 3, 0, 0)); p = Vector(Q(a, k * zs)) + rt
            for q in (wl, wn): o.append(PR.put(q, p, rot, (w / 3, 1, zs / 3)))
            c = PR.lib(kit, lambda q: q == corn, center=False, name=corn); o.append(PR.put(c, Vector(Q(a, (k + 1) * zs - .2)) + rt, rot, (w / 3, 1, 1)))
            if R.random() < .16: ap = Vector(Q(a + w * .36, k * zs + .5)) - Matrix.Rotation(rot, 3, "Z") @ Vector((0, .2, 0)) * 1; ap = Vector(Q(a + w * .36, k * zs + .5)) + Matrix.Rotation(rot, 3, "Z") @ Vector((0, -.22, 0)); o.append(PR.put(PR.lib("exterior_aircon_unit", lambda n: n.endswith("rusted"), 420, name="acfar"), ap, rot, 1.1))
    for _ in range(3):   # tangke ng tubig, tubo, antenna sa bubong
        x, y = R.uniform(x0 + 1.5, x1 - 1.5), R.uniform(y0 + 1.5, y1 - 1.5); t = R.random()
        if t < .5: o += [cyl((x, y, h + .9), (x, y, h + 2.7), .75, "steel", seg=18, bevel=.03), cyl((x, y, h + 2.7), (x, y, h + 2.95), .75, "steel", r2=.2, seg=18, bevel=0)] + [bar((x + a, y + b, h), (x + a, y + b, h + .95), .04) for a in (-.5, .5) for b in (-.5, .5)]
        elif t < .8: o += [bar((x, y, h), (x, y, h + 3.6), .025)] + [bar((x - .5, y, h + 2.2 + q * .28), (x + .5, y, h + 2.2 + q * .28), .012) for q in range(5)]
        else: o.append(box((x - 1.2, y - 1, h), (x + 1.2, y + 1, h + 2.2), wall, .02, 1))
    return o
def clutter():
    """Maliliit na gamit na nakadikit sa pader o nasa ibabaw ng kahon; walang collision kaya hindi inilalagay sa daanan."""
    o = []; L = lambda m, t=1800, pick=None, name=None: PR.lib(m, pick, t, name=name); r = lambda a=.2: R.uniform(-a, a)
    for s in (1, -1):
        f = 0 if s > 0 else math.pi; p = lambda m, x, y, z=0., rot=0., sc=1., tilt=None: o.append(PR.put(m, (x * s, y * s, z), rot + f, sc, tilt))
        bag, box_, cem, jer, tyr, amm, gas, pla = L("trashbag"), L("cardboard_box_01", 1400), L("cement_bag"), L("metal_jerrycan_green", 2200), L("old_tyre", 1400), L("ammo_box", 1500), L("propane_tank", 2000), L("plastic_crate_02", 1500); can = lambda q: L("metal_trash_can", 2600, lambda n: ("rust" in n) == q, "can%d" % q)
        for x, y, z in ((-27.6, 23.45, 0), (-27.05, 23.6, 0), (-27.3, 23.1, 0), (-.5, 8.42, 0), (24.6, 23.5, 0), (12.9, 23.55, 0)): p(bag, x, y, z, R.random() * 6, R.uniform(.9, 1.2))
        for x, y, q in ((-26.1, 23.55, 1), (5.4, 8.45, 0), (23.6, 23.55, 1)): p(can(q), x, y, 0, math.pi + r())
        for k in range(8): p(cem, -16.4 + (k % 2) * .52, 23.45 + r(.03), .16 * (k // 2), r(.12))
        for k in range(4): p(tyr, -5.4 + r(.04), 23.5 + r(.04), .085 + k * .165, R.random() * 6, 1.05, (math.pi / 2, "X"))
        p(tyr, -4.75, 23.72, 0, .1, 1.05, (.2, "X")); p(tyr, 6.5, 8.28, 0, .15, 1.05, (.2, "X"))
        for x in (10.4, 10.8, 11.15): p(gas, x, 23.6 + r(.05), 0, R.random() * 6)
        p(L("utility_box_02", 2600), -12.9, 23.68, 0, 0, 1.35); p(L("utility_box_02", 2600), 9.6, 8.32, 0, math.pi, 1.2)
        p(L("portable_generator", 4000), -7.95, 8.5, 0, math.pi); p(jer, -9.55, 8.25, 0, .1); p(jer, -9.12, 8.27, 0, -.15); p(jer, 8.8, .75, 1.2, .6)
        for x, y, z, q in ((25.5, 23.5, 0, .1), (25.45, 23.5, .34, .5), (26.0, 23.5, 0, -.2), (26.75, 13.25, 1.2, .4), (26.95, 12.95, 1.2, 1.1), (2.3, 2.7, 1.2, .3)): p(box_, x, y, z, q, 1.05)
        # loob ng bodega
        wm = L("wooden_military_crate", 2800); om = lambda q: L("old_military_crate", 2400, lambda n: n.endswith(q), "om" + q)
        p(wm, -2.4, 7.3, 0, .02); p(wm, -.9, 7.28, 0, -.05); p(om("a"), -2.3, 7.28, .46, .08); p(amm, -1.1, 7.25, .46, 1.3); p(amm, -.85, 7.3, .46, 1.7); p(amm, .5, 10.15, 1.2, .5); p(amm, .72, 10.3, 1.2, .9); p(om("b"), 8.65, 15.3, 1.8, .4)
        p(L("hand_truck", 2200), 6.0, 7.12, 0, math.pi, 1, (-.2, "X")); [p(pla, 7.2 + r(.02), 7.3, .25 * k, r(.08)) for k in range(4)]; [p(pla, 7.78, 7.3 + r(.02), .25 * k, r(.08)) for k in range(2)]
        p(L("Barrel_02", 1800), .7, 7.2, 0, .5); p(L("Barrel_02", 1800), 1.25, 7.3, 0, 2.5); [p(box_, x, 7.25, z, q, 1.05) for x, z, q in ((4.9, 0, .1), (4.95, .35, .4), (5.42, 0, -.15))]
        p(gas, 10.35, -6.9, 0, 1); p(gas, 10.35, -6.5, 0, 2)
    return o
def gable(x0, y0, x1, y1, h, m="concrete"):
    m = "p_factory_brick" if m == "brick" else m; TILE.setdefault(m, 3)
    o = [grid_box((x0, y0, -.5), (x1, y1, h), m, 2.5)]; ym = (y0 + y1) / 2; hh = (y1 - y0) * .22
    for s in (1, -1):
        q = sheet(x0 - .5, x1 + .5, 0, (y1 - y0) / 2 + .6, 0, pitch=.6, amp=.06, slope=-.44); [w.data.transform(Matrix.Translation((0, ym, h + hh)) @ (Matrix.Identity(4) if s > 0 else Matrix.Translation((x0 + x1, 0, 0)) @ Matrix.Rotation(math.pi, 4, "Z"))) for w in q]; o += q
    for x in (x0, x1): bm = bmesh.new(); v = [bm.verts.new(p) for p in ((x, y0, h), (x, y1, h), (x, ym, h + hh))]; bm.faces.new(v); f = obj_from_bm(bm, "tri", m); o.append(f); g = f.data.copy(); g.flip_normals(); w = bpy.data.objects.new("tri2", g); bpy.context.scene.collection.objects.link(w); o.append(w)
    return o
def outside():
    o = [];
    o += building(-34, 34, -17, 46, 9.4, "brick", "y-") + building(-9, 38, 7, 50, 15.6, "plaster", "y-") + gable(14, 32, 34, 44, 6.5) + building(38, 33, 52, 46, 12.5, "plaster", "y-") + building(-54, 30, -40, 42, 12.5, "plaster", "x+")
    o += building(18, -46, 35, -33, 9.4, "brick", "y+") + building(-7, -52, 9, -37, 18.8, "plaster", "y+") + gable(-36, -44, -14, -32, 6.5) + building(-56, -46, -40, -31, 12.5, "brick", "x+")
    o += building(42, -26, 56, -10, 12.5, "plaster", "x-") + gable(41, -4, 56, 10, 7, "brick") + building(42, 14, 54, 27, 9.4, "brick", "x-") + building(-56, 6, -42, 22, 9.4, "plaster", "x+") + gable(-58, -10, -41, 2, 7) + building(-54, -28, -42, -14, 15.6, "brick", "x+") + building(38, -48, 54, -32, 15.6, "plaster", "y+")
    for x, y, h in ((-28, 27.5, 8.4), (-12.5, 28.5, 9.6), (9.5, 27.8, 7.8), (12, 29.6, 9.4), (36.5, 9, 8.6), (36.2, -17, 9.4), (-36.6, -2, 9.2), (-37, 15, 7.9), (-20, -27.6, 9.), (2.5, -28.4, 8.2), (27, -28, 9.6), (-3.5, 30, 8.8), (37.6, 22, 8)): o += palm(x, y, h)
    for x, y, h, r in ((-22, 29.5, 8.5, 2.9), (3.4, 30.4, 9.2, 3.1), (24, 28.6, 7.8, 2.7), (-9, -30, 8.8, 3), (13.5, -29.4, 9.6, 3.3), (-30, -28.8, 7.6, 2.6), (37.4, 2, 8.2, 2.8), (-37.6, 8.4, 8.8, 2.9), (-37.5, -14, 8, 2.7), (37.6, -7.6, 7.4, 2.4)): o += tree(x, y, h, r)
    for x, y, h in ((-25.4, 26.6, 5.2), (-24.2, 27.3, 4.6), (16.8, 26.7, 5.4), (18, 27.2, 4.8), (-14.6, -26.8, 5.4), (20, -26.7, 5.2), (21.4, -27.3, 4.6), (34.8, 13.6, 5.2), (-34.8, 19.6, 5.2), (-34.7, -8, 5.)): o += banana(x, y, h)
    # poste at kable
    for s in (1, -1):
        px = [-46 + 15.3 * k for k in range(7)]
        for i, x in enumerate(px):
            o += [cyl((x, 30.9 * s, -.5), (x, 30.9 * s, 10.2), .19, "concrete", r2=.12, seg=12, bevel=0), box((x - .06, 30.9 * s - 1.1, 9.4), (x + .06, 30.9 * s + 1.1, 9.52), "steel", 0), box((x - .05, 30.9 * s - .7, 8.5), (x + .05, 30.9 * s + .7, 8.6), "steel", 0)]
            if i % 3 == 1: o.append(cyl((x + .5, 30.9 * s, 7.4), (x + .5, 30.9 * s, 8.5), .32, "steel", seg=16, bevel=.03))
            if i: 
                for yy, z in ((-1, 9.56), (-.35, 9.56), (.4, 9.56), (1, 9.56), (-.6, 8.62), (.1, 8.5), (.12, 8.3), (.6, 8.62), (.05, 8.05)):
                    sag = R.uniform(.35, .9); q = [Vector((px[i - 1] + (x - px[i - 1]) * t / 7, (30.9 * s) + yy, z - sag * 4 * (t / 7) * (1 - t / 7))) for t in range(8)]; o += [cyl(a, b, .013, "dark", seg=4, bevel=0) for a, b in zip(q, q[1:])]
    o.append(grid_box((-260, -260, -.7), (260, 260, -.5), "dirt", 40)); bm = bmesh.new(); n = 160; ring = []
    for i in range(n):
        a = i / n * 2 * math.pi; e = 6 + 26 * max(0, mn.fractal(Vector((math.cos(a) * 1.7, math.sin(a) * 1.7, 2)), 1, 2, 6) + .42) + 40 * math.exp(-((a - 2.2) / .42) ** 2); ring.append([bm.verts.new((math.cos(a) * r, math.sin(a) * r, z)) for r, z in ((215, -2), (228, e * .35), (240, e * .72), (252, e))])
    for i in range(n):
        for k in range(3): bm.faces.new((ring[i][k], ring[i][k + 1], ring[(i + 1) % n][k + 1], ring[(i + 1) % n][k]))
    g = obj_from_bm(bm, "bundok", "mountain", 180); 
    for p in g.data.polygons:
        if p.normal.dot(p.center) > 0: g.data.flip_normals(); break
    o.append(g); return o
