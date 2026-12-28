"""Pintura at decals ng jeepney at tricycle. python3 tools/sasakyan/pinta.py -> assets/textures/{jeep,trike}*_c/_n/_orm.jpg

Dito palitan ang mga nakasulat. Ang mga sukat (metro) ay kapareho ng sa hugis.py.
Mga font: Lobster, Bungee, Alfa Slab One, Rye (lahat OFL) mula sa Google Fonts.
"""
import math, os, sys
import cairocffi as C
import cv2
import numpy as np
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures")
N, SS = 2048, 2
S = N * SS
HARAP, PAMILYA, IKLI = "ANAK NI KULOT", "MENDIOLA FAMILY", "KULOT"
RUTA = "SAN PEDRO  •  PANTALAN  •  RESORT  •  ESKWELA"
# kulay: pangunahin, madilim, pampatingkad, bubong
KULAY = [
    ((.05, .20, .66), (.03, .09, .30), (.98, .86, .20), (.16, .47, .86)),   # asul
    ((.72, .06, .06), (.32, .02, .03), (.99, .80, .15), (.80, .12, .10)),   # pula
    ((.03, .42, .20), (.02, .19, .10), (.98, .92, .45), (.10, .55, .28)),   # berde
    ((.93, .50, .04), (.45, .16, .02), (.98, .96, .88), (.96, .66, .10)),   # dilaw-kahel
    ((.36, .08, .46), (.17, .03, .24), (.40, .92, .90), (.50, .18, .62)),   # ube
]
PUTI, ITIM = (.96, .95, .92), (.03, .03, .035)
# parihaba sa atlas: x, y, lapad, taas (px sa 2048)
JEEP = dict(yb=-3.5, yf=3.35, z0=.15, z1=2.45, R=(0, 0, 2048, 688), L=(0, 688, 2048, 688), F=(0, 1384, 658, 643), B=(664, 1384, 658, 643), T=(1330, 1384, 718, 230), sw=(1330, 1622, 170, 200))
TRIKE = dict(yb=-1.25, yf=1.25, z0=.1, z1=2.0, R=(0, 0, 1020, 775), L=(1028, 0, 1020, 775), F=(0, 784, 1020, 775), B=(1028, 784, 1020, 775), T=(0, 1568, 610, 440), sw=(620, 1568, 170, 200))
SWATCH = ["galva", "main", "chrome", "goma", "loob", "upuan", "ilaw", "pula"]


class Papel:
    """Pintura (rgba) at taas (para sa normal map) na magkasabay iginuguhit."""
    def __init__(s, k):
        s.k = k
        s.p = C.ImageSurface(C.FORMAT_ARGB32, S, S); s.c = C.Context(s.p); s.c.scale(SS, SS)
        s.h = C.ImageSurface(C.FORMAT_A8, S, S); s.hc = C.Context(s.h); s.hc.scale(SS, SS)
        s.m = C.ImageSurface(C.FORMAT_A8, S, S); s.mc = C.Context(s.m); s.mc.scale(SS, SS)   # chrome
    def panel(s, r, a0, a1, z0, z1, flip=False):
        """Gumawa ng koordinatang metro sa loob ng parihaba r; flip = pakaliwa ang harap"""
        x, y, w, h = r
        return Panel(s, x, y, w, h, a0, a1, z0, z1, flip)


