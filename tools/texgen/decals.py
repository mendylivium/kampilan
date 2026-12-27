"""Karatula, pintura sa kalsada, mantsa, puddles (decals.png, puddle.png) at halaman (foliage.png)."""
import os, math, random, numpy as np, cv2, cairocffi as cairo
R = os.path.join(os.path.dirname(__file__), "..", ".."); O = R + "/assets/textures/"; rng = np.random.default_rng(11); rnd = random.Random(5)
C = 512; W, H = 4 * C, 8 * C
# pangalan: (col, row, lapad, taas) sa cells na 512 px. Ginagamit din ng tools/blender/map.py
CELLS = dict(bodega=(0, 0, 2, 1), bawal=(2, 0, 1, 1), ingat=(3, 0, 1, 1), graf1=(0, 1, 2, 1), graf2=(2, 1, 2, 1), cont_id=(0, 2, 1, 1), line=(1, 2, 2, 1), num7=(3, 2, 1, 1),
             drip=(0, 3, 1, 1), oil=(1, 3, 1, 1), litter=(2, 3, 1, 1), manhole=(3, 3, 1, 1), window=(0, 4, 1, 1), shutter=(1, 4, 1, 1), door=(2, 4, 1, 1), ebox=(3, 4, 1, 1),
             yline=(0, 5, 2, 1), arrow=(2, 5, 1, 1), hatch=(3, 5, 1, 1), posters=(0, 6, 1, 1), moss=(1, 6, 2, 1), leak=(3, 6, 1, 1), tire=(0, 7, 2, 1), crack=(2, 7, 1, 1), vent=(3, 7, 1, 1))
def tn(n, p, lo=1):
    s = np.fft.rfft2(rng.standard_normal((n, n))); fx = np.fft.rfftfreq(n, 1 / n)[None]; fy = np.fft.fftfreq(n, 1 / n)[:, None]; f = np.hypot(fx, fy); f[0, 0] = 1; s *= f ** -p * (f >= lo); s[0, 0] = 0
    a = np.fft.irfft2(s, (n, n)); return np.clip(a / a.std() * .18 + .5, 0, 1).astype(np.float32)
def ss(a, l, h): t = np.clip((a - l) / (h - l), 0, 1); return t * t * (3 - 2 * t)
class Cv:
    def __init__(s, w, h): s.w, s.h = int(w), int(h); s.s = cairo.ImageSurface(cairo.FORMAT_ARGB32, s.w, s.h); s.c = cairo.Context(s.s)
    def rgb(s, r, g, b, a=1.): s.c.set_source_rgba(r / 255, g / 255, b / 255, a); return s
    def rect(s, x, y, w, h, r=0):
        c = s.c
        if r: c.new_sub_path(); c.arc(x + w - r, y + r, r, -math.pi / 2, 0); c.arc(x + w - r, y + h - r, r, 0, math.pi / 2); c.arc(x + r, y + h - r, r, math.pi / 2, math.pi); c.arc(x + r, y + r, r, math.pi, 1.5 * math.pi); c.close_path()
        else: c.rectangle(x, y, w, h)
        c.fill(); return s
    def text(s, t, x, y, size, font="Anton", center=True, width=None):
        c = s.c; c.select_font_face(font, 0, 1 if font != "Anton" else 0); c.set_font_size(size); e = c.text_extents(t)
        if width and e[2] > width: c.set_font_size(size * width / e[2]); e = c.text_extents(t)
        c.move_to(x - (e[2] / 2 + e[0] if center else 0), y); c.show_text(t); return s
    def arr(s):
        a = np.frombuffer(bytes(s.s.get_data()), np.uint8).reshape(s.h, s.w, 4).astype(np.float32) / 255; al = a[..., 3:]; return np.dstack([np.where(al > 0, a[..., :3] / np.maximum(al, 1e-3), 0)[..., ::-1], al])
