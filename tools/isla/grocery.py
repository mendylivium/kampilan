"""Mga tindahan at kainan sa bayan: Madali, Betamart, Puregreen, MangRonalds, Beelijins. Kathang-isip ang mga pangalan; ang mga karatula at paninda ay galing sa tatak.py."""
from kit import *
MAG, RED, BLU, YEL, GRN, PUT, CRM = (.46, .015, .22), (.64, .012, .014), (.012, .045, .32), (.98, .60, .012), (.006, .145, .03), (.86, .86, .84), (.84, .78, .64)   # linear
KRT, ABO, ITM, INX = (.42, .28, .15), (.42, .43, .45), (.05, .05, .055), (.56, .58, .60)
def larawan(k, m, n, px, c, w, h, face="S", lift=.012, low=False):
    """Bahagi ng larawan (x, y, lapad, taas sa pixel) sa isang patag; w = lapad, h = taas sa metro"""
    x, y, z = c; a, b = w / 2, h / 2; u0, u1, v0, v1 = (px[0] + 2) / n, (px[0] + px[2] - 2) / n, 1 - (px[1] + px[3] - 2) / n, 1 - (px[1] + 2) / n
    q = {"S": [(x - a, y - b, z + lift), (x + a, y - b, z + lift), (x + a, y + b, z + lift), (x - a, y + b, z + lift)], "N": [(x + a, y - b, z - lift), (x - a, y - b, z - lift), (x - a, y + b, z - lift), (x + a, y + b, z - lift)], "E": [(x + lift, y - b, z + a), (x + lift, y - b, z - a), (x + lift, y + b, z - a), (x + lift, y + b, z + a)], "W": [(x - lift, y - b, z - a), (x - lift, y - b, z + a), (x - lift, y + b, z + a), (x - lift, y + b, z - a)]}[face]; k.quad(q, m, uv=[(u0, v0), (u1, v0), (u1, v1), (u0, v1)], low=low)
sagisag = lambda k, i, c, w, face="S", low=False, **kw: larawan(k, "tatak", 4096, (i * 640, 2860, 640, 640), c, w, w, face, low=low, **kw)
paskil = lambda k, i, c, w=.6, face="S", **kw: larawan(k, "tatak", 4096, (i * 590, 3503, 590, 590), c, w, w, face, **kw)
def istante(k, ax, a0, a1, at, y, sides=(-1, 1), tier=5, c=PUT, cap=None, dulo=None):
    """Istante ng paninda sa kahabaan ng ax; sides = saan nakaharap"""
    P = (lambda u, v, h: (u, v, at + h)) if ax == "x" else (lambda u, v, h: (at + h, v, u)); H = .29; top = y + .12 + tier * H; L = a1 - a0
    lo, hi = (-.34 if -1 in sides else -.02), (.34 if 1 in sides else .02); e = (.42 if len(sides) == 2 else .42)
    b = lambda u0, v0, h0, u1, v1, h1, m, cc, **kw: k.cube(*P(u0, v0, h0), *P(u1, v1, h1), m, cc, **kw)
    b(a0, y, lo - .05 * (-1 in sides), a1, y + .12, hi + .05 * (1 in sides), "panel", ABO); b(a0 - .03, y, lo - .06 * (-1 in sides), a0, top + .05, hi + .06 * (1 in sides), "panel", c); b(a1, y, lo - .06 * (-1 in sides), a1 + .03, top + .05, hi + .06 * (1 in sides), "panel", c); b(a0, top, lo, a1, top + .05, hi, "panel", cap or c)
    for s_ in sides:
        h = s_ * .34
        for t in range(tier):
            v = y + .12 + t * H; row = k.r.randrange(10); u0 = k.r.random(); du = L / 4.24; v1, v0 = 1 - (row * 140 + 1) / 2048, 1 - (row * 140 + 139) / 2048; q = [P(a0, v, h), P(a1, v, h), P(a1, v + H, h), P(a0, v + H, h)]; uv = [(u0, v0), (u0 + du, v0), (u0 + du, v1), (u0, v1)]
            if (s_ > 0) != (ax == "x"): q = [q[1], q[0], q[3], q[2]]
            k.quad(q, "paninda", uv=uv); b(a0, v - .012, h, a1, v + .024, h + s_ * .075, "panel", PUT)
    k.hit(*P(a0 - .03, y, lo - .07 * (-1 in sides)), *P(a1 + .03, top + .05, hi + .07 * (1 in sides)), "m")
    if dulo is not None: larawan(k, "tatak", 4096, (dulo * 590, 3503, 590, 590), P(a1 + .03, y + 1.0, (lo + hi) / 2), .62, .62, "E" if ax == "x" else "S"); larawan(k, "tatak", 4096, (((dulo + 2) % 5) * 590, 3503, 590, 590), P(a0 - .03, y + 1.0, (lo + hi) / 2), .62, .62, "W" if ax == "x" else "N")