class Panel:
    def __init__(s, P, x, y, w, h, a0, a1, z0, z1, flip):
        s.P, s.r, s.flip = P, (x, y, w, h), flip
        s.X = (lambda a: x + (a1 - a) / (a1 - a0) * w) if flip else (lambda a: x + (a - a0) / (a1 - a0) * w)
        s.Z = lambda z: y + (z1 - z) / (z1 - z0) * h
        s.u = h / (z1 - z0)
        s.main, s.dark, s.hi, s.roof = P.k
    def path(s, pts, c=None):
        c = c or s.P.c; c.new_path()
        for i, (a, z) in enumerate(pts): (c.move_to if i == 0 else c.line_to)(s.X(a), s.Z(z))
        c.close_path()
    def rrect(s, a0, a1, z0, z1, r=.04, c=None):
        c = c or s.P.c; xa, xb = sorted((s.X(a0), s.X(a1))); ya, yb = s.Z(z1), s.Z(z0); q = min(r * s.u, (xb - xa) / 2, (yb - ya) / 2); c.new_path()
        for cx, cy, t in ((xb - q, ya + q, -90), (xb - q, yb - q, 0), (xa + q, yb - q, 90), (xa + q, ya + q, 180)): c.arc(cx, cy, q, math.radians(t), math.radians(t + 90))
        c.close_path()
    def fill(s, col, a=1.): s.P.c.set_source_rgba(*col, a); s.P.c.fill()
    def stroke(s, col, w): s.P.c.set_source_rgb(*col); s.P.c.set_line_width(w * s.u); s.P.c.set_line_join(C.LINE_JOIN_ROUND); s.P.c.stroke()
    def box(s, a0, a1, z0, z1, col, r=.04, edge=None, w=.012):
        s.rrect(a0, a1, z0, z1, r); s.fill(col)
        if edge: s.rrect(a0 + .018, a1 - .018, z0 + .018, z1 - .018, r * .7) if a1 > a0 else None; s.stroke(edge, w)
    def seam(s, pts, w=.012, up=False):
        c = s.P.hc; c.new_path(); [(c.move_to if i == 0 else c.line_to)(s.X(a), s.Z(z)) for i, (a, z) in enumerate(pts)]; c.set_operator(C.OPERATOR_OVER); c.set_source_rgba(0, 0, 0, .9 if up else .5); c.set_line_width(w * s.u); c.stroke()
    def rivets(s, a0, z0, a1, z1, step=.09):
        n = max(1, int(math.hypot(a1 - a0, z1 - z0) / step)); c = s.P.hc
        for i in range(n + 1): a, z = a0 + (a1 - a0) * i / n, z0 + (z1 - z0) * i / n; c.new_path(); c.arc(s.X(a), s.Z(z), .009 * s.u, 0, 7); c.set_source_rgba(0, 0, 0, 1); c.fill()
    def chrome(s, a0, a1, z0, z1):
        c = s.P.mc; c.rectangle(min(s.X(a0), s.X(a1)), s.Z(z1), abs(s.X(a1) - s.X(a0)), (z1 - z0) * s.u); c.set_source_rgba(0, 0, 0, 1); c.fill()
    def text(s, t, a, z, h, font, col, w=None, out=None, ow=.02, shade=None, skew=0., bold=False, out2=None):
        """Nakasentro sa (a, z); h = taas ng letra sa metro; w = pinakamalapad"""
        c = s.P.c; c.save(); c.select_font_face(font, C.FONT_SLANT_NORMAL, C.FONT_WEIGHT_BOLD if bold else C.FONT_WEIGHT_NORMAL); c.set_font_size(100.); xb, yb, tw, th, xa, _ = c.text_extents(t); _, _, _, H, _, _ = c.text_extents("H"); k = h * s.u / H; kx = min(k, w * s.u / tw) if w else k
        c.translate(s.X(a), s.Z(z)); c.transform(C.Matrix(1, 0, -skew, 1, 0, 0)); c.scale(kx, k); c.translate(-xb - tw / 2, H / 2 if yb > -H * 1.3 else H / 2); c.new_path(); c.move_to(0, 0); c.text_path(t); p = c.copy_path(); c.set_line_join(C.LINE_JOIN_ROUND); q = s.u / k
        if shade: c.save(); c.translate(ow * 1.5 * q, ow * 1.7 * q); c.new_path(); c.append_path(p); c.set_source_rgb(*shade); c.set_line_width(ow * 2 * q); c.stroke_preserve(); c.fill(); c.restore()
        for col_, m in ((out2, 4.), (out, 2.)):
            if col_: c.new_path(); c.append_path(p); c.set_source_rgb(*col_); c.set_line_width(ow * m * q); c.stroke()
        c.new_path(); c.append_path(p)
        if isinstance(col[0], tuple):   # dalawang kulay, itaas pababa
            g = C.LinearGradient(0, -H, 0, 0); g.add_color_stop_rgb(0, *col[0]); g.add_color_stop_rgb(.48, *col[0]); g.add_color_stop_rgb(.56, *col[1]); g.add_color_stop_rgb(1, *col[1]); c.set_source(g)
        else: c.set_source_rgb(*col)
        c.fill(); c.restore()
    def flames(s, a0, a1, z0, h, n, col=PUTI):
        """Mga alon na umiikot ang dulo"""
        L = (a1 - a0) / n; c = s.P.c
        for i in range(n):
            a = a0 + i * L; hh = h * (1 - .5 * i / n); P = lambda u, v: (s.X(a + u * L), s.Z(z0 + v * hh)); c.new_path(); c.move_to(*P(-.2, 0)); c.curve_to(*P(.3, .05), *P(.45, .5), *P(.95, 1.)); c.curve_to(*P(.7, .55), *P(.75, .25), *P(1.25, .12)); c.line_to(*P(1.25, 0)); c.close_path(); s.fill(col)
    def emblem(s, a, z, r):
        """Araw na may kampilan"""
        c = s.P.c; x, y, q = s.X(a), s.Z(z), r * s.u; c.new_path(); c.arc(x, y, q, 0, 7); s.fill(PUTI); c.new_path(); c.arc(x, y, q * .9, 0, 7); s.fill(s.main)
        for i in range(8): t = i * math.tau / 8; c.new_path(); c.move_to(x + math.cos(t) * q * .82, y + math.sin(t) * q * .82); c.line_to(x + math.cos(t + .2) * q * .4, y + math.sin(t + .2) * q * .4); c.line_to(x + math.cos(t - .2) * q * .4, y + math.sin(t - .2) * q * .4); c.close_path(); s.fill(s.hi)
        c.new_path(); c.arc(x, y, q * .42, 0, 7); s.fill(s.hi); c.save(); c.translate(x, y); c.rotate(-.8); c.new_path(); c.move_to(-q * .7, -q * .05); c.line_to(q * .55, -q * .13); c.line_to(q * .72, q * .1); c.line_to(-q * .7, q * .06); c.close_path(); s.fill(PUTI); c.rectangle(-q * .74, -q * .16, q * .09, q * .34); s.fill(ITIM); c.restore()
    def mural(s, a0, a1, z0, z1):
        """Dapithapon sa dagat: araw, bundok, bangka at niyog"""
        c = s.P.c; c.save(); s.rrect(a0, a1, z0, z1, .015); c.clip(); x0, x1 = sorted((s.X(a0), s.X(a1))); y0, y1 = s.Z(z1), s.Z(z0); w, h = x1 - x0, y1 - y0; g = C.LinearGradient(0, y0, 0, y0 + h * .62)
        for t, col in ((0, (.20, .10, .38)), (.45, (.85, .25, .30)), (.8, (.99, .62, .18)), (1, (1., .86, .40))): g.add_color_stop_rgb(t, *col)
        c.set_source(g); c.paint(); c.new_path(); c.arc(x0 + w * .62, y0 + h * .52, h * .17, 0, 7); s.fill((1., .93, .62))
        for i in range(5): c.rectangle(x0, y0 + h * (.10 + i * .075), w, h * .012); s.fill((.25, .08, .30), .55)
        for pts, col in (((0, .62, .10, .46, .22, .52, .36, .34, .50, .52, .64, .47, .80, .62), (.22, .16, .40)), ((.45, .62, .62, .54, .78, .43, .92, .52, 1., .47, 1., .62), (.13, .11, .30))):
            c.new_path(); [(c.move_to if i == 0 else c.line_to)(x0 + w * pts[i], y0 + h * pts[i + 1]) for i in range(0, len(pts), 2)]; c.close_path(); s.fill(col)
        c.rectangle(x0, y0 + h * .62, w, h); s.fill((.05, .38, .50))
        for i in range(9): c.rectangle(x0 + w * (.62 - .16 + .02 * i * (-1) ** i), y0 + h * (.64 + i * .038), w * (.32 - i * .02), h * .013); s.fill((1., .78, .38), .8)
        bx, by, b = x0 + w * .33, y0 + h * .77, w * .17; c.new_path(); c.move_to(bx - b, by - b * .14); c.curve_to(bx - b * .5, by + b * .22, bx + b * .5, by + b * .22, bx + b, by - b * .14); c.curve_to(bx + b * .4, by + b * .03, bx - b * .4, by + b * .03, bx - b, by - b * .14); s.fill(ITIM); c.new_path(); c.move_to(bx, by); c.line_to(bx, by - b * 1.35); c.line_to(bx + b * .75, by - b * .15); c.close_path(); s.fill((.96, .93, .85)); c.rectangle(bx - b * .9, by + b * .2, b * 1.8, b * .05); s.fill(ITIM)
        tx, ty = x0 + w * .9, y0 + h * 1.; c.new_path(); c.move_to(tx, ty); c.curve_to(tx - w * .02, ty - h * .4, tx - w * .06, ty - h * .55, tx - w * .10, ty - h * .72); c.set_source_rgb(*ITIM); c.set_line_width(w * .022); c.stroke(); cx, cy = tx - w * .10, ty - h * .72
        for i in range(8): t = -2.9 + i * .42 + (.5 if i > 3 else 0); L = w * .17; c.new_path(); c.move_to(cx, cy); ex, ey = cx + math.cos(t) * L, cy + math.sin(t) * L * .8 + L * .28; c.curve_to(cx + math.cos(t) * L * .5, cy + math.sin(t) * L * .7 - L * .12, ex, ey - L * .2, ex, ey); c.curve_to(cx + math.cos(t) * L * .6, cy + math.sin(t) * L * .4 + L * .05, cx, cy + L * .05, cx, cy); s.fill(ITIM)
        c.restore(); s.rrect(a0, a1, z0, z1, .015); s.stroke(ITIM, .014)
    def plate(s, a, z, w=.40, t="KMP 027"): s.box(a - w / 2, a + w / 2, z - .075, z + .075, (.97, .80, .08), .012); s.text(t, a, z, .085, "Anton", ITIM, w * .86)
    def stencil(s, a, z, rows, h=.045):
        s.box(a - .19, a + .19, z - h * 1.7 * len(rows) / 2 - .02, z + h * 1.7 * len(rows) / 2 + .02, (.97, .82, .12), .005)
        for i, t in enumerate(rows): s.text(t, a, z + h * 1.7 * (len(rows) / 2 - i - .5), h, "Fira Sans", ITIM, .34, bold=True)