A = np.zeros((H, W, 4), np.float32); A[..., :3] = .4
def put(name, a, wear=None):
    c, r, w, h = CELLS[name]; a = a.copy(); hh, ww = a.shape[:2]
    if wear is not None: n = np.tile(tn(1024, 1.1, 2) * .6 + tn(1024, 1.7) * .4, (1, 2))[:hh, :ww]; a[..., 3] *= 1 - ss(n, wear, wear + .05) * .95; a[..., :3] *= (.8 + .4 * np.tile(tn(1024, 1.5), (1, 2))[:hh, :ww])[..., None]
    a[:4] = a[-4:] = 0 if name not in ("window", "shutter", "door", "ebox", "vent") else a[4:8].mean(); A[r * C:(r + h) * C, c * C:(c + w) * C] = a
c = Cv(2 * C, C); c.rgb(28, 62, 104).rect(6, 60, 1012, 392, 14).rgb(240, 238, 228).rect(20, 74, 984, 364, 8).rgb(28, 62, 104).rect(30, 84, 964, 344, 5).rgb(245, 240, 226).text("BODEGA 7", 512, 320, 230, width=880).rgb(240, 196, 60).text("KAMPILAN TRADING  *  SAN PEDRO, LAGUNA", 512, 396, 52, "Fira Sans", width=880); put("bodega", c.arr(), .72)
c = Cv(C, C); c.rgb(236, 232, 222).rect(30, 30, 452, 452, 12).rgb(196, 34, 30).rect(44, 44, 424, 110, 6).rgb(255, 255, 255).text("BABALA", 256, 136, 96).rgb(30, 30, 30).text("BAWAL", 256, 256, 104).text("PUMARADA DITO", 256, 350, 80, width=400).text("Ipapahila ang sasakyan", 256, 430, 38, "Fira Sans", width=400); put("bawal", c.arr(), .74)
c = Cv(C, C); c.rgb(24, 24, 24).rect(26, 90, 460, 332, 14).rgb(244, 190, 32).rect(38, 102, 436, 308, 8).rgb(24, 24, 24); k = c.c; k.move_to(256, 124); k.line_to(352, 286); k.line_to(160, 286); k.close_path(); k.fill(); c.rgb(244, 190, 32).text("!", 256, 272, 120).rgb(24, 24, 24).text("MAG-INGAT", 256, 376, 78, width=400); put("ingat", c.arr(), .74)
def graffiti(t, cols, sh):
    c = Cv(2 * C, C); k = c.c; k.select_font_face("Anton"); k.set_font_size(330); x = 60; w = sum(k.text_extents(q)[4] for q in t); sc = 860 / w
    for lw, cl in ((58, (16, 14, 20)), (34, (244, 242, 236)), (0, None)):
        x = 70
        for i, q in enumerate(t):
            k.save(); k.translate(x, 380 + 26 * math.sin(i * 1.9)); k.scale(sc, 1.05); k.rotate(.13 * math.sin(i * 2.3 + sh)); k.move_to(0, 0); k.text_path(q)
            if lw: c.rgb(*cl); k.set_line_width(lw); k.set_line_join(1); k.stroke()
            else:
                g = cairo.LinearGradient(0, -300, 0, 30); g.add_color_stop_rgb(0, *[v / 255 for v in cols[0]]); g.add_color_stop_rgb(1, *[v / 255 for v in cols[1]]); k.set_source(g); k.fill()
            k.restore(); x += k.text_extents(q)[4] * sc
    a = c.arr(); b = cv2.GaussianBlur(a, (0, 0), 1.4); al = b[..., 3]; f = al.copy()
    for _ in range(26):
        x = rnd.randrange(90, 930); y = rnd.randrange(330, 420)
        if f[y, x] > .5: L = rnd.randrange(20, 90); b[y:y + L, x:x + 4, :3] = b[y, x, :3]; b[y:y + L, x:x + 4, 3] = np.maximum(b[y:y + L, x:x + 4, 3], .85)
    return b
