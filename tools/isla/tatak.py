"""Mga karatula ng tindahan at kainan (tatak_*.jpg) at mga paninda sa istante (paninda_*.jpg) -> assets/textures. Kathang-isip ang lahat ng pangalan at guhit.
tatak 4096: 5 karatula (4096 x 420), 2 menu (2048 x 760), 5 sagisag (640), 6 paskil (590). paninda 2048: 10 hilera ng paninda (140 px), tapos 4 na ref (512 x 640)."""
import cairocffi as C, cv2, numpy as np, math, os, random
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures"); R_ = random.Random(5)
W, K = (.97, .97, .95), (.07, .06, .08); MAG, RED, BLU, YEL, GRN = (.70, .08, .50), (.83, .07, .09), (.05, .22, .60), (1., .80, .05), (.02, .42, .18)
class G:
    def __init__(s, n, ss=1): s.n, s.ss = n, ss; s.s = C.ImageSurface(C.FORMAT_RGB24, n * ss, n * ss); s.c = C.Context(s.s); s.c.scale(ss, ss)
    def R(s, x, y, w, h, col, r=0):
        c = s.c; c.new_path()
        if r: [c.arc(x + a, y + b, r, q * math.pi / 2, (q + 1) * math.pi / 2) for a, b, q in ((w - r, h - r, 0), (r, h - r, 1), (r, r, 2), (w - r, r, 3))]; c.close_path()
        else: c.rectangle(x, y, w, h)
        c.set_source_rgb(*col); c.fill()
    def O(s, x, y, a, col, b=None): c = s.c; c.save(); c.translate(x, y); c.scale(a, b or a); c.new_path(); c.arc(0, 0, 1, 0, math.tau); c.restore(); c.set_source_rgb(*col); c.fill()
    def P(s, pts, col): c = s.c; c.new_path(); [c.line_to(*p) for p in pts]; c.close_path(); c.set_source_rgb(*col); c.fill()
    def L(s, pts, col, w): c = s.c; c.new_path(); [c.line_to(*p) for p in pts]; c.set_line_cap(C.LINE_CAP_ROUND); c.set_line_join(C.LINE_JOIN_ROUND); c.set_line_width(w); c.set_source_rgb(*col); c.stroke()
    def T(s, t, x, y, h, f, col, w=None, out=None, ow=6, skew=0., bold=False):
        c = s.c; c.save(); c.select_font_face(f, C.FONT_SLANT_NORMAL, C.FONT_WEIGHT_BOLD if bold else C.FONT_WEIGHT_NORMAL); c.set_font_size(100); xb, yb, tw, th, xa, _ = c.text_extents(t); H = c.text_extents("H")[3]; k = h / H; kx = min(k, w / tw) if w else k; c.translate(x, y); c.transform(C.Matrix(1, 0, -skew, 1, 0, 0)); c.scale(kx, k); c.move_to(-xb - tw / 2, H / 2); c.text_path(t); p = c.copy_path(); c.new_path(); c.set_line_join(C.LINE_JOIN_ROUND)
        if out: c.append_path(p); c.set_source_rgb(*out); c.set_line_width(ow * 2 / k); c.stroke()
        c.append_path(p); c.set_source_rgb(*col); c.fill(); c.restore()
    def img(s): a = np.ndarray((s.n * s.ss, s.n * s.ss, 4), np.uint8, bytes(s.s.get_data()))[..., :3]; return cv2.resize(a, (s.n, s.n), interpolation=cv2.INTER_AREA) if s.ss > 1 else a.copy()
# ---- sariling sagisag ng bawat tindahan (r = kalahating laki)
def basket(g, x, y, r, a, b):   # basket na humaharurot
    for i, (dy, l) in enumerate(((-.42, .55), (-.05, .8), (.32, .5))): g.L([(x - r * (.55 + l), y + r * dy), (x - r * .62, y + r * dy)], a, r * .11)
    g.L([(x - r * .25, y - r * .15), (x + r * .02, y - r * .72), (x + r * .55, y - r * .72), (x + r * .78, y - r * .15)], a, r * .13); g.P([(x - r * .5, y - r * .2), (x + r * 1.02, y - r * .2), (x + r * .8, y + r * .68), (x - r * .28, y + r * .68)], a)
    for i in range(4): q = x - r * .16 + i * r * .29; g.L([(q, y), (q + r * .02, y + r * .46)], b, r * .09)