def jeep(k):
    P = Papel(k); J = JEEP
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(J[key], J["yb"], J["yf"], J["z0"], J["z1"], flip); m, d, hi, rf = k
        # sinturon at mga guhit
        s.box(-3.3, .42, 1.10, 1.27, d, .01); s.text(RUTA, -1.55, 1.185, .072, "Anton", PUTI, 2.9)
        for z in (1.285, 1.085, .64): s.chrome(-3.32, .42, z - .013, z + .013); s.seam([(-3.32, z - .02), (.42, z - .02)], .01)
        # itaas na likod
        s.box(-3.28, -2.86, 1.31, 1.82, m, .03, hi); s.text("ANAK NI", -3.07, 1.67, .07, "Lobster", PUTI, .34); s.text(IKLI, -3.07, 1.50, .13, "Bungee", (hi, PUTI), .35, ITIM, .012)
        s.box(-2.82, -2.45, 1.31, 1.82, d, .03, m); s.emblem(-2.635, 1.57, .155)
        # bakal ng likod
        s.path([(-3.28, 1.02), (-2.75, 1.06), (-2.5, .98), (-2.72, .92), (-3.28, .80)]); s.fill(m); s.path([(-3.28, .98), (-2.85, 1.01), (-2.66, .965), (-2.88, .945), (-3.28, .90)]); s.fill(hi); s.plate(-3.02, .72)
        s.box(-2.08, -1.42, .83, .97, m, .05, hi, .01); s.text(IKLI, -1.75, .90, .085, "Alfa Slab One", PUTI, .5, skew=.2)
        s.mural(-.98, -.02, .66, 1.07)
        # poste sa gitna
        s.box(-.27, .33, .66, 1.07, d, .05, hi, .01) if False else None; s.emblem(.13, .93, .125); s.flames(.05, 1.25, .655, .17, 5)
        s.path([(-.3, 1.31), (.38, 1.31), (.38, 1.84), (-.3, 1.84)]); s.fill(d); s.rrect(-.24, .32, 1.35, 1.80, .06); s.stroke(m, .03)
        # tapakan
        s.chrome(-1.2, 1.3, .40, .43); s.box(-1.1, .75, .455, .605, m, .015, hi, .008); s.text(PAMILYA, -.17, .53, .095, "Rye", PUTI, 1.6, ITIM, .008)
        # nguso
        s.box(1.46, 2.40, .86, 1.03, m, .02, hi, .01); s.text(PAMILYA, 1.93, .945, .095, "Alfa Slab One", (PUTI, hi), .84, d, .010, skew=.15); s.stencil(1.2, .92, ["NET CAP 1500", "GW 3000", "PASAHERO 21"], .042) if False else None
        s.box(1.18, 1.36, .72, 1.02, (.97, .82, .12), .008); [s.text(t, 1.27, .97 - i * .062, .036, "Fira Sans", ITIM, .15, bold=True) for i, t in enumerate(("CAP 1500", "GW 3000", "PASS 21", "S. PEDRO"))]
        # noo (visor)
        s.path([(.88, 1.88), (1.62, 1.88), (1.55, 2.42), (.98, 2.42)]); s.fill(m); s.path([(1.18, 1.88), (1.62, 1.88), (1.60, 2.02), (1.30, 2.0)]); s.fill(hi); s.text("Anak ni", 1.21, 2.30, .10, "Lobster", PUTI, .5, d, .012); s.text(IKLI, 1.25, 2.12, .14, "Bungee", (PUTI, hi), .52, ITIM, .014)
        for a in (-3.3, -2.44, -.3, .4, 1.15, 1.4): s.seam([(a, .4), (a, 1.85)])
        s.rivets(-3.26, 1.045, -.35, 1.045); s.rivets(-3.26, .68, -.35, .68); s.rivets(.45, 1.02, 1.12, .70, .1)
        s.path([(-3.4, 1.86), (.9, 1.86), (.9, 1.98), (-3.4, 1.98)]); s.fill(m); s.chrome(-3.42, .92, 1.86, 1.885); s.chrome(-3.42, .92, 1.955, 1.98)
    f = P.panel(J["F"], -1.1, 1.1, .3, 2.45); m, d, hi, rf = k   # harap; kaliwa ng larawan = kanan ng sasakyan
    f.box(-1.02, 1.02, 1.88, 2.42, m, .02, hi, .014); f.path([(-1.0, 1.9), (-.45, 1.9), (-.75, 2.4), (-1.0, 2.4)]); f.fill(d); f.path([(1.0, 1.9), (.45, 1.9), (.75, 2.4), (1.0, 2.4)]); f.fill(d); f.text("Anak ni", 0, 2.325, .105, "Lobster", hi, .8, ITIM, .012); f.text(IKLI, 0, 2.08, .24, "Bungee", (PUTI, hi), 1.5, ITIM, .022, shade=d, out2=None)
    f.box(-.98, .98, 1.27, 1.45, m, .01, hi, .01); f.text(PAMILYA, 0, 1.36, .11, "Alfa Slab One", PUTI, 1.6, ITIM, .010, skew=.15); f.box(-.9, .9, 1.17, 1.225, d, .004); f.text(RUTA, 0, 1.197, .036, "Fira Sans", PUTI, 1.65, bold=True)
    f.box(-.30, .30, .62, 1.14, m, .05, hi, .01); f.emblem(0, 1.0, .115); [f.box(-.24 + i * .06, -.215 + i * .06, .66, .86, ITIM, .004) for i in range(9)]; f.plate(0, .55, .42)
    for q in (-1, 1): f.path([(q * .32, .62), (q * .62, .66), (q * .60, 1.12), (q * .32, 1.14)]); f.fill(PUTI if False else m)
    b = P.panel(J["B"], -1.1, 1.1, .3, 2.45)   # likod
    b.box(-1.0, 1.0, 1.83, 2.10, m, .04, hi, .012); b.text(HARAP, 0, 1.965, .135, "Bungee", (PUTI, hi), 1.75, ITIM, .014)
    for q in (-1, 1): b.box(q * .99, q * .62, 1.31, 1.82, m, .03); b.emblem(q * .80, 1.62, .12); b.box(q * .99, q * .62, .70, 1.27, d, .03); b.text("BASTA DRIVER" if q < 0 else "INGAT LAGI", q * .80, 1.18, .035, "Fira Sans", hi, .3, bold=True); b.flames(q * .80 - .16, q * .80 + .12, .73, .14, 2); b.chrome(q * .99, q * .62, 1.275, 1.30)
    b.plate(.80, .98, .32); b.text("MENDIOLA", -.80, 1.02, .07, "Rye", PUTI, .32); b.text("FAMILY", -.80, .92, .07, "Rye", PUTI, .30)
    b.box(-1.0, 1.0, .42, .60, m, .01); b.text(PAMILYA, 0, .51, .10, "Alfa Slab One", PUTI, 1.3, ITIM, .010)
    x, y, w, h = J["T"]; c = P.c; c.rectangle(x, y, w, h); c.set_source_rgb(*rf); c.fill()
    r = np.random.default_rng(4)
    for _ in range(26): c.rectangle(x + r.random() * w * .8, y + r.random() * h * .9, w * r.uniform(.05, .3), h * r.uniform(.04, .16)); c.set_source_rgba(*(d if r.random() < .5 else PUTI), .10); c.fill()
    [P.hc.rectangle(x + w * i / 7, y, 2, h) for i in range(8)]; P.hc.set_source_rgba(0, 0, 0, .6); P.hc.fill()
    return P


