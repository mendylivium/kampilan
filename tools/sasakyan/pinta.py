"""Pintura at decals ng jeepney at tricycle. python3 tools/sasakyan/pinta.py -> assets/textures/{jeep,trike}*_c/_n/_orm.jpg

Dito palitan ang mga nakasulat. Ang mga sukat (metro) ay kapareho ng sa hugis.py.
Mga font: Lobster, Bungee, Alfa Slab One, Rye (lahat OFL) mula sa Google Fonts.
"""
import random
import math, os, sys
import cairocffi as C
import cv2
import numpy as np
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures")
N, SS = 2048, 2
S = N * SS
# Bawat sasakyan: maliit at malaking pangalan, pamilya, plaka / numero, hayop, hulihan (kaliwa, kanan), guhit, puno (pintado ba ang ibaba),
# at kulay: pangunahin, madilim, pampatingkad, bubong
ASUL = ((.05, .20, .66), (.03, .09, .30), (.98, .86, .20), (.16, .47, .86)); PULA = ((.72, .06, .06), (.32, .02, .03), (.99, .80, .15), (.74, .16, .13)); BERDE = ((.03, .42, .20), (.02, .19, .10), (.98, .92, .45), (.10, .55, .28))
KAHEL = ((.93, .50, .04), (.45, .16, .02), (.98, .96, .88), (.96, .66, .10)); UBE = ((.36, .08, .46), (.17, .03, .24), (.40, .92, .90), (.50, .18, .62)); ITIMGINTO = ((.07, .07, .08), (.03, .03, .035), (.93, .70, .22), (.10, .10, .11))
DAGAT = ((.02, .45, .50), (.01, .20, .26), (1., .74, .30), (.05, .56, .60)); ROSAS = ((.82, .12, .38), (.38, .03, .18), (.99, .90, .50), (.90, .88, .84))
JEEPS = [   # unang disenyo
    dict(a="Anak ni", b="KULOT", pam="MENDIOLA FAMILY", no="KMP 027", guhit=0, k=ASUL),
    dict(a="Dobol", b="BIYAHE", pam="REYES FAMILY", no="KMP 118", hayop="kalabaw", guhit=2, k=BERDE),
    dict(a="Tres", b="MARIAS", pam="BAUTISTA FAMILY", no="KMP 733", hayop="tandang", guhit=1, k=KAHEL),
    dict(a="Bahala", b="NA", pam="GARCIA FAMILY", no="KMP 562", hayop="isda", guhit=3, k=DAGAT),
]
JEEPBS = [   # ikalawang disenyo
    dict(a="Hari ng", b="KALSADA", pam="SANTOS FAMILY", no="KMP 451", hayop="tupa", dulo=("RESORT", "SAN PEDRO"), guhit=1, puno=0, k=PULA),
    dict(a="Reyna ng", b="DAAN", pam="DELA CRUZ FAMILY", no="KMP 305", hayop="kabayo", dulo=("BAYAN", "RESORT"), guhit=3, puno=0, k=UBE),
    dict(a="Katas ng", b="PAWIS", pam="VILLANUEVA FAMILY", no="KMP 869", hayop="kalabaw", dulo=("SAN PEDRO", "MINAHAN"), guhit=0, puno=1, k=ITIMGINTO),
    dict(a="Bunso", b="LAMBING", pam="RAMOS FAMILY", no="KMP 240", hayop="tandang", dulo=("RESORT", "ESKWELA"), guhit=2, puno=0, k=ROSAS),
    dict(a="Lakas ng", b="LOOB", pam="NAVARRO FAMILY", no="KMP 614", hayop="agila", dulo=("PANTALAN", "BAYAN"), guhit=1, puno=1, k=BERDE),
    dict(a="Ilaw ng", b="TAHANAN", pam="SORIANO FAMILY", no="KMP 992", hayop="isda", dulo=("ESKWELA", "PANTALAN"), guhit=3, puno=0, k=ASUL),
]
TRIKES = [
    dict(a="Anak ni", b="KULOT", pam="MENDIOLA FAMILY", no="027", hayop="agila", guhit=0, k=ASUL), dict(a="Boy", b="BILIS", pam="OCAMPO FAMILY", no="014", hayop="kabayo", guhit=1, k=PULA), dict(a="Totoy", b="KULIT", pam="PASCUAL FAMILY", no="108", hayop="kalabaw", guhit=2, k=BERDE),
    dict(a="Inday", b="GANDA", pam="MERCADO FAMILY", no="056", hayop="isda", guhit=3, k=ROSAS), dict(a="Mang", b="KANOR", pam="SALVADOR FAMILY", no="231", hayop="tandang", guhit=1, k=KAHEL), dict(a="Aling", b="NENA", pam="TOLENTINO FAMILY", no="077", hayop="tupa", guhit=0, k=DAGAT),
]
PULANGMAGS, ITIMMAGS, GINTOMAGS = (.72, .02, .03), (.035, .035, .04), (.70, .46, .12)
PILAKMAGS, TANSOMAGS, PUTIMAGS = (.42, .42, .44), (.62, .27, .045), (.80, .80, .80)
# m = kaha, d = pangalawang kulay, hi = mga letra; ulo, ibaba, buntot at guhit = sariling kulay ng bahaging iyon kung mayroon
MOTORS = [dict(no=n, k=(m, d, hi, (.02, .02, .03)), rim=r_, **x) for n, m, d, hi, r_, x in (
    ("KMP 100", (.44, .02, .06), (.045, .045, .05), (.70, .70, .72), ITIMMAGS, {}), ("KMP 237", (.030, .030, .035), (.66, .03, .04), (.95, .95, .92), PULANGMAGS, {}), ("KMP 374", (.03, .10, .46), (.04, .04, .05), (.95, .95, .92), ITIMMAGS, {}),
    ("KMP 511", (.88, .88, .86), (.62, .04, .05), (.08, .08, .10), PULANGMAGS, {}), ("KMP 648", (.035, .035, .04), (.60, .42, .10), (.92, .80, .45), GINTOMAGS, {}),
    ("KMP 725", (.86, .84, .77), (.03, .03, .035), (.96, .95, .90), TANSOMAGS, dict(ulo=(.028, .028, .032), ibaba=(.20, .20, .22), buntot=(.028, .028, .032), guhit=(.72, .33, .06), visor=(.86, .84, .77))),   # ginto at puti
    ("KMP 803", (.016, .016, .019), (.055, .055, .060), (.62, .62, .64), ITIMMAGS, dict(guhit=(.13, .13, .14))),   # itim
    ("KMP 916", (.205, .012, .040), (.035, .032, .034), (.90, .88, .86), PILAKMAGS, dict(ulo=(.205, .012, .040), buntot=(.205, .012, .040), guhit=(.035, .032, .034))))]   # maroon
TANKS = [dict(no="K-07", k=((.205, .225, .115), (.030, .034, .026), (.80, .80, .72), (.03, .03, .035)), kam=((.205, .225, .115), (.095, .125, .060), (.285, .220, .125), (.042, .048, .036)), rim=(.17, .19, .10), d2=(.80, .62, .10)),
         dict(no="K-21", k=((.36, .28, .17), (.06, .055, .045), (.10, .09, .07), (.03, .03, .035)), kam=((.36, .28, .17), (.24, .17, .095), (.44, .37, .25), (.12, .10, .070)), rim=(.30, .235, .145), d2=(.62, .10, .06))]
MAKINA = [dict(no="A-20", k=((.90, .53, .035), (.045, .045, .05), (.05, .05, .055), (.03, .03, .035)), rim=(.055, .055, .06), d2=(.10, .10, .105)), dict(no="A-07", k=((.86, .27, .03), (.045, .045, .05), (.95, .94, .90), (.03, .03, .035)), rim=(.055, .055, .06), d2=(.10, .10, .105))]   # dilaw at kahel
SCOOTS = [dict(no=n, k=(m, d, hi, (.02, .02, .03)), rim=r_, d2=d2) for n, m, d, hi, r_, d2 in (
    ("KMP 150", (.030, .030, .033), (.055, .055, .060), (.60, .60, .62), ITIMMAGS, (.62, .03, .04)), ("KMP 268", (.040, .058, .078), (.022, .024, .028), (.74, .77, .80), ITIMMAGS, (.62, .03, .04)), ("KMP 339", (.86, .87, .88), (.030, .030, .034), (.05, .05, .06), ITIMMAGS, (.62, .03, .04)),
    ("KMP 471", (.50, .018, .028), (.030, .028, .030), (.93, .92, .90), ITIMMAGS, (.95, .95, .93)), ("KMP 582", (.022, .10, .34), (.028, .030, .036), (.90, .92, .94), TANSOMAGS, (.72, .33, .06)))]
EBIKES = [dict(no=n, k=(m, d, hi, (.035, .035, .04)), rim=PILAKMAGS, d2=d2) for n, m, d, hi, d2 in (
    ("EV 001", (.88, .89, .90), (.05, .055, .065), (.62, .05, .06), (.05, .12, .42)), ("EV 014", (.020, .16, .44), (.05, .055, .065), (.95, .95, .93), (.98, .74, .10)), ("EV 027", (.58, .030, .040), (.05, .050, .055), (.95, .95, .93), (.95, .95, .93)),
    ("EV 033", (.36, .66, .58), (.05, .055, .060), (.97, .97, .94), (.05, .20, .20)), ("EV 058", (.94, .60, .06), (.05, .050, .055), (.06, .06, .07), (.06, .06, .07)))]