def ref(k, ax, a0, n, at, y, d, c):
    """Mga ref ng inumin na nakasandal sa pader (at); d = direksyon ng harap"""
    P = (lambda u, v, h: (u, v, at + h * d)) if ax == "x" else (lambda u, v, h: (at + h * d, v, u)); W = 1.1; a1 = a0 + n * W; k.solid(*P(a0, y, 0), *P(a1, y + 2.1, .7), "panel", ITM, k="m"); k.cube(*P(a0, y + 1.78, .7), *P(a1, y + 2.1, .73), "panel", c); k.cube(*P(a0, y, .7), *P(a1, y + .34, .72), "panel", ABO)
    f = ("S" if d > 0 else "N") if ax == "x" else ("E" if d > 0 else "W")
    for i in range(n): larawan(k, "paninda", 2048, (k.r.randrange(4) * 512, 1400, 512, 648), P(a0 + (i + .5) * W, y + 1.06, .70), W, 1.42, f)
def freezer(k, x, z, y, ew=True, c=BLU):
    a, b = (.75, .36) if ew else (.36, .75); k.solid(x - a, y + .06, z - b, x + a, y + .82, z + b, "panel", PUT, k="m"); k.cube(x - a + .05, y, z - b + .05, x + a - .05, y + .06, z + b - .05, "dark"); k.cube(x - a - .012, y + .30, z - b - .012, x + a + .012, y + .52, z + b + .012, "panel", c, skip="UD"); k.cube(x - a, y + .82, z - b, x + a, y + .87, z + b, "panel", ABO); k.cube(x - a + .06, y + .87, z - b + .06, x + a - .06, y + .885, z + b - .06, "pane")
def kahero(k, x, z, y, c, d=1):
    """Kaha: mesa sa kahabaan ng z, may makina at kendi"""
    k.solid(x - .3, y, z - .95, x + .3, y + .88, z + .95, "panel", c, k="w"); k.cube(x - .34, y + .88, z - 1., x + .34, y + .93, z + 1., "panel", INX); k.cube(x - .22, y + .93, z - .85, x + .22, y + .94, z + .1, "dark"); k.cube(x - .16, y + .93, z + .38, x + .18, y + 1.03, z + .78, "panel", ITM); k.cube(x - .02, y + 1.06, z + .42, x + .02, y + 1.34, z + .76, "panel", ITM); k.cyl((x, y + 1.0, z + .59), (x, y + 1.1, z + .59), .03, "dark", seg=6)
    k.cube(x - .04, y + .93, z + .86, x + .04, y + 1.5, z + .94, "panel", INX); larawan(k, "paninda", 2048, (0, 9 * 140, 700, 140), (x + d * .3, y + .62, z - .1), 1.5, .3, "E" if d > 0 else "W")
def karton(k, x, z, y, n=3, s=.46):
    for i in range(n): w = s * k.r.uniform(.8, 1.) / 2; h = s * .72; ox, oz = k.r.uniform(-.04, .04), k.r.uniform(-.04, .04); k.solid(x + ox - w, y + i * h, z + oz - w, x + ox + w, y + (i + 1) * h - .004, z + oz + w, "panel", [v * k.r.uniform(.85, 1.1) for v in KRT], k="w"); k.cube(x + ox - w - .003, y + i * h, z + oz - .03, x + ox + w + .003, y + (i + 1) * h - .001, z + oz + .03, "panel", (.55, .42, .26))
def salamin(k, x0, x1, y0, y1, z, c, basag=False, n=2):
    """Salamin sa harap; kung basag ay puwedeng lusutan"""
    f = .05
    for a in (x0, x1 - f): k.cube(a, y0, z - .05, a + f, y1, z + .05, "panel", c)
    for b in (y0, y1 - f): k.cube(x0 + f, b, z - .05, x1 - f, b + f, z + .05, "panel", c)
    if not basag:
        for i in range(1, n): x = x0 + (x1 - x0) * i / n; k.cube(x - .025, y0 + f, z - .04, x + .025, y1 - f, z + .04, "panel", c)
        q = [(x0 + f, y0 + f, z), (x1 - f, y0 + f, z), (x1 - f, y1 - f, z), (x0 + f, y1 - f, z)]; k.quad(q, "glass"); k.quad([q[1], q[0], q[3], q[2]], "glass"); k.hit(x0, y0, z - .04, x1, y1, z + .04, "m", True); return
    a, b, cc, d = x0 + f, x1 - f, y0 + f, y1 - f
    for i in range(9): u = a + (b - a) * i / 9; w = (b - a) / 9; h = k.r.uniform(.05, .28); q = [(u, cc, z), (u + w, cc, z), (u + w * k.r.uniform(.3, .7), cc + h, z), (u + w * .3, cc + h * .8, z)]; k.quad(q, "pane"); k.quad([q[1], q[0], q[3], q[2]], "pane"); h = k.r.uniform(.05, .35); q = [(u + w, d, z), (u, d, z), (u + w * .4, d - h, z), (u + w * .6, d - h * .9, z)]; k.quad(q, "pane"); k.quad([q[1], q[0], q[3], q[2]], "pane")
    for i in range(14): u, v = k.r.uniform(a, b), z + k.r.uniform(-.7, .9); r = k.r.uniform(.03, .09); y = .162; k.quad([(u - r, y, v + r), (u + r, y, v + r * .4), (u + r * .5, y, v - r), (u - r * .6, y, v - r * .7)], "pane")