def trike(k):
    P = Papel(k); T = TRIKE; m, d, hi, rf = k
    # R/L: gilid ng sidecar at tangke; F/B: harap at likod (x -1.25..1.25, sidecar sa kanan ng motor)
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(T[key], T["yb"], T["yf"], T["z0"], T["z1"], flip)
        s.box(-.98, .60, .42, .74, m, .03, hi, .012); s.text("MENDIOLA", .27, .665, .085, "Alfa Slab One", (PUTI, hi), .56, ITIM, .009); s.text("FAMILY", .27, .55, .075, "Alfa Slab One", PUTI, .5, ITIM, .008); s.flames(-.02, .5, .43, .05, 4); s.box(-.98, .60, .32, .40, d, .008); s.text("SAN PEDRO TODA", .27, .36, .05, "Anton", hi, .56)
        s.box(-1.0, -.62, .80, 1.42, d, .04, hi, .010); s.emblem(-.81, 1.22, .13); s.text(IKLI, -.81, .96, .09, "Bungee", (PUTI, hi), .32, ITIM, .008)
        s.box(-1.05, 1.0, 1.46, 1.60, m, .015, hi, .008); s.text(HARAP, -.1, 1.53, .085, "Bungee", PUTI, 1.5, ITIM, .008)
        s.box(.2, .62, .95, 1.12, m, .05); s.text(IKLI, .41, 1.035, .06, "Lobster", hi, .3)
        for z in (.41, .76, 1.44): s.chrome(-1.05, .7, z - .010, z + .010)
        s.rivets(-.95, .78, .55, .78); s.rivets(-1.0, 1.44, .9, 1.44)
    f = P.panel(T["F"], -1.25, 1.25, T["z0"], T["z1"])   # sidecar: a -1.05..-.05 (kanan ng sasakyan = kaliwa ng larawan)
    f.box(-1.02, -.10, 1.44, 1.62, m, .015, hi, .010); f.text(IKLI, -.56, 1.53, .12, "Bungee", (PUTI, hi), .74, ITIM, .010)
    f.box(-1.0, -.12, .40, .92, m, .03)
    for i in range(3): f.path([(-.90 + i * .13, .42), (-.82 + i * .13, .42), (-.82 + i * .13, .90), (-.90 + i * .13, .90)]); f.fill(hi)
    f.box(-.50, -.16, .72, .90, (.85, .10, .10), .01); f.text("027", -.33, .815, .10, "Anton", PUTI, .24); f.text("SAN PEDRO TODA", -.33, .742, .022, "Fira Sans", PUTI, .30, bold=True); f.text("MENDIOLA", -.31, .60, .075, "Rye", PUTI, .34); f.text("FAMILY", -.31, .50, .06, "Rye", PUTI, .26)
    f.box(.22, .98, 1.02, 1.28, m, .03, hi, .010); f.text("Anak ni", .60, 1.225, .06, "Lobster", hi, .5, ITIM, .008); f.text(IKLI, .60, 1.11, .11, "Bungee", (PUTI, hi), .62, ITIM, .010); f.box(.22, .98, 1.62, 1.80, m, .02, hi, .010); f.text(PAMILYA, .60, 1.71, .07, "Alfa Slab One", PUTI, .66)
    b = P.panel(T["B"], -1.25, 1.25, T["z0"], T["z1"])
    b.box(.10, 1.02, .40, .95, m, .03, hi, .012); b.text("ANAK NI", .56, .83, .10, "Alfa Slab One", hi, .7, ITIM, .008); b.text(IKLI, .56, .64, .17, "Bungee", (PUTI, hi), .8, ITIM, .012); b.text("MENDIOLA FAMILY", .56, .47, .06, "Rye", PUTI, .8)
    b.box(.10, 1.02, .98, 1.42, d, .03, hi, .010); b.mural(.24, .88, 1.02, 1.38); b.box(.10, 1.02, 1.46, 1.60, m, .01); b.text("INGAT LAGI", .56, 1.53, .07, "Anton", PUTI, .7)
    x, y, w, h = T["T"]; P.c.rectangle(x, y, w, h); P.c.set_source_rgb(*rf); P.c.fill()
    return P