def beta(g, x, y, r): g.O(x, y, r, BLU); g.O(x, y, r * .86, W); g.O(x, y, r * .76, BLU); g.T("ß", x, y - r * .02, r * .92, "Fira Sans", YEL, bold=True)
def dahon(g, x, y, r, a, b):
    c = g.c; c.save(); c.translate(x, y); c.rotate(.6); c.scale(r, r); c.move_to(0, 1.); c.curve_to(-.95, .45, -.75, -.6, 0, -1.); c.curve_to(.75, -.6, .95, .45, 0, 1.); c.restore(); c.set_source_rgb(*a); c.fill()
    ro = lambda u, v: (x + r * (u * math.cos(.6) - v * math.sin(.6)), y + r * (u * math.sin(.6) + v * math.cos(.6))); g.L([ro(0, 1.18), ro(0, -.7)], b, r * .09); [g.L([ro(0, v), ro(sg * .42, v - .34)], b, r * .06) for v in (.6, .2, -.2) for sg in (-1, 1)]
def burger(g, x, y, r, bigote=True):   # burger na may salakot at bigote
    B, D = (.90, .58, .22), (.45, .22, .10); c = g.c
    c.save(); c.translate(x, y + r * .02); c.scale(r * .88, r * .62); c.new_path(); c.arc(0, 0, 1, math.pi, 0); c.close_path(); c.restore(); c.set_source_rgb(*B); c.fill()
    g.R(x - r * .95, y + r * .02, r * 1.9, r * .13, (.30, .62, .18), r * .06); g.R(x - r * .9, y + r * .15, r * 1.8, r * .2, D, r * .09); g.P([(x - r * .8, y + r * .13), (x + r * .8, y + r * .13), (x + r * .3, y + r * .30), (x - r * .1, y + r * .16), (x - r * .5, y + r * .28)], YEL); g.R(x - r * .88, y + r * .36, r * 1.76, r * .32, B, r * .14)
    g.P([(x - r * .92, y - r * .42), (x, y - r * 1.12), (x + r * .92, y - r * .42)], (.86, .70, .40)); [g.L([(x, y - r * 1.05), (x + r * q, y - r * .46)], (.62, .46, .22), r * .025) for q in (-.6, -.3, 0, .3, .6)]
    if bigote:
        for sg in (-1, 1): g.O(x + sg * r * .3, y - r * .28, r * .075, K); c.new_path(); c.move_to(x, y - r * .14); c.curve_to(x + sg * r * .2, y - r * .22, x + sg * r * .42, y - r * .10, x + sg * r * .58, y - r * .20); c.curve_to(x + sg * r * .5, y + r * .06, x + sg * r * .15, y + r * .04, x, y - r * .06); c.close_path(); c.set_source_rgb(*K); c.fill()
def hita(g, x, y, r, a=(.80, .45, .12)):   # pritong hita ng manok
    c = g.c; c.save(); c.translate(x, y); c.rotate(-.7); c.scale(r, r); c.set_line_cap(C.LINE_CAP_ROUND); c.set_line_width(.2); c.set_source_rgb(.98, .95, .86); c.move_to(0, .3); c.line_to(0, .92); c.stroke(); [(c.arc(q, .98, .14, 0, math.tau), c.fill()) for q in (-.1, .1)]
    c.move_to(-.1, .5); c.curve_to(-.75, .2, -.8, -.9, 0, -.95); c.curve_to(.8, -.9, .75, .2, .1, .5); c.close_path(); c.set_source_rgb(*a); c.fill(); q = random.Random(3)
    for _ in range(26): t, d = q.random() * 6.28, q.random() ** .5; c.arc(.5 * d * math.cos(t), -.28 + .55 * d * math.sin(t), q.uniform(.03, .07), 0, math.tau); c.set_source_rgb(*[v * q.choice((.78, 1.18)) for v in a]); c.fill()
    c.restore()