def ilaw(k, x, z, H, p=1., L=1.2, ew=True):
    a, b = (L / 2, .07) if ew else (.07, L / 2); k.cube(x - a - .03, H - .06, z - b - .03, x + a + .03, H, z + b + .03, "panel", PUT); k.cube(x - a, H - .075, z - b, x + a, H - .06, z + b, "lampglow"); k.lamps.append((x, H - .55, z, p * 1.9))   # mas mababa ang ilaw sa bake para hindi masunog ang kisame
def balat(k, X, Z0, Z1, H, i, bays, pader, guhit, gilid, likod=(), tagiliran=(), kan=1.5, cc=None):
    """Kabuuan ng tindahan. bays = (x0, x1, uri) sa harap: pinto / salamin / basag; i = hilera ng karatula. Ibinabalik ang taas ng sahig"""
    y = .15; k.solid(-X - .2, -.6, Z0 - .2, X + .2, y, Z1 + kan + .1, "concrete", (.9, .9, .88), low=True, mats={"U": ("concrete", (.85, .85, .83))}); k.quad([(-X, y + .006, Z1), (X, y + .006, Z1), (X, y + .006, Z0), (-X, y + .006, Z0)], "baldosa", (1., .985, .95)); K_ = dict(mo="pinta", co=pader, mi="pinta", ci=PUT, t=.18, k="c"); vt = y + 2.45
    k.wall("x", -X, X, Z1, y, H, holes=[(a, b, y if q == "pinto" else y + .42, vt) for a, b, q in bays], out=1, **K_); k.wall("x", -X, X, Z0, y, H, holes=likod, out=-1, **K_); k.wall("z", Z0, Z1, -X, y, H, holes=[h[1:] for h in tagiliran if h[0] < 0], out=-1, **K_); k.wall("z", Z0, Z1, X, y, H, holes=[h[1:] for h in tagiliran if h[0] > 0], out=1, **K_)
    for a, b, q in bays:
        if q != "pinto": salamin(k, a, b, y + .42, vt, Z1, cc or ABO, q == "basag"); continue
        for u in (a, b - .06): k.cube(u, y, Z1 - .11, u + .06, vt, Z1 + .11, "panel", cc or ABO)
        k.cube(a, vt - .06, Z1 - .11, b, vt, Z1 + .11, "panel", cc or ABO)   # pintong salamin na naiwang bukas
        for u, s_ in ((a, -1), (b, 1)):
            w = (b - a) / 2 - .06; q0, q1 = (u - w, u) if s_ < 0 else (u, u + w); z = Z1 + .16; [k.cube(e, y + .02, z - .02, e + .05, vt - .1, z + .02, "panel", cc or ABO) for e in (q0, q1 - .05)]; [k.cube(q0, e, z - .02, q1, e + .07, z + .02, "panel", cc or ABO) for e in (y + .02, vt - .17)]; g = [(q0 + .05, y + .09, z), (q1 - .05, y + .09, z), (q1 - .05, vt - .17, z), (q0 + .05, vt - .17, z)]; k.quad(g, "glass"); k.quad([g[1], g[0], g[3], g[2]], "glass"); k.cyl((q0 + .1 if s_ > 0 else q1 - .1, y + .85, z + .05), (q0 + .1 if s_ > 0 else q1 - .1, y + 1.35, z + .05), .016, "panel", INX, 5)
    # guhit ng kulay sa paligid
    k.cube(-X - .1, y + 2.55, Z0 - .1, X + .1, y + 2.8, Z1 + .1, "pinta", guhit, skip="UDS", low=True); k.cube(-X - .1, y, Z0 - .1, X + .1, y + .35, Z1 + .1, "pinta", gilid, skip="UDSN" + ("W" if any(h[0] < 0 and h[3] < .5 for h in tagiliran) else ""), low=True)
    for s_ in (-1, 1): k.cube(s_ * (X - .115), H - .62, Z0 + .1, s_ * (X - .09), H - .34, Z1 - .1, "panel", guhit); k.cube(s_ * (X - .12), H - .67, Z0 + .1, s_ * (X - .09), H - .62, Z1 - .1, "panel", gilid)
    # kisame, bubong, parapet
    k.solid(-X - .09, H, Z0 - .09, X + .09, H + .2, Z1 + .09, "concrete", (.8, .8, .78), low=True, mats={"D": ("panel", (.80, .80, .78))}); pt = H + .75
    for q in ((-X - .09, Z0 - .09, X + .09, Z0 + .09), (-X - .09, Z0 + .09, -X + .09, Z1 - .09), (X - .09, Z0 + .09, X + .09, Z1 - .09), (-X - .09, Z1 - .09, X + .09, Z1 + .09)): k.solid(q[0], H + .2, q[1], q[2], pt, q[3], "pinta", pader, k="c", low=True)
    # habong na may karatula: buong lapad ang larawan (4096 x 420)
    w = 2 * X + .5; h = w * 420 / 4096; b0 = max(y + 2.62, H + .55 - h * .62); k.solid(-w / 2, b0, Z1 + .09, w / 2, b0 + h, Z1 + kan, "panel", guhit, k="m", low=True, mats={"D": ("panel", (.8, .8, .78)), "U": ("panel", ABO)}); larawan(k, "tatak", 4096, (0, i * 420, 4096, 420), (0, b0 + h / 2, Z1 + kan), w, h, "S", low=True)
    for x in (-X * .55, X * .55): ilaw(k, x, Z1 + kan * .55, b0, .5)
    # aircon, tubo ng ulan, at paso sa gilid
    for q in (Z0 + 1.6, Z0 + 2.9): k.solid(X + .12, y + 1.9 + .95, q - .42, X + .46, y + 2.45 + .95, q + .42, "panel", PUT, k="m"); k.cyl((X + .47, y + 3.12, q), (X + .455, y + 3.12, q), .22, "dark", seg=12); k.cube(X + .1, y + 2.8, q - .3, X + .46, y + 2.85, q + .3, "panel", ABO)
    k.cyl((-X - .15, y, Z0 + .3), (-X - .15, H + .3, Z0 + .3), .05, "panel", PUT, 6)
    for x in (-X + .5, X - .5): k.cyl((x, y, Z1 + kan - .25), (x, y + .85, Z1 + kan - .25), .07, "panel", YEL, 8); k.hit(x - .07, y, Z1 + kan - .32, x + .07, y + .85, Z1 + kan - .18, "m")
    k.wc = getattr(k, "wc", 0); return y
