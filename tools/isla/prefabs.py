"""Mga gusali at gamit ng isla. Takbo: KMP_SRC=... python3 tools/isla/prefabs.py [pangalan ..] -> assets/models/i_*.glb, assets/maps/lm_*.png, /tmp/isla/prefabs.json"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *
P = {}
def prefab(res=512, spp=48):
    def f(fn): P[fn.__name__] = (fn, res, spp); return fn
    return f
CR, WD_, DK_ = (.93, .90, .82), (.55, .40, .28), (.55, .57, .55)
def slab(k, x0, x1, z0, z1, y=.18, m="tiles", over=.12):
    k.solid(x0 - over, -.7, z0 - over, x1 + over, y - .05, z1 + over, "concrete", (.75, .75, .73), low=True); k.cube(x0, y - .05, z0, x1, y, z1, m, skip="D"); k.hit(x0, y - .1, z0, x1, y, z1, "c")
@prefab()
def bahay1(k):
    """Isang palapag na bahay: sala, kusina, dalawang kwarto, beranda"""
    X0, X1, Z0, Z1, H, y = -4.4, 4.4, -3.8, 2.6, 3.0, .18; slab(k, X0, X1, Z0, Z1); dr = lambda a, b=.95: (a, a + b, y, y + 2.1); wn = lambda a, b=1.5, v=1.0, h=1.15: (a, a + b, y + v, y + v + h)
    k.wall("x", X0, X1, Z1, y, H, holes=[dr(-.6), wn(-3.6), wn(1.6)], out=1); k.wall("x", X0, X1, Z0, y, H, holes=[dr(2.6, .9), wn(-3.4, 1.4), wn(.2, 1.0, 1.4, .8)], out=-1); k.wall("z", Z0, Z1, X0, y, H, holes=[wn(-2.9, 1.3), wn(.4, 1.4)], out=-1); k.wall("z", Z0, Z1, X1, y, H, holes=[wn(-2.8, 1.3), wn(.2, 1.4)], out=1)
    k.wall("x", X0, X1, -.7, y, H, .10, [dr(-3.2, .9), dr(1.4, .9)], 0); k.wall("z", Z0, -.7, .1, y, H, .10, [dr(-2.2, .85)], 0)
    for ax, at, a, b, o in (("x", Z1, -3.6, 1.5, 1), ("x", Z1, 1.6, 1.5, 1), ("x", Z0, -3.4, 1.4, -1), ("z", X0, -2.9, 1.3, -1), ("z", X0, .4, 1.4, -1), ("z", X1, -2.8, 1.3, 1), ("z", X1, .2, 1.4, 1)): k.window(ax, at, a, a + b, y + 1., y + 2.15, k.r.choice(["jal", "jal", "grill", "open"]), o)
    k.window("x", Z0, .2, 1.2, y + 1.4, y + 2.2, "open", -1); k.door("x", Z1, -.6, .35, y, out=1); k.door("x", Z0, 2.6, 3.5, y, out=-1, c=(.75, .78, .72)); k.door("x", -.7, -3.2, -2.3, y, out=1, hinge=1); k.cube(X0, H - .03, Z0, X1, H, Z1, "wallin", (.9, .9, .88), skip="U"); k.hit(X0, H - .03, Z0, X1, H + .05, Z1, "w")
    k.gable(X0, X1, Z0, Z1 + 1.7, H, 1.75, wallm="paint", beams=False)
    # beranda
    k.solid(X0 - .1, -.7, Z1, X1 + .1, .10, Z1 + 1.8, "concrete", (.8, .8, .78), low=True)
    for x in (X0 + .15, -1.3, 1.1, X1 - .15): k.solid(x - .09, .10, Z1 + 1.5, x + .09, H + .05, Z1 + 1.68, "paint", low=True)
    for a, b in ((X0 + .15, -1.3), (1.1, X1 - .15)): k.solid(a, .1, Z1 + 1.52, b, .85, Z1 + 1.66, "paint", (.92, .92, .9), low=True); k.cube(a - .02, .85, Z1 + 1.48, b + .02, .91, Z1 + 1.70, "concrete")
    k.prop("Sofa_01", -3.2, y, 1.55, 0, .95, 1400, solid="w"); k.prop("small_wooden_table_01" if False else "WoodenTable_02", 2.7, y, 1.2, 0, tris=900, size=(1.15, .76, .72), solid="w"); [k.prop("plastic_monobloc_chair_01", x, y, z, r, 1., 900) for x, z, r in ((1.7, 1.2, 1.4), (3.7, 1.3, -1.5))]; k.prop("old_bed_frame", -3.0, y, -2.9, 1.57, .95, 1800, solid="w"); k.prop("drawer_cabinet", -.5, y, -3.3, 0, .9, 900, solid="w"); k.solid(1.4, y, -3.72, 2.5, .95, -3.15, "tiles", (.9, .9, .88)); k.solid(3.9, y, -3.7, 4.3, .95, -1.6, "tiles", (.9, .9, .88))
    k.lamp(0, H - .25, 1.); k.lamp(-2.3, H - .25, -2.3, .7); k.lamp(2.3, H - .25, -2.3, .7); k.loot((-1.6, y, 1.2), (1.0, y, .2), (-1.4, y, -2.2), (3.0, y, -2.4), (.8, y, -1.4), (3.4, .1, 3.6))
@prefab(1024)
def bahay2(k):
    """Dalawang palapag na may hagdan at balkonahe"""
    X0, X1, Z0, Z1, y, H, H2 = -4.2, 4.2, -4., 4., .18, 3.05, 6.0; slab(k, X0, X1, Z0, Z1); dr = lambda a, f=y, b=.95: (a, a + b, f, f + 2.1); wn = lambda a, f=y, b=1.4: (a, a + b, f + 1., f + 2.15); y2 = H + .18; lo = dict(mo="paint", co=(1, 1, 1)); up = dict(mo="paint", co=(.93, .92, .88))
    k.wall("x", X0, X1, Z1, y, y2, holes=[dr(-.5), wn(-3.4), wn(1.7)], out=1, **lo); k.wall("x", X0, X1, Z0, y, y2, holes=[dr(-3.7), wn(-.6), wn(2.1)], out=-1, **lo); k.wall("z", Z0, Z1, X0, y, y2, holes=[wn(1.4)], out=-1, **lo); k.wall("z", Z0, Z1, X1, y, y2, holes=[wn(-3.2), wn(1.6)], out=1, **lo)
    k.wall("x", X0, X1, Z1, y2, H2, holes=[dr(-.5, y2), wn(-3.4, y2), wn(1.7, y2)], out=1, **up); k.wall("x", X0, X1, Z0, y2, H2, holes=[wn(-2.4, y2), wn(1.6, y2)], out=-1, **up); k.wall("z", Z0, Z1, X0, y2, H2, holes=[wn(-1.0, y2), wn(1.8, y2)], out=-1, **up); k.wall("z", Z0, Z1, X1, y2, H2, holes=[wn(-3.0, y2), wn(1.2, y2)], out=1, **up)
    # hagdan sa kaliwang pader, butas sa sahig
    n, rs, rn = 15, (y2 - y) / 15, .27; k.stairs(X0 + .62, 2.9 - .0, 0, -1, 1.0, n, rs, rn, y, "planks"); hx, hz0, hz1 = X0 + 1.18, 2.9 - n * rn, 2.05
    for a in ((X0, Z0, X1, hz0), (hx, hz0, X1, hz1), (X0, hz1, X1, Z1)): k.solid(a[0], H, a[1], a[2], y2, a[3], "planks", low=False, mats={"D": ("wallin", (.9, .9, .88))})
    k.rail_((hx, hz0 + .95), (hx, hz1), y2); k.rail_((X0 + .1, hz1), (hx, hz1), y2)
    k.wall("x", hx, X1, .1, y, H, .10, [dr(-.8, y, 1.1)], 0); k.wall("x", hx, X1, -.3, y2, H2, .10, [dr(-2.2, y2, .9), dr(1.6, y2, .9)], 0); k.wall("z", Z0, -.3, .6, y2, H2, .10, [], 0)
    for ax, at, o, L in (("x", Z1, 1, [(-3.4, y), (1.7, y), (-3.4, y2), (1.7, y2)]), ("x", Z0, -1, [(-.6, y), (2.1, y), (-2.4, y2), (1.6, y2)]), ("z", X0, -1, [(1.4, y), (-1., y2), (1.8, y2)]), ("z", X1, 1, [(-3.2, y), (1.6, y), (-3., y2), (1.2, y2)])):
        for a, f in L: k.window(ax, at, a, a + 1.4, f + 1., f + 2.15, k.r.choice(["jal", "jal", "grill", "open", "open"]), o)
    k.door("x", Z1, -.5, .45, y, out=1); k.door("x", Z0, -3.7, -2.75, y, out=-1, c=(.7, .74, .68), hinge=1); k.door("x", Z1, -.5, .45, y2, out=1, c=(.8, .8, .75)); k.cube(X0 - .1, H - .02, Z0 - .1, X1 + .1, y2 - .02, Z1 + .1, "concrete", (.85, .85, .83), low=True, skip="UD")
    k.solid(X0 - .05, H, Z1, X1 + .05, y2 - .03, Z1 + 1.5, "concrete", (.85, .85, .83), low=True); k.rail_((X0, Z1 + 1.42), (X1, Z1 + 1.42), y2 - .03, 1., "dark", (1, 1, 1), .12); k.rail_((X0, Z1), (X0, Z1 + 1.42), y2 - .03, 1., "dark", (1, 1, 1), .12); k.rail_((X1, Z1), (X1, Z1 + 1.42), y2 - .03, 1., "dark", (1, 1, 1), .12)
    for x in (X0 + .1, X1 - .1): k.solid(x - .12, -.3, Z1 + 1.2, x + .12, H, Z1 + 1.44, "paint", low=True)
    k.cube(X0, H2 - .03, Z0, X1, H2, Z1, "wallin", (.9, .9, .88), skip="U"); k.hit(X0, H2 - .03, Z0, X1, H2 + .04, Z1, "w"); k.gable(X0, X1, Z0, Z1, H2, 1.9, .7, wallm="paint", wc=(.93, .92, .88), beams=False)
    k.prop("Sofa_01", 2.6, y, 3.2, 3.14, .95, 1400, solid="w"); k.prop("WoodenTable_02", 1.0, y, -2.0, 0, tris=900, size=(1.15, .76, .72), solid="w"); [k.prop("plastic_monobloc_chair_01", x, y, z, r, 1., 900) for x, z, r in ((.0, -1.9, 1.4), (2.0, -2.1, -1.5))]; k.solid(3.5, y, -3.9, 4.1, .95, -1.2, "tiles", (.9, .9, .88)); k.prop("old_bed_frame", -1.0, y2, -3.0, 1.57, .95, 1800, solid="w"); k.prop("old_bed_frame", 3.1, y2, -3.0, 1.57, .95, 1800, solid="w"); k.prop("drawer_cabinet", 3.6, y2, 3.5, 3.14, .9, 900, solid="w")
    for x, yy, z in ((1, H - .22, 2), (1.5, H - .22, -2), (1, H2 - .22, 2), (-1, H2 - .22, -2.2), (2.6, H2 - .22, -2.2)): k.lamp(x, yy, z, .8)
    k.loot((1., y, 2.), (-1.8, y, -2.8), (2.4, y, -.6), (0, y2, 2.2), (2.4, y2, 1.4), (-1., y2, -1.2), (2., y2, -1.2), (3., y2 - .03, 4.8))
@prefab()
def kubo(k):
    """Bahay kubo na nakaangat sa lupa"""
    X0, X1, Z0, Z1, y, H = -2.6, 2.6, -2.2, 2.2, .85, 3.35; bw = (1, 1, 1); 
    for x in (X0, 0, X1):
        for z in (Z0, Z1): k.cyl((x, -.5, z), (x, y - .05 if x == 0 and z == Z1 else H, z), .085, "bark", (1.1, 1., .85), 8, low=True); k.hit(x - .08, -.5, z - .08, x + .08, y, z + .08, "w")
    k.solid(X0 - .15, y - .14, Z0 - .15, X1 + .15, y, Z1 + .15, "planks", (1.1, 1.05, .9), low=True); wn = lambda a, b=1.3: (a, a + b, y + .8, y + 1.7); W = dict(t=.07, mo="bamboo", mi="bamboo", ci=(.85, .85, .85), k="w")
    k.wall("x", X0, X1, Z1, y, H, holes=[(-.5, .5, y, y + 2.05), wn(.95, 1.1), wn(-2.1, 1.1)], out=1, **W); k.wall("x", X0, X1, Z0, y, H, holes=[wn(-.65)], out=-1, **W); k.wall("z", Z0, Z1, X0, y, H, holes=[wn(-.65)], out=-1, **W); k.wall("z", Z0, Z1, X1, y, H, holes=[wn(-.65)], out=1, **W)
    for at, o, a, b, ax in ((Z1, 1, .95, 1.1, "x"), (Z1, 1, -2.1, 1.1, "x"), (Z0, -1, -.65, 1.3, "x"), (X0, -1, -.65, 1.3, "z"), (X1, 1, -.65, 1.3, "z")):   # nakatukod na bintana
        q = lambda u, v, h: (u, v, at + h) if ax == "x" else (at + h, v, u); p = [q(a, y + 1.72, .05 * o), q(a + b, y + 1.72, .05 * o), q(a + b, y + 1.25, .62 * o), q(a, y + 1.25, .62 * o)]; k.quad(p, "bamboo"); k.quad(p[::-1], "bamboo", (.8, .8, .8)); k.cyl(q(a + b / 2, y + .8, .05 * o), q(a + b / 2, y + 1.27, .6 * o), .012, "bark", seg=4)
    for x in (X0, X1): k.cyl((x, H, Z0 - .05), (x, H, Z1 + .05), .05, "bark", (1.1, 1, .85), 6)
    k.gable(X0, X1, Z0, Z1, H, 2.0, .7, "pawid", (1, 1, 1), under="pawid", wallm="bamboo", beams=False)
    for i in range(3): k.solid(-.45, y - .28 * (i + 1) - .05, Z1 + .15 + i * .28, .45, y - .28 * (i + 1) + .0, Z1 + .15 + (i + 1) * .30, "planks", (1.1, 1.05, .9))
    k.hit(-.45, -.4, Z1 + .15, .45, y - .28, Z1 + .43, "w"); k.hit(-.45, -.4, Z1 + .43, .45, y - .56, Z1 + .73, "w"); k.prop("WoodenTable_02", 1.5, y, -1.4, 0, tris=700, size=(1.15, .76, .72), solid="w"); k.loot((-1.4, y, -1.0), (1.2, y, .6), (-1.6, y, 1.2)); k.lamp(0, H - .1, 0, .3)
@prefab()
def tindahan(k):
    X0, X1, Z0, Z1, y, H = -2.6, 2.6, -2., 1.6, .15, 2.8; slab(k, X0, X1, Z0, Z1, y, "floor"); W = dict(mo="paint", co=(1, 1, 1)); k.wall("x", X0, X1, Z1, y, H, holes=[(-2.0, 1.0, y + .95, y + 2.05), (1.4, 2.3, y, y + 2.05)], out=1, **W); k.wall("x", X0, X1, Z0, y, H, holes=[(-.6, .5, y + 1.1, y + 1.9)], out=-1, **W); k.wall("z", Z0, Z1, X0, y, H, holes=[(-.8, .4, y + 1., y + 2.)], out=-1, **W); k.wall("z", Z0, Z1, X1, y, H, out=1, **W)
    for i in range(1, 22): k.cyl((-2.0 + i * .136, y + .95, Z1), (-2.0 + i * .136, y + 2.05, Z1), .007, "dark", seg=4)
    k.hit(-2., y + .95, Z1 - .04, 1., y + 2.05, Z1 + .04, "m", True); k.solid(-2.1, y + .86, Z1 - .35, 1.1, y + .95, Z1 + .4, "wood", (.8, .7, .55)); k.window("x", Z0, -.6, .5, y + 1.1, y + 1.9, "jal", -1); k.window("z", X0, -.8, .4, y + 1., y + 2., "grill", -1); k.door("x", Z1, 1.4, 2.3, y, 2.05, 1, c=(.4, .55, .5))
    a = [(X0 - .3, H - .12, Z1 + 1.5), (X1 + .3, H - .12, Z1 + 1.5), (X1 + .3, H + .16, Z1), (X0 - .3, H + .16, Z1)]; k.quad(a, "roof", low=True); k.quad(a[::-1], "yero"); k.solid(X0 - .3, H, Z0 - .3, X1 + .3, H + .16, Z1 + .05, "roof", k="m", low=True)
    for x in (X0 - .1, X1 + .1): k.cyl((x, 0, Z1 + 1.4), (x, H - .1, Z1 + 1.4), .035, "dark", seg=6, low=True); k.hit(x - .04, 0, Z1 + 1.36, x + .04, H, Z1 + 1.44, "m")
    k.sign(0, 0, 2, (0, H + .62, Z1 + .05), 3.8, .92, "S", .02); k.cube(-1.95, H + .14, Z1, 1.95, H + 1.1, Z1 + .05, "wood", (.6, .5, .4), low=True)
    for yy in (.5, 1.05, 1.6): k.solid(-2.4, y + yy, Z0 + .1, 1.9, y + yy + .04, Z0 + .45, "wood", (.8, .7, .55))
    for i in range(26): x = -2.3 + (i % 13) * .32; yy = y + (.54, 1.09)[i // 13]; h = k.r.uniform(.12, .28); k.cube(x, yy, Z0 + .14, x + .2, yy + h, Z0 + .36, "paint", k.r.choice([(.75, .12, .1), (.1, .35, .6), (.85, .65, .1), (.15, .5, .2), (.9, .9, .88)]))
    k.solid(1.95, y, -1.8, 2.5, 1.95, -1.1, "paint", (.75, .12, .1)); k.prop("plastic_crate_01", -2.0, y, .9, .2, 1., 600); k.prop("wooden_picnic_table", -.5, 0, Z1 + 2.7, 0, .74, 900, solid="w"); k.lamp(0, H - .2, -.2, .7); k.loot((.3, y, -.6), (-1.4, y, .3), (1.7, y, .7), (.6, 0, Z1 + 1.4))
def kaha(k, x, y, z, w, h):
    """Kahoy na kahon na may balangkas"""
    c = [v * k.r.uniform(.8, 1.1) for v in (.95, .82, .62)]; a = w / 2; t = .035; d = [v * .72 for v in c]; k.solid(x - a, y, z - a, x + a, y + h, z + a, "planks", c, low=True)
    for s_ in (-1, 1):
        for q in (0, h - .11): k.cube(x - a - t, y + q, z + s_ * a, x + a + t, y + q + .11, z + s_ * (a + t), "wood", d); k.cube(x + s_ * a, y + q, z - a, x + s_ * (a + t), y + q + .11, z + a, "wood", d)
        for e in (-1, 1): k.cube(x + e * a - .055 * (1 + e) , y, z + s_ * a, x + e * a + .055 * (1 - e), y + h, z + s_ * (a + t), "wood", d); k.cube(x + s_ * a, y, z + e * a - .055 * (1 + e), x + s_ * (a + t), y + h, z + e * a + .055 * (1 - e), "wood", d)
@prefab(1024)
def bodega(k):
    """Malaking bodega: hollow block sa baba, yero sa itaas, may entresuwelo"""
    X0, X1, Z0, Z1, H, y = -11., 11., -6.5, 6.5, 6., .15; slab(k, X0, X1, Z0, Z1, y, "floor"); M = dict(mo="hollow", mi="hollow"); S_ = dict(mo="yero", mi="yero", t=.08, k="m"); D = (-2.2, 2.2, y, 4.2)
    k.wall("x", X0, X1, Z1, y, 3., holes=[(-2.2, 2.2, y, 3.), (6., 7., y, y + 2.1)], out=1, **M); k.wall("x", X0, X1, Z0, y, 3., holes=[(-9., -8., y, y + 2.1), (3., 5., y + 1.2, y + 2.2)], out=-1, **M); k.wall("z", Z0, Z1, X0, y, 3., holes=[(-2., 2., y, 3.)], out=-1, **M); k.wall("z", Z0, Z1, X1, y, 3., holes=[(1.6, 2.6, y, y + 2.1), (-4., -2., y + 1.2, y + 2.2)], out=1, **M)
    wh = [(-9.5 + i * 3.8, -7.3 + i * 3.8, 4.4, 5.3) for i in range(5)]; k.wall("x", X0, X1, Z1, 3., H, holes=[(-2.2, 2.2, 3., 4.2), wh[0], wh[1], wh[3], wh[4]], out=1, **S_); k.wall("x", X0, X1, Z0, 3., H, holes=wh, out=-1, **S_); k.wall("z", Z0, Z1, X0, 3., H, holes=[(-2., 2., 3., 4.2)], out=-1, **S_); k.wall("z", Z0, Z1, X1, 3., H, out=1, **S_)
    for x in (-11, -5.5, 0, 5.5, 11):
        for z in (Z0, Z1):
            if x == 0 and z == Z1: continue
            k.solid(x - .15, y, z - (.28 if z > 0 else -.0), x + .15, H, z + (0 if z > 0 else .28), "steel", (.8, .82, .85))
        if abs(x) < 11: k.cube(x - .08, H - .1, Z0, x + .08, H + .1, Z1, "steel"); [k.cyl((x, H, z), (x, H + 2.3 * (1 - abs(z) / 6.5), z), .045, "steel", seg=4) for z in (-4.4, -2.2, 0, 2.2, 4.4)]; [k.cyl((x, H + 2.3 * (1 - abs(a) / 6.5), a), (x, H, b), .035, "steel", seg=4) for a, b in ((-4.4, -2.2), (-2.2, 0), (2.2, 0), (4.4, 2.2))]
    k.gable(X0, X1, Z0, Z1, H, 2.3, .5, "yero", under="yero", wallm="yero", beams=False); n = 14; k.solid(4.2, 2.95, Z0 + .1, X1 - .1, 3.10, -1.4, "planks", low=False); k.stairs(3.95 - n * .27, Z0 + .8, 1, 0, 1.1, n, (3.1 - y) / n, .27 + .02, y, "steel", False); k.rail_((4.2, -1.4), (X1 - .2, -1.4), 3.1); k.rail_((4.2, Z0 + 1.45), (4.2, -1.4), 3.1)
    for x in (4.4, 7.6, 10.7): k.solid(x - .08, y, -1.6, x + .08, 2.95, -1.44, "steel")
    for x, z, h, r in ((-6.5, 3.6, 2, .1), (-5.1, 3.7, 1, -.1), (-6.4, -4.6, 1, 0), (1.5, -4.9, 2, .05), (8.6, 4.2, 1, .1), (9.9, 4.1, 2, 0)):
        for i in range(h): kaha(k, x + i * r * .6, y + i * 1.02, z - i * .06, 1.16 - i * .10, 1.02)
    [k.prop("steel_frame_shelves_01", x, b, Z0 + .50, 0, .1, 700, solid="m") for x, b in ((5.6, y), (6.9, y), (8.2, y), (6.4, 3.1), (7.7, 3.1), (9.6, 3.1))]; k.prop("portable_generator", -9.4, y, 4.9, .8, 1., 1400, solid="m"); [k.prop("Barrel_01", x, y, z, x, 1., 700, solid="m") for x, z in ((-9.9, -5.2), (-9.2, -5.6), (-9.3, -4.6))]
    for x in (-7, 0, 7): k.lamp(x, H - .3, 0, 2.2)
    k.lamp(7.5, 2.7, -4, .8); k.sign(2, 3, 2, (0, 4.9, Z1 + .04), 5.6, 1.35, "S"); k.loot((-3., y, 0), (-8., y, 1.), (-4., y, -4.5), (3.4, y, 3.), (7.4, y, 1.6), (7., y, -4.), (6., 3.1, -3.), (9.4, 3.1, -4.), (8., 3.1, -5.4), (0, y, -2.))
@prefab(1024)
def simbahan(k):
    X0, X1, Z0, Z1, H, y = -5.5, 5.5, -14., 9., 6.2, .3; slab(k, X0, X1, Z0, Z1, y); A = dict(mo="paint", co=(.98, .94, .84), t=.4); side = [(z, z + 1.1, y + 1.6, y + 4.4) for z in (-11.5, -8., -4.5, -1., 2.5, 6.)]
    k.wall("z", Z0, Z1, X0, y, H, holes=side[:2] + [(-4.5, -3.3, y, y + 2.3)] + side[3:], out=-1, **A); k.wall("z", Z0, Z1, X1, y, H, holes=side[:2] + [(-4.5, -3.3, y, y + 2.3)] + side[3:], out=1, **A); k.wall("x", X0, X1, Z1, y, H + 2.2, holes=[(-1.2, 1.2, y, y + 3.2), (-.8, .8, y + 4.6, y + 6.2)], out=1, **A); k.wall("x", X0, X1, Z0, y, H, out=-1, **A)
    for z in side[:2] + side[3:]:
        for X, o in ((X0, -1), (X1, 1)): k.window("z", X, z[0], z[1], z[2], z[3], "grill", o)
    k.gable(X0, X1, Z0, Z1 - .2, H, 3.2, .5, "roof", (.75, .42, .36), along="z", wallm="paint", wc=(.98, .94, .84), beams=True); k.sign(0, 2, 2, (0, y + 3.9, Z1 + .2), 4.4, 1.0, "S")
    # kampanaryo
    a0, a1, b0, b1, T = X0 - 4.4, X0, Z1 - 4.4, Z1, 13.; W = dict(mo="paint", co=(.95, .91, .81), t=.4); k.solid(a0 - .2, -.7, b0 - .2, a1, .3, b1 + .2, "concrete", low=True); k.wall("x", a0, a1, b1, .3, T, holes=[(a0 + 1.5, a0 + 2.7, .3, 2.6), (a0 + 1.2, a0 + 3.0, 9.6, 11.6)], out=1, **W); k.wall("x", a0, a1, b0, .3, T, holes=[(a0 + 1.2, a0 + 3.0, 9.6, 11.6), (a0 + 1.8, a0 + 2.4, 4., 5.2)], out=-1, **W); k.wall("z", b0, b1, a0, .3, T, holes=[(b0 + 1.2, b0 + 3.0, 9.6, 11.6), (b0 + 1.8, b0 + 2.4, 5., 6.2)], out=-1, **W); k.wall("z", b0, b1, a1, .3, T, holes=[(b0 + 1.2, b0 + 3.0, 9.6, 11.6)], out=1, **W)
    # paikot na hagdan sa loob
    cx, cz = (a0 + a1) / 2, (b0 + b1) / 2; yy = .3; R_ = 1.45; dirs = [((cx - 1.45, cz + 1.5), (0, -1)), ((cx - 1.5, cz - 1.45), (1, 0)), ((cx + 1.45, cz - 1.5), (0, 1)), ((cx + 1.5, cz + 1.45), (-1, 0))]; st = 0
    while yy < 8.55:
        (x, z), (dx, dz) = dirs[st % 4]; n = 7; k.stairs(x + dx * .45, z + dz * .45, dx, dz, .95, n, .175, .27, yy, "planks", False); yy += n * .175; c = (x + dx * (.45 + n * .27 + .5), z + dz * (.45 + n * .27 + .5)); st += 1; q = [(-1, -1), (1, -1), (1, 1), (-1, 1)][(st - 1) % 4]; k.solid(cx + (q[0] * 1.95 if q[0] < 0 else .95), yy - .1, cz + (q[1] * 1.95 if q[1] < 0 else .95), cx + (-.95 if q[0] < 0 else 1.95), yy, cz + (-.95 if q[1] < 0 else 1.95), "planks")
    top = yy; k.solid(cx - 1.0, top - .1, cz - 1.0, cx + 1.0, top, cz + 1.0, "planks"); k.solid(a0 - .15, T, b0 - .15, a1 + .15, T + .25, b1 + .15, "concrete", low=True)
    for sg, ax in ((1, 0), (-1, 0), (1, 1), (-1, 1)): e = 2.5; q = [(cx - e, T + .25, cz + e), (cx + e, T + .25, cz + e), (cx, T + 3.4, cz), (cx, T + 3.4, cz)]; ro = [(0, 1), (1, 0)][ax]; q = [(cx + (p[0] - cx) * sg, p[1], cz + (p[2] - cz) * sg) if ax == 0 else (cx + (p[2] - cz) * sg, p[1], cz - (p[0] - cx) * sg) for p in q]; k.quad(q, "roof", (.75, .42, .36), low=True)
    k.hit(cx - 2.2, T, cz - 2.2, cx + 2.2, T + 1.6, cz + 2.2, "m"); k.cyl((cx, T + 3.3, cz), (cx, T + 5., cz), .06, "steel", seg=6, low=True); k.cyl((cx - .5, T + 4.4, cz), (cx + .5, T + 4.4, cz), .05, "steel", seg=6, low=True); k.cyl((cx, 10.2, cz), (cx, 11.0, cz), .55, "steel", (.7, .55, .3), 14, .25); k.cyl((cx, 11., cz), (cx, 12.9, cz), .04, "dark", seg=5)
    for i in range(8):   # mga upuan
        for sx in (-1, 1): z = 5.6 - i * 1.55; k.solid(sx * .8, y, z - .02, sx * 4.4, y + .44, z + .40, "wood", (.7, .52, .36)); k.solid(sx * .8, y + .44, z + .36, sx * 4.4, y + .92, z + .42, "wood", (.7, .52, .36))
    k.solid(-4.8, y, Z0 + .3, 4.8, y + .35, Z0 + 4.4, "tiles", (.9, .86, .78)); k.solid(-1.3, y + .35, Z0 + 1.8, 1.3, y + 1.35, Z0 + 2.7, "wallin", (1, .96, .88)); k.cube(-.09, y + 2.2, Z0 + .22, .09, y + 5., Z0 + .36, "wood", (.5, .36, .25)); k.cube(-.8, y + 3.9, Z0 + .22, .8, y + 4.1, Z0 + .36, "wood", (.5, .36, .25))
    for z in (-10, -4, 2, 7): k.lamp(0, H - .2, z, 1.6)
    k.lamp(cx, 3.2, cz, .8); k.lamp(cx, 8., cz, .6); k.loot((0, y, 7.5), (-3., y, -9.), (3., y, -9.), (0, y + .35, Z0 + 3.2), (0, y, 0), (4.8, y, 1.), (cx, .3, cz), (cx, top, cz), (cx + .5, top, cz - .4))
@prefab(1024)
def eskwela(k):
    """Hanay ng apat na silid-aralan"""
    X0, X1, Z0, Z1, y, H = -14., 14., -3.2, 3.4, .35, 3.4; slab(k, X0, X1, Z0, Z1 + 2.2, y, "floor"); w = 7.; dr = []; wf = []; wb = []
    for i in range(4): a = X0 + i * w; dr += [(a + .5, a + 1.5, y, y + 2.15), (a + 5.5, a + 6.5, y, y + 2.15)]; wf += [(a + 2., a + 5., y + 1., y + 2.2)]; wb += [(a + .8, a + 3.2, y + 1., y + 2.2), (a + 3.8, a + 6.2, y + 1., y + 2.2)]
    C = dict(mo="paint"); k.wall("x", X0, X1, Z1, y, H, holes=sorted(dr + wf), out=1, **C); k.wall("x", X0, X1, Z0, y, H, holes=wb, out=-1, **C); k.wall("z", Z0, Z1, X0, y, H, out=-1, **C); k.wall("z", Z0, Z1, X1, y, H, out=1, **C)
    for i in (1, 2, 3): k.wall("z", Z0, Z1, X0 + i * w, y, H, .15, [(2.0, 3.0, y, y + 2.15)] if i == 2 else [], 0)
    for a in wf: k.window("x", Z1, *a, "open", 1)   # ang bukas na jalousie na ganito kalapad ay haharang sa tapat ng pinto
    for a in wb: k.window("x", Z0, *a, k.r.choice(["jal", "open", "grill"]), -1)
    for i, d in enumerate(dr): k.door("x", Z1, d[0], d[1], y, 2.15, 1, i % 3 != 0, (.35, .55, .42), i % 2)
    for i in range(5): x = X0 + i * w; x = min(max(x, X0 + .15), X1 - .15); k.solid(x - .14, y, Z1 + 1.9, x + .14, H, Z1 + 2.15, "paint", low=True)
    k.cube(X0, H - .04, Z0, X1, H, Z1 + 2.1, "wallin", (.92, .92, .9), skip="U"); k.hit(X0, H - .04, Z0, X1, H + .04, Z1 + 2.1, "w"); k.gable(X0, X1, Z0, Z1 + 2.2, H, 1.9, .5, "roof", (.45, .62, .5), wallm="paint", beams=False); k.sign(0, 1, 2, (0, H + .52, Z1 + 2.85), 6., 1.2, "S", .02); k.cube(-3.05, H - .1, Z1 + 2.80, 3.05, H + 1.14, Z1 + 2.85, "wood", (.6, .5, .4), low=True)
    for i in range(4):
        a = X0 + i * w; k.cube(a + .09, y + .9, -1.4, a + .13, y + 2.1, 1.8, "dark", (.6, 1.4, 1.0)); k.prop("metal_office_desk", a + 1.3, y, -1.8, 1.57, .9, 900, solid="m"); k.lamp(a + 3.5, H - .25, 0, 1.1)
        for r in range(3):
            for c in range(2):
                if k.r.random() < .75: x, z = a + 3. + r * 1.25, -1.6 + c * 2.0 + k.r.uniform(-.1, .1); k.prop("SchoolDesk_01", x, y, z, 1.57 + k.r.uniform(-.2, .2), 1., 350, solid="w"); k.prop("SchoolChair_01", x + .55, y, z, -1.57 + k.r.uniform(-.4, .4), 1., 350)
        k.loot((a + 1.6, y, .6), (a + 4.6, y, 2.3), (a + 6., y, -2.))
    k.loot((-3., y, Z1 + 1.2), (9., y, Z1 + 1.2))
@prefab(1024)
def court(k):
    """Covered court ng barangay"""
    X0, X1, Z0, Z1, H = -14.5, 14.5, -9., 9., 6.5; k.solid(X0 - 1, -.7, Z0 - 1, X1 + 1, .12, Z1 + 1, "floor", (.85, .95, .9), low=True); y = .12; ln = lambda a, b, c, d: k.cube(a, y, b, c, y + .006, d, "paint", (.95, .95, .9), skip="D")
    ln(-14, -7.5, 14, -7.42); ln(-14, 7.42, 14, 7.5); ln(-14, -7.5, -13.92, 7.5); ln(13.92, -7.5, 14, 7.5); ln(-.04, -7.5, .04, 7.5); [ln(s * 8.2 - .04, -2.4, s * 8.2 + .04, 2.4) for s in (-1, 1)]; [ln(min(s * 8.2, s * 14), z - .04, max(s * 8.2, s * 14), z + .04) for s in (-1, 1) for z in (-2.4, 2.4)]
    for i in range(24): a, b = i / 24 * math.tau, (i + 1) / 24 * math.tau; k.quad([(math.cos(q) * r, y + .006, math.sin(q) * r) for q, r in ((b, 1.8), (a, 1.8), (a, 1.72), (b, 1.72))][::-1], "paint", (.95, .95, .9))
    # bilog na sagisag sa gitna; nakaharap sa mga upuan (hilaga)
    e_ = lambda q, r: (math.cos(q) * r, y + .004, math.sin(q) * r); u_ = lambda q: (.5 + math.cos(q) * .5, .5 - math.sin(q) * .5)
    for i in range(0, 32, 2): q = [i / 32 * math.tau, (i + 1) / 32 * math.tau, (i + 2) / 32 * math.tau]; P_ = [e_(q[2], 1.72), e_(q[1], 1.72), e_(q[0], 1.72), (0, y + .004, 0)]; k.quad(P_, "korte", uv=[u_(q[2]), u_(q[1]), u_(q[0]), (.5, .5)])
    for x in (-14.3, -7.2, 0, 7.2, 14.3):
        for z in (Z0, Z1): k.solid(x - .22, y, z - .22, x + .22, H, z + .22, "concrete", (.9, .9, .88), low=True)
        N = 10; pt = [(z_, H + .3 + 2.2 * math.sin(math.pi * i / N)) for i, z_ in enumerate(np.linspace(Z0, Z1, N + 1))]
        for (a, ya), (b, yb) in zip(pt, pt[1:]): k.cyl((x, ya, a), (x, yb, b), .07, "steel", seg=5); k.cyl((x, ya - .7, a), (x, yb - .7, b), .05, "steel", seg=4); k.cyl((x, ya - .7, a), (x, yb, b), .03, "steel", seg=4)
    N = 10; pt = [(z_, H + .4 + 2.2 * math.sin(math.pi * i / N)) for i, z_ in enumerate(np.linspace(Z0 - 1.2, Z1 + 1.2, N + 1))]
    for (a, ya), (b, yb) in zip(pt, pt[1:]): q = [(X0 - .8, yb, b), (X1 + .8, yb, b), (X1 + .8, ya, a), (X0 - .8, ya, a)]; uv = [(p[0] / 2.4, p[2] / 2.4) for p in q]; k.quad(q, "roof", (.45, .6, .8), uv, low=True); k.quad(q[::-1], "roof", (.8, .8, .8), uv[::-1]); k.hit(X0 - .8, min(ya, yb) - .05, a, X1 + .8, max(ya, yb), b, "m")
    for s in (-1, 1):   # ring at bleachers
        k.solid(s * 13.9 - .12, y, -.12, s * 13.9 + .12, 3.2, .12, "steel", (.4, .5, .8)); k.cube(min(s * 12.75, s * 12.8), 2.75, -.9, max(s * 12.75, s * 12.8), 3.85, .9, "paint", (.95, .95, .95), low=True); k.hit(s * 12.7, 2.75, -.9, s * 12.85, 3.85, .9, "w"); k.cyl((s * 13.9, 3.1, 0), (s * 12.8, 3.2, 0), .06, "steel", seg=5)
        for i in range(12): a, b = i / 12 * math.tau, (i + 1) / 12 * math.tau; c = s * 12.48; k.cyl((c + math.cos(a) * .23, 3.05, math.sin(a) * .23), (c + math.cos(b) * .23, 3.05, math.sin(b) * .23), .012, "rail", (1.2, .5, .2), 4); k.cyl((c + math.cos(a) * .23, 3.05, math.sin(a) * .23), (c + math.cos(a) * .13, 2.62, math.sin(a) * .13), .004, "paint", seg=3)
    for i in range(4): k.solid(-10, y, Z0 - .2 + (3 - i) * -.0 + .3 + (-.0) - 0 + i * -.0 + (0) + (0.0), -9.99, y + .01, Z0 + .31, "concrete") if False else k.solid(-10., y + (.0), Z0 + .35 + 0 * i, 10., y + .42 * (4 - i), Z0 + .35 + .55 * (i + 1), "concrete", (.85, .85, .82), skip="D", low=True)
    k.solid(-4., y, Z1 - 2.6 + 1.7, 4., 1.0, Z1 + .9, "planks", low=True); k.sign(2, 0, 2, (0, H + .4, Z1 + 1.3), 7., 1.6, "S")
    for x in (-7, 0, 7): k.lamp(x, 7.2, 0, 1.5)
    k.loot((0, y, 0), (-10., y, 4.), (10., y, 4.), (-6., y + .42 * 4, Z0 + .6), (6., y + .42 * 2, Z0 + 1.7), (0, 1.0, Z1 + .2))
@prefab(1024)
def gusali3(k):
    """Tatlong palapag na apartment, naaakyat hanggang bubong"""
    X0, X1, Z0, Z1, F, y = -7., 7., -5., 5., 3.1, .18; slab(k, X0, X1, Z0, Z1, y); sx = 3.9   # hagdan sa kanan
    for f in range(3):
        a = y + f * F; b = a + F; c = (1, 1, 1) if f % 2 == 0 else (.95, .94, .9); wn = lambda u, d=1.5: (u, u + d, a + 1., a + 2.2); W = dict(mo="paint", co=c); d0 = [(-1.0, .2, a, a + 2.2)] if f == 0 else [wn(-1.2)]
        k.wall("x", X0, X1, Z1, a, b, holes=[wn(-6.2), wn(-3.8), *d0, wn(1.5), wn(4.9, 1.2)], out=1, **W); k.wall("x", X0, X1, Z0, a, b, holes=[wn(-6.2), wn(-3.4), wn(-.6), wn(1.6)] + ([(4.9, 5.9, a, a + 2.15)] if f == 0 else [wn(4.9, 1.)]), out=-1, **W); k.wall("z", Z0, Z1, X0, a, b, holes=[wn(-3.6), wn(1.6)], out=-1, **W); k.wall("z", Z0, Z1, X1, a, b, holes=[wn(-3.7, 1.2)], out=1, **W)
        for u, d, at, o in ((-6.2, 1.5, Z1, 1), (-3.8, 1.5, Z1, 1), (1.5, 1.5, Z1, 1), (4.9, 1.2, Z1, 1), (-6.2, 1.5, Z0, -1), (-3.4, 1.5, Z0, -1), (-.6, 1.5, Z0, -1), (1.6, 1.5, Z0, -1)) + (((-1.2, 1.5, Z1, 1), (4.9, 1., Z0, -1)) if f else ()): k.window("x", at, u, u + d, a + 1., a + 2.2, k.r.choice(["jal", "grill", "open", "open"]), o)
        k.window("z", X0, -3.6, -2.1, a + 1., a + 2.2, "jal", -1); k.window("z", X0, 1.6, 3.1, a + 1., a + 2.2, "open", -1); k.window("z", X1, -3.7, -2.5, a + 1., a + 2.2, "grill", 1)
        k.wall("z", Z0, Z1, sx, a, b, .12, [(-3.4, -2.4, a, a + 2.15), (3.05, 4.05, a, a + 2.15)], 0); k.wall("x", X0, sx, -.2, a, b, .12, [(-5.4, -4.4, a, a + 2.15), (-1.2, -.2, a, a + 2.15), (2.4, 3.4, a, a + 2.15)], 0); k.wall("z", Z0, -.2, -2.4, a, b, .12, [], 0); k.wall("z", -.2, Z1, 1.0, a, b, .12, [(.2, 1.2, a, a + 2.15)], 0)
        # dalawang takbo ng hagdan
        n = 9; r = F / 18; g = .28; zz = 2.55 - n * g; m = a + F / 2; xm = 5.44
        k.takbo(sx + .06, xm - .02, 2.55, -1, a, n, r, g, puno=f == 0); k.takbo(xm + .02, X1 - .07, zz, 1, m, n, r, g); k.gabay(xm, 2.55, -1, a, n, r, g); k.gabay(xm, zz, 1, m, n, r, g)
        k.solid(sx + .06, m - .16, -1.5, X1 - .07, m, zz, "concrete", mats={"D": ("wallin", (.92, .92, .9))}); k.wall("x", sx, X1, -1.5, a, b, .12, [], 0)   # sarado ang likod: hiwalay na silid iyon
        t = b; k.solid(X0, t - .16, Z0, sx, t, Z1, "tiles" if f < 2 else "concrete", low=f == 2, mats={"D": ("wallin", (.92, .92, .9))}); k.solid(sx, t - .16, 2.55, X1, t, Z1, "tiles" if f < 2 else "concrete", low=f == 2, mats={"D": ("wallin", (.92, .92, .9))}); k.solid(sx, t - .16, Z0, X1, t, -1.5, "tiles" if f < 2 else "concrete", low=f == 2, mats={"D": ("wallin", (.92, .92, .9))})
        if f == 2: k.rail_((sx + .1, -1.45), (X1 - .1, -1.45), t, .95); k.rail_((sx + .1, 2.55), (5.4, 2.55), t, .95); k.rail_((sx + .06, -1.45), (sx + .06, 2.55), t, .95)   # sa bubong lang: sa ibaba, dito nagsisimula ang susunod na akyat
        k.lamp(5.5, b - .3, -3.2, .8); y1 = m + (2. if f < 2 else 1.3); k.lamps.append((5.44, y1 + .06, -1.12, 1.1)); k.cube(5.32, y1, -1.44, 5.56, y1 + .12, -1.36, "lampglow")   # ilaw sa dingding ng bawat landing
        k.lamp(-4.6, b - .3, 2.4, .9); k.lamp(-4.6, b - .3, -2.6, .9); k.lamp(1.6, b - .3, -2.6, .9); k.lamp(5.5, b - .3, 3.8, 1.); k.lamp(-.6, b - .3, 2.6, .8); k.loot((5.6, a, -3.6), (-4., a, 3.), (-5., a, -3.), (.6, a, -3.2), (2.4, a, 2.6), (-.4, a, 1.4)); k.prop("old_bed_frame", -6.0, a, -4.1, 0, .9, 1200, solid="w"); k.prop("Sofa_01", -2.9, a, 4.35, 3.14, .95, 1000, solid="w"); k.prop("WoodenTable_02", 2.4, a, 4.1, 0, tris=700, size=(1.15, .76, .72), solid="w"); k.prop("drawer_cabinet", 3.2, a, -4.5, 0, .9, 700, solid="w")
        k.cube(X0 - .12, t - .22, Z0 - .12, X1 + .12, t - .02, Z1 + .12, "concrete", (.85, .85, .83), skip="UD", low=True)
    T = y + 3 * F; [k.solid(*q, "paint", (.95, .94, .9), low=True) for q in ((X0 - .1, T - .02, Z1 - .08, X1 + .1, T + .95, Z1 + .1), (X0 - .1, T - .02, Z0 - .1, X1 + .1, T + .95, Z0 + .08), (X0 - .1, T - .02, Z0, X0 + .08, T + .95, Z1), (X1 - .08, T - .02, Z0, X1 + .1, T + .95, Z1))]
    k.solid(-6., T, -4., -4.4, T + .5, -2.4, "concrete"); k.cyl((-5.2, T + .5, -3.2), (-5.2, T + 2.3, -3.2), .75, "steel", (.55, .62, .72), 14, low=True); k.hit(-5.9, T + .5, -3.9, -4.5, T + 2.3, -2.5, "m"); k.loot((0, T, 0), (-3., T, 3.), (5.6, T, 3.6)); [k.prop("exterior_aircon_unit", x, T, -3.6, 0, 1., 900, pick=lambda n: n.endswith("_01"), name="ac1", solid="m") for x in (1.2, 2.6)] if False else None
@prefab()
def bantayan(k):
    """Tore ng bantay na may hagdan"""
    e, T = 1.7, 5.2
    for x in (-e, e):
        for z in (-e, e): k.solid(x - .11, -.5, z - .11, x + .11, T + 2.6, z + .11, "wood", (.85, .75, .6), low=True)
    for a, b in (((-e, -e), (e, -e)), ((e, -e), (e, e)), ((e, e), (-e, e)), ((-e, e), (-e, -e))): k.cyl((a[0], .3, a[1]), (b[0], T - .4, b[1]), .05, "wood", (.8, .7, .55), 5, low=True)
    k.solid(-e - .15, T - .15, -e - .15, e + .15, T, .55, "planks", low=True); k.solid(-.55, T - .15, .55, e + .15, T, e + .15, "planks", low=True)
    for q in ((-e, T, -e - .1, e, T + 1., -e), (e, T, -e, e + .1, T + 1., e), (-e - .1, T, -e, -e, T + 1., .5), (-.4, T, e, e, T + 1., e + .1)): k.solid(*q, "planks", (.9, .85, .7), low=True)
    n = 20; k.stairs(-1.15, 1.1 + n * .0 + .0 + 0. + 3.95, 0, -1, .95, n, T / n, .235, 0, "planks", False); k.gable(-e, e, -e, e, T + 2.6, 1.1, .5, "yero", under="yero", beams=False, steps=3); k.solid(e - .9, T, -e + .1, e - .1, T + .5, -e + .7, "burlap", (.9, .85, .7), k="d"); k.loot((.6, T, -.6), (0, T, .2), (0, 0, 0))
@prefab()
def kwartel(k):
    """Kubong bakal (Quonset) ng kampo"""
    R_, X0, X1, y = 3.6, -7., 7., .15; slab(k, X0, X1, -R_, R_, y, "floor"); N = 12; pt = [(math.cos(math.pi * i / N) * R_, .9 + math.sin(math.pi * i / N) * 2.7) for i in range(N + 1)]; G = (.62, .68, .5)
    for z in (-R_, R_): k.solid(X0, y, z - .08, X1, .95, z + .08, "concrete", (.8, .82, .76), low=True)
    for (a, ya), (b, yb) in zip(pt, pt[1:]): q = [(X0 - .3, ya, a), (X1 + .3, ya, a), (X1 + .3, yb, b), (X0 - .3, yb, b)]; L = math.hypot(a - b, ya - yb); uv = [(p[0] / 2.4, j * 0 + (0 if j < 2 else L / 2.4)) for j, p in enumerate(q)]; k.quad(q, "roof", G, uv, low=True); k.quad(q[::-1], "yero", (.9, .95, .8), uv[::-1]); k.hit(X0 - .3, min(ya, yb) - .04, min(a, b), X1 + .3, max(ya, yb), max(a, b), "m")
    for X, o in ((X0, -1), (X1, 1)):
        k.wall("z", -R_, R_, X, y, 2.35, .1, [(-.6, .6, y, y + 2.15), (-2.5, -1.3, 1.1, 1.9), (1.3, 2.5, 1.1, 1.9)], o, "planks", G, "planks", (1, 1, 1), low=True); g = [(X, 2.35, -R_ + .45), (X, 2.35, R_ - .45), (X, 3.5, 1.4), (X, 3.5, -1.4)]; g = g if o < 0 else g[::-1]; k.quad(g, "planks", G, low=True); k.quad(g[::-1], "planks"); k.hit(X - .05, 2.35, -3.1, X + .05, 3.5, 3.1, "w")
    for i in range(4):
        for s in (-1, 1): x = -5.4 + i * 3.4; k.solid(x, y, s * 2.9 - .45, x + 1.95, .55, s * 2.9 + .45, "burlap", (.55, .6, .42), k="d"); k.solid(x, .55, s * 2.9 - .4, x + .5, .68, s * 2.9 + .4, "paint", (.9, .9, .85))
    k.prop("old_military_crate", 4.9, y, -.2, .3, 1., 900, solid="w"); k.prop("wooden_military_crate", -5.8, y, .6, .1, 1., 900, solid="w"); [k.lamp(x, 3.3, 0, 1.) for x in (-4, 0, 4)]; k.loot((-3., y, 0), (0, y, .3), (3., y, -.3), (5.8, y, 1.2), (-5.9, y, -1.4))
@prefab()
def gasolinahan(k):
    k.solid(-8., -.6, -6.5, 8., .12, 7.5, "floor", low=True); y, H = .12, 4.4
    for x in (-4.6, 4.6): k.solid(x - .25, y, 3.2, x + .25, H, 3.7, "paint", low=True); 
    k.solid(-7., H, .4, 7., H + .7, 6.6, "paint", (.95, .95, .93), low=True); k.cube(-7.02, H + .1, .38, 7.02, H + .25, 6.62, "paint", (.75, .12, .1), skip="UD", low=True); k.sign(2, 1, 2, (0, H + .36, 6.6), 5.4, .66, "S")
    for x in (-2., 2.): k.solid(x - 1.2, y, 3.0, x + 1.2, .3, 3.9, "concrete", low=True); k.solid(x - .45, .3, 3.2, x + .45, 1.75, 3.7, "paint", (.75, .12, .1), low=True); k.cube(x - .34, 1.1, 3.71, x + .34, 1.6, 3.72, "dark"); k.cyl((x + .5, 1.2, 3.45), (x + .5, .5, 3.45), .02, "dark", seg=5)
    X0, X1, Z0, Z1, h = -5., 5., -6., -1.4, 3.3; W = dict(mo="paint"); k.wall("x", X0, X1, Z1, y, h, holes=[(-4.4, -1., y + .7, y + 2.3), (-.6, .6, y, y + 2.2), (1., 4.4, y + .7, y + 2.3)], out=1, **W); k.wall("x", X0, X1, Z0, y, h, holes=[(3., 4., y, y + 2.1), (-3., -1.6, y + 1.3, y + 2.1)], out=-1, **W); k.wall("z", Z0, Z1, X0, y, h, holes=[(-4.4, -3., y + 1., y + 2.2)], out=-1, **W); k.wall("z", Z0, Z1, X1, y, h, out=1, **W)
    k.solid(X0 - .15, h, Z0 - .15, X1 + .15, h + .3, Z1 + .15, "concrete", low=True, mats={"D": ("wallin", (.95, .95, .93))}); k.door("x", Z0, 3., 4., y, out=-1); [k.window("x", Z1, a, b, y + .7, y + 2.3, "open", 1) for a, b in ((-4.4, -1.), (1., 4.4))]; k.window("z", X0, -4.4, -3., y + 1., y + 2.2, "jal", -1); k.solid(-3.2, y, -2.6, -.2, 1.1, -2.0, "wood", (.8, .7, .55)); [k.solid(x, y, -5.2, x + 2.1, 1.75, -4.75, "steel", (.8, .8, .8)) for x in (-4.2, -1.4)]; k.prop("old_tyre", 6.2, y, -4.6, 0, 1., 900); k.prop("old_tyre", 6.25, y + .24, -4.6, .5, 1., 900); k.hit(5.8, y, -5., 6.6, .65, -4.2, "d"); k.prop("propane_tank", 6.4, y, -2.6, 0, 1., 600, solid="m")
    k.lamp(-2.5, h - .2, -3.7, 1.); k.lamp(2.5, h - .2, -3.7, 1.); k.lamp(0, H - .15, 3.4, .8); k.loot((-2., y, -3.6), (2., y, -3.), (3.4, y, -5.), (-4.2, y, -4.), (0, y, 5.), (0, h + .3, -3.6))
@prefab()
def radyo(k):
    """Toreng bakal ng radyo at maliit na kontrol"""
    h, e = 34., 1.5; w = lambda y: e * (1 - y / h * .72); k.solid(-2.2, -.8, -2.2, 2.2, .4, 2.2, "concrete", low=True); n = 13
    for i in range(n):
        a, b = .4 + (h - .4) * i / n, .4 + (h - .4) * (i + 1) / n; wa, wb = w(a), w(b); C = [(1, 1), (1, -1), (-1, -1), (-1, 1)]; c = (1.25, .45, .3) if i % 2 == 0 else (1.5, 1.5, 1.5)
        for (sx, sz), (tx, tz) in zip(C, C[1:] + C[:1]): k.cyl((sx * wa, a, sz * wa), (sx * wb, b, sz * wb), .07, "steel", c, 5, low=True); k.cyl((sx * wa, a, sz * wa), (tx * wb, b, tz * wb), .03, "steel", c, 4, low=True); k.cyl((sx * wb, b, sz * wb), (tx * wb, b, tz * wb), .03, "steel", c, 4)
        if a < 4:
            for sx, sz in C: k.hit(sx * wa - .1, a, sz * wa - .1, sx * wa + .1, b, sz * wa + .1, "m")
    k.cyl((0, h, 0), (0, h + 4.5, 0), .04, "steel", seg=5, low=True); [k.cyl((s * .6, 26. + i * 2.2, .75), (s * .6, 26. + i * 2.2, 1.0), .6, "paint", seg=12) for i, s in enumerate((-1, 1, -1))]
    X0, X1, Z0, Z1, y, H = 4., 8., -2., 2., .15, 2.7; slab(k, X0, X1, Z0, Z1, y, "floor"); W = dict(mo="hollow", mi="wallin"); k.wall("z", Z0, Z1, X0, y, H, holes=[(-.5, .5, y, y + 2.1)], out=-1, **W); k.wall("z", Z0, Z1, X1, y, H, holes=[(-.7, .7, y + 1., y + 1.9)], out=1, **W); k.wall("x", X0, X1, Z1, y, H, out=1, **W); k.wall("x", X0, X1, Z0, y, H, holes=[(5.2, 6.6, y + 1., y + 1.9)], out=-1, **W); k.solid(X0 - .3, H, Z0 - .3, X1 + .3, H + .2, Z1 + .3, "concrete", low=True); k.window("z", X1, -.7, .7, y + 1., y + 1.9, "grill", 1); k.prop("metal_office_desk", 7.2, y, 1.3, 3.14, .9, 900, solid="m"); k.prop("power_box_01", 4.4, y, 1.6, 1.57, 1., 700) if False else None; k.lamp(6, H - .2, 0, .9); k.loot((6., y, -.6), (7., y, .3), (6., H + .2, 0), (2.8, .0, 2.6), (0, .4, 0))
@prefab()
def konteyner(k):
    """Container na bukas ang isang dulo"""
    X, Z, H = 3.05, 1.22, 2.6; t = .06; B_ = (1, 1, 1); U = lambda a, b: [(a[0], a[1]), (b[0], a[1]), (b[0], b[1]), (a[0], b[1])]; m = "container"
    def side(p, u, low=True): k.quad(p, m, B_, u, low=low)
    side([(-X, 0, Z), (X, 0, Z), (X, H, Z), (-X, H, Z)], U((0, 0), (2.03, .87))); side([(X, 0, -Z), (-X, 0, -Z), (-X, H, -Z), (X, H, -Z)], U((0, 0), (2.03, .87))); side([(-X, 0, -Z), (-X, 0, Z), (-X, H, Z), (-X, H, -Z)], U((0, 0), (.81, .87))); side([(-X, H, Z), (X, H, Z), (X, H, -Z), (-X, H, -Z)], U((0, 0), (2.03, .81)))
    i = Z - t; side([(X, 0, i), (-X, 0, i), (-X, H - t, i), (X, H - t, i)], U((0, 0), (2.03, .87)), False); side([(-X, 0, -i), (X, 0, -i), (X, H - t, -i), (-X, H - t, -i)], U((0, 0), (2.03, .87)), False); side([(-X + t, 0, i), (-X + t, 0, -i), (-X + t, H, -i), (-X + t, H, i)], U((0, 0), (.81, .87)), False); side([(-X, H - t, -i), (X, H - t, -i), (X, H - t, i), (-X, H - t, i)], U((0, 0), (2.03, .81)), False); k.cube(-X, .0, -Z, X, .12, Z, "planks", (.7, .65, .6), low=True)
    for z in (-Z, Z): k.cube(-X, 0, z - .05, X, .16, z + .05, "steel", (.6, .6, .62)); k.cube(X - .1, 0, z - .07, X, H, z + .07, "steel", (.6, .6, .62), low=True)
    k.cube(X - .1, H - .14, -Z, X, H, Z, "steel", (.6, .6, .62))
    for s in (1, -1): p = [(X, .1, s * Z), (X + .75, .1, s * (Z + .92)), (X + .75, H - .1, s * (Z + .92)), (X, H - .1, s * Z)]; k.quad(p if s > 0 else p[::-1], m, B_, [(0, 0), (.4, 0), (.4, .85), (0, .85)], low=True); k.quad(p[::-1] if s > 0 else p, m, B_, [(.4, 0), (0, 0), (0, .85), (.4, .85)]); k.hit(X, 0, s * Z - .05, X + .75, H, s * (Z + .92), "m")
    k.hit(-X, 0, Z - t, X, H, Z, "m"); k.hit(-X, 0, -Z, X, H, -Z + t, "m"); k.hit(-X, 0, -Z, -X + t, H, Z, "m"); k.hit(-X, H - t, -Z, X, H, Z, "m"); k.hit(-X, -.3, -Z, X, .12, Z, "w"); k.loot((-1.6, .12, 0), (1.2, .12, .2))
@prefab()
def konteyner2(k):
    """Dalawang patong na saradong container"""
    X, Z, H = 3.05, 1.22, 2.6
    for j, dx in ((0, 0.), (1, .25)):
        y = j * H; U = lambda a, b: [(0, 0), (a, 0), (a, b), (0, b)]; a, b = -X + dx, X + dx; Q = lambda p, u: k.quad(p, "container", (1, 1, 1) if j == 0 else (.8, .85, .95), u, low=True)
        Q([(a, y, Z), (b, y, Z), (b, y + H, Z), (a, y + H, Z)], U(2.03, .87)); Q([(b, y, -Z), (a, y, -Z), (a, y + H, -Z), (b, y + H, -Z)], U(2.03, .87)); Q([(a, y, -Z), (a, y, Z), (a, y + H, Z), (a, y + H, -Z)], U(.81, .87)); Q([(b, y, Z), (b, y, -Z), (b, y + H, -Z), (b, y + H, Z)], U(.81, .87)); Q([(a, y + H, Z), (b, y + H, Z), (b, y + H, -Z), (a, y + H, -Z)], U(2.03, .81)); k.hit(a, y - (.3 if j == 0 else 0), -Z, b, y + H, Z, "m")
        for s in (-1, 1): [k.cyl((b + .03, y + .15, s * q), (b + .03, y + H - .15, s * q), .018, "steel", seg=5) for q in (.3, .85)]
@prefab()
def kreyn(k):
    """Kreyn ng pantalan"""
    H = 15.; Y_ = (1.3, .95, .3)
    for x in (-3.6, 3.6):
        for z in (-3., 3.): k.solid(x - .3, -.4, z - .3, x + .3, H, z + .3, "rail", Y_, low=True, k="m")
        k.cube(x - .25, H - .8, -3., x + .25, H, 3., "rail", Y_, low=True); k.cyl((x, 1., -3), (x, H - 1, 3), .12, "rail", Y_, 6, low=True)
    for z in (-3., 3.): k.cube(-3.6, H - .8, z - .25, 3.6, H, z + .25, "rail", Y_, low=True); k.cyl((-3.6, 6, z), (3.6, H - 1, z), .12, "rail", Y_, 6, low=True)
    for z in (-1.1, 1.1): k.cube(-9., H, z - .25, 17., H + .9, z + .25, "rail", Y_, low=True)
    k.cube(5., H + .9, -1.6, 7.4, H + 1.5, 1.6, "steel", low=True); k.cube(-6.5, H + .9, -1.5, -3., H + 2.9, 1.5, "paint", (.9, .9, .86), low=True); [k.cyl((6.2 + s * .5, H + .9, 0), (6.2 + s * .5, 6., 0), .02, "dark", seg=4, low=True) for s in (-1, 1)]; k.cube(5.6, 5.4, -.4, 6.8, 6., .4, "rail", Y_); k.loot((0, 0, 0))
@prefab(256)
def tulay(k):
    L, W_ = 19., 4.6; k.solid(-L, -.7, -W_, L, 0, W_, "concrete", (.85, .85, .83), low=True); k.cube(-L, 0, -W_ + .8, L, .015, W_ - .8, "asphalt", skip="D", low=True)
    for s in (-1, 1):
        k.solid(-L, 0, s * W_ - (.8 if s > 0 else 0), L, .16, s * W_ + (0 if s > 0 else .8), "concrete", low=True); n = 13
        for i in range(n + 1): x = -L + .2 + (2 * L - .4) * i / n; k.solid(x - .14, .16, s * (W_ - .16) - .12, x + .14, 1.12, s * (W_ - .16) + .12, "concrete", (.95, .95, .92))
        for a in (.45, .92): k.cube(-L, a, s * (W_ - .16) - .07, L, a + .16, s * (W_ - .16) + .07, "concrete", (.95, .95, .92), low=True)
        k.hit(-L, .16, s * (W_ - .16) - .07, L, 1.1, s * (W_ - .16) + .07, "c")
    for x in (-8., 8.): k.solid(x - .6, -6., -W_ + .4, x + .6, -.7, W_ - .4, "concrete", (.75, .75, .72), low=True)
@prefab(256)
def pantalan(k):
    """Pantalang kahoy"""
    L, W_ = 12., 1.6; y = 1.0; k.hit(0, y - .2, -W_, 2 * L, y, W_, "w"); k.cube(0, y - .16, -W_ + .1, 2 * L, y - .04, W_ - .1, "wood", (.6, .5, .4), low=True); n = 72
    for i in range(n): x = i * 2 * L / n; k.cube(x + .02, y - .04, -W_ - k.r.uniform(0, .08), x + 2 * L / n - .02, y + k.r.uniform(-.008, .008), W_ + k.r.uniform(0, .08), "planks", (k.r.uniform(.75, 1.05),) * 3)
    for i in range(7):
        for s in (-1, 1): x = .6 + i * (2 * L - 1.2) / 6; k.cyl((x, -6., s * (W_ - .1)), (x, y + (.75 if i % 2 == 0 else .1), s * (W_ - .1)), .13, "bark", (.8, .75, .7), 8, low=True); k.hit(x - .12, -6, s * (W_ - .1) - .12, x + .12, y + .75, s * (W_ - .1) + .12, "w")
    k.loot((2 * L - 1.5, y, .4), (L, y, -.5))
@prefab(256)
def pader(k):
    """Pader na hollow block, 6 m"""
    k.solid(-3., -.8, -.08, 3., 2.05, .08, "hollow", low=True); k.cube(-3.02, 2.05, -.12, 3.02, 2.13, .12, "concrete", low=True); [k.solid(x - .15, -.8, -.15, x + .15, 2.2, .15, "concrete", low=True) for x in (-3., 0, 3.)]
@prefab(256)
def bakod(k):
    """Bakod na kawayan, 5 m"""
    for i in range(6): x = -2.5 + i; k.cyl((x, -.5, 0), (x, 1.25 + k.r.uniform(-.05, .1), 0), .045, "bark", (1.2, 1.1, .8), 6, low=True)
    for y in (.4, .8, 1.12): k.cyl((-2.6, y, .05), (2.6, y + k.r.uniform(-.04, .04), .05), .032, "bark", (1.2, 1.1, .8), 6, low=True)
    k.hit(-2.6, 0, -.05, 2.6, 1.15, .08, "w", True)
@prefab(256)
def sako(k):
    """Hanay ng sako ng buhangin"""
    from mathutils import noise as mn
    for row in range(4):
        for i in range(6 - row % 2):
            x = -1.45 + i * .56 + (row % 2) * .28; bm = bmesh.new(); bmesh.ops.create_uvsphere(bm, u_segments=12, v_segments=8, radius=1); 
            for v in bm.verts: q = v.co.copy(); r = 1 + .06 * mn.noise(q * 2 + Vector((i * 3, row * 5, 0))); s = lambda a, p: math.copysign(abs(a) ** p, a); v.co = Vector((x + s(q.x, .7) * .31 * r, s(q.y, .75) * .20 * r, .12 + row * .215 + s(q.z, .8) * .125 * r))
            l = bm.loops.layers.uv.new("UVMap"); [setattr(lp[l], "uv", ((lp.vert.co.x + lp.vert.co.y) / .5, lp.vert.co.z / .5 + i * .3)) for f in bm.faces for lp in f.loops]; me = bpy.data.meshes.new("s"); bm.to_mesh(me); bm.free(); me.materials.append(mat("burlap")); [setattr(p, "use_smooth", True) for p in me.polygons]; o = bpy.data.objects.new("s", me); bpy.context.scene.collection.objects.link(o); k.objs.append(o)
    k.hit(-1.7, -.2, -.22, 1.7, .92, .22, "d"); k.cube(-1.65, 0, -.18, 1.65, .85, .18, "burlap", low=True, skip="NSEWUD"); k.q += [(q[0], q[1], q[2], q[3], True) for q in []]; k.quad([(-1.6, 0, .17), (1.6, 0, .17), (1.6, .88, .12), (-1.6, .88, .12)], "burlap", (.9, .9, .9), low=True); k.quad([(1.6, 0, -.17), (-1.6, 0, -.17), (-1.6, .88, -.12), (1.6, .88, -.12)], "burlap", (.9, .9, .9), low=True)
def one(name, model, tris, solid, scale=1., size=None, pick=None, extra=None, loot=(), rot=0.):
    @prefab(256, 32)
    def f(k): 
        b = k.prop(model, 0, 0, 0, rot, scale, tris, pick, size, solid, name=name); k.loot(*loot)
        if extra: extra(k)
        if tris > 1500: k.loq = True
    P[name] = (f, 256, 32); f.__name__ = name
one("kotse", "covered_car", 5200, None, extra=lambda k: (k.hit(-2.25, 0, -.9, 2.25, .95, .9, "m"), k.hit(-1.3, .95, -.75, 1.2, 1.5, .75, "m")), loot=((0, 0, 1.5),)); one("bangka", "ship_pinnace", 4600, "w", size=6.2, pick=lambda n: "hull" in n or "deck" in n or "interior" in n); one("bariles", "Barrel_01", 1100, "m"); one("bariles2", "Barrel_02", 1100, "m"); one("kahon", "wooden_crate_02", 900, "w", size=(1.25, 1.1, 1.25)); one("kahon2", "wooden_military_crate", 1600, "w", scale=1.15); one("harang", "concrete_road_barrier", 1600, "c", pick=lambda n: True); one("heneretor", "portable_generator", 2400, "m"); one("poste", "street_lamp_01", 3000, None, extra=lambda k: k.hit(-.12, 0, -.12, .12, 5., .12, "m")); one("mesa", "wooden_picnic_table", 1800, "w")
# ---- kalsadang ginagawa, karatula ng proyekto, at mga poste ng kuryente
DILAW, KALAWANG, KAHEL = (.93, .62, .06), (.42, .20, .10), (.95, .33, .05)
def bunton(k, x, z, r, h, m, c):
    """Bunton ng graba o buhangin"""
    n = 14; J = [k.r.uniform(.82, 1.12) for _ in range(n)]; R_ = [(1., 0.), (.72, .45), (.38, .82), (.08, 1.)]
    P_ = lambda i, q: (x + math.cos(i / n * math.tau) * r * q[0] * J[i % n], h * q[1], z + math.sin(i / n * math.tau) * r * q[0] * J[i % n])
    for a, b in zip(R_, R_[1:]):
        for i in range(n): k.quad([P_(i + 1, a), P_(i, a), P_(i, b), P_(i + 1, b)], m, c, low=True)
    for q0, y in ((.78, .30), (.5, .62), (.25, .88)): k.hit(x - r * q0, 0, z - r * q0, x + r * q0, h * y, z + r * q0, "d")
def baril(k, x, z):
    """Plastik na dram na kahel at puti"""
    for y0, y1, c in ((0, .3, KAHEL), (.3, .5, (.95, .95, .93)), (.5, .75, KAHEL), (.75, .95, (.95, .95, .93))): k.cyl((x, y0, z), (x, y1, z), .27, "paint", c, 12, low=True)
    k.hit(x - .24, 0, z - .24, x + .24, .95, z + .24, "w")
def harangan(k, x, z, w=1.5, ew=True):
    """Kahoy na harang na may guhit"""
    B = (lambda a, y, b, a1, y1, b1, m, c=(1, 1, 1), low=False: k.cube(x + a, y, z + b, x + a1, y1, z + b1, m, c, low=low)) if ew else (lambda a, y, b, a1, y1, b1, m, c=(1, 1, 1), low=False: k.cube(x + b, y, z + a, x + b1, y1, z + a1, m, c, low=low)); n = 6
    for y in (.45, .85): [B(-w / 2 + w * i / n, y, -.02, -w / 2 + w * (i + 1) / n, y + .22, .02, "paint", KAHEL if i % 2 else (.95, .95, .93), True) for i in range(n)]
    for a in (-w / 2 + .1, w / 2 - .16): B(a, 0, -.04, a + .06, 1.1, -.02, "wood"); B(a, 0, -.30, a + .06, .05, .30, "wood")
    a, b = (w / 2, .06) if ew else (.06, w / 2); k.hit(x - a, .3, z - b, x + a, 1.08, z + b, "w", True)
def diyamante(k, x, z, i, face="S"):
    """Babalang hugis diyamante; ang guhit ay nasa trapal_c.jpg (ibabang hilera)"""
    k.cyl((x, 0, z), (x, 2.5, z), .035, "metal", (.8, .8, .8), 6, low=True); d = 1 if face == "S" else -1; c, r = 2.05, .56; q = [(x, c - r, z + d * .05), (x + d * r, c, z + d * .05), (x, c + r, z + d * .05), (x - d * r, c, z + d * .05)]; u0 = i * .25; uv = [(u0 + .125, .002), (u0 + .248, .125), (u0 + .125, .248), (u0 + .002, .125)]; k.quad(q, "trapal", uv=uv, low=True); k.quad([(a, b, z + d * .04) for a, b, _ in q[::-1]], "metal", (.7, .7, .7)); k.hit(x - .05, 0, z - .05, x + .05, 2.5, z + .05, "m")
@prefab(256)
def karatula(k):
    """Trapal ng proyekto sa balangkas na kahoy"""
    for x in (-1.32, 1.32): k.solid(x - .05, 0, -.05, x + .05, 3.55, .05, "wood", (.8, .62, .42), low=True); k.cyl((x, 2.0, -.03), (x, 0, -1.3), .035, "wood", (.75, .6, .42), 4)
    for y in (.95, 3.42): k.cube(-1.36, y, -.09, 1.36, y + .08, -.04, "wood", (.8, .62, .42))
    n, m = 8, 7; W = lambda i, j: (-1.30 + 2.6 * i / n, 1.0 + 2.4 * j / m, .07 + .045 * math.sin(i * 1.7 + j * 1.1) * math.sin(math.pi * i / n) * (1.2 - j / m) + .03 * math.sin(j * 2.3 + i))
    for i in range(n):
        for j in range(m): q = [W(i, j), W(i + 1, j), W(i + 1, j + 1), W(i, j + 1)]; uv = [(a / n, .25 + b / m * .75) for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))]; k.quad(q, "trapal", uv=uv, low=(i + j) >= 0); k.quad([(a, b, c - .01) for a, b, c in q[::-1]], "paint", (.62, .62, .60))
    k.hit(-1.32, .95, -.02, 1.32, 3.45, .10, "w", True)
@prefab(1024)
def gawaan(k):
    """30 m na kalsadang kalahati pa lang ang sementado. Ang daan ay pahalang (x); ang tapos na linya ay nasa z < 0."""
    y = .20
    for i in range(5):   # tapos na slab, may puwang
        a = -15 + i * 4.5; k.solid(a + .015, 0, -3.5, a + 4.485, y, -.06, "concrete", (1.12, 1.12, 1.08), low=True)
    a = 7.5; k.quad([(a, .10, -.06), (15, .06, -.06), (15, .06, -3.5), (a, .10, -3.5)], "graba", (.95, .92, .86), low=True); k.hit(a, 0, -3.5, 15, .06, -.06, "d")
    k.quad([(-15, .05, 3.5), (15, .05, 3.5), (15, .05, -.02), (-15, .05, -.02)], "graba", (.9, .84, .74), low=True)
    # bakal na nakalatag sa basa pang seksyon, at mga porma
    for i in range(19): x = -10.6 + i * .3; k.cyl((x, .16, .05), (x + k.r.uniform(-.02, .02), .16, 3.3), .009, "metal", KALAWANG, 4)
    for i in range(12): z = .12 + i * .28; k.cyl((-11.2 + k.r.uniform(-.2, .2), .175, z), (-4.8 + k.r.uniform(-.2, .3), .175, z), .009, "metal", KALAWANG, 4)
    for z in (-.03, 3.42): k.solid(-11., .02, z, -5., .26, z + .05, "planks", (.9, .75, .55), low=True)
    for i in range(7): x = -15 + i * 4.5; [k.cyl((x + k.r.uniform(-.2, .2), y - .04, zz), (x + .02, y + k.r.uniform(.25, .5), zz + .1), .009, "metal", KALAWANG, 4) for zz in (-.05,)]
    for i in range(16): z = .7 + (i % 4) * .05; yy = .07 + (i // 4) * .03; k.cyl((-4.2, yy, z), (1.9 + k.r.uniform(-.3, .3), yy, z), .011, "metal", KALAWANG, 4)   # nakatalaksang bakal
    k.hit(-4.2, 0, .65, 1.9, .2, .9, "m")
    bunton(k, 5.6, 1.7, 1.75, 1.25, "graba", (.95, .92, .88)); bunton(k, 9.6, 2.0, 1.55, 1.05, "graba", (1.05, .88, .62))
    for i in range(14): a_, b_ = 2.6 + (i % 4) * .42, 2.9; yy = (i // 4) * .15 + .05; k.solid(a_, yy, b_, a_ + .40, yy + .14, b_ + .5, "burlap", (.92, .9, .84), k="d")
    # panghalo ng semento
    x, z = 2.6, 1.3; k.cyl((x - .25, .95, z), (x + .35, 1.25, z), .42, "paint", KAHEL, 12, .30); k.cyl((x + .35, 1.25, z), (x + .62, 1.38, z), .30, "paint", KAHEL, 12, .20); [k.cyl((x + dx, .05, z + dz), (x, .9, z + dz * .6), .03, "metal", (.4, .4, .42), 5) for dx in (-.5, .5) for dz in (-.42, .42)]; [k.cyl((x - .5, .25, z + dz), (x - .5, .25, z + dz * 1.15), .22, "dark", seg=12) for dz in (-.5, .5)]; k.solid(x - .75, .4, z - .2, x - .4, .9, z + .2, "metal", (.3, .32, .36), k="m"); k.hit(x - .7, 0, z - .5, x + .6, 1.4, z + .5, "m")
    # backhoe
    X, Z = 11.6, -1.9
    for dz in (-.95, .95): k.solid(X - 1.5, .06, Z + dz - .25, X + 1.5, .78, Z + dz + .25, "rail", (.32, .30, .28), k="m", low=True); [k.cyl((X + dx, .40, Z + dz + .25 * (1 if dz > 0 else -1)), (X + dx, .40, Z + dz + .29 * (1 if dz > 0 else -1)), .24, "metal", (.35, .33, .3), 12) for dx in (-1.1, -.37, .37, 1.1)]
    k.solid(X - .6, .55, Z - .7, X + .6, .85, Z + .7, "metal", (.3, .3, .3), k="m"); k.solid(X - .2, .85, Z - 1.15, X + 1.9, 1.75, Z + 1.15, "paint", DILAW, k="m", low=True); k.solid(X + 1.2, .85, Z - 1.18, X + 1.95, 1.9, Z + 1.18, "paint", (.20, .20, .21), k="m", low=True)
    k.solid(X - 1.2, .85, Z + .15, X - .2, 1.35, Z + 1.15, "paint", DILAW, k="m", low=True); [k.cube(X + a - .04, 1.35, Z + b - .04, X + a + .04, 2.55, Z + b + .04, "paint", DILAW) for a in (-1.15, -.25) for b in (.2, 1.1)]; k.cube(X - 1.22, 2.55, Z + .13, X - .18, 2.63, Z + 1.17, "paint", DILAW, low=True); k.cube(X - 1.17, 1.4, Z + .24, X - 1.15, 2.5, Z + 1.06, "pane"); k.cube(X - 1.1, 1.4, Z + 1.10, X - .3, 2.5, Z + 1.11, "pane"); k.hit(X - 1.2, 1.35, Z + .13, X - .2, 2.63, Z + 1.17, "m")
    def braso(a, b, w0, w1, c=DILAW):   # kahong braso sa plane ng x-y
        a, b = Vector((*a, 0)), Vector((*b, 0)); d = (b - a).normalized(); n_ = Vector((-d.y, d.x, 0)); q = [a + n_ * w0, b + n_ * w1, b - n_ * w1, a - n_ * w0]; f = [(p.x, p.y, Z - .30) for p in q]; g = [(p.x, p.y, Z - .02) for p in q]; k.quad(f, "paint", c, low=True); k.quad(g[::-1], "paint", c, low=True); [k.quad([f[i], g[i], g[(i + 1) % 4], f[(i + 1) % 4]], "paint", c, low=True) for i in range(4)]
    braso((X - .3, 1.5), (X - 2.2, 3.5), .20, .26); braso((X - 2.2, 3.5), (X - 4.1, 2.9), .26, .16); braso((X - 3.9, 3.15), (X - 4.7, 1.15), .20, .13); k.cyl((X - .8, 1.45, Z - .16), (X - 2.0, 3.0, Z - .16), .06, "metal", (.75, .75, .78), 6); k.cyl((X - 2.3, 3.75, Z - .16), (X - 3.8, 3.4, Z - .16), .05, "metal", (.75, .75, .78), 6)
    for dz in (-.52, .20): k.quad([(X - 4.9, 1.15, Z + dz), (X - 4.3, 1.1, Z + dz), (X - 4.1, .45, Z + dz), (X - 4.6, .10, Z + dz)], "metal", (.3, .29, .28)); k.quad([(X - 4.6, .10, Z + dz), (X - 4.1, .45, Z + dz), (X - 4.3, 1.1, Z + dz), (X - 4.9, 1.15, Z + dz)], "metal", (.3, .29, .28))
    for a, b in (((-4.3, 1.1), (-4.1, .45)), ((-4.1, .45), (-4.6, .10))): q = [(X + a[0], a[1], Z - .52), (X + b[0], b[1], Z - .52), (X + b[0], b[1], Z + .20), (X + a[0], a[1], Z + .20)]; k.quad(q, "metal", (.32, .30, .28)); k.quad(q[::-1], "metal", (.32, .30, .28))
    k.hit(X - 4.9, .1, Z - .5, X - 4.1, 1.15, Z + .2, "m"); k.hit(X - 1.6, 1.9, Z - .32, X - .3, 2.8, Z, "m", True)
    for x, z in ((-14.6, .5), (-14.6, 1.8), (-14.6, 3.1), (14.4, .6), (14.4, 2.), (14.4, -3.1), (-11.6, 3.7), (6.9, -3.2)): baril(k, x, z)
    harangan(k, -13.4, 1.8, 2.4, False); harangan(k, 13.6, -1.6, 2.4, False); diyamante(k, -15.6, 3.6, 0); diyamante(k, 15.6, -3.9, 1, "S"); diyamante(k, -13.5, 3.9, 2)
    k.prop("concrete_road_barrier", -7.8, y, -3.9, 0, 1., 500, solid="c") if False else None
    k.loot((0, .05, 2.2), (-8, .2, -1.8), (12.5, .1, .6))
def poste_k(k, trafo):
    k.cyl((0, 0, 0), (0, 8.8, 0), .17, "concrete", (.86, .85, .82), 8, .10, low=True); k.hit(-.15, 0, -.15, .15, 8.8, .15, "c"); k.cube(-1.05, 8.05, -.05, 1.05, 8.17, .05, "wood", (.6, .5, .4), low=True); k.cyl((-.6, 8.05, 0), (0, 7.5, 0), .015, "metal", (.5, .5, .5), 4); k.cyl((.6, 8.05, 0), (0, 7.5, 0), .015, "metal", (.5, .5, .5), 4)
    for x in (-.95, .0, .95): y = 8.17 if x else 8.8; k.cyl((x, y, 0), (x, y + .10, 0), .05, "paint", (.45, .25, .18), 6); k.cyl((x, y + .10, 0), (x, y + .17, 0), .035, "paint", (.45, .25, .18), 6)
    for y in (6.35, 6.6): k.cyl((0, y, .10), (0, y, .20), .04, "paint", (.85, .85, .82), 6)
    for y in (1.2, 1.4, 1.6): k.cyl((0, y, 0), (0, y + .1, 0), .165, "paint", (.95, .75, .1) if y != 1.4 else (.1, .1, .1), 8)
    k.cyl((.13, 1.7, -.02), (.12, 1.95, -.02), .09, "metal", (.7, .7, .72), 8); k.cyl((-.10, 0, .12), (-.08, 6.3, .10), .02, "dark", seg=4)
    if trafo: k.cyl((.42, 6.9, 0), (.42, 7.75, 0), .24, "steel", (.75, .77, .78), 12, low=True); [k.cyl((.42 + a, 7.75, b), (.42 + a, 7.95, b), .025, "paint", (.45, .25, .18), 5) for a, b in ((-.1, 0), (.1, 0))]; k.cube(.05, 7.2, -.04, .2, 7.3, .04, "metal"); k.cyl((0, 5.6, 0), (0, 5.9, 1.5), .03, "metal", (.6, .6, .62), 6); k.cube(-.09, 5.84, 1.4, .09, 5.93, 1.95, "steel", (.85, .85, .85)); k.quad([(-.07, 5.835, 1.9), (.07, 5.835, 1.9), (.07, 5.835, 1.5), (-.07, 5.835, 1.5)][::-1], "lampglow")
@prefab(256, 24)
def kuryente(k): poste_k(k, False)
@prefab(256, 24)
def kuryente2(k): poste_k(k, True)
# ---- abandonadong sari-sari store
def paskil(k, i, x, y, z, w=.42, d=1, tilt=0.):
    """Isang paskil o (i >= 4) mahabang karatula mula sa tinda_c.jpg, nakaharap sa timog (d=1) o hilaga"""
    if i < 4: u0, u1, v0, v1, h = i * .25 + .004, i * .25 + .246, .004, .246, w
    else: j = i - 4; u0, u1, v1, v0, h = .002, .998, 1 - j * .1875 - .003, 1 - (j + 1) * .1875 + .003, w * .1875
    q = [(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)]; c_, s_ = math.cos(tilt), math.sin(tilt); P_ = [(x + d * (a * c_ - b * s_), y + a * s_ + b * c_, z) for a, b in q]; k.quad(P_, "tinda", uv=[(u0, v0), (u1, v0), (u1, v1), (u0, v1)], low=i >= 4)
def yerobong(k, a, b, m="yero", c=(1, 1, 1), n=5, butas=()):
    """Bubong na yero, hati-hati; a = harap (x0, y, z, x1), b = likod; ang ilang piraso ay wala na o nakalawit"""
    for i in range(n):
        if i in butas: continue
        f0, f1 = i / n, (i + 1) / n + .01; x = lambda f: a[0] + (a[3] - a[0]) * f; j = k.r.uniform(-.03, .05); sag = .22 if k.r.random() < .18 else 0; cc = [v * k.r.uniform(.75, 1.05) for v in c]; q = [(x(f0), a[1] + j - sag, a[2] + k.r.uniform(-.05, .10)), (x(f1), a[1] + j, a[2]), (x(f1), b[1] + j, b[2]), (x(f0), b[1] + j, b[2])]
        k.quad(q, m, cc, low=True); k.quad(q[::-1], "yero", [v * .8 for v in cc])
def sarisari(k, v):
    X0, X1, Z0, Z1, H = -1.8, 1.8, -1.5, 1.2, 2.45; y = .12; wood = v == 1; c = [(.72, .74, .62), (.80, .62, .52)][v - 1]; k.solid(X0 - .1, -.3, Z0 - .1, X1 + .1, y, Z1 + .1, "concrete", (.85, .84, .8), low=True)
    W = dict(t=.07, mo="planks", mi="planks", co=c, ci=(.7, .66, .6), k="w") if wood else dict(t=.14, mo="hollow", mi="hollow", co=(.95, .95, .92), ci=(.8, .8, .78)); bk = (-1.45, .75, y + .92, y + 1.95)
    k.wall("x", X0, X1, Z1, y, H, holes=[bk, (1.0, 1.7, y, y + 2.0)], out=1, **W); k.wall("x", X0, X1, Z0, y, H - .25, holes=[(-.5, .5, y + 1.0, y + 1.75)] if v == 2 else [], out=-1, **W); k.wall("z", Z0, Z1, X0, y, H - .12, holes=[(-.9, .2, y + 1.0, y + 1.8)] if wood else [], out=-1, **W); k.wall("z", Z0, Z1, X1, y, H - .12, holes=[(-1.1, -.2, y, y + 1.95)] if v == 2 else [], out=1, **W)
    # sirang rehas: kalahati na lang ang natira
    for i in range(18):
        x = bk[0] + .05 + i * .122
        if x > -.35 + k.r.uniform(-.15, .1): break
        k.cyl((x, bk[2], Z1), (x + k.r.uniform(-.03, .05), bk[3] - (.4 if k.r.random() < .15 else 0), Z1 + k.r.uniform(-.02, .06)), .006, "metal", KALAWANG, 4)
    k.solid(bk[0] - .1, y + .86, Z1 - .28, bk[1] + .1, y + .92, Z1 + .34, "wood", (.62, .55, .46)); [k.cyl((x, y + .2, Z1 + .05), (x, y + .88, Z1 + .3), .022, "wood", (.6, .5, .4), 4) for x in (bk[0], bk[1])]
    # bubong na kinakalawang, may butas; nakalaylay na habong
    yerobong(k, (X0 - .3, H + .05, Z1 + .15, X1 + .3), (0, H - .30, Z0 - .35), "roof", (.62, .42, .32), 6, (4,) if wood else (1,)); yerobong(k, (X0 - .2, H - .42, Z1 + 1.35, X1 + .1), (0, H - .02, Z1 + .05), "yero", (.78, .62, .5), 5, (3,) if v == 2 else ())
    k.hit(X0 - .3, H - .25, Z0 - .35, X1 + .3, H + .05, Z1 + .15, "m"); [k.solid(x - .035, 0, Z1 + 1.18, x + .035, H - .42, Z1 + 1.25, "wood", (.6, .5, .4), low=True) for x in ((X0 - .05, X1 - .05) if wood else (X0 - .05,))]
    if v == 2: k.cyl((X1 - .1, 0, Z1 + 1.5), (X1 - .5, 1.1, Z1 + .9), .035, "wood", (.6, .5, .4), 4)   # natumbang poste
    i = {1: 4, 2: 5}[v]; paskil(k, i, -.1, H + .30, Z1 + .12, 3.5, tilt=[.0, -.035][v - 1]); k.cube(X0, H + .0, Z1 + .06, X1 - .1, H + .60, Z1 + .10, "wood", (.5, .42, .34), low=True); paskil(k, i, -.1, H + .30, Z1 + .045, 3.5, -1) if False else None
    paskil(k, 0, 1.36, y + 1.45, Z1 + .13, .42, tilt=.12) if False else None; paskil(k, 0, -.95, y + 1.45, Z1 + .06, .40, tilt=-.10); paskil(k, 1, -1.60, y + .50, Z1 + .085, .38, tilt=.05); paskil(k, 2, -.35, y + .46, Z1 + .085, .42, tilt=-.04); paskil(k, 3, .42, y + .50, Z1 + .085, .36, tilt=.09)
    # loob: mga istanteng halos walang laman
    for yy in (.45, .95, 1.45):
        t = k.r.uniform(-.10, .10) if yy == .95 else 0; q0, q1 = y + yy, y + yy + t; k.quad([(X0 + .15, q0, Z0 + .42), (1.0, q1, Z0 + .42), (1.0, q1, Z0 + .10), (X0 + .15, q0, Z0 + .10)], "wood", (.62, .54, .44)); k.quad([(X0 + .15, q0 - .03, Z0 + .10), (1.0, q1 - .03, Z0 + .10), (1.0, q1 - .03, Z0 + .42), (X0 + .15, q0 - .03, Z0 + .42)], "wood", (.5, .44, .36)); k.quad([(X0 + .15, q0 - .03, Z0 + .42), (1.0, q1 - .03, Z0 + .42), (1.0, q1, Z0 + .42), (X0 + .15, q0, Z0 + .42)], "wood", (.6, .52, .42))
        for n in range(3): x = k.r.uniform(X0 + .3, .8); h = k.r.uniform(.10, .22); k.cyl((x, q0 + t * .5, Z0 + .26), (x, q0 + t * .5 + h, Z0 + .26), .035, "paint", k.r.choice([(.5, .12, .1), (.12, .28, .4), (.55, .45, .15), (.6, .6, .56)]), 7)
    k.hit(X0 + .12, y, Z0 + .07, 1.02, y + 1.5, Z0 + .44, "w", True)
    # kalat sa harap at sa loob
    k.prop("plastic_monobloc_chair_01", -1.3, 0, Z1 + 1.9, 2.2, 1., 900, solid="w") if wood else k.prop("wooden_crate_01", -1.3, 0, Z1 + .75, .3, .9, 500, solid="w"); k.prop("plastic_crate_01", .3, 0, Z1 + .75, .5, 1., 500, solid="w"); k.prop("plastic_crate_02", X0 - .55, 0, .3, 1.2, 1., 500, solid="w"); k.prop("trashbag", X1 + .45, 0, .6, .8, 1., 500); k.prop("cardboard_box_01", 1.2, y, -.9, .7, .8, 300); k.prop("trashbag", -1.0, y, .3, 2., .8, 400)
    for n in range(9): x, z = k.r.uniform(-1.8, 1.8), Z1 + k.r.uniform(.5, 2.4); a = k.r.uniform(0, 6.28); k.cyl((x, .035, z), (x + math.cos(a) * .22, .035, z + math.sin(a) * .22), .03, "paint", k.r.choice([(.12, .22, .12), (.25, .16, .08), (.5, .5, .48)]), 6)   # bote
    for n in range(7): x, z = k.r.uniform(-2.2, 2.2), k.r.uniform(Z1 + .4, Z1 + 2.4); a = k.r.uniform(0, 3.1); L, w = k.r.uniform(.4, 1.2), .09; ca, sa = math.cos(a), math.sin(a); q = [(x - ca * L / 2 - sa * w / 2, .03, z - sa * L / 2 + ca * w / 2), (x + ca * L / 2 - sa * w / 2, .04, z + sa * L / 2 + ca * w / 2), (x + ca * L / 2 + sa * w / 2, .04, z + sa * L / 2 - ca * w / 2), (x - ca * L / 2 + sa * w / 2, .03, z - sa * L / 2 - ca * w / 2)]; k.quad(q, "planks", (.6, .54, .46))
    k.loot((-.6, y, -.5), (.6, y, .4), (0, y + .92, Z1 + .05) if wood else (-1.2, y, .6))
@prefab(512, 40)
def sarisari1(k): sarisari(k, 1)
@prefab(512, 40)
def sarisari2(k): sarisari(k, 2)
def main():
    dry = "--dry" in sys.argv; names = [a for a in sys.argv[1:] if a != "--dry"] or list(P); f = "/tmp/isla/prefabs.json"; D = json.load(open(f)) if os.path.exists(f) else {}
    for n in names:
        reset(); 
        import props as PR; PR._scene.clear(); PR._cache.clear(); k = Kit(n); fn, res, spp = P[n]; fn(k); harang(k); patong(k); D = json.load(open(f)) if os.path.exists(f) else {}; D[n] = dict(boxes=k.box_, loot=k.loot_) if dry else finish(k, res, spp); json.dump(D, open(f + ".tmp", "w")); os.replace(f + ".tmp", f)
    if dry: return
    import glob; keys = sorted({k for k in PR.USED if k != "pane"} | {l.strip() for l in open("/tmp/isla/props.txt")} if os.path.exists("/tmp/isla/props.txt") else {k for k in PR.USED if k != "pane"}); open("/tmp/isla/props.txt", "w").write("\n".join(keys))
if __name__ == "__main__": main()