put("graf1", graffiti("TROPA", ((90, 210, 220), (30, 70, 190)), 0), .78); put("graf2", graffiti("LAGUNA", ((250, 200, 60), (226, 60, 70)), 1), .78)
c = Cv(C, C); c.rgb(245, 245, 240).text("KMPU 204817 2", 256, 110, 62, "Fira Sans", width=440).text("22G1", 256, 170, 52, "Fira Sans")
for i, (l, v) in enumerate((("MAX GROSS", "30,480 KG"), ("TARE", "2,250 KG"), ("NET", "28,230 KG"), ("CU. CAP.", "33.2 CU.M"))): c.text(l, 50, 260 + i * 48, 30, "Fira Sans", False).text(v, 290, 260 + i * 48, 30, "Fira Sans", False)
put("cont_id", c.arr(), .76)
c = Cv(2 * C, C); c.rgb(245, 243, 236).text("LAWA LINES", 560, 330, 210, width=820); k = c.c
for i in range(3): k.move_to(36, 190 + i * 56); k.curve_to(70, 150 + i * 56, 100, 230 + i * 56, 136, 190 + i * 56); k.set_line_width(24); k.stroke()
put("line", c.arr(), .72); c = Cv(C, C); c.rgb(240, 236, 224).text("07", 256, 400, 400); put("num7", c.arr(), .62)
y, x = np.mgrid[0:C, 0:C].astype(np.float32) / C; n1, n2, n3 = tn(C, 1.6), tn(C, 1.2, 4), tn(C, 1.9)
def flat(rgb, a): return np.dstack([np.broadcast_to(np.array(rgb, np.float32) / 255, (*a.shape, 3)) * (.75 + .5 * tn(1024, 1.3)[:a.shape[0], :min(a.shape[1], 1024)])[..., None], a])
env = ss(x, 0, .1) * ss(1 - x, 0, .1); cols = np.interp(np.arange(C), np.arange(0, C, 8), rng.random(C // 8)).astype(np.float32); ln = .25 + .75 * cv2.GaussianBlur(cols[None], (0, 0), 3)[0]
put("drip", flat((44, 38, 32), env * np.clip(1 - y / ln[None], 0, 1) ** 1.3 * (.35 + .8 * n2) * .85)); put("leak", flat((116, 62, 30), env * np.exp(-((x - .5) / (.07 + .13 * y)) ** 2) * np.clip(1 - y, 0, 1) * (.3 + n2) * .95))
r = np.hypot(x - .5, y - .5) + (n3 - .5) * .42; put("oil", flat((22, 19, 17), (1 - ss(r, .22, .36)) * .8)); 
c = Cv(C, C); k = c.c
for _ in range(120):  # tuyong dahon, papel, upos
    k.save(); k.translate(rnd.gauss(256, 105), rnd.gauss(256, 105)); k.rotate(rnd.random() * 6.3); t = rnd.random()
    if t < .72: q = rnd.uniform(7, 17); c.rgb(*rnd.choice([(120, 84, 42), (92, 66, 38), (142, 112, 52), (84, 92, 44)])); k.move_to(-q, 0); k.curve_to(-q * .3, -q * .6, q * .5, -q * .5, q, 0); k.curve_to(q * .5, q * .5, -q * .3, q * .6, -q, 0); k.fill(); c.rgb(50, 36, 20, .6); k.set_line_width(1); k.move_to(-q, 0); k.line_to(q, 0); k.stroke()
    elif t < .9: c.rgb(*rnd.choice([(214, 210, 200), (196, 188, 170), (180, 60, 50), (60, 100, 150)])); k.rectangle(-9, -6, rnd.uniform(9, 24), rnd.uniform(7, 16)); k.fill()
    else: c.rgb(222, 214, 200); k.rectangle(-7, -1.7, 14, 3.4); k.fill(); c.rgb(196, 130, 70); k.rectangle(-7, -1.7, 4, 3.4); k.fill()
    k.restore()
put("litter", c.arr())
c = Cv(C, C); k = c.c; c.rgb(40, 38, 36); k.arc(256, 256, 230, 0, 7); k.fill(); c.rgb(98, 92, 86); k.arc(256, 256, 206, 0, 7); k.fill(); c.rgb(58, 54, 50)
for i in range(-7, 8):
    for j in range(-7, 8):
        if math.hypot(i, j) * 26 < 180: c.rect(256 + i * 26 - 8, 256 + j * 26 - 8, 16, 16, 4)
put("manhole", c.arr())
c = Cv(C, C); c.rgb(58, 60, 58).rect(0, 0, C, C); 
for i in range(4):
    for j in range(5):
        q = rnd.random(); q2 = rnd.uniform(.7, 1.1); cl = (22, 26, 30) if q < .16 else tuple(int(v * q2) for v in (92, 108, 112)); c.rgb(*cl).rect(22 + i * 119, 18 + j * 97, 110, 88)
a = c.arr(); g = ss(tn(C, 1.5), .45, .8)[..., None]; a[..., :3] = a[..., :3] * (1 - .45 * g) + np.array([.52, .48, .40]) * .45 * g; put("window", a)
s = np.sin(y * 26 * 2 * np.pi) * .5 + .5; a = np.dstack([np.array([.42, .47, .46]) * (.55 + .5 * s)[..., None], np.ones((C, C))]); g = (ss(tn(C, 1.4), .68, .72) * .75)[..., None]; a[..., :3] = a[..., :3] * (1 - g) + np.array([.34, .19, .1]) * g; a[..., :3] *= (1 - .45 * ss(y, .8, 1))[..., None]; put("shutter", a.astype(np.float32))
c = Cv(C, C); c.rgb(70, 88, 84).rect(0, 0, C, C).rgb(52, 68, 66).rect(40, 30, 432, 200).rect(40, 262, 432, 220).rgb(76, 96, 92).rect(52, 42, 408, 176).rect(52, 274, 408, 196).rgb(170, 160, 130).rect(440, 244, 34, 12, 4); a = c.arr(); g = (ss(tn(C, 1.4),   .68, .72) * .8)[..., None]; a[..., :3] = a[..., :3] * (1 - g) + np.array([.32, .2, .12]) * g; put("door", a)
c = Cv(C, C); c.rgb(128, 134, 130).rect(0, 0, C, C).rgb(108, 114, 110).rect(26, 26, 460, 460, 8).rgb(238, 188, 30); k = c.c; k.move_to(256, 110); k.line_to(340, 256); k.line_to(172, 256); k.close_path(); k.fill(); c.rgb(20, 20, 20); k.move_to(262, 142); k.line_to(236, 204); k.line_to(256, 204); k.line_to(246, 244); k.line_to(280, 190); k.line_to(258, 190); k.close_path(); k.fill(); c.rgb(230, 226, 214).text("220 V", 256, 340, 70); a = c.arr(); g = (ss(tn(C, 1.4), .64, .68) * .8)[..., None]; a[..., :3] = a[..., :3] * (1 - g) + np.array([.34, .2, .12]) * g; put("ebox", a)
c = Cv(2 * C, C); c.rgb(226, 176, 44).rect(0, 196, 2 * C, 120); put("yline", c.arr(), .55); c = Cv(C, C); k = c.c; c.rgb(226, 224, 214); k.move_to(256, 20); k.line_to(400, 210); k.line_to(300, 210); k.line_to(300, 490); k.line_to(212, 490); k.line_to(212, 210); k.line_to(112, 210); k.close_path(); k.fill(); put("arrow", c.arr(), .54)
c = Cv(C, C); k = c.c; c.rgb(230, 178, 40); k.set_line_width(44)
for i in range(-6, 8): k.move_to(i * 100, C); k.line_to(i * 100 + C, 0); k.stroke()
put("hatch", c.arr(), .55)
c = Cv(C, C); k = c.c
for i, (t1, t2, bg, fg) in enumerate((("BINGO", "TUWING SABADO", (238, 196, 60), (170, 30, 40)), ("KAPE", "BARAKO 3-IN-1", (92, 48, 30), (246, 226, 180)), ("ROOM FOR RENT", "Hanapin si Aling Nena", (238, 236, 226), (30, 40, 60)), ("LABADA", "P35 / KILO", (60, 130, 180), (255, 255, 255)))):
    k.save(); k.translate(66 + (i % 2) * 240 + 70, 20 + (i // 2) * 244 + 110); k.rotate(rnd.uniform(-.05, .05)); c.rgb(*bg).rect(-92, -108, 184, 216).rgb(*fg).text(t1, 0, -10, 70, width=160).text(t2, 0, 50, 30, "Fira Sans", width=160); k.restore()
put("posters", c.arr(), .68)
yy, xx = np.mgrid[0:C, 0:2 * C].astype(np.float32) / C; nn = np.hstack([tn(1024, 1.3, 3)[:C], tn(1024, 1.3, 3)[:C][:, ::-1]])[:, :2 * C]; hh = np.hstack([tn(1024, 1.7)[:C]])[:, :2 * C]
put("moss", np.dstack([np.array([.23, .27, .12]) * (.6 + nn)[..., None], np.clip(ss(nn * .7 + hh * .5 + yy * .9 - .35, .62, .8), 0, 1) * ss(xx, 0, .15) * ss(2 - xx, 0, .15) * .9]).astype(np.float32))
tr = (np.exp(-((yy - .3) / .06) ** 6) + np.exp(-((yy - .7) / .06) ** 6)) * (.45 + .55 * (np.sin(xx * 90 + yy * 20) > -.3)) * ss(xx, 0, .5) * ss(2 - xx, 0, .5) * (.3 + nn); put("tire", np.dstack([np.full((C, 2 * C, 3), .05), np.clip(tr, 0, 1) * .75]).astype(np.float32))
from scipy.spatial import cKDTree
P = np.stack([y + (n1 - .5) * .35, x + (n3 - .5) * .35], -1).reshape(-1, 2); d, _ = cKDTree(rng.random((14, 2))).query(P, k=2); e = (d[:, 1] - d[:, 0]).reshape(C, C); put("crack", flat((16, 15, 14), (1 - ss(e, .002, .009)) * (1 - ss(np.hypot(x - .5, y - .5), .3, .5)) * .9))
c = Cv(C, C); c.rgb(150, 152, 146).rect(0, 0, C, C).rgb(24, 25, 26).rect(34, 34, 444, 444)
for i in range(11): c.rgb(142, 144, 138).rect(34, 44 + i * 40, 444, 22)
put("vent", c.arr())
def dilate(a):  # ikalat ang kulay sa ilalim ng transparent para walang maitim na gilid
    rgb, al = a[..., :3], a[..., 3:]; acc, w = rgb * al, al.copy()
    for s in (2, 6, 18, 50): b = cv2.GaussianBlur(np.dstack([rgb * al, al]), (0, 0), s); k = .02 ** (s ** .3); acc = acc + b[..., :3] * k; w = w + b[..., 3:] * k
    return np.dstack([acc / np.maximum(w, 1e-6), al])
def wr(n, a): cv2.imwrite(O + n, (np.clip(a[..., [2, 1, 0, 3]], 0, 1) * 255 + .5).astype(np.uint8))
if __name__ == "__main__":
    wr("decals.png", dilate(A))
    m = [1 - ss(np.hypot((x - .5) * a, (y - .5) * b) + (tn(C, 1.9) - .5) * .55, .27, .37) for a, b in ((1, 1.3), (1.5, .95), (1, 1), (1.25, 1.1))]; m = np.vstack([np.hstack(m[:2]), np.hstack(m[2:])]); wr("puddle.png", np.dstack([np.full((*m.shape, 3), .055) * np.array([1, .95, .85]), m * .93]))
    # halaman: 4x2 cells
    F = Cv(4 * C, 2 * C); k = F.c
    def leaf(L, w, cl, vein=True):
        F.rgb(*cl); k.move_to(0, 0); k.curve_to(L * .25, -w, L * .7, -w * .8, L, 0); k.curve_to(L * .7, w * .8, L * .25, w, 0, 0); k.fill_preserve(); g = cairo.LinearGradient(0, -w, 0, w); g.add_color_stop_rgba(0, 1, 1, .7, .16); g.add_color_stop_rgba(.5, 1, 1, .7, 0); g.add_color_stop_rgba(.51, 0, 0, 0, .22); g.add_color_stop_rgba(1, 0, 0, 0, .06); k.set_source(g); k.fill()
        if vein: F.rgb(206, 214, 140, .45); k.set_line_width(max(.8, w * .07)); k.move_to(0, 0); k.line_to(L * .95, 0); k.stroke()
    def gcol(a=0): t = rnd.random(); return tuple(int(v) for v in ((78 + 60 * t + a, 104 + 44 * t + a, 40 + 18 * t)))
    def cell(i, j, fn): k.save(); k.rectangle(i * C + 3, j * C + 3, C - 6, C - 6); k.clip(); k.translate(i * C, j * C); fn(); k.restore()
    def blades(n, hmin, hmax, wd, dry):
        def f():
            for _ in range(n):
                x0 = rnd.gauss(256, 62); L = rnd.uniform(hmin, hmax); b = (x0 - 256) / 256 * 1.2 + rnd.gauss(0, .3); w = rnd.uniform(*wd); cl = (170 + rnd.randrange(30), 150 + rnd.randrange(24), 88) if rnd.random() < dry else gcol(-10); F.rgb(*cl); x1 = x0 + b * L * .7; y1 = 508 - L; mx = x0 + b * L * .15; my = 508 - L * .6
                k.move_to(x0 - w, 510); k.curve_to(mx - w, my, x1 - w * .5, y1, x1, y1 + abs(b) * L * .25); k.curve_to(x1, y1, mx + w, my, x0 + w, 510); k.fill()
        return f
    cell(0, 0, blades(230, 150, 480, (2.2, 5), .22)); cell(1, 0, blades(150, 60, 260, (2, 4.4), .4))
    def cluster():
        for _ in range(170): k.save(); a = rnd.random() * 6.3; r = 200 * math.sqrt(rnd.random()); k.translate(256 + math.cos(a) * r, 256 + math.sin(a) * r); k.rotate(rnd.random() * 6.3); leaf(rnd.uniform(44, 74), rnd.uniform(11, 17), gcol(-14 if r < 110 else 8)); k.restore()
    cell(2, 0, cluster)
    def vine():
        for q in range(9):
            x = 40 + q * 54 + rnd.uniform(-14, 14); y_ = 0; L = rnd.uniform(220, 505); F.rgb(70, 62, 40); k.set_line_width(3); k.move_to(x, 0); pts = []
            while y_ < L: y_ += 17; x += rnd.uniform(-9, 9); k.line_to(x, y_); pts.append((x, y_))
            k.stroke()
            for px, py in pts:
                for s in (-1, 1): k.save(); k.translate(px, py); k.rotate(math.pi / 2 + s * rnd.uniform(.5, 1.4)); leaf(rnd.uniform(24, 42), rnd.uniform(10, 16), gcol(-6)); k.restore()
    cell(3, 0, vine)
    def frond():  # 2 cells ang haba
        F.rgb(150, 150, 84); k.set_line_width(7); k.move_to(0, 256); k.line_to(1016, 256); k.stroke()
        for i in range(78):
            x = 60 + i * 12.2; L = 236 * math.sin(min(1, (i + 8) / 40) * math.pi / 2) * (1 - (i / 80) ** 3 * .8)
            for s in (-1, 1): k.save(); k.translate(x, 256); k.rotate(s * (1.05 - i * .004 + rnd.uniform(-.07, .07))); leaf(min(L, 238), 7.5, gcol(4), True); k.restore()
    k.save(); k.translate(0, C); k.rectangle(0, 3, 2 * C - 4, C - 6); k.clip(); frond(); k.restore()
    def banana():  # 2 cells ang haba
        leaf(1010, 170, (104, 138, 50)); F.rgb(60, 90, 30, .35); k.set_line_width(1.6); k.set_operator(cairo.OPERATOR_ATOP)
        for i in range(60): x = 30 + i * 16; k.move_to(x, 0); k.line_to(x + 40, -200); k.move_to(x, 0); k.line_to(x + 40, 200); k.stroke()
        k.set_operator(cairo.OPERATOR_DEST_OUT); F.rgb(0, 0, 0)
        for i in range(17): x = rnd.uniform(130, 960); s = rnd.choice((-1, 1)); k.move_to(x, s * rnd.uniform(16, 60)); k.line_to(x + 52, s * 210); k.line_to(x + 52 + rnd.uniform(8, 26), s * 210); k.close_path(); k.fill()
        k.set_operator(cairo.OPERATOR_OVER)
    k.save(); k.rectangle(2 * C + 2, C + 3, 2 * C - 4, C - 6); k.clip(); k.translate(2 * C, C + 256); banana(); k.restore()
    wr("foliage.png", dilate(F.arr()))
    a = np.concatenate([cv2.resize(cv2.imread(O + n, -1), (1000, h), interpolation=cv2.INTER_AREA) for n, h in (("decals.png", 2000), ("foliage.png", 500))]).astype(np.float32); al = a[..., 3:] / 255; cv2.imwrite("/tmp/decals.jpg", a[..., :3] * al + 150 * (1 - al), [1, 85])