def likurang_pinto(k, Z0, a, b, y): k.door("x", Z0, a, b, y, 2.1, -1, c=(.35, .38, .40), m="metal")
def tore(k, i, x, z, h=5.6, w=1.9, c=RED):
    """Karatulang nasa poste, dalawang mukha"""
    k.solid(x - .32, -.4, z - .32, x + .32, .3, z + .32, "concrete", low=True); k.solid(x - .11, .3, z - .11, x + .11, h - w / 2, z + .11, "panel", ABO, k="m", low=True); k.solid(x - w / 2 - .05, h - w / 2 - .05, z - .14, x + w / 2 + .05, h + w / 2 + .05, z + .14, "panel", c, k="m", low=True); sagisag(k, i, (x, h, z + .14), w, "S", True); sagisag(k, i, (x, h, z - .14), w, "N", True)
def basura(k, x, z, y, c): k.solid(x - .24, y, z - .24, x + .24, y + 1.0, z + .24, "panel", c, k="w"); k.cube(x - .27, y + 1., z - .27, x + .27, y + 1.06, z + .27, "panel", ITM); k.cube(x - .16, y + .72, z + .24, x + .16, y + .88, z + .245, "dark")
def upuan(k, x, z, y, r, c):
    """Upuang plastik; r = saan nakaharap (0 = +z, 1 = +x, 2 = -z, 3 = -x)"""
    dx, dz = [(0, 1), (1, 0), (0, -1), (-1, 0)][r]; k.cube(x - .21, y + .43, z - .21, x + .21, y + .47, z + .21, "panel", c); bx, bz = x - dx * .20, z - dz * .20; a, b = (.21, .02) if dz else (.02, .21); k.cube(bx - a, y + .52, bz - b, bx + a, y + .90, bz + b, "panel", c); [k.cyl((x + p * .18, y, z + q * .18), (x + p * .17, y + (.88 if (p * dx + q * dz) < 0 else .43), z + q * .17), .013, "panel", INX, 4) for p in (-1, 1) for q in (-1, 1)]
    k.hit(x - .2, y, z - .2, x + .2, y + .47, z + .2, "w", True)