def noise(n, oct_, seed, base=4):
    r = np.random.default_rng(seed); o = np.zeros((n, n), np.float32); a = 1.
    for i in range(oct_): k = base * 2 ** i; o += a * cv2.resize(r.random((k, k), np.float32), (n, n), interpolation=cv2.INTER_CUBIC); a *= .55
    return cv2.normalize(o, None, 0, 1, cv2.NORM_MINMAX)


def tapos(P, spec, name, extra):
    """Pagsamahin sa galvanized na bakal, dagdagan ng dumi, isulat ang c / n / orm."""
    a = np.frombuffer(bytes(P.p.get_data()), np.uint8).reshape(S, S, 4).astype(np.float32) / 255; al = a[..., 3:]; col = np.where(al > 0, a[..., :3] / np.maximum(al, 1e-3), 0)
    st = P.h.get_stride(); gh = np.frombuffer(bytes(P.h.get_data()), np.uint8).reshape(S, st)[:, :S].astype(np.float32) / 255; ch = np.frombuffer(bytes(P.m.get_data()), np.uint8).reshape(S, st)[:, :S].astype(np.float32) / 255
    # galvanized: maliliit na kristal
    r = np.random.default_rng(1); q = S // 4; pts = np.stack([r.integers(0, q, 42000), r.integers(0, q, 42000)], 1); im = np.full((q, q), 255, np.uint8); im[pts[:, 0], pts[:, 1]] = 0; _, lab = cv2.distanceTransformWithLabels(im, cv2.DIST_L2, 5, labelType=cv2.DIST_LABEL_PIXEL); sp = cv2.resize(r.random(lab.max() + 1).astype(np.float32)[lab], (S, S), interpolation=cv2.INTER_LINEAR)
    n1, n2, n3 = noise(S, 7, 2), noise(S, 5, 3, 3), noise(S, 6, 5, 90)
    base = (.46 + .13 * (sp - .5) + .10 * (n1 - .5))[..., None] * np.array([.99, 1., .985], np.float32); base = base * (1 - ch[..., None]) + ch[..., None] * .66
    out = base * (1 - al) + col * al; metal = np.clip((1 - al[..., 0]) * .85 + ch, 0, 1) * (1 - al[..., 0] * (1 - ch)); rough = np.where(al[..., 0] > .5, .34 + .2 * (n1 - .5), .46 + .16 * (sp - .5)) * (1 - ch) + .16 * ch
    # swatches
    x0, y0, w, h = [v * SS for v in spec["sw"]]
    SW = dict(galva=None, main=(P.k[0], .0, .35), chrome=((.70, .71, .72), 1., .14), goma=((.030, .030, .032), 0., .85), loob=((.13, .13, .135), .3, .7), upuan=(P.k[1], 0., .55), ilaw=((.93, .93, .88), .0, .08), pula=((.65, .03, .02), .0, .15))
    for i, nme in enumerate(SWATCH):
        if SW[nme] is None: continue
        c_, mt, ro = SW[nme]; xx, yy = x0 + (i % 4) * (w + 8 * SS), y0 + (i // 4) * (h + 8 * SS); sl = np.s_[yy:yy + h, xx:xx + w]; out[sl] = np.array(c_[::-1], np.float32) * (1 + .12 * (n3[sl] - .5))[..., None]; metal[sl] = mt; rough[sl] = np.clip(ro + .1 * (n1[sl] - .5), .06, 1); gh[sl] = 0
    # luma: gasgas, dumi sa ibaba, kalawang sa dugtungan
    chip = ((n3 > .74) & (al[..., 0] > .5) & (n2 > .52)).astype(np.float32); chip = cv2.GaussianBlur(chip, (3, 3), 0); out = out * (1 - chip[..., None]) + chip[..., None] * .40; metal = np.maximum(metal, chip * .7)
    dirt = np.zeros((S, S), np.float32)
    for k_ in ("R", "L", "F", "B"): x, y, w, h = [v * SS for v in spec[k_]]; g = np.linspace(0, 1, h)[:, None] ** 6; dirt[y:y + h, x:x + w] = g * .6
    dirt = np.clip(dirt * (.5 + n1) + np.clip(n2 - .62, 0, 1) * .7 * n3, 0, .8); mud = np.array([.20, .27, .33], np.float32); out = out * (1 - dirt[..., None]) + mud * dirt[..., None]; metal *= 1 - dirt; rough = rough * (1 - dirt) + .9 * dirt
    rust = np.clip(cv2.GaussianBlur(gh, (0, 0), 5) * 2.4, 0, 1) * np.clip(n3 - .45, 0, 1) * 1.6 * (metal > .3); out = out * (1 - rust[..., None]) + np.array([.07, .15, .32], np.float32) * rust[..., None]; metal *= 1 - rust; rough = np.maximum(rough, rust * .8)
    down = lambda im: cv2.resize(im, (N, N), interpolation=cv2.INTER_AREA); wr = lambda t, im: cv2.imwrite(f"{OUT}/{name}_{t}.jpg", np.clip(down(im) * 255 + .5, 0, 255).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, 92, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, 0x111111]); wr("c", np.clip(out, 0, 1))
    if extra:
        H = -gh * 1.6 + .10 * sp * (1 - al[..., 0]) + .25 * cv2.GaussianBlur(n1, (0, 0), 3) * 2; H = cv2.GaussianBlur(H.astype(np.float32), (0, 0), 1.); gx, gy = cv2.Sobel(H, cv2.CV_32F, 1, 0) * .35, cv2.Sobel(H, cv2.CV_32F, 0, 1) * .35; L = np.sqrt(gx * gx + gy * gy + 1); wr("n", np.dstack([1 / L, gy / L, -gx / L]) * .5 + .5)
        ao = 1 - .5 * cv2.GaussianBlur(gh, (0, 0), 3); wr("orm", np.dstack([metal, rough, ao]))


if __name__ == "__main__":
    for i, k in enumerate(KULAY):
        for n, f, sp in (("jeep", jeep, JEEP), ("trike", trike, TRIKE)): tapos(f(k), sp, f"{n}{i}" if i else n, i == 0); print(n, i, flush=True)