RUTA = "SAN PEDRO  •  PANTALAN  •  RESORT  •  ESKWELA"
DILAW = (.97, .80, .08)
PUTI, ITIM = (.96, .95, .92), (.03, .03, .035)
# parihaba sa atlas: x, y, lapad, taas (px sa 2048)
JEEP = dict(yb=-3.5, yf=3.35, z0=.15, z1=2.45, R=(0, 0, 2048, 688), L=(0, 688, 2048, 688), F=(0, 1384, 658, 643), B=(664, 1384, 658, 643), T=(1330, 1384, 718, 230), sw=(1330, 1622, 170, 200))
TRIKE = dict(yb=-1.25, yf=1.25, z0=.1, z1=2.0, R=(0, 0, 1020, 775), L=(1028, 0, 1020, 775), F=(0, 784, 1020, 775), B=(1028, 784, 1020, 775), T=(0, 1568, 610, 440), sw=(620, 1568, 170, 200))
MOTOR = dict(yb=-1.05, yf=1.05, z0=.1, z1=1.2, R=(0, 0, 1533, 803), L=(0, 811, 1533, 803), F=(1541, 0, 500, 611), B=(1541, 620, 500, 611), T=(1541, 1240, 500, 300), sw=(8, 1622, 170, 200), HL=(1446, 1556, 590, 484), hl=(-.16, .16, .715, .9775))
# HL at TL: harap at likod na ilaw, nakapinta nang malapitan; hl at tl = (x0, x1, z0, z1) sa metro
SCOOT = dict(MOTOR, HL=(1446, 1556, 590, 236), hl=(-.21, .21, .545, .713), TL=(1446, 1800, 590, 240), tl=(-.13, .13, .752, .858))
TANK = dict(yb=-3.3, yf=3.3, z0=.0, z1=2.7, R=(0, 0, 1020, 418), L=(1028, 0, 1020, 418), F=(0, 426, 560, 472), B=(568, 426, 560, 472), T=(0, 906, 1220, 592), sw=(8, 1580, 170, 200))
HUKAY = dict(yb=-2.4, yf=4.4, z0=.0, z1=3.0, R=(0, 0, 1020, 450), L=(1028, 0, 1020, 450), F=(0, 458, 480, 450), B=(488, 458, 480, 450), T=(0, 916, 1020, 480), sw=(8, 1580, 170, 200))
DOZER = dict(yb=-2.6, yf=2.9, z0=.0, z1=2.9, R=(0, 0, 1020, 537), L=(1028, 0, 1020, 537), F=(0, 545, 630, 537), B=(638, 545, 630, 537), T=(1276, 545, 764, 472), sw=(8, 1580, 170, 200))
EBIKE = dict(yb=-1.3, yf=1.3, z0=.2, z1=1.8, R=(0, 0, 1020, 628), L=(1028, 0, 1020, 628), F=(0, 636, 640, 930), B=(648, 636, 640, 930), T=(1296, 636, 740, 330), HL=(1296, 974, 740, 370), hl=(-.5, .5, .42, .92), TL=(1296, 1352, 740, 200), tl=(-.5, .5, .455, .725), sw=(8, 1580, 170, 200))
SWATCH = ["galva", "main", "chrome", "goma", "loob", "upuan", "ilaw", "pula",
          "led", "amber", "ledpula", "rgb", "bakal", "kintab", "dalawa", "usok"]   # huling walo: para sa mga bagong sasakyan lang