def mesa(k, x, z, y, c, w=.72, d=.72, up=((0, .62, 2), (0, -.62, 0)), uc=RED, tray=True):
    k.cube(x - w / 2, y + .72, z - d / 2, x + w / 2, y + .75, z + d / 2, "panel", c); k.cyl((x, y + .02, z), (x, y + .72, z), .04, "panel", INX, 6); k.cube(x - .22, y, z - .22, x + .22, y + .025, z + .22, "panel", ABO); k.hit(x - w / 2, y + .66, z - d / 2, x + w / 2, y + .75, z + d / 2, "w"); k.hit(x - .06, y, z - .06, x + .06, y + .7, z + .06, "m"); [upuan(k, x + a, z + b, y, r, uc) for a, b, r in up]
    if tray and k.r.random() < .7: a, b = k.r.uniform(-.1, .1), k.r.uniform(-.1, .1); k.cube(x + a - .19, y + .75, z + b - .13, x + a + .19, y + .765, z + b + .13, "panel", uc); k.cyl((x + a + .1, y + .765, z + b), (x + a + .1, y + .90, z + b), .034, "panel", PUT, 7, .042); k.cube(x + a - .13, y + .765, z + b - .06, x + a - .01, y + .83, z + b + .06, "panel", YEL)
def bangko(k, x, z0, z1, y, d, c):
    """Mahabang upuang nakasandal sa pader; d = direksyon ng harap sa x"""
    k.solid(x, y, z0, x + d * .5, y + .45, z1, "panel", c, k="w"); k.solid(x, y + .45, z0, x + d * .12, y + 1.05, z1, "panel", [v * .8 for v in c], k="w")
def kusina(k, X, Z0, zc, y, H, c, i, menu, daan=(-1., 0.)):
    """Kaunter, menu sa itaas, at kusina sa likod; daan = butas sa kaunter"""
    L = -X + .1; R = X - .1; a, b = daan
    for q0, q1 in ((L, a), (b, R)): k.solid(q0, y, zc - .32, q1, y + 1.0, zc + .32, "panel", c, k="w"); k.cube(q0, y + 1.0, zc - .36, q1, y + 1.05, zc + .36, "panel", INX); k.cube(q0, y + .42, zc + .32, q1, y + .58, zc + .325, "panel", YEL)
    for x in (L + 1.3, (b + R) / 2, R - 1.1): k.cube(x - .17, y + 1.05, zc - .12, x + .17, y + 1.13, zc + .18, "panel", ITM); k.cube(x - .18, y + 1.15, zc - .02, x + .18, y + 1.42, zc + .02, "panel", ITM); k.cyl((x, y + 1.1, zc), (x, y + 1.18, zc), .025, "dark", seg=5)
    h = 1.18; w = h * 2048 / 760; ym = H - .08 - h / 2; k.solid(L, H - h - .16, zc - .52, R, H - .01, zc - .30, "panel", ITM, k="w"); larawan(k, "tatak", 4096, (menu * 2048, 2100, 2048, 760), (0, ym, zc - .30), w, h); [sagisag(k, i, (s_ * (w / 2 + .75), ym, zc - .30), h) for s_ in (-1, 1)]
    # likod: mesa, kalan, prituhan, at tapal sa pader
    k.solid(L, y, Z0 + .12, -1.2, y + .9, Z0 + .8, "panel", INX); k.solid(2.3, y, Z0 + .12, R, y + .9, Z0 + .8, "panel", INX); k.cube(L, y + 1.9, Z0 + .1, -1.2, y + 2.4, Z0 + .95, "panel", INX); k.hit(L, y + 1.9, Z0 + .1, -1.2, y + 2.4, Z0 + .95, "m")
    for x in np.arange(L + .5, -1.6, .75): k.cube(x - .26, y + .9, Z0 + .2, x + .26, y + .93, Z0 + .7, "dark"); k.cyl((x, y + .93, Z0 + .45), (x, y + 1.08, Z0 + .45), .17, "panel", (.35, .36, .38), 10)
    for x in np.arange(2.6, R - .2, .5): karton(k, float(x), Z0 + .42, y + .9, 1, .36)
    ilaw(k, -X * .5, (Z0 + zc) / 2, H, .9); ilaw(k, X * .5, (Z0 + zc) / 2, H, .9)