g = G(4096); N = 4096; g.R(0, 0, N, N, W); H = 420
# 0 Madali
g.R(0, 0, N, H, MAG); g.R(0, H - 46, N, 46, W); basket(g, 520, 190, 135, W, MAG); g.T("MADALI", 2050, 158, 210, "Bungee", W, 1900, skew=.16); g.T("MURANG GROCERY  *  BILIS LABAS", 2050, 322, 58, "Fira Sans", W, 1900, bold=True); basket(g, 3600, 190, 135, W, MAG)
# 1 Betamart
y = H; g.R(0, y, N, H, RED); g.R(0, y + 318, N, 42, YEL); g.R(0, y + 360, N, 60, BLU); beta(g, 640, y + 170, 150); g.T("BETAMART", 2130, y + 165, 215, "Alfa Slab One", W, 2100, BLU, 12); beta(g, 3560, y + 170, 150)
# 2 Puregreen
y = 2 * H; g.R(0, y, N, H, GRN); g.R(0, y, N, 34, YEL); g.R(0, y + H - 34, N, 34, YEL); dahon(g, 480, y + 200, 128, YEL, GRN); g.T("PUREGREEN", 2060, y + 170, 200, "Bungee", YEL, 2500, (.0, .22, .08), 10); g.T("SUPERMARKET  *  PALENGKE PRICE ARAW-ARAW", 2060, y + 326, 54, "Fira Sans", W, 2300, bold=True); dahon(g, 3640, y + 200, 128, YEL, GRN)
# 3 MangRonalds
y = 3 * H; g.R(0, y, N, H, RED); g.R(0, y + H - 40, N, 40, YEL); g.O(520, y + 196, 172, YEL); burger(g, 520, y + 222, 118); g.T("MangRonalds", 2130, y + 185, 215, "Lobster", YEL, 2300, (.45, .02, .03), 10); g.O(3650, y + 196, 172, YEL); burger(g, 3650, y + 222, 118)
# 4 Beelijins
y = 4 * H; g.R(0, y, N, H, W); g.R(0, y, N, 52, RED); g.R(0, y + H - 52, N, 52, RED); g.O(560, y + 210, 140, YEL); hita(g, 560, y + 205, 100); g.T("Beelijins", 2080, y + 194, 180, "Alfa Slab One", RED, 2000, YEL, 12); g.O(3560, y + 210, 140, YEL); hita(g, 3560, y + 205, 100)
# ---- mga menu
def menu(x0, y0, bg, hd, name, items, icon):
    g.R(x0, y0, 2048, 760, bg)
    for i, (t, p) in enumerate(items):
        x = x0 + 24 + (i % 4) * 504; y = y0 + 120 + (i // 4) * 318; g.R(x, y, 488, 300, W, 22); icon(i, x + 130, y + 128, 88); g.R(x + 268, y + 60, 196, 96, YEL, 20); g.T(p, x + 366, y + 108, 58, "Anton", RED, 176); g.T(t, x + 244, y + 256, 34, "Fira Sans", K, 450, bold=True)
    g.T(name, x0 + 1024, y0 + 62, 64, "Bungee", hd, 1800)
def fries(x, y, r): [g.L([(x - r * .45 + i * r * .18, y + r * .3), (x - r * .6 + i * r * .24, y - r * (.75 + .2 * (i % 2)))], (.97, .78, .25), r * .15) for i in range(6)]; g.P([(x - r * .62, y - r * .15), (x + r * .62, y - r * .15), (x + r * .45, y + r * .85), (x - r * .45, y + r * .85)], RED)
def baso(x, y, r, a): g.P([(x - r * .5, y - r * .55), (x + r * .5, y - r * .55), (x + r * .36, y + r * .85), (x - r * .36, y + r * .85)], a); g.R(x - r * .58, y - r * .7, r * 1.16, r * .18, W, 6); g.R(x - r * .58, y - r * .7, r * 1.16, r * .05, (.7, .7, .7)); g.L([(x + r * .1, y - r * .7), (x + r * .25, y - r * 1.15)], K, r * .07)
def kanin(x, y, r): g.O(x, y + r * .4, r, (.85, .87, .9), r * .45); g.O(x - r * .3, y + r * .1, r * .5, W, r * .42); g.L([(x - r * .3, y - r * .1)] * 2, (.9, .9, .88), 4); hita(g, x + r * .35, y, r * .62)
def pasta(x, y, r): g.O(x, y + r * .3, r, (.85, .87, .9), r * .5); [g.O(x + q * r * .2, y + r * .12 - abs(q) * 3, r * .5, (.93, .72, .32), r * .3) for q in (-1, 0, 1)]; g.O(x, y - r * .05, r * .48, (.75, .14, .06), r * .24); [g.O(x + q * r * .2, y - r * .1, r * .1, (.60, .25, .12)) for q in (-1, 0, 1)]
def sorbet(x, y, r): g.P([(x - r * .4, y), (x + r * .4, y), (x, y + r)], (.86, .62, .32)); [g.O(x, y - r * q, r * (.48 - q * .3), (.98, .96, .88), r * .22) for q in (0, .25, .5)]
menu(0, 2100, (.35, .03, .04), YEL, "MENU NI MANG RONALD", (("BURGER NI MANG", "P45"), ("DOBLENG BURGER", "P79"), ("PATATAS", "P35"), ("SOFTDRINKS", "P25"), ("MANOK + KANIN", "P89"), ("SPAGHETTI", "P55"), ("SORBETES", "P15"), ("KAPE BARAKO", "P20")), lambda i, x, y, r: [lambda: burger(g, x, y + 12, r, False), lambda: (burger(g, x - 22, y + 6, r * .8, False), burger(g, x + 26, y + 24, r * .8, False)), lambda: fries(x, y, r), lambda: baso(x, y, r, RED), lambda: kanin(x, y, r), lambda: pasta(x, y, r), lambda: sorbet(x, y - 6, r), lambda: baso(x, y, r, (.36, .2, .1))][i]())
menu(2048, 2100, (.80, .05, .07), W, "SARAP NG BEELIJINS", (("1 PC. MANOK", "P82"), ("2 PC. MANOK", "P159"), ("SPAG NI TITA", "P60"), ("BURGER PINOY", "P40"), ("MANOK + SPAG", "P135"), ("PATATAS", "P38"), ("SOPAS", "P45"), ("ICED TEA", "P25")), lambda i, x, y, r: [lambda: kanin(x, y, r), lambda: (hita(g, x - 30, y, r * .8), hita(g, x + 30, y + 14, r * .8)), lambda: pasta(x, y, r), lambda: burger(g, x, y + 12, r, False), lambda: (pasta(x - 14, y + 14, r * .8), hita(g, x + 44, y - 8, r * .6)), lambda: fries(x, y, r), lambda: (g.O(x, y + 10, r, (.2, .4, .7), r * .5), g.O(x, y - 2, r * .84, (.96, .9, .72), r * .36)), lambda: baso(x, y, r, (.72, .38, .10))][i]())
# ---- sagisag: 640 px bawat isa
y = 2860
for i, (bg, f) in enumerate(((MAG, lambda x, y: (basket(g, x + 40, y - 40, 170, W, MAG), g.T("MADALI", x, y + 220, 84, "Bungee", W, 540))), (RED, lambda x, y: (g.R(x - 320, y + 250, 640, 70, BLU), g.R(x - 320, y + 222, 640, 28, YEL), beta(g, x, y - 62, 205), g.T("BETAMART", x, y + 178, 56, "Alfa Slab One", W, 560))), (GRN, lambda x, y: (dahon(g, x, y - 60, 180, YEL, GRN), g.T("PUREGREEN", x, y + 235, 66, "Bungee", YEL, 580))), (RED, lambda x, y: (g.O(x, y - 50, 230, YEL), burger(g, x, y - 20, 160), g.T("MangRonalds", x, y + 240, 84, "Lobster", YEL, 590))), (W, lambda x, y: (g.R(x - 320, y - 320, 640, 34, RED), g.R(x - 320, y + 286, 640, 34, RED), g.O(x, y - 50, 200, YEL), hita(g, x, y - 55, 145), g.T("Beelijins", x, y + 215, 84, "Alfa Slab One", RED, 560))))): g.R(i * 640, y, 640, 640, bg); f(i * 640 + 320, y + 320)
g.R(3200, y, 896, 640, (.88, .88, .86)); g.R(3230, y + 30, 836, 270, (.12, .45, .2), 20); g.T("ENTRANCE", 3648, y + 165, 110, "Anton", W, 760); g.R(3230, y + 335, 836, 270, (.8, .1, .1), 20); g.T("EXIT", 3648, y + 470, 120, "Anton", W, 760)
# ---- paskil: 590 px bawat isa
y = 3503
def pk(i, bg, rows): g.R(i * 590, y, 590, 590, bg); g.R(i * 590 + 16, y + 16, 558, 558, [min(1, v * 1.12 + .02) for v in bg]); [g.T(t, i * 590 + 295, y + q, h, f, col, 510, bold=f == "Fira Sans") for t, q, h, f, col in rows]
pk(0, YEL, (("SALE!", 170, 150, "Bungee", RED), ("BUY 1", 340, 90, "Anton", K), ("TAKE 1", 470, 90, "Anton", K))); pk(1, MAG, (("BAGSAK", 160, 110, "Bungee", W), ("PRESYO", 300, 100, "Bungee", YEL), ("LINGGO-LINGGO", 460, 48, "Fira Sans", W))); pk(2, BLU, (("LOAD", 150, 110, "Bungee", YEL), ("BILLS PAYMENT", 300, 56, "Fira Sans", W), ("PADALA DITO", 440, 70, "Anton", W)))
pk(3, GRN, (("BIGAS", 160, 130, "Bungee", YEL), ("P42 / KILO", 340, 90, "Anton", W), ("HABANG MERON", 480, 48, "Fira Sans", W))); pk(4, RED, (("BUKAS", 150, 110, "Bungee", W), ("24 ORAS", 320, 120, "Anton", YEL), ("ARAW-ARAW", 480, 52, "Fira Sans", W))); pk(5, W, (("CR SA LIKOD", 150, 72, "Anton", K), ("5 PESOS", 320, 100, "Anton", RED), ("BAWAL ANG WALANG TSINELAS", 480, 34, "Fira Sans", K)))
def nz(n, k, o, seed):
    r = np.random.default_rng(seed); q = np.zeros((n, n), np.float32); a = 1.
    for i in range(o): m = k * 2 ** i; q += a * cv2.resize(r.random((m, m), np.float32), (n, n), interpolation=cv2.INTER_CUBIC); a *= .55
    return cv2.normalize(q, None, 0, 1, cv2.NORM_MINMAX)
def labas(name, a, rough, wear):
    n = a.shape[0]; a = a.astype(np.float32) / 255; d = nz(n, 5, 5, 3)[..., None]; a = a * (1 - wear) + (a * .8 + .2 * np.array([.42, .50, .55], np.float32)) * wear; a *= 1 - wear * .5 * np.clip(d - .45, 0, 1); cv2.imwrite(f"{OUT}/{name}_c.jpg", (a * 255).clip(0, 255).astype(np.uint8), [1, 90])
    m = 512; h = nz(m, 24, 3, 4) * .5; gx, gy = cv2.Sobel(h, cv2.CV_32F, 1, 0) * .25, cv2.Sobel(h, cv2.CV_32F, 0, 1) * .25; L = np.sqrt(gx ** 2 + gy ** 2 + 1); cv2.imwrite(f"{OUT}/{name}_n.jpg", ((np.dstack([1 / L, gy / L, -gx / L]) * .5 + .5) * 255).astype(np.uint8), [1, 88]); cv2.imwrite(f"{OUT}/{name}_orm.jpg", (np.dstack([np.zeros((m, m)), rough + .15 * nz(m, 8, 3, 6), np.ones((m, m))]) * 255).clip(0, 255).astype(np.uint8), [1, 88])
labas("tatak", g.img(), .52, .30)
# ---- mga paninda
g = G(2048, 2); HU = [(.80, .10, .10), (.95, .72, .08), (.10, .35, .70), (.10, .52, .22), (.92, .45, .08), (.55, .15, .50), (.15, .60, .65), (.90, .88, .82), (.45, .24, .12), (.85, .25, .45)]
NAMES = ["TUYO", "SARDINAS", "KAPE", "GATAS", "PANSIT", "NOODLES", "SABON", "SUKA", "TOYO", "PATIS", "CHICHA", "BISKWIT", "TINAPAY", "KENDI", "ASUKAL", "ASIN", "MANTIKA", "KETSAP", "BAGOONG", "TSAA", "MANI", "KROPEK", "POLVORON", "CHOCO"]
def item(kind, x, base, w, h, col, nm, r):
    dk, lt = [v * .72 for v in col], [min(1, v * 1.25 + .08) for v in col]; lab = r.choice([W, YEL, lt])
    if kind == "lata": g.R(x, base - h, w, h, (.72, .73, .74), 4); g.R(x, base - h * .92, w, h * .82, col); g.R(x + w * .12, base - h * .92, w * .08, h * .82, lt); g.R(x, base - h * .62, w, h * .3, lab); g.T(nm, x + w / 2, base - h * .47, h * .15, "Anton", K, w * .86)
    elif kind == "bote": g.R(x + w * .32, base - h, w * .36, h * .1, dk, 3); g.R(x + w * .36, base - h * .92, w * .28, h * .2, col); g.R(x, base - h * .74, w, h * .74, col, w * .16); g.R(x + w * .1, base - h * .7, w * .08, h * .66, lt); g.R(x, base - h * .5, w, h * .3, lab); g.T(nm, x + w / 2, base - h * .35, h * .13, "Anton", K, w * .84)
    elif kind == "supot": g.P([(x + w * .04, base), (x, base - h * .5), (x + w * .06, base - h), (x + w * .94, base - h), (x + w, base - h * .5), (x + w * .96, base)], col); g.R(x + w * .06, base - h, w * .88, h * .07, dk); g.O(x + w / 2, base - h * .36, w * .34, lt, h * .2); g.T(nm, x + w / 2, base - h * .7, h * .17, "Bungee", lab, w * .82, dk, 2)
    else: g.R(x, base - h, w, h, col); g.R(x, base - h, w, h * .16, dk); g.R(x + w * .08, base - h * .7, w * .84, h * .3, lab); g.T(nm, x + w / 2, base - h * .55, h * .17, "Alfa Slab One", K, w * .76); g.O(x + w * .7, base - h * .2, w * .14, lt)
KIND = ["lata", "supot", "bote", "kahon", "lata", "supot", "bote", "kahon", "supot", "lata"]; SZ = dict(lata=(58, 78), supot=(92, 118), bote=(48, 128), kahon=(76, 116))
for row in range(10):
    y0 = row * 140; g.R(0, y0, 2048, 140, (.10, .09, .09)); r = random.Random(row + 40); x = 4
    while x < 2040:
        kd = KIND[row] if r.random() < .85 else r.choice(KIND); w, h = SZ[kd]; h *= r.uniform(.86, 1.); w *= r.uniform(.9, 1.08); col = r.choice(HU); nm = r.choice(NAMES); n = r.randint(3, 6)
        for _ in range(n):
            if x + w > 2044: x = 2050; break
            if r.random() > .09: item(kd, x, y0 + 126, w - 3, h, [v * r.uniform(.92, 1.04) for v in col], nm, random.Random(nm))   # may ilang nawala na
            x += w
        x += r.choice([0, 0, 6, 34])
    g.R(0, y0 + 126, 2048, 14, (.90, .88, .80)); q = 30
    while q < 2020: g.R(q, y0 + 127, 38, 12, r.choice([YEL, W, YEL])); g.T(f"P{r.randint(8, 199)}", q + 19, y0 + 133, 8, "Anton", RED, 30); q += r.randint(120, 210)
for i in range(4):   # ref ng inumin
    x0, y0 = i * 512, 1400; r = random.Random(90 + i); g.R(x0, y0, 512, 648, (.16, .20, .24))
    for s_ in range(5):
        b = y0 + 118 + s_ * 122; x = x0 + 14; g.R(x0, b, 512, 8, (.75, .78, .80))
        while x < x0 + 470:
            kd = r.choice(["bote", "bote", "lata"]); w, h = (36, 104) if kd == "bote" else (38, 66); col = r.choice(HU); nm = r.choice(["COLA", "LIMON", "TUBIG", "ICED TEA", "SAGO", "BUKO", "ORANGE", "GATAS"])
            for _ in range(r.randint(2, 4)):
                if x + w > x0 + 500: break
                if r.random() > .16: item(kd, x, b, w - 3, h, col, nm, random.Random(nm))
                x += w
            x += 2
    for q in (0, 250, 500): g.R(x0 + q, y0, 12, 648, (.55, .57, .60))
    for q in (232, 268): g.R(x0 + q, y0 + 220, 8, 200, (.85, .86, .88))
labas("paninda", g.img(), .78, .22)