def swbox(spec, i):
    """Kinalalagyan ng swatch i sa atlas (px)"""
    x, y, w, h = spec["sw"]; return x + (i % 4 + 4 * (i // 8)) * (w + 8), y + (i % 8 // 4) * (h + 8), w, h


class Papel:
    """Pintura (rgba) at taas (para sa normal map) na magkasabay iginuguhit."""
    def __init__(s, k):
        s.k = k
        s.p = C.ImageSurface(C.FORMAT_ARGB32, S, S); s.c = C.Context(s.p); s.c.scale(SS, SS)
        s.h = C.ImageSurface(C.FORMAT_A8, S, S); s.hc = C.Context(s.h); s.hc.scale(SS, SS)
        s.m = C.ImageSurface(C.FORMAT_A8, S, S); s.mc = C.Context(s.m); s.mc.scale(SS, SS)   # chrome
        s.e = C.ImageSurface(C.FORMAT_ARGB32, N, N); s.ec = C.Context(s.e)   # umiilaw kapag may nagmamaneho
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
    def glow(s, pts, col, a=1.):
        s.path(pts, s.P.ec); s.P.ec.set_source_rgba(*col, a); s.P.ec.fill()
    def silver(s, pts):
        s.path(pts, s.P.mc); s.P.mc.set_source_rgba(0, 0, 0, 1); s.P.mc.fill()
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
    def hayop(s, uri, a, z, r, col=None, linya=None):
        """Ulo o katawan ng hayop, nakasentro; r = kalahating laki sa metro"""
        c = s.P.c; q = r * s.u; col, li = col or (.80, .30, .18), linya or ITIM; c.save(); c.translate(s.X(a), s.Z(z)); c.scale(q, -q); w = .05
        def sh(pts, f, e=w):   # makinis na hugis sa mga punto (Catmull-Rom)
            n = len(pts); c.new_path(); c.move_to(*pts[0])
            for i in range(n): p0, p1, p2, p3 = pts[i - 1], pts[i], pts[(i + 1) % n], pts[(i + 2) % n]; c.curve_to(p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6, p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6, *p2)
            c.close_path(); c.set_source_rgb(*f); c.fill_preserve(); c.set_source_rgb(*li); c.set_line_width(e); c.set_line_join(C.LINE_JOIN_ROUND); c.stroke() if e else c.new_path()
        def dot(x, y, r_, f): c.new_path(); c.arc(x, y, r_, 0, 7); c.set_source_rgb(*f); c.fill()
        def ln(pts, e=w, f=None): c.new_path(); c.move_to(*pts[0]); [c.line_to(*p) for p in pts[1:]]; c.set_source_rgb(*(f or li)); c.set_line_width(e); c.set_line_cap(C.LINE_CAP_ROUND); c.set_line_join(C.LINE_JOIN_ROUND); c.stroke()
        hi = (.96, .93, .84); dk = tuple(v * .6 for v in col)
        if uri in ("tupa", "kalabaw"):   # nakaharap na ulo
            if uri == "kalabaw":
                for t in (-1, 1): sh([(t * .22, .42), (t * .62, .40), (t * .92, .58), (t * .98, .95), (t * .80, .72), (t * .55, .66), (t * .24, .68)], hi); sh([(t * .30, .30), (t * .66, .28), (t * .78, .12), (t * .40, .10)], col)
            sh([(-.30, .62), (0, .70), (.30, .62), (.36, .30), (.26, -.10), (.22, -.55), (.12, -.82), (-.12, -.82), (-.22, -.55), (-.26, -.10), (-.36, .30)], col); sh([(-.20, -.42), (.20, -.42), (.24, -.68), (.10, -.86), (-.10, -.86), (-.24, -.68)], hi)
            for t in (-1, 1): dot(t * .19, .16, .085, (1, 1, 1)); dot(t * .17, .14, .045, ITIM); dot(t * .09, -.62, .035, ITIM); ln([(t * .10, .26), (t * .28, .30)])
            if uri == "tupa":
                for t in (-1, 1):   # pilipit na sungay
                    P_ = [(t * (.52 + math.cos(u) * (.44 - .052 * u)) - 0, .26 + math.sin(u) * (.44 - .052 * u)) for u in [2.4 - k_ * .33 for k_ in range(22)]] if False else [(t * (.55 - math.cos(.55 * k_) * (.40 - .022 * k_)), .20 + math.sin(.55 * k_ + .9) * (.42 - .023 * k_)) for k_ in range(15)]
                    ln(P_, .25); ln(P_, .16, hi); [ln([(p_[0] * .97, p_[1] - .05), (p_[0] * 1.03, p_[1] + .05)], .03) for p_ in P_[1:12:2]]
        elif uri == "agila":
            for t in (-1, 1):
                for k_ in range(6): f = k_ / 5; x1, y1 = t * (1.0 - f * .30), .80 - f * 1.05; sh([(t * .10, .18 - f * .10), (t * .45, .50 - f * .45), (x1, y1), (t * .50, .22 - f * .55), (t * .12, -.05 - f * .12)], col if k_ % 2 else dk, .035)
            sh([(0, .42), (.17, .12), (.15, -.30), (0, -.52), (-.15, -.30), (-.17, .12)], col); [sh([(x - .06, -.42), (x + .06, -.42), (x * 2.1 + .05, -.92), (x * 2.1 - .07, -.92)], hi, .03) for x in (-.12, 0, .12)]; sh([(-.12, .40), (-.14, .66), (.02, .76), (.15, .64), (.12, .40)], hi); sh([(.10, .62), (.34, .56), (.28, .42), (.12, .50)], (.98, .74, .1), .035); dot(.05, .62, .035, ITIM)
        elif uri == "kabayo":
            sh([(-.62, -.92), (-.50, -.30), (-.40, .20), (-.12, .55), (-.10, .90), (.08, .66), (.30, .50), (.62, .05), (.86, -.18), (.80, -.38), (.58, -.42), (.30, -.22), (.10, -.18), (.08, -.50), (.22, -.92)], col)
            sh([(-.10, .82), (-.34, .74), (-.60, .40), (-.80, -.05), (-.88, -.60), (-.70, -.45), (-.58, -.70), (-.46, -.25), (-.34, .10), (-.18, .40), (-.02, .62)], hi, .04); dot(.20, .30, .06, (1, 1, 1)); dot(.21, .29, .035, ITIM); dot(.70, -.16, .035, ITIM); ln([(.76, -.32), (.56, -.27)], .035); ln([(.36, .42), (.52, -.32)], .06, DILAW); ln([(.52, -.10), (.12, -.10), (-.42, -.42)], .05, DILAW)
        elif uri == "tandang":
            for k_ in range(6): f = k_ / 5; sh([(-.30, -.10), (-.55 - f * .20, .55 - f * .35), (-.92, .78 - f * 1.0), (-.72 - f * .1, .30 - f * .70), (-.34, -.32)], ((.05, .25, .30), dk, (.98, .74, .1))[k_ % 3], .035)
            sh([(.22, .62), (.38, .40), (.42, .02), (.26, -.36), (-.05, -.50), (-.38, -.34), (-.40, -.02), (-.12, .04), (.04, .26), (.06, .58)], col); sh([(.06, .60), (.36, .56), (.44, .16), (.24, .02), (.08, .14), (-.04, .06), (.04, .30)], (.98, .70, .12), .035); sh([(-.30, -.05), (.10, -.02), (.16, -.24), (-.20, -.34)], dk, .035)
            sh([(.04, .60), (.08, .80), (.24, .84), (.38, .72), (.36, .56), (.20, .50)], col, .04); sh([(.06, .76), (.02, .98), (.14, .90), (.20, 1.02), (.27, .90), (.38, .96), (.36, .76), (.22, .82)], (.85, .06, .06), .035); sh([(.36, .70), (.58, .62), (.37, .58)], (.98, .74, .1), .03); sh([(.30, .56), (.40, .54), (.38, .34), (.29, .40)], (.85, .06, .06), .03); dot(.26, .70, .04, ITIM)
            [ln([(x, -.46), (x + .04, -.84), (x + .22, -.92)], .06, (.98, .70, .1)) or ln([(x + .04, -.84), (x - .10, -.94)], .05, (.98, .70, .1)) for x in (-.08, .12)]
        else:   # isda
            sh([(.92, .06), (.62, .36), (.12, .44), (-.36, .22), (-.60, .10), (-.96, .46), (-.84, .02), (-.98, -.42), (-.60, -.10), (-.34, -.24), (.14, -.38), (.62, -.24)], col); sh([(.80, -.08), (.40, -.28), (-.20, -.22), (.10, -.10), (.50, -.02)], hi, 0); sh([(-.05, .40), (.12, .74), (.40, .66), (.46, .40)], dk, .04); sh([(.10, -.02), (-.18, -.10), (-.22, -.32), (.06, -.22)], dk, .04); dot(.62, .14, .075, (1, 1, 1)); dot(.64, .14, .04, ITIM); [ln([(x, .28 - abs(x) * .2), (x - .07, .06), (x, -.16)], .03) for x in (.36, .16, -.04, -.24)]
        c.restore()
    def anghel(s, a, z, r, col=(.86, .42, .16)):
        """Bilog na panel na may anghel na may trumpeta"""
        c = s.P.c; s.rrect(a - r * .62, a + r * .62, z - r, z + r, r * .55); s.fill(col); s.rrect(a - r * .50, a + r * .50, z - r * .88, z + r * .88, r * .45); s.stroke((.98, .92, .6), .010); q = r * s.u * .8; c.save(); c.translate(s.X(a), s.Z(z)); c.scale(q, -q)
        def f(pts, col):
            c.new_path(); c.move_to(*pts[0]); [c.curve_to(*pts[i], *pts[i + 1], *pts[i + 2]) for i in range(1, len(pts) - 2, 3)]; c.close_path(); c.set_source_rgb(*col); c.fill()
        f([(-.02, .30), (-.30, .75), (-.62, .70), (-.60, .30), (-.62, 0), (-.40, -.25), (-.02, .05)], (.97, .95, .88)); f([(-.04, .20), (-.25, .45), (-.45, .42), (-.48, .18), (-.45, .0), (-.3, -.1), (-.04, .05)], (.80, .84, .90)); f([(-.02, .42), (.18, .40), (.20, .10), (.16, -.1), (.20, -.5), (.30, -.75), (.34, -.95), (.10, -.90), (-.10, -1.), (-.28, -.88), (-.16, -.5), (-.14, -.1), (-.12, .2)], (.96, .94, .90)); c.new_path(); c.arc(.06, .60, .15, 0, 7); c.set_source_rgb(.80, .56, .38); c.fill(); c.new_path(); c.arc(.02, .66, .15, .3, 3.9); c.set_source_rgb(.22, .10, .05); c.fill()
        for p_, w_, k_ in (([(.08, .34), (.34, .30), (.36, .52)], .09, (.80, .56, .38)), ([(.20, .56), (.62, .72)], .05, (.99, .82, .25))): c.new_path(); c.move_to(*p_[0]); [c.line_to(*v) for v in p_[1:]]; c.set_source_rgb(*k_); c.set_line_width(w_); c.set_line_cap(C.LINE_CAP_ROUND); c.stroke()
        c.new_path(); c.move_to(.58, .70); c.line_to(.76, .92); c.line_to(.82, .64); c.close_path(); c.set_source_rgb(.99, .82, .25); c.fill(); c.new_path(); c.arc(.05, .84, .12, 0, 7); c.set_source_rgb(.99, .88, .35); c.set_line_width(.035); c.stroke(); c.restore()
    def guhit(s, i, a0, a1, z0, h):
        """Palamuti: 0 apoy, 1 guhit na pahilis, 2 bituin, 3 banig"""
        if i == 0: return s.flames(a0, a1, z0, h, max(2, int((a1 - a0) / .24)))
        c = s.P.c; n = max(2, int((a1 - a0) / (h * (.9 if i != 1 else .55)))); L = (a1 - a0) / n
        for k_ in range(n):
            a = a0 + k_ * L
            if i == 1: s.path([(a, z0), (a + L * .5, z0), (a + L * 1.1, z0 + h), (a + L * .6, z0 + h)]); s.fill((s.hi, PUTI)[k_ % 2])
            elif i == 2: x, y, q = s.X(a + L / 2), s.Z(z0 + h / 2), h * .5 * s.u; c.new_path(); [c.line_to(x + math.sin(v * math.pi / 5) * q * (1 if v % 2 == 0 else .42), y - math.cos(v * math.pi / 5) * q * (1 if v % 2 == 0 else .42)) for v in range(10)]; c.close_path(); s.fill((s.hi, PUTI)[k_ % 2])
            else: s.path([(a, z0 + h / 2), (a + L / 2, z0 + h), (a + L, z0 + h / 2), (a + L / 2, z0)]); s.fill((s.hi, PUTI)[k_ % 2]); s.path([(a + L * .28, z0 + h / 2), (a + L / 2, z0 + h * .72), (a + L * .72, z0 + h / 2), (a + L / 2, z0 + h * .28)]); s.fill(s.main)
    def abiso(s, a0, a1, z0, z1, rows):
        """Dilaw na panel na may itim na istensil"""
        s.box(a0, a1, z0, z1, DILAW, .006); h = (z1 - z0) / len(rows)
        for i, t in enumerate(rows): s.text(t, (a0 + a1) / 2, z1 - h * (i + .5), h * .56, "Fira Sans", ITIM, (a1 - a0) * .90, bold=True)
    def plate(s, a, z, w=.40, t="KMP 027"): s.box(a - w / 2, a + w / 2, z - .075, z + .075, (.97, .80, .08), .012); s.text(t, a, z, .085, "Anton", ITIM, w * .86)
    def stencil(s, a, z, rows, h=.045):
        s.box(a - .19, a + .19, z - h * 1.7 * len(rows) / 2 - .02, z + h * 1.7 * len(rows) / 2 + .02, (.97, .82, .12), .005)
        for i, t in enumerate(rows): s.text(t, a, z + h * 1.7 * (len(rows) / 2 - i - .5), h, "Fira Sans", ITIM, .34, bold=True)


def jeep(L):
    """Unang disenyo"""
    k = L["k"]; HARAP, PAMILYA, IKLI = L["a"].upper() + " " + L["b"], L["pam"], L["b"]; una = PAMILYA.split(" FAMILY")[0]; P = Papel(k); J = JEEP
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(J[key], J["yb"], J["yf"], J["z0"], J["z1"], flip); m, d, hi, rf = k
        # sinturon at mga guhit
        s.box(-3.3, .42, 1.10, 1.27, d, .01); s.text(RUTA, -1.55, 1.185, .072, "Anton", PUTI, 2.9)
        for z in (1.285, 1.085, .64): s.chrome(-3.32, .42, z - .013, z + .013); s.seam([(-3.32, z - .02), (.42, z - .02)], .01)
        # itaas na likod
        s.box(-3.28, -2.86, 1.31, 1.82, m, .03, hi); s.text(L["a"].upper(), -3.07, 1.67, .07, "Lobster", PUTI, .34); s.text(IKLI, -3.07, 1.50, .13, "Bungee", (hi, PUTI), .35, ITIM, .012)
        s.box(-2.82, -2.45, 1.31, 1.82, d, .03, m); s.hayop(L["hayop"], -2.635, 1.57, .16, hi, m) if L.get("hayop") else s.emblem(-2.635, 1.57, .155)
        # bakal ng likod
        s.path([(-3.28, 1.02), (-2.75, 1.06), (-2.5, .98), (-2.72, .92), (-3.28, .80)]); s.fill(m); s.path([(-3.28, .98), (-2.85, 1.01), (-2.66, .965), (-2.88, .945), (-3.28, .90)]); s.fill(hi); s.plate(-3.02, .72, t=L["no"])
        s.box(-2.08, -1.42, .83, .97, m, .05, hi, .01); s.text(IKLI, -1.75, .90, .085, "Alfa Slab One", PUTI, .5, skew=.2)
        s.mural(-.98, -.02, .66, 1.07)
        # poste sa gitna
        s.box(-.27, .33, .66, 1.07, d, .05, hi, .01) if False else None; s.emblem(.13, .93, .125); s.flames(.05, 1.25, .655, .17, 5) if L["guhit"] == 0 else s.guhit(L["guhit"], .05, 1.1, .66, .12)
        s.path([(-.3, 1.31), (.38, 1.31), (.38, 1.84), (-.3, 1.84)]); s.fill(d); s.rrect(-.24, .32, 1.35, 1.80, .06); s.stroke(m, .03)
        # tapakan
        s.chrome(-1.2, 1.3, .40, .43); s.box(-1.1, .75, .455, .605, m, .015, hi, .008); s.text(PAMILYA, -.17, .53, .095, "Rye", PUTI, 1.6, ITIM, .008)
        # nguso
        s.box(1.46, 2.40, .86, 1.03, m, .02, hi, .01); s.text(PAMILYA, 1.93, .945, .095, "Alfa Slab One", (PUTI, hi), .84, d, .010, skew=.15); s.stencil(1.2, .92, ["NET CAP 1500", "GW 3000", "PASAHERO 21"], .042) if False else None
        s.box(1.18, 1.36, .72, 1.02, (.97, .82, .12), .008); [s.text(t, 1.27, .97 - i * .062, .036, "Fira Sans", ITIM, .15, bold=True) for i, t in enumerate(("CAP 1500", "GW 3000", "PASS 21", "S. PEDRO"))]
        # noo (visor)
        s.path([(.88, 1.88), (1.62, 1.88), (1.55, 2.42), (.98, 2.42)]); s.fill(m); s.path([(1.18, 1.88), (1.62, 1.88), (1.60, 2.02), (1.30, 2.0)]); s.fill(hi); s.text(L["a"], 1.21, 2.30, .10, "Lobster", PUTI, .5, d, .012); s.text(IKLI, 1.25, 2.12, .14, "Bungee", (PUTI, hi), .52, ITIM, .014)
        for a in (-3.3, -2.44, -.3, .4, 1.15, 1.4): s.seam([(a, .4), (a, 1.85)])
        s.rivets(-3.26, 1.045, -.35, 1.045); s.rivets(-3.26, .68, -.35, .68); s.rivets(.45, 1.02, 1.12, .70, .1)
        s.path([(-3.4, 1.86), (.9, 1.86), (.9, 1.98), (-3.4, 1.98)]); s.fill(m); s.chrome(-3.42, .92, 1.86, 1.885); s.chrome(-3.42, .92, 1.955, 1.98)
    f = P.panel(J["F"], -1.1, 1.1, .3, 2.45); m, d, hi, rf = k   # harap; kaliwa ng larawan = kanan ng sasakyan
    f.box(-1.02, 1.02, 1.88, 2.42, m, .02, hi, .014); f.path([(-1.0, 1.9), (-.45, 1.9), (-.75, 2.4), (-1.0, 2.4)]); f.fill(d); f.path([(1.0, 1.9), (.45, 1.9), (.75, 2.4), (1.0, 2.4)]); f.fill(d); f.text(L["a"], 0, 2.325, .105, "Lobster", hi, .8, ITIM, .012); f.text(IKLI, 0, 2.08, .24, "Bungee", (PUTI, hi), 1.5, ITIM, .022, shade=d, out2=None)
    f.box(-.98, .98, 1.27, 1.45, m, .01, hi, .01); f.text(PAMILYA, 0, 1.36, .11, "Alfa Slab One", PUTI, 1.6, ITIM, .010, skew=.15); f.box(-.9, .9, 1.17, 1.225, d, .004); f.text(RUTA, 0, 1.197, .036, "Fira Sans", PUTI, 1.65, bold=True)
    f.box(-.30, .30, .62, 1.14, m, .05, hi, .01); f.emblem(0, 1.0, .115); [f.box(-.24 + i * .06, -.215 + i * .06, .66, .86, ITIM, .004) for i in range(9)]; f.plate(0, .55, .42, L["no"])
    for q in (-1, 1): f.path([(q * .32, .62), (q * .62, .66), (q * .60, 1.12), (q * .32, 1.14)]); f.fill(PUTI if False else m)
    b = P.panel(J["B"], -1.1, 1.1, .3, 2.45)   # likod
    b.box(-1.0, 1.0, 1.83, 2.10, m, .04, hi, .012); b.text(HARAP, 0, 1.965, .135, "Bungee", (PUTI, hi), 1.75, ITIM, .014)
    for q in (-1, 1): b.box(q * .99, q * .62, 1.31, 1.82, m, .03); b.hayop(L["hayop"], q * .80, 1.58, .16, hi, d) if L.get("hayop") else b.emblem(q * .80, 1.62, .12); b.box(q * .99, q * .62, .70, 1.27, d, .03); b.text("BASTA DRIVER" if q < 0 else "INGAT LAGI", q * .80, 1.18, .035, "Fira Sans", hi, .3, bold=True); b.flames(q * .80 - .16, q * .80 + .12, .73, .14, 2); b.chrome(q * .99, q * .62, 1.275, 1.30)
    b.plate(.80, .98, .32, L["no"]); b.text(una, -.80, 1.02, .07, "Rye", PUTI, .32); b.text("FAMILY", -.80, .92, .07, "Rye", PUTI, .30)
    b.box(-1.0, 1.0, .42, .60, m, .01); b.text(PAMILYA, 0, .51, .10, "Alfa Slab One", PUTI, 1.3, ITIM, .010)
    x, y, w, h = J["T"]; c = P.c; c.rectangle(x, y, w, h); c.set_source_rgb(*rf); c.fill()
    r = np.random.default_rng(4)
    for _ in range(26): c.rectangle(x + r.random() * w * .8, y + r.random() * h * .9, w * r.uniform(.05, .3), h * r.uniform(.04, .16)); c.set_source_rgba(*(d if r.random() < .5 else PUTI), .10); c.fill()
    [P.hc.rectangle(x + w * i / 7, y, 2, h) for i in range(8)]; P.hc.set_source_rgba(0, 0, 0, .6); P.hc.fill()
    return P


def jeepb(L):
    P = Papel(L["k"]); J = JEEP; m, d, hi, rf = L["k"]; A, B, F = L["a"], L["b"], L["pam"]; apel = F.split(" FAMILY")[0]
    linya = lambda s, a0, a1, z0, z1: (s.rrect(a0, a1, z0, z1, .02), s.stroke(hi, .012), s.rrect(a0 + .014, a1 - .014, z0 + .014, z1 - .014, .015), s.stroke(m, .012))   # dalawang manipis na linya sa bakal
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(J[key], J["yb"], J["yf"], J["z0"], J["z1"], flip)
        # sinturon: karatula ng ruta sa gitna, pangalan ng bayan sa sulok
        linya(s, -3.36, -2.36, 1.12, 1.27); s.box(-3.24, -2.94, 1.14, 1.25, DILAW, .006); s.text(L["dulo"][1], -3.09, 1.195, .062, "Anton", ITIM, .27); s.box(-2.12, .36, 1.115, 1.265, d, .01); s.text("   ".join(RUTA.split("  ")), -.88, 1.19, .068, "Anton", PUTI, 2.3)
        for z in (1.285, 1.085, .64): s.chrome(-3.32, .42, z - .013, z + .013); s.seam([(-3.32, z - .02), (.42, z - .02)], .01)
        # itaas na likod: hayop, dilaw na abiso, anghel
        s.box(-3.42, -2.88, 1.31, 1.82, PUTI if L["puno"] == 0 else hi, .02, m, .016); s.hayop(L["hayop"], -3.06, 1.56, .19, m if L["puno"] else None); s.abiso(-2.86, -2.42, 1.33, 1.81, ("SUMBONG SA", "MUNISIPYO", "PASAHERO 21", "ORAS 24", "BAWAL SABIT")); s.anghel(-2.265, 1.57, .235, m)
        # ibaba, sa likod ng mga bara
        linya(s, -3.34, -2.42, .82, 1.06) if not L["puno"] else s.box(-3.40, -2.30, .66, 1.07, m, .01, hi); s.abiso(-2.80, -2.36, .86, 1.04, ("OPISYAL NA RUTA", L["dulo"][0] + " - " + L["dulo"][1], "MAY-ARI: " + apel)); s.plate(-2.62, .725, .30, L["no"])
        if L["puno"]: s.path([(-1.30, .66), (.40, .66), (.40, 1.07), (-1.18, 1.07)]); s.fill(m); s.guhit(L["guhit"], -1.10, .36, .67, .10)
        s.box(-2.08, -1.42, .83, .97, m, .05, hi, .01); s.text(B, -1.75, .90, .085, "Alfa Slab One", PUTI, .5, skew=.2)
        s.mural(-.98, -.02, .72 if not L["puno"] else .79, 1.05); s.emblem(.17, .94, .115)
        if not L["puno"]: s.guhit(L["guhit"], .02, 1.10, .655, .11)
        s.path([(-.3, 1.31), (.38, 1.31), (.38, 1.84), (-.3, 1.84)]); s.fill(d); s.rrect(-.24, .32, 1.35, 1.80, .06); s.stroke(m, .03); s.hayop(L["hayop"], .04, 1.58, .17, hi, m)
        # tapakan
        s.chrome(-1.2, 1.3, .40, .43); s.box(-1.1, .75, .455, .605, m, .015, hi, .008); s.text(F, -.17, .53, .095, "Rye", PUTI, 1.6, ITIM, .008)
        # nguso
        s.box(1.46, 2.40, .86, 1.03, m, .02, hi, .01); s.text(F, 1.93, .945, .095, "Alfa Slab One", (PUTI, hi), .84, d, .010, skew=.15)
        s.box(1.18, 1.36, .72, 1.02, DILAW, .008); [s.text(t, 1.27, .97 - i * .062, .036, "Fira Sans", ITIM, .15, bold=True) for i, t in enumerate(("CAP 1500", "GW 3000", "PASS 21", "S. PEDRO"))]
        # noo (visor)
        s.path([(.88, 1.88), (1.62, 1.88), (1.55, 2.42), (.98, 2.42)]); s.fill(m); s.path([(1.18, 1.88), (1.62, 1.88), (1.60, 2.02), (1.30, 2.0)]); s.fill(hi); s.text(A, 1.21, 2.30, .10, "Lobster", PUTI, .5, d, .012); s.text(B, 1.25, 2.12, .14, "Bungee", (PUTI, hi), .52, ITIM, .014)
        for a in (-2.86, -2.14, -.3, .4, 1.15, 1.4): s.seam([(a, .4), (a, 1.85)])
        s.rivets(-2.3, 1.045, -.35, 1.045); s.rivets(-1.1, .68, -.35, .68); s.rivets(.45, 1.02, 1.12, .70, .1); s.rivets(-2.84, 1.32, -2.18, 1.32)
        s.path([(-3.4, 1.86), (.9, 1.86), (.9, 1.98), (-3.4, 1.98)]); s.fill(m) if L["puno"] else (linya(s, -3.4, .9, 1.89, 1.95)); s.chrome(-3.42, .92, 1.86, 1.885); s.chrome(-3.42, .92, 1.955, 1.98)
    f = P.panel(J["F"], -1.1, 1.1, .15, 2.45)   # harap; kaliwa ng larawan = kanan ng sasakyan
    f.box(-1.02, 1.02, 1.88, 2.42, m, .02, hi, .014); f.path([(-1.0, 1.9), (-.45, 1.9), (-.75, 2.4), (-1.0, 2.4)]); f.fill(d); f.path([(1.0, 1.9), (.45, 1.9), (.75, 2.4), (1.0, 2.4)]); f.fill(d); f.text(A, 0, 2.325, .105, "Lobster", hi, .8, ITIM, .012); f.text(B, 0, 2.08, .24, "Bungee", (PUTI, hi), 1.5, ITIM, .022, shade=d); [f.hayop(L["hayop"], q * .82, 2.14, .14, hi, m) for q in (-1, 1)] if len(B) < 7 else None
    f.box(-.98, .98, 1.27, 1.45, m, .01, hi, .01); f.text(F, 0, 1.36, .11, "Alfa Slab One", PUTI, 1.6, ITIM, .010, skew=.15); f.box(-.9, .9, 1.17, 1.225, d, .004); f.text(RUTA, 0, 1.197, .036, "Fira Sans", PUTI, 1.65, bold=True)
    f.box(-.30, .30, .62, 1.14, m, .05, hi, .01); f.emblem(0, 1.0, .115); [f.box(-.24 + i * .06, -.215 + i * .06, .66, .86, ITIM, .004) for i in range(9)]; f.plate(0, .55, .42, L["no"])
    for q in (-1, 1): f.path([(q * .32, .62), (q * .62, .66), (q * .60, 1.12), (q * .32, 1.14)]); f.fill(m)
    b = P.panel(J["B"], -1.1, 1.1, .15, 2.45)   # likod: pinto sa gitna (x -.5 .. .5), mga bilog na sulok
    b.text(A + " " + B.title(), 0, 1.95, .085, "Lobster", hi, .95, m, .012)
    for q in (-1, 1):
        lo, hi_ = sorted((q * .53, q * .99)); b.box(lo, hi_, 1.31, 1.82, PUTI if not L["puno"] else hi, .02, m, .016); b.hayop(L["hayop"], q * .74, 1.57, .19, m if L["puno"] else None); linya(b, lo, hi_, 1.12, 1.27); b.box(lo + .03, hi_ - .08, 1.14, 1.25, DILAW, .006); b.text(L["dulo"][q > 0], (lo + hi_) / 2 - .025, 1.195, .062, "Anton", ITIM, .32)
        b.box(lo, hi_, .66, 1.07, m, .01) if L["puno"] else linya(b, lo, hi_, .82, 1.06); b.chrome(lo, hi_, 1.272, 1.30); b.chrome(lo, hi_, 1.075, 1.10)
    b.plate(-.76, .725, .34, L["no"]); b.text("INGAT LAGI", .76, .725, .055, "Anton", ITIM if not L["puno"] else PUTI, .36)
    for i in range(24): b.path([(-.96 + i * .08, .30), (-.92 + i * .08, .30), (-.90 + i * .08, .43), (-.94 + i * .08, .43)]); b.fill(PUTI)   # guhit ng estribo
    P.c.set_operator(C.OPERATOR_DEST_OVER); b.box(-1.0, 1.0, .30, .43, (.72, .05, .04), .0); P.c.set_operator(C.OPERATOR_OVER)
    x, y, w, h = J["T"]; c = P.c; c.rectangle(x, y, w, h); c.set_source_rgb(*rf); c.fill()
    r = np.random.default_rng(4)
    for _ in range(26): c.rectangle(x + r.random() * w * .8, y + r.random() * h * .9, w * r.uniform(.05, .3), h * r.uniform(.04, .16)); c.set_source_rgba(*(d if r.random() < .5 else PUTI), .10); c.fill()
    [P.hc.rectangle(x + w * i / 7, y, 2, h) for i in range(8)]; P.hc.set_source_rgba(0, 0, 0, .6); P.hc.fill()
    return P


def trike(L):
    P = Papel(L["k"]); T = TRIKE; m, d, hi, rf = L["k"]; A, B, F = L["a"], L["b"], L["pam"]; apel = F.split(" FAMILY")[0]
    # R/L: gilid ng sidecar at tangke; F/B: harap at likod (x -1.25..1.25, sidecar sa kanan ng motor)
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(T[key], T["yb"], T["yf"], T["z0"], T["z1"], flip)
        s.box(-.98, .60, .42, .74, m, .03, hi, .012); s.text(apel, .27, .665, .085, "Alfa Slab One", (PUTI, hi), .56, ITIM, .009); s.text("FAMILY", .27, .55, .075, "Alfa Slab One", PUTI, .5, ITIM, .008); s.guhit(L["guhit"], -.02, .5, .43, .05); s.box(-.98, .60, .32, .40, d, .008); s.text("SAN PEDRO TODA", .27, .36, .05, "Anton", hi, .56)
        s.box(-1.0, -.62, .80, 1.42, d, .04, hi, .010); s.hayop(L["hayop"], -.81, 1.20, .15, hi, m); s.text(B, -.81, .92, .09, "Bungee", (PUTI, hi), .32, ITIM, .008)
        s.box(-1.05, 1.0, 1.46, 1.60, m, .015, hi, .008); s.text(A.upper() + " " + B, -.1, 1.53, .085, "Bungee", PUTI, 1.5, ITIM, .008)
        s.box(.2, .62, .95, 1.12, m, .05); s.text(B, .41, 1.035, .06, "Lobster", hi, .3)
        for z in (.41, .76, 1.44): s.chrome(-1.05, .7, z - .010, z + .010)
        s.rivets(-.95, .78, .55, .78); s.rivets(-1.0, 1.44, .9, 1.44)
    f = P.panel(T["F"], -1.25, 1.25, T["z0"], T["z1"])   # sidecar: a -1.05..-.05 (kanan ng sasakyan = kaliwa ng larawan)
    f.box(-1.02, -.10, 1.44, 1.62, m, .015, hi, .010); f.text(B, -.56, 1.53, .12, "Bungee", (PUTI, hi), .74, ITIM, .010); f.box(-1.0, -.12, .40, .92, m, .03)
    if L["guhit"] % 2: f.guhit(L["guhit"], -.96, -.54, .50, .30)
    else:
        for i in range(3): f.path([(-.90 + i * .13, .42), (-.82 + i * .13, .42), (-.82 + i * .13, .90), (-.90 + i * .13, .90)]); f.fill(hi)
    f.box(-.50, -.16, .72, .90, (.85, .10, .10), .01); f.text(L["no"], -.33, .815, .10, "Anton", PUTI, .24); f.text("SAN PEDRO TODA", -.33, .742, .022, "Fira Sans", PUTI, .30, bold=True); f.text(apel, -.31, .60, .075, "Rye", PUTI, .34); f.text("FAMILY", -.31, .50, .06, "Rye", PUTI, .26)
    f.box(.22, .98, 1.02, 1.28, m, .03, hi, .010); f.text(A, .60, 1.225, .06, "Lobster", hi, .5, ITIM, .008); f.text(B, .60, 1.11, .11, "Bungee", (PUTI, hi), .62, ITIM, .010); f.box(.22, .98, 1.62, 1.80, m, .02, hi, .010); f.text(F, .60, 1.71, .07, "Alfa Slab One", PUTI, .66)
    b = P.panel(T["B"], -1.25, 1.25, T["z0"], T["z1"])
    b.box(.10, 1.02, .40, .95, m, .03, hi, .012); b.text(A.upper(), .56, .83, .10, "Alfa Slab One", hi, .7, ITIM, .008); b.text(B, .56, .64, .17, "Bungee", (PUTI, hi), .8, ITIM, .012); b.text(F, .56, .47, .06, "Rye", PUTI, .8)
    b.box(.10, 1.02, .98, 1.42, d, .03, hi, .010); b.mural(.24, .88, 1.02, 1.38); b.box(.10, 1.02, 1.46, 1.60, m, .01); b.text(("INGAT LAGI", "BAWAL MAINGAY", "HINDI KASKASERO", "SABIT LANG", "BARYA LANG PO", "SAN PEDRO LINE")[int(L["no"]) % 6], .56, 1.53, .07, "Anton", PUTI, .8)
    x, y, w, h = T["T"]; P.c.rectangle(x, y, w, h); P.c.set_source_rgb(*rf); P.c.fill()
    return P


def salamin(f, pts, base=(.30, .31, .33), hati=9, tayo=True):
    """Loob ng ilaw: makintab na reflector na may mga guhit, itim sa gilid"""
    f.path(pts); f.fill((.05, .05, .055)); c = f.P.c; c.save(); f.path(pts); c.clip(); X = [p[0] for p in pts]; Z = [p[1] for p in pts]; a0, a1, z0, z1 = min(X), max(X), min(Z), max(Z)
    for i in range(hati):   # mga hiwa na salit-salit ang kinang
        t0, t1 = i / hati, (i + .80) / hati; q = [(a0 + (a1 - a0) * t0, z0), (a0 + (a1 - a0) * t1, z0), (a0 + (a1 - a0) * t1, z1), (a0 + (a1 - a0) * t0, z1)] if tayo else [(a0, z0 + (z1 - z0) * t0), (a1, z0 + (z1 - z0) * t0), (a1, z0 + (z1 - z0) * t1), (a0, z0 + (z1 - z0) * t1)]
        g = C.LinearGradient(0, f.Z(z1), 0, f.Z(z0)); k = (.75, 1.25, 1.)[i % 3]; [g.add_color_stop_rgb(t, *[min(1, v * k * m_) for v in base]) for t, m_ in ((0, 2.5), (.25, 1.1), (.5, .55), (.75, 1.5), (1, .7))]; f.path(q); c.set_source(g); c.fill()
    c.restore()


def motor(L):
    """Rider 150: matutulis na guhit at pangalan sa kaha at buntot"""
    P = Papel(L["k"]); M = MOTOR; m, d, hi, rf = L["k"]; G = (.05, .05, .055); ulo, iba, bun, gu = L.get("ulo", m), L.get("ibaba", m), L.get("buntot"), L.get("guhit")
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(M[key], M["yb"], M["yf"], M["z0"], M["z1"], flip); s.box(-1.05, 1.05, .1, 1.2, m, 0); L_ = lambda pts, c_: (s.path(pts), s.fill(c_))
        # ibaba (talim at ilalim ng makina), ulo at tapaludo
        L_([(-.30, .1), (.47, .1), (.47, .640), (.335, .690), (.18, .668), (.06, .652), (-.10, .652), (-.30, .652)], iba); L_([(.345, .735), (1.05, .735), (1.05, 1.2), (.345, 1.2)], ulo); L_([(.47, .1), (1.05, .1), (1.05, .735), (.47, .735)], ulo)
        # buntot: madilim, may malaking pangalan
        t = bun or (G if m[0] > .06 or m[2] > .1 else m); L_([(-1.05, .60), (-.04, .60), (-.12, .80), (-1.05, .98)], t)
        if gu:   # mga hiwang pahilis mula buntot pababa sa kaha
            for i in range(7): w = .022 - i * .0016; x = -.16 - i * .040; L_([(x, .628 + max(0, -x - .2) * .22), (x + w, .626 + max(0, -x - .2) * .22), (x + w - .075, .760 + max(0, -x - .2) * .10), (x - .075, .762 + max(0, -x - .2) * .10)], gu)
            for i in range(6): w = .020 - i * .0018; x = .02 + i * .034; L_([(x + .055, .640), (x + .055 + w, .640), (x + w - .015, .500 - i * .012), (x - .015, .500 - i * .012)], gu)
        else: L_([(-.92, .790), (-.30, .672), (-.14, .630), (-.10, .630), (-.30, .686), (-.92, .805)], d if d != G else m)
        s.text("R", -.62, .784, .050, "Bungee", (.72, .04, .05) if gu else hi, .08, skew=.35); s.text("150", -.50, .756, .046, "Bungee", hi, .16, skew=.35); s.text("SAN PEDRO RACING", -.24, .694, .011, "Fira Sans", hi, .2, bold=True, skew=.3) if not gu else None
        # pakpak ng kaha: pangalan at tatlong hiwa
        L_([(-.10, .700), (.20, .720), (.44, .80), (.40, .735), (.20, .672), (-.06, .655)], d); s.text("RIDER", .15, .698, .036, "Bungee", hi, .20, ITIM if hi[0] > .5 else PUTI, .003, skew=.35)
        if not gu:
            for i in range(3): L_([(.27 + i * .032, .615 - i * .012), (.29 + i * .032, .615 - i * .012), (.255 + i * .032, .520 - i * .012), (.235 + i * .032, .520 - i * .012)], hi if i == 1 else d)
        s.text("150", .212, .455, .030, "Bungee", hi, .085); L_([(-.02, .24), (.34, .20), (.40, .165), (-.02, .20)], d); s.text("KAMPILAN", .15, .213, .013, "Anton", hi, .2, skew=.3)
        # ulo: dalawang linya ng letra na pababa sa ilaw, gaya ng nasa tunay
        c_ = PUTI if sum(ulo) < 1.2 else ITIM; s.text("SAN PEDRO", .462, .905, .011, "Bungee", c_, .075, skew=-.5) if gu else None
        L_([(.42, .62), (.62, .645), (.86, .54), (.62, .622)], d) if not gu else None; s.seam([(-.05, .60), (-.12, .78)], .005); s.seam([(.12, .62), (.30, .64)], .005)
    for k_ in ("F", "B"):
        f = P.panel(M[k_], -.45, .45, .1, 1.2); f.box(-.45, .45, .1, 1.2, ulo if k_ == "F" else (bun or G), 0)
        if k_ == "F": f.box(-.45, .45, .1, .735, iba, 0); f.box(-.12, .12, .45, .735, ulo, 0)
        else: f.box(-.12, .12, .545, .655, (.95, .95, .93), .008); f.text(L["no"], 0, .60, .046, "Anton", ITIM, .2)
    # headlight: malaking lente na hinati ng matulis na guhit, ilaw sa magkabilang gilid na may kahel, at maliit na V sa itaas
    x0, x1, z0, z1 = M["hl"]; f = P.panel(M["HL"], x0, x1, z0, z1); f.box(x0, x1, z0, z1, (.012, .012, .014), 0); W = (1., .97, .88)
    itaas = [(-.080, .905), (.080, .905), (.090, .866), (.084, .836), (0, .806), (-.084, .836), (-.090, .866)]; ibaba = [(-.083, .828), (0, .798), (.083, .828), (.074, .782), (.050, .748), (.026, .732), (-.026, .732), (-.050, .748), (-.074, .782)]
    salamin(f, itaas, (.36, .37, .40), 13); salamin(f, ibaba, (.20, .21, .23), 7, False)
    for q in (-1, 1): f.path([(q * .012, .822), (q * .060, .842), (q * .058, .878), (q * .012, .890)]); f.fill((.07, .07, .08)); f.path([(q * .018, .829), (q * .054, .846), (q * .053, .873), (q * .018, .883)]); f.fill((.93, .93, .90)); f.glow([(q * .018, .829), (q * .054, .846), (q * .053, .873), (q * .018, .883)], W)
    f.path([(-.050, .776), (0, .760), (.050, .776), (.040, .752), (.018, .740), (-.018, .740), (-.040, .752)]); f.fill((.06, .06, .07)); [(f.path([(-.076 + i * .006, .820 - i * .017), (0, .792 - i * .015), (.076 - i * .006, .820 - i * .017), (.076 - i * .006, .8185 - i * .017), (0, .7905 - i * .015), (-.076 + i * .006, .8185 - i * .017)]), f.fill((.62, .63, .66))) for i in range(4)]
    v = [(-.090, .8345), (0, .8040), (.090, .8345), (.088, .8290), (0, .7985), (-.088, .8290)]; f.path(v); f.fill((.75, .75, .78)); f.silver(v)
    for q in (-1, 1):
        g_ = [(q * .092, .905), (q * .098, .845), (q * .128, .882), (q * .146, .972), (q * .132, .962)]; salamin(f, g_, (.42, .43, .46), 8); f.path([(q * .112, .876), (q * .128, .900), (q * .137, .950), (q * .122, .930), (q * .112, .905)]); f.fill((.78, .27, .03)); [(f.path([(q * (.097 + i * .008), .858 + i * .012), (q * (.100 + i * .008), .860 + i * .012), (q * (.103 + i * .009), .916 + i * .012), (q * (.100 + i * .009), .914 + i * .012)]), f.fill((.82, .82, .84))) for i in range(4)]
    s_ = [(-.038, .957), (-.024, .957), (0, .943), (.024, .957), (.038, .957), (.030, .934), (0, .914), (-.030, .934)]; salamin(f, s_, (.60, .61, .64), 12); f.glow(s_, W, .8)
    x, y, w, h = M["T"]; P.c.rectangle(x, y, w, h); P.c.set_source_rgb(*rf); P.c.fill(); P.rim = L["rim"]; P.dalawa = L.get("visor", (.02, .02, .023)); return P


def scoot(L):
    """Touch 150: matulis na scooter; LED sa harap at likod"""
    P = Papel(L["k"]); M = SCOOT; m, d, hi, rf = L["k"]; d2 = L["d2"]; W = (.92, .97, 1.)
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(M[key], M["yb"], M["yf"], M["z0"], M["z1"], flip); s.box(-1.05, 1.05, .1, 1.2, m, 0); L_ = lambda pts, c_: (s.path(pts), s.fill(c_))
        # ibabang takip at tapakan: madilim
        L_([(-1.05, .1), (.40, .1), (.36, .345), (.10, .345), (-.06, .400), (-.30, .470), (-1.05, .620)], d)
        # buntot: pangalan at manipis na guhit
        s.text("TOUCH", -.395, .685, .044, "Bungee", hi, .25, skew=.45); s.text("150", -.60, .748, .026, "Bungee", d2, .08, skew=.45); s.seam([(-.10, .48), (-.04, .70)], .005)
        # harap na panangga sa binti: 150 na may pulang dulo, at hiwa
        s.text("150", .385, .662, .034, "Bungee", hi, .11, skew=.30); s.text("S", .462, .674, .034, "Bungee", d2, .03, skew=.30); L_([(.36, .52), (.44, .47), (.48, .36), (.40, .36), (.36, .42)], d); s.seam([(.37, .80), (.56, .66)], .005); s.seam([(.37, .62), (.60, .52)], .005)
    for k_ in ("F", "B"):
        f = P.panel(M[k_], -.45, .45, .1, 1.2); f.box(-.45, .45, .1, 1.2, m, 0)
        if k_ == "F": f.path([(-.050, .955), (.050, .955), (.030, .75), (-.030, .75)]); f.fill(d); f.box(-.45, .45, .1, .42, d, 0)
        else: f.box(-.11, .11, .465, .575, (.95, .95, .93), .008); f.text(L["no"], 0, .52, .044, "Anton", ITIM, .19)
    # harap na ilaw: dalawang lente sa ibaba, at matulis na LED na paakyat sa gilid
    x0, x1, z0, z1 = M["hl"]; f = P.panel(M["HL"], x0, x1, z0, z1); f.box(x0, x1, z0, z1, (.010, .010, .012), 0)
    for q in (-1, 1):
        a = [(q * .008, .628), (q * .118, .640), (q * .104, .560), (q * .062, .548), (q * .008, .548)]; salamin(f, a, (.26, .27, .29), 8); b = [(q * .018, .616), (q * .096, .624), (q * .086, .572), (q * .018, .566)]; f.path(b); f.fill((.05, .05, .06)); c_ = [(q * .030, .606), (q * .082, .611), (q * .075, .580), (q * .030, .577)]; f.path(c_); f.fill((.90, .93, .95)); f.glow(c_, W)
        e = [(q * .056, .650), (q * .150, .676), (q * .206, .711), (q * .206, .704), (q * .150, .666), (q * .056, .641)]; f.path(e); f.fill((.95, .97, 1.)); f.glow(e, W); g_ = [(q * .100, .652), (q * .150, .660), (q * .196, .690), (q * .188, .668), (q * .140, .640)]; salamin(f, g_, (.40, .30, .18), 7); [(f.path([(q * (.112 + i * .018), .652 + i * .007), (q * (.122 + i * .018), .654 + i * .007), (q * (.120 + i * .018), .645 + i * .007), (q * (.110 + i * .018), .643 + i * .007)]), f.fill((.80, .34, .05))) for i in range(4)]
    # likod na ilaw: kahel na bara at limang bloke bawat gilid, pulang LED sa gitna, at bahaghari sa dulo
    x0, x1, z0, z1 = M["tl"]; b = P.panel(M["TL"], x0, x1, z0, z1); b.box(x0, x1, z0, z1, (.030, .020, .022), 0); K, R_ = (1., .42, .05), (1., .03, .02)
    for q in (-1, 1):
        e = [(q * .040, .850), (q * .118, .838), (q * .122, .822), (q * .046, .836)]; b.path(e); b.fill((.98, .58, .22)); b.glow(e, K)
        for i in range(5): x = .050 + i * .014; e = [(q * x, .828 - i * .002), (q * (x + .011), .826 - i * .002), (q * (x + .009), .806 - i * .001), (q * (x + .001), .808 - i * .001)]; b.path(e); b.fill((.98, .62, .28)); b.glow(e, K)
        for i in range(5):
            for j_ in range(3): x, z = .006 + j_ * .0125 + (i % 2) * .004, .840 - i * .0165; e = [(q * x, z), (q * (x + .0085), z), (q * (x + .0085), z - .010), (q * x, z - .010)]; b.path(e); b.fill((.80, .03, .03)); b.glow(e, R_)
        for i, k_ in enumerate(((1, .1, .1), (1, .75, .1), (.2, 1, .3), (.1, .8, 1), (.35, .2, 1), (1, .15, .8))): z = .806 - i * .0085; e = [(q * .108, z), (q * .126, z), (q * .126, z - .0085), (q * .108, z - .0085)]; b.path(e); b.fill(k_); b.glow(e, k_)
    x, y, w, h = M["T"]; P.c.rectangle(x, y, w, h); P.c.set_source_rgb(*rf); P.c.fill(); P.rim = L["rim"]; P.dalawa = d; P.pinta = .46; return P


def tank(L):
    """Tanke: camo sa lahat ng panig, numero at pangalan"""
    P = Papel(L["k"]); M = TANK; m, d, hi, rf = L["k"]; K = L["kam"]; d2 = L["d2"]; r = random.Random(L["no"])
    def kam(s, a0, a1, z0, z1, n, k):
        s.box(a0, a1, z0, z1, K[0], 0)
        for i in range(n):   # malalaking hindi pantay na patse
            c_ = K[1 + i % 3]; x, z = r.uniform(a0, a1), r.uniform(z0, z1); w, h = r.uniform(.35, .95) * k, r.uniform(.16, .38) * k; t = r.uniform(-.5, .5); q = 13
            pts = [(x + math.cos(j / q * math.tau) * w * (.6 + .4 * r.random()) - math.sin(j / q * math.tau) * h * t, z + math.sin(j / q * math.tau) * h * (.6 + .4 * r.random()) + math.cos(j / q * math.tau) * w * t * .3) for j in range(q)]; s.path(pts); s.fill(c_)
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(M[key], M["yb"], M["yf"], M["z0"], M["z1"], flip); kam(s, -3.3, 3.3, 0, 2.7, 46, 1.)
        s.text(L["no"], -.20, 1.92, .26, "Anton", hi, .62); s.text("KALABAW", -1.45, 1.22, .13, "Bungee", hi, .85); [s.box(.42 + i * .10, .48 + i * .10, 1.80, 1.98, d2, 0) for i in range(3)]
    f = P.panel(M["F"], -1.6, 1.6, 0, 2.7); kam(f, -1.6, 1.6, 0, 2.7, 26, .8); f.text("KALABAW", 0, 1.20, .15, "Bungee", hi, 1.0); [(f.path([(q * .95, .80), (q * 1.30, .80), (q * 1.30, .72), (q * .95, .72)]), f.fill(d2)) for q in (-1, 1)]
    b = P.panel(M["B"], -1.6, 1.6, 0, 2.7); kam(b, -1.6, 1.6, 0, 2.7, 26, .8); b.text(L["no"], -.95, 1.24, .20, "Anton", hi, .5)
    t = P.panel(M["T"], -3.3, 3.3, -1.6, 1.6); kam(t, -3.3, 3.3, -1.6, 1.6, 60, 1.); P.rim = L["rim"]; P.dalawa = d; P.pinta = .62; return P


def babala(s, a0, a1, z0, z1, L, n=9):
    """Guhit na dilaw at itim na pang-babala"""
    s.box(a0, a1, z0, z1, (.95, .62, .04), 0); c = s.P.c; c.save(); s.rrect(a0, a1, z0, z1, 0); c.clip(); h = z1 - z0; w = (a1 - a0) / n
    for i in range(-2, n + 2): s.path([(a0 + i * w, z0), (a0 + (i + .5) * w, z0), (a0 + (i + .5) * w + h, z1), (a0 + i * w + h, z1)]); s.fill((.03, .03, .035))
    c.restore()


def hukay(L):
    """Backhoe ng kathang-isip na ANAHAW"""
    P = Papel(L["k"]); M = HUKAY; m, d, hi, rf = L["k"]
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(M[key], M["yb"], M["yf"], 0, 3., flip); s.box(-2.4, 4.4, 0, 3., m, 0); s.box(-1.5, 1.2, .98, 1.13, d, 0); babala(s, -1.95, -1.46, 1.20, 1.42, L, 3); s.text("ANAHAW", -.82, 1.72, .17, "Bungee", hi, .95); s.text(L["no"], -.82, 1.48, .13, "Anton", hi, .5)
        s.text("ANAHAW 200", 3.02, 1.80, .15, "Bungee", hi, 1.10); s.seam([(-1.42, 1.18), (-1.42, 1.90)]); s.seam([(-.30, 1.18), (-.30, 1.90)]); s.seam([(-1.42, 1.60), (-.30, 1.60)], .008); [s.box(-1.30 + i * .10, -1.25 + i * .10, 1.22, 1.38, d, .01) for i in range(9)]
    for key in "FB": f = P.panel(M[key], -1.6, 1.6, 0, 3.); f.box(-1.6, 1.6, 0, 3., m, 0); babala(f, -1.1, 1.1, 1.12, 1.34, L, 9) if key == "B" else None; f.text("LUMAYO SA IKOT", 0, 1.56, .10, "Anton", hi, 1.0) if key == "B" else None
    t = P.panel(M["T"], -2.4, 4.4, -1.6, 1.6); t.box(-2.4, 4.4, -1.6, 1.6, m, 0); P.rim = L["rim"]; P.dalawa = L["d2"]; P.pinta = .46; return P


def dozer(L):
    P = Papel(L["k"]); M = DOZER; m, d, hi, rf = L["k"]
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(M[key], M["yb"], M["yf"], 0, 2.9, flip); s.box(-2.6, 2.9, 0, 2.9, m, 0); s.text("ANAHAW D60", .92, 1.50, .13, "Bungee", hi, 1.25); [s.box(.30 + i * .11, .36 + i * .11, 1.02, 1.34, d, .01) for i in range(12)]; s.seam([(.06, .8), (.06, 1.72)]); s.text(L["no"], -1.32, 1.42, .14, "Anton", hi, .5); babala(s, .2, 2.2, .53, .70, L, 12)
    f = P.panel(M["F"], -1.7, 1.7, 0, 2.9); f.box(-1.7, 1.7, 0, 2.9, m, 0); f.text("ANAHAW", 0, .70, .30, "Bungee", hi, 1.9); babala(f, -1.62, 1.62, 1.02, 1.24, L, 16)
    for q in (-1, 1): babala(f, *sorted((q * 1.62, q * 1.30)), .30, 1.02, L, 2)
    b = P.panel(M["B"], -1.7, 1.7, 0, 2.9); b.box(-1.7, 1.7, 0, 2.9, m, 0); babala(b, -.82, .82, 1.12, 1.30, L, 8); b.text("LUMAYO", 0, 1.50, .15, "Anton", hi, .8)
    t = P.panel(M["T"], -2.6, 2.9, -1.7, 1.7); t.box(-2.6, 2.9, -1.7, 1.7, m, 0); P.rim = L["rim"]; P.dalawa = L["d2"]; P.pinta = .46; return P


def ebike(L):
    """Ebike na apat ang gulong; TROPA EV ang pangalan"""
    P = Papel(L["k"]); M = EBIKE; m, d, hi, rf = L["k"]; d2 = L["d2"]; W = (.95, .98, 1.)
    for key, flip in (("R", False), ("L", True)):
        s = P.panel(M[key], M["yb"], M["yf"], M["z0"], M["z1"], flip); s.box(-1.3, 1.3, .2, 1.8, m, 0)
        [(s.path([(-1.22, .655 - i * .030), (-.52, .600 - i * .030), (-.52, .588 - i * .030), (-1.22, .640 - i * .030)]), s.fill(c_)) for i, c_ in enumerate((hi, d2, hi))]
        s.text("TROPA", -.85, .672, .050, "Bungee", hi, .28, skew=.2); s.text("EV", -.655, .668, .046, "Bungee", d2, .09, skew=.2); s.text("4 SAKAY", -.02, .55, .030, "Anton", hi, .20); s.box(-.12, .08, .40, .50, (.80, .82, .84), .01); s.text("48V 500W", -.02, .45, .024, "Fira Sans", ITIM, .16, bold=True)
        s.path([(.62, .62), (.94, .74), (1.24, .72), (1.24, .700), (.94, .715), (.62, .595)]); s.fill(d2); s.seam([(.62, .36), (.62, .92)], .006); s.seam([(-.52, .32), (-.52, .70)], .006)
    f = P.panel(M["F"], -.55, .55, .2, 1.8); f.box(-.55, .55, .2, 1.8, m, 0); f.text("TROPA", 0, .875, .040, "Bungee", hi, .22, skew=.1); f.box(-.40, .40, .36, .42, d, .01)
    b = P.panel(M["B"], -.55, .55, .2, 1.8); b.box(-.55, .55, .2, 1.8, m, 0); b.box(-.17, .17, .50, .64, (.95, .95, .93), .01); b.text(L["no"], 0, .57, .062, "Anton", ITIM, .28); b.box(-.20, .20, 1.06, 1.14, d, .015); b.text("TROPA EV", 0, 1.10, .046, "Bungee", PUTI, .34)
    # harap: itim na maskara, dalawang pahilis na ilaw, at butas na ihawan
    x0, x1, z0, z1 = M["hl"]; h_ = P.panel(M["HL"], x0, x1, z0, z1); h_.box(x0, x1, z0, z1, m, 0); mk = [(-.47, .835), (0, .800), (.47, .835), (.44, .690), (.20, .655), (-.20, .655), (-.44, .690)]; h_.path(mk); h_.fill((.018, .018, .022)); h_.text("TROPA EV", 0, .728, .038, "Bungee", (.80, .81, .84), .24, skew=.1)
    for q in (-1, 1):
        a = [(q * .155, .790), (q * .450, .822), (q * .425, .712), (q * .300, .700), (q * .170, .735)]; salamin(h_, a, (.34, .35, .38), 10); [(h_.path(e), h_.fill((.93, .95, .97)), h_.glow(e, W)) for e in ([(q * .205, .775), (q * .290, .786), (q * .285, .738), (q * .210, .745)], [(q * .315, .788), (q * .400, .798), (q * .388, .735), (q * .312, .738)])]; e = [(q * .165, .800), (q * .455, .832), (q * .452, .822), (q * .165, .791)]; h_.path(e); h_.fill((.95, .97, 1.)); h_.glow(e, W)
        h_.box(*sorted((q * .465, q * .490)), .60, .66, (.85, .36, .05), .004)
    gr = [(-.36, .600), (.36, .600), (.30, .470), (-.30, .470)]; h_.path(gr); h_.fill((.02, .02, .023))
    for i in range(19):
        for j_ in range(5): h_.P.c.new_path(); h_.P.c.arc(h_.X(-.315 + i * .035 + (j_ % 2) * .017), h_.Z(.582 - j_ * .024), .0085 * h_.u, 0, 7); h_.fill((.16, .16, .17))
    # likod na ilaw
    x0, x1, z0, z1 = M["tl"]; t = P.panel(M["TL"], x0, x1, z0, z1); t.box(x0, x1, z0, z1, m, 0)
    for q in (-1, 1):
        a = [(q * .205, .690), (q * .455, .690), (q * .455, .590), (q * .205, .590)]; t.path(a); t.fill((.16, .012, .016)); e = [(q * .215, .682), (q * .445, .682), (q * .445, .672), (q * .225, .672), (q * .225, .608), (q * .445, .608), (q * .445, .598), (q * .215, .598)]; t.path(e); t.fill((.85, .04, .04)); t.glow(e, (1., .03, .02))
        [(t.path(e), t.fill(c_)) for e, c_ in (([(q * .245, .660), (q * .330, .660), (q * .330, .620), (q * .245, .620)], (.55, .02, .03)), ([(q * .345, .660), (q * .385, .660), (q * .385, .620), (q * .345, .620)], (.80, .80, .78)), ([(q * .400, .660), (q * .435, .660), (q * .435, .620), (q * .400, .620)], (.85, .36, .05)))]
    x, y, w, h = M["T"]; P.c.rectangle(x, y, w, h); P.c.set_source_rgb(*rf); P.c.fill(); P.rim = L["rim"]; P.dalawa = d; P.upo = (.045, .045, .05); return P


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
    hibla = cv2.resize(r.random((S // 4, 24), np.float32), (S, S), interpolation=cv2.INTER_LINEAR); base = ((.60 + .035 * (sp - .5) + .10 * (n1 - .5) + .05 * (hibla - .5)) if name.startswith('jeepb') else (.46 + .13 * (sp - .5) + .10 * (n1 - .5)))[..., None] * np.array([.99, 1., .985], np.float32); base = base * (1 - ch[..., None]) + ch[..., None] * .66
    out = base * (1 - al) + col * al; metal = np.clip((1 - al[..., 0]) * .85 + ch, 0, 1) * (1 - al[..., 0] * (1 - ch)); rough = np.where(al[..., 0] > .5, .34 + .2 * (n1 - .5), .30 + .05 * (sp - .5) + .10 * (n1 - .5) if name.startswith('jeepb') else .46 + .16 * (sp - .5)) * (1 - ch) + .16 * ch
    # swatches
    if getattr(P, 'pinta', None): rough = np.where(al[..., 0] > .5, P.pinta + .16 * (n1 - .5), rough) * (1 - ch) + .16 * ch
    if name.startswith(('motor', 'scoot', 'ebike', 'tank', 'hukay', 'dozer', 'trak', 'pickup')): SW2 = dict(led=((.92, .95, .97), 0., .10), amber=((.80, .33, .04), 0., .10), ledpula=((.72, .03, .03), 0., .10), rgb=((.2, .6, .9), 0., .1), bakal=((.50, .50, .51), 1., .34), kintab=((.012, .012, .014), 0., .10), dalawa=(P.dalawa, 0., getattr(P, 'pinta', .30)), usok=((.03, .032, .036), .0, .06))
    else: SW2 = {}
    SW = dict(galva=None, main=(P.k[0], .0, .35), chrome=((.70, .71, .72), 1., .14), goma=((.030, .030, .032), 0., .85), loob=((.13, .13, .135), .3, .7), upuan=(getattr(P, 'rim', P.k[1]), 0., .32 if hasattr(P, 'rim') else .55), ilaw=((.93, .93, .88), .0, .08), pula=((.65, .03, .02), .0, .15))
    SW.update(SW2)
    for i, nme in enumerate(SWATCH):
        if SW.get(nme) is None: continue
        c_, mt, ro = SW[nme]; xx, yy, w, h = [v * SS for v in swbox(spec, i)]; sl = np.s_[yy:yy + h, xx:xx + w]; out[sl] = np.array(c_[::-1], np.float32) * (1 + .12 * (n3[sl] - .5))[..., None]; metal[sl] = mt; rough[sl] = np.clip(ro + .1 * (n1[sl] - .5), .06, 1); gh[sl] = 0
    # salamin ng mga ilaw: makintab, walang gasgas
    linis = np.ones((S, S), np.float32)
    for k_ in ('HL', 'TL'):
        if k_ in spec: x, y, w, h = [v * SS for v in spec[k_]]; sl = np.s_[y:y + h, x:x + w]; rough[sl] = np.where(ch[sl] > .5, .14, .07); linis[sl] = 0; gh[sl] = 0
    # luma: gasgas, dumi sa ibaba, kalawang sa dugtungan
    chip = linis * ((n3 > .74) & (al[..., 0] > .5) & (n2 > .52)).astype(np.float32); chip *= (n1 > .62) if SW2 else 1.; chip = cv2.GaussianBlur(chip, (3, 3), 0); out = out * (1 - chip[..., None]) + chip[..., None] * .40; metal = np.maximum(metal, chip * .7)
    dirt = np.zeros((S, S), np.float32)
    for k_ in ("R", "L", "F", "B"): x, y, w, h = [v * SS for v in spec[k_]]; g = np.linspace(0, 1, h)[:, None] ** 6; dirt[y:y + h, x:x + w] = g * .6
    dirt = np.clip(dirt * (.5 + n1) + np.clip(n2 - .62, 0, 1) * .7 * n3, 0, .8); mud = np.array([.20, .27, .33], np.float32); out = out * (1 - dirt[..., None]) + mud * dirt[..., None]; metal *= 1 - dirt; rough = rough * (1 - dirt) + .9 * dirt
    rust = np.clip(cv2.GaussianBlur(gh, (0, 0), 5) * 2.4, 0, 1) * np.clip(n3 - .45, 0, 1) * 1.6 * (metal > .3); out = out * (1 - rust[..., None]) + np.array([.07, .15, .32], np.float32) * rust[..., None]; metal *= 1 - rust; rough = np.maximum(rough, rust * .8)
    down = lambda im: cv2.resize(im, (N, N), interpolation=cv2.INTER_AREA); wr = lambda t, im: cv2.imwrite(f"{OUT}/{name}_{t}.jpg", np.clip(down(im) * 255 + .5, 0, 255).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, 92, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, 0x111111]); wr("c", np.clip(out, 0, 1))
    if extra:
        H = -gh * 1.6 + (.02 if name.startswith('jeepb') else .10) * sp * (1 - al[..., 0]) + .25 * cv2.GaussianBlur(n1, (0, 0), 3) * 2; H = cv2.GaussianBlur(H.astype(np.float32), (0, 0), 1.); gx, gy = cv2.Sobel(H, cv2.CV_32F, 1, 0) * .35, cv2.Sobel(H, cv2.CV_32F, 0, 1) * .35; L = np.sqrt(gx * gx + gy * gy + 1); wr("n", np.dstack([1 / L, gy / L, -gx / L]) * .5 + .5)
        ao = 1 - .5 * cv2.GaussianBlur(gh, (0, 0), 3); wr("orm", np.dstack([metal, rough, ao]))
        if SW2:   # mga umiilaw
            e = np.frombuffer(bytes(P.e.get_data()), np.uint8).reshape(N, N, 4)[..., :3].astype(np.float32).copy()
            for nme, c_ in (("led", (.92, .97, 1.)), ("amber", (1., .42, .05)), ("ledpula", (1., .03, .02))): x, y, w, h = swbox(spec, SWATCH.index(nme)); e[y:y + h, x:x + w] = np.array(c_[::-1]) * 255
            cv2.imwrite(f"{OUT}/{name}_e.jpg", cv2.resize(cv2.GaussianBlur(e, (0, 0), 1.2), (1024, 1024), interpolation=cv2.INTER_AREA), [cv2.IMWRITE_JPEG_QUALITY, 88])


if __name__ == "__main__":
    for n, f, sp, LL in (("jeep", jeep, JEEP, JEEPS), ("jeepb", jeepb, JEEP, JEEPBS), ("trike", trike, TRIKE, TRIKES), ("motor", motor, MOTOR, MOTORS), ("scoot", scoot, SCOOT, SCOOTS), ("ebike", ebike, EBIKE, EBIKES), ("tank", tank, TANK, TANKS), ("hukay", hukay, HUKAY, MAKINA), ("dozer", dozer, DOZER, MAKINA)):
        for i, L in enumerate(LL):
            if len(sys.argv) < 2 or n + str(i) in sys.argv or n in sys.argv: tapos(f(L), sp, f"{n}{i}" if i else n, i == 0); print(n, i, flush=True)