def kariton(k, x, z, y, r=1):
    c = (.65, .66, .68); a, b = .27, .42; lo, hi = y + .45, y + .92; C_ = [(-a, -b), (a, -b), (a, b), (-a, b)]
    for i in range(4):
        p, q = C_[i], C_[(i + 1) % 4]; [k.cyl((x + p[0] * f, v, z + p[1] * f), (x + q[0] * f, v, z + q[1] * f), .008 if n else .014, "panel", c, 4) for n, (v, f) in enumerate(((hi, 1.), (lo + .32, .95), (lo + .16, .9), (lo, .85)))]
        for t in range(5): f = t / 5; u, w = p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f; k.cyl((x + u * .85, lo, z + w * .85), (x + u, hi, z + w), .005, "panel", c, 3)
        k.cyl((x + p[0] * .8, y + .05, z + p[1] * .85), (x + p[0] * .85, lo, z + p[1] * .85), .012, "panel", c, 4); k.cyl((x + p[0] * .8 - .015, y + .05, z + p[1] * .85), (x + p[0] * .8 + .015, y + .05, z + p[1] * .85), .05, "dark", seg=7)
    k.cyl((x - a, hi + .08, z + b + .1), (x + a, hi + .08, z + b + .1), .017, "panel", GRN, 6); k.hit(x - a, y, z - b, x + a, hi, z + b, "m", True)
def lagay(prefab):
    @prefab(1024)
    def madali(k):
        X, Z0, Z1, H = 5., -6., 5., 3.5; y = balat(k, X, Z0, Z1, H, 0, [(-4.6, -1.5, "salamin"), (-1.1, 1.1, "pinto"), (1.5, 4.6, "basag")], PUT, MAG, MAG, likod=[(3.2, 4.2, .15, 2.25), (-3.6, -2.2, 2.4, 3.0)]); likurang_pinto(k, Z0, 3.2, 4.2, y); k.window("x", Z0, -3.6, -2.2, 2.4, 3.0, "grill", -1)
        k.wall("x", -X + .09, X - .09, -3.6, y, H, .12, [(-3.9, -2.7, y, y + 2.1)], 0, mi="pinta", ci=PUT)   # bodega sa likod
        for x in (-2.9, -.9, 1.1): istante(k, "z", -2.4, 2.0, x, y, c=PUT, cap=MAG, dulo=(1, 0, 3)[int(x + 3) // 2])
        ref(k, "z", -3.2, 4, X - .09, y, -1, MAG); istante(k, "z", -2.3, 3.6, -X + .11, y, sides=(1,), cap=MAG); kahero(k, 3.0, 3.1, y, MAG, -1); freezer(k, -3.3, 4.35, y, True, MAG)
        for x, z, n in ((-1.4, -5.4, 4), (-.8, -5.3, 3), (.2, -5.5, 5), (1.0, -5.3, 2), (-4.4, -5.4, 4), (2.2, -4.1, 3), (4.3, 1.9, 2), (-4.4, -4.2, 2)): karton(k, x, z, y, n)
        for x in (-2.9, .1, 3.): ilaw(k, x, 2.6, H, 1.); ilaw(k, x, -1.4, H, 1.)
        ilaw(k, 0, -4.8, H, .8); sagisag(k, 0, (0, 2.95, -3.54), .9); paskil(k, 1, (-4.0, 1.5, Z1 + .02), .8, lift=.03); k.loot((-1.9, y, 0.), (.1, y, -1.6), (3., y, .8), (2.1, y, -5.), (-3.2, y, -4.6), (-3.9, y, 1.), (0, y, 4.2))
    @prefab(1024)
    def betamart(k):
        X, Z0, Z1, H = 4.3, -5., 4., 3.4; y = balat(k, X, Z0, Z1, H, 1, [(-3.9, -.6, "salamin"), (-.2, 1.7, "pinto"), (2.1, 3.9, "salamin")], PUT, RED, BLU, likod=[(-3.6, -2.6, .15, 2.25)]); likurang_pinto(k, Z0, -3.6, -2.6, y)
        k.wall("x", -X + .09, X - .09, -3.2, y, H, .12, [(-1.7, -.6, y, y + 2.1)], 0, mi="pinta", ci=PUT)
        for x in (-1.9, .3): istante(k, "z", -1.6, 1.6, x, y, c=PUT, cap=RED, dulo=(0, 2)[x > 0])
        ref(k, "z", -3.1, 3, -X + .09, y, 1, BLU); istante(k, "z", .4, 3.4, -X + .11, y, sides=(1,), cap=RED); istante(k, "z", -3., -.2, X - .11, y, sides=(-1,), cap=RED); kahero(k, 2.6, 2.1, y, RED, -1); k.solid(3.75, y, .9, 4.2, y + 2., 3.3, "panel", BLU, k="w"); larawan(k, "paninda", 2048, (900, 140, 1100, 420), (3.75, y + 1.2, 2.1), 2.3, .88, "W")
        for x, z, n in ((.6, -4.4, 4), (1.3, -4.3, 5), (2.2, -4.5, 3), (3.4, -4.3, 4), (3.5, -3.6, 2), (-3.9, -3.7, 2)): karton(k, x, z, y, n)
        freezer(k, 3.1, Z1 + .75, y, True, RED); ilaw(k, -2.2, 1.8, H); ilaw(k, 2.0, 1.8, H); ilaw(k, -1., -1.8, H); ilaw(k, 2.4, -1.8, H); ilaw(k, 1., -4.1, H, .7); sagisag(k, 1, (1.6, 2.85, -3.14), .95); k.loot((-.8, y, .2), (1.6, y, -1.), (-.8, y, 2.8), (3.4, y, .3), (0, y, -4.), (-3.1, y, -3.9))
    @prefab(1024)
    def puregreen(k):
        X, Z0, Z1, H = 8.2, -8., 6.5, 4.4; y = balat(k, X, Z0, Z1, H, 2, [(-7.7, -5., "salamin"), (-4.6, -2.4, "pinto"), (-2., .6, "salamin"), (1., 3.6, "basag"), (4., 6.2, "pinto")], (.80, .82, .74), GRN, YEL, likod=[(5.6, 7.2, .15, 2.5), (-6., -4., 3., 3.6), (-2., 0., 3., 3.6)], tagiliran=[(-1, -6.8, -5.8, .15, 2.25)], kan=2.4); k.door("z", -X, -6.8, -5.8, y, 2.1, -1, c=(.35, .38, .40), m="metal"); [k.window("x", Z0, a, a + 2., 3., 3.6, "grill", -1) for a in (-6., -2.)]
        k.wall("x", -X + .09, X - .09, -5.2, y, H, .14, [(-1., .6, y, y + 2.3), (5.2, 6.4, y, y + 2.2)], 0, mi="pinta", ci=PUT)
        for j, x in enumerate((-5.3, -3.0, -.7, 1.6, 3.9)): istante(k, "z", -3.6, 1.2, x, y, c=PUT, cap=GRN if j % 2 else YEL, dulo=(3, 0, 1, 3, 0)[j])
        ref(k, "x", -7.6, 6, -5.13, y, 1, GRN); ref(k, "z", -3.4, 5, X - .09, y, -1, GRN); istante(k, "z", -2.4, 5.8, -X + .11, y, sides=(1,), tier=6, cap=GRN)
        for j, x in enumerate((-1.2, .6, 2.4)): kahero(k, x, 3.7, y, GRN, 1); k.cyl((x + .0, y + 1.5, 4.6), (x + .0, y + 2.0, 4.6), .02, "dark", seg=5); k.cube(x - .18, y + 1.75, 4.55, x + .18, y + 2.1, 4.65, "panel", YEL)
        for j in range(3): kariton(k, -6.4 + j * .7, 5.6, y)
        for x, z in ((6.4, 3.2), (7.1, 3.2), (6.4, 4.1), (7.1, 4.1)):   # mga sako ng bigas
            for q in range(4): a = k.r.uniform(-.05, .05); k.cube(x - .32 + a, y + q * .17, z - .42, x + .32 + a, y + q * .17 + .16, z + .42, "burlap", (1., .95, .82))
            k.hit(x - .32, y, z - .42, x + .32, y + .68, z + .42, "d")
        larawan(k, "tatak", 4096, (3 * 590, 3503, 590, 590), (X - .09, y + 1.9, 3.6), .9, .9, "W")
        for i in range(16): karton(k, -7.4 + (i % 8) * 1.25 + k.r.uniform(-.2, .2), -7.4 + (i // 8) * .9 - (.0 if i < 8 else .1), y, k.r.randint(2, 6)) if i not in (13, 5) else None
        k.solid(2.8, y, -7.8, 5.2, y + .16, -6.6, "wood", (.8, .7, .5)); [karton(k, 3.1 + (i % 4) * .55, -7.4 + (i // 4) * .5, y + .16, 3, .52) for i in range(8)]
        for x in (-6.2, -1.9, 2.7, 6.2):
            for z in (-2.6, .4, 4.2): ilaw(k, x, z, H, 1.25)
        ilaw(k, -4., -6.6, H, 1.); ilaw(k, 3., -6.6, H, 1.); sagisag(k, 2, (3.2, 3.2, -5.13), 1.6); [paskil(k, q, (x, 3.45, -5.13), .9) for x, q in ((-6., 0), (6.9, 1))]; larawan(k, "tatak", 4096, (3230, 2890, 836, 270), (-3.5, y + 2.9, Z1 + .09), 1.6, .3); larawan(k, "tatak", 4096, (3230, 3195, 836, 270), (5.1, y + 2.9, Z1 + .09), 1.6, .3); tore(k, 2, X + 1.3, Z1 + 2.6, 6.4, 2.2, GRN)
        k.loot((-4.2, y, -1.), (-1.8, y, -2.8), (.5, y, 0.), (2.8, y, -1.8), (5.4, y, -2.4), (6.2, y, 1.8), (-6.3, y, 2.4), (1.5, y, 5.3), (0, y, -6.), (6.4, y, -6.6), (-7.2, y, -6.0))
    @prefab(1024)
    def mangronalds(k):
        X, Z0, Z1, H = 6., -6., 5., 3.7; y = balat(k, X, Z0, Z1, H, 3, [(-5.5, -1.6, "salamin"), (-1.2, 1.2, "pinto"), (1.6, 5.5, "salamin")], CRM, RED, RED, likod=[(.2, 1.2, .15, 2.25), (3.4, 5., 2.4, 3.)], tagiliran=[(-1, .2, 3.6, .57, 2.6)], cc=RED); likurang_pinto(k, Z0, .2, 1.2, y); k.window("x", Z0, 3.4, 5., 2.4, 3., "grill", -1); k.window("z", -X, .2, 3.6, .57, 2.6, "open", -1, fr=(.64, .02, .02))
        kusina(k, X, Z0, -2.2, y, H, RED, 3, 0, daan=(-5.9, -4.7)); bangko(k, X - .1, -.9, 4.4, y, -1, RED)
        for z in (-.2, 1.5, 3.2): mesa(k, 4.7, z, y, CRM, up=((-.62, 0, 1),), uc=YEL)
        for x, z in ((-4., 3.4), (-4., 1.1), (-2.2, 3.4), (2.4, 3.3), (2.4, .9), (-1.9, .7)): mesa(k, x, z, y, CRM, uc=RED if x < 0 else YEL)
        basura(k, -5.5, -.7, y, RED); basura(k, 1.6, 4.5, y, RED); ilaw(k, -3.4, 2.2, H, 1.1); ilaw(k, 0, 1.6, H, 1.); ilaw(k, 3.6, 2.2, H, 1.1); ilaw(k, 0, -.8, H, .7); larawan(k, "tatak", 4096, (0, 3 * 420, 4096, 420), (X - .09, 2.4, 1.8), 4.6, .47, "W"); tore(k, 3, X + 1.4, Z1 + 1.9, 6.4, 2.2, RED)
        k.loot((-3.1, y, 2.3), (.3, y, 2.8), (3.5, y, 2.1), (0, y, -.9), (-2.4, y, -3.9), (3.2, y, -4.1), (-5.3, y, -3.4))
    @prefab(1024)
    def beelijins(k):
        X, Z0, Z1, H = 6., -5.6, 5.4, 3.7; y = balat(k, X, Z0, Z1, H, 4, [(-5.5, -3., "salamin"), (-2.6, -.4, "pinto"), (0., 2.6, "salamin"), (3., 5.5, "basag")], PUT, RED, YEL, likod=[(-1., 0., .15, 2.25)], tagiliran=[(1, .4, 3.6, .57, 2.6)], cc=PUT); likurang_pinto(k, Z0, -1., 0., y); k.window("z", X, .4, 3.6, .57, 2.6, "open", 1, fr=(.86, .86, .84))
        kusina(k, X, Z0, -1.9, y, H, RED, 4, 1, daan=(4.6, 5.8)); bangko(k, -X + .1, -.6, 4.8, y, 1, YEL)
        for z in (.1, 1.8, 3.5): mesa(k, -4.7, z, y, PUT, up=((.62, 0, 3),), uc=RED)
        for x, z in ((.9, 3.7), (.9, 1.3), (2.7, 3.7), (2.7, 1.3), (4.5, 2.6)): mesa(k, x, z, y, PUT, uc=RED if x != 2.7 else YEL)
        basura(k, 5.4, -.6, y, YEL); basura(k, -3.4, 4.8, y, RED); ilaw(k, -3.4, 2.4, H, 1.1); ilaw(k, 0, 1.6, H, 1.); ilaw(k, 3.6, 2.4, H, 1.1); ilaw(k, 0, -.6, H, .7); larawan(k, "tatak", 4096, (0, 4 * 420, 4096, 420), (-X + .09, 2.5, 2.), 4.6, .47, "E"); tore(k, 4, -X - 1.4, Z1 + 1.9, 6.4, 2.2, RED)
        k.loot((-2.6, y, 2.6), (1.8, y, 2.5), (4.2, y, 4.4), (-1.2, y, .2), (-3., y, -3.6), (1.6, y, -3.7), (5.2, y, -3.2))
