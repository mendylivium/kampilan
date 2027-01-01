"""Mga character ng Battle Royale: 4 na lalaki at 4 na babae, sibilyan ang damit. Katawan, damit, sapatos at buhok ay MakeHuman (CC0);
isinusukat, kinukulayan at iniluluto sa isang atlas bawat tao: assets/textures/<pangalan>_{c,n,orm}.jpg at <pangalan>_hair.png
Takbo: KMP_SRC=... python3 people.py [pangalan ...] [laki ng atlas]"""
import sys, os; sys.path.insert(0, os.path.dirname(__file__))
from gayak import *; from buhok import ayos, larawan_buhok, normal_buhok; from soldier import N, L, fill_and_save, unwrap, dup; import cv2, time
TX = ARA + "textures/"; OUT = ROOT + "/assets/textures/"; TMP = "/tmp/people/"; os.makedirs(TMP, exist_ok=True)
FINGERS = [f"f{f}{i}" for f in range(1, 6) for i in range(1, 4)]
SIDE = ["clav", "sho", "arm", "armt", "fore", "foret", "hand", *FINGERS, "thigh", "thight", "shin", "foot", "toe"]
BONES = ["pelvis", "spine", "chest", "neck", "head"] + [f"{b}_{s}" for s in "rl" for b in SIDE]
def game(n):
    """Buto ng MakeHuman -> buto ng laro"""
    b, _, sd = n.partition("."); k = {"R": "_r", "L": "_l"}.get(sd, "")
    for t, names in dict(pelvis="root pelvis spine05", spine="spine04 spine03", chest="spine02 spine01 breast", neck="neck0").items():
        if any(b.startswith(x) for x in names.split()): return t
    one = dict(clavicle="clav", shoulder01="sho", upperarm01="arm", upperarm02="armt", lowerarm01="fore", lowerarm02="foret", wrist="hand", upperleg01="thigh", upperleg02="thight", lowerleg01="shin", lowerleg02="shin", foot="foot").get(b)
    if one: return one + k
    if b.startswith("metacarpal"): return "hand" + k
    if b.startswith("toe"): return "toe" + k
    if b.startswith("finger"): return f"f{b[6]}{b[8]}" + k
    return "head"
def skeleton(h):
    j = {n: (Vector(a), Vector(b)) for n, (a, b, _) in h.bones.items()}; g = lambda n: j[n][0]; B = {"pelvis": (g("spine05"), g("spine04"), None), "spine": (g("spine04"), g("spine02"), "pelvis"), "chest": (g("spine02"), g("neck01"), "spine"), "neck": (g("neck01"), g("head"), "chest"), "head": (g("head"), j["head"][1], "neck")}
    for k, q in (("R", "r"), ("L", "l")):
        G = lambda n: g(f"{n}.{k}"); toe = sum((G(f"toe{i}-1") for i in range(1, 6)), Vector()) / 5; te = sum((j[f"toe{i}-2.{k}"][1] for i in range(1, 6)), Vector()) / 5
        B |= {f"clav_{q}": (G("clavicle"), G("shoulder01"), "chest"), f"sho_{q}": (G("shoulder01"), G("upperarm01"), f"clav_{q}"), f"arm_{q}": (G("upperarm01"), G("upperarm02"), f"sho_{q}"), f"armt_{q}": (G("upperarm02"), G("lowerarm01"), f"arm_{q}"), f"fore_{q}": (G("lowerarm01"), G("lowerarm02"), f"armt_{q}"), f"foret_{q}": (G("lowerarm02"), G("wrist"), f"fore_{q}"), f"hand_{q}": (G("wrist"), G("finger3-1"), f"foret_{q}"),
              f"thigh_{q}": (G("upperleg01"), G("upperleg02"), "pelvis"), f"thight_{q}": (G("upperleg02"), G("lowerleg01"), f"thigh_{q}"), f"shin_{q}": (G("lowerleg01"), G("foot"), f"thight_{q}"), f"foot_{q}": (G("foot"), toe, f"shin_{q}"), f"toe_{q}": (toe, te, f"foot_{q}")}
        for f in range(1, 6):
            for i in range(1, 4): a, b = j[f"finger{f}-{i}.{k}"]; B[f"f{f}{i}_{q}"] = (a, b, f"hand_{q}" if i == 1 else f"f{f}{i - 1}_{q}")
    return B
def rgb(*c): return np.array(c[::-1], np.float32) / 255
def tee(src, y1, tint, trim, name, pants=None, tatak=None):
    """Alisin ang logo at palitan ang kulay ng T-shirt; y1 = saan nakalagay ang mga piraso ng damit"""
    im = cv2.imread(TX + src).astype(np.float32) / 255; hsv = cv2.cvtColor((im * 255).astype(np.uint8), cv2.COLOR_BGR2HSV); H, S_ = [hsv[..., i].astype(np.float32) for i in range(2)]; yy, xx = np.mgrid[0:im.shape[0], 0:im.shape[1]] / im.shape[0]; reg = y1(xx, yy); g = im.max(-1)
    blue = (H > 90) & (H < 125) & (S_ > 150); org = (H < 25) & (S_ > 130); logo = cv2.dilate(big(cv2.dilate(org.astype(np.uint8), np.ones((3, 3))) > 0).astype(np.uint8), np.ones((9, 9))) > 0; B = lambda x, k: cv2.blur(x.astype(np.float32), (k, k))
    det = 1 + cv2.GaussianBlur(cv2.randn(np.zeros(g.shape, np.float32), 0, .11), (0, 0), .8); tr = cv2.GaussianBlur((org & ~logo).astype(np.float32), (0, 0), 1.2)[..., None]; neck = cv2.GaussianBlur((blue & (B(g, 41) < .47)).astype(np.float32), (0, 0), 1.5)[..., None]
    c = rgb(*tint) * (1 - tr) + rgb(*trim) * tr; c = c * (1 - .22 * neck); out = im * (rgb(*pants) * 2 if pants else 1); im = np.where(reg[..., None], c * det[..., None], out); tatak and guhit(im, logo & reg, tatak, trim, src); cv2.imwrite(TMP + name, (np.clip(im, 0, 1) * 255).astype(np.uint8)); return TMP + name
def guhit(im, m, kind, trim, src):
    """Sariling disenyo sa lugar ng dating logo"""
    n, lab, st, ce = cv2.connectedComponentsWithStats(m.astype(np.uint8)); k = 1 + int(st[1:, 4].argmax()); cx, cy = ce[k]; r = max(st[k][2:4]) * .62; fem = "female" in src; a = np.linspace(0, math.tau, 65)[:-1]; L_ = np.zeros(m.shape, np.float32); R = lambda P: np.array([((cx + (-y if not fem else -y) * r, cy + x * r) if fem else (cx + x * r, cy + y * r)) for x, y in P], np.float32)
    def poly(P, v): cv2.fillPoly(L_, [np.round(R(P) * 16).astype(np.int32)], v, cv2.LINE_AA, 4)
    if kind == "kidlat": poly([(math.cos(t), math.sin(t)) for t in a], 1); poly([(.86 * math.cos(t), .86 * math.sin(t)) for t in a], 0); poly([(.16, -.80), (-.46, .10), (-.06, .10), (-.22, .80), (.46, -.18), (.04, -.18)], 1)
    else:
        for i in range(8): t = math.tau * i / 8; poly([(math.cos(t + d) * q, math.sin(t + d) * q) for d, q in ((-.20, .58), (-.10, 1.), (.10, 1.), (.20, .58))], 1)
        poly([(.48 * math.cos(t), .48 * math.sin(t)) for t in a], 1); poly([(.36 * math.cos(t), .36 * math.sin(t)) for t in a], 0); poly([(.28 * math.cos(t), .28 * math.sin(t)) for t in a], 1)
    L_ *= .55 + .45 * (cv2.GaussianBlur(cv2.randn(np.zeros(m.shape, np.float32), 0, 1), (0, 0), 1.) > -.30); im[:] = im * (1 - L_[..., None]) + rgb(*trim) * L_[..., None]
def big(m):
    """Logo = kumpol na halos parisukat; ang mga guhit sa laylayan ay manipis at mahaba"""
    n, lab, st, _ = cv2.connectedComponentsWithStats(m.astype(np.uint8)); o = np.zeros_like(m)
    for i in range(1, n):
        x, y, a, b, s = st[i]
        if .3 < a / max(b, 1) < 3.3 and 25 < max(a, b) < 330 and s > 60: o |= lab == i
    return o
def hue(src, name, f):
    im = cv2.imread(TX + src).astype(np.float32) / 255; hsv = cv2.cvtColor((im * 255).astype(np.uint8), cv2.COLOR_BGR2HSV); yy, xx = np.mgrid[0:im.shape[0], 0:im.shape[1]] / im.shape[0]; cv2.imwrite(TMP + name, (np.clip(f(im, hsv, xx, yy), 0, 1) * 255).astype(np.uint8)); return TMP + name
def denim(im, h):
    """Buong piraso ng maong, kasama ang kupas na bahagi"""
    j = ((h[..., 0] > 92) & (h[..., 0] < 120) & (h[..., 1] > 55) & (h[..., 2] > 40)).astype(np.uint8); s = cv2.resize(j, (512, 512), interpolation=cv2.INTER_AREA); s = cv2.morphologyEx(cv2.morphologyEx(s, cv2.MORPH_OPEN, np.ones((9, 9))), cv2.MORPH_CLOSE, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (61, 61))); s = cv2.dilate(s, np.ones((5, 5))); return cv2.resize(s, im.shape[1::-1], interpolation=cv2.INTER_NEAREST)[..., None] > 0
def jacket(c, shirt, jean=(255, 255, 255)):  # berdeng dyaket -> ibang kulay; guhit-guhit na polo -> payak
    def f(im, h, x, y):
        g = im.max(-1, keepdims=True); red = ((h[..., 0] < 14) | (h[..., 0] > 160)) & (h[..., 1] > 45); red = cv2.morphologyEx(cv2.morphologyEx(red.astype(np.uint8), cv2.MORPH_OPEN, np.ones((3, 3))), cv2.MORPH_CLOSE, np.ones((27, 27))) > 0; j = np.clip(g / .27, 0, 1.9) * rgb(*c); s = (.8 + .35 * np.clip(g, 0, .6)) * rgb(*shirt); return np.where(denim(im, h), im * rgb(*jean), np.where(red[..., None], s, j))
    return f
def stripes(c, jean=(150, 150, 155)):
    def f(im, h, x, y): g = im.mean(-1, keepdims=True); return np.where(denim(im, h), im * rgb(*jean), np.clip(g * 1.5, 0, 1) * rgb(*c) * 1.6)
    return f
TEE_M = lambda x, y: y < .405
TEE_F = lambda x, y: (y < .415) | ((x > .745) & (y > .56) & (y < .86))
TEE_S = lambda x, y: (y < .40) | ((x > .72) & (y > .56) & (y < .84))
def X(c): c = c.lstrip("#"); return tuple(int(c[i:i + 2], 16) / 255 for i in (0, 2, 4))
def mukha(s):
    """'head/oval .5 cheek-bones+ .6' -> mga target; + ay -incr, - ay -decr"""
    d = {}; q = s.split()
    for k, v in zip(q[::2], q[1::2]):
        g, n = k.split("/"); n = n.replace("+", "-incr").replace("~", "-decr"); base = f"{g}/{g}-{n}" if g not in ("eyes", "cheek", "ears") else f"{g}/r-{dict(eyes='eye', cheek='cheek', ears='ear')[g]}-{n}"
        if g == "eyebrows": base = f"eyebrows/eyebrows-{n}"
        d[base] = float(v)
    return d
# iisang katawan bawat kasarian; ang usog ng ulo at ang kulay ng balat ay nasa mukha/ (sinukat mula sa mga larawan)
KATAWAN = dict(f=dict(t=hugis("f", dict(asian=.6, caucasian=.4), 0., .15, -.25, .9), h=1.70), m=dict(t=hugis("m", dict(asian=.6, caucasian=.4), .0, .70, -.10, .8), h=1.82))
MUKHA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "mukha", "")
A = "skin_young_asian_"; C04, C05, C03 = "outfit_male_casualsuit04.jpg", "outfit_male_casualsuit05.jpg", "outfit_male_casualsuit03.jpg"
def bagay_lakan(c): return sinturon(c.co, c.waist, "tela#39382c", "goma#1c1c1c", c.B, bulsa=((1.15, .075, .11, .034, "tela#4a4a35"), (-1.2, .085, .13, .045, "tela#4a4a35"), (-1.9, .085, .13, .045, "tela#4a4a35"))), tuhuran(c.pants, c.B, "tela#3a3a2e", "goma#262622"), guwantes(c.body, c.B, "tela#35342b")
def bagay_dagitab(c): return headset_leeg(c.h, "goma#1d1d20", "tela#a03a2c", c.B), sinturon(c.co, c.waist, "tela#6b5a3c", "bakal#8a8680", c.B, w=.026, bulsa=((-1.6, .13, .11, .055, "tela#26303a"),)), braso(c.body, c.B, "goma#151517", "l", .80, .93, .004)
def bagay_bantay(c): return sinturon(c.co, c.waist, "balat#2a1c12", "bakal#a89868", c.B, bulsa=((1.3, .06, .085, .03, "balat#2a1c12"), (-1.3, .07, .12, .035, "goma#1b1b1c"))), guwantes(c.body, c.B, "balat#1d1b1a"), holster(c.pants, c.B, "tela#26272a", "goma#161617")
def bagay_panday(c): return guwantes(c.body, c.B, "balat#8a5a2e", False, .075), sinturon(c.co, c.waist, "balat#4a2e18", "bakal#9a8a60", c.B, w=.044, bulsa=((1.2, .12, .14, .05, "balat#5a381e"), (-1.25, .10, .16, .05, "balat#5a381e"), (.72, .05, .10, .03, "balat#4a2e18"))), bupanda(c.h, "tela#8c3f2e", c.B, .52, 2)
def bagay_tala(c): return sinturon(c.co, c.waist, "tela#6e6048", "goma#2a2825", c.B, bulsa=((1.3, .11, .13, .055, "tela#7d6f52"), (-1.3, .11, .13, .055, "tela#7d6f52"), (2.5, .12, .10, .05, "tela#6e6048"))), tuhuran(c.binti, c.B, "tela#4d4636", "goma#2e2c28"), guwantes(c.body, c.B, "tela#2c3b52"), braso(c.body, c.B, "tela#e6e2d8", "l", -.62, -.38, .008)
def bagay_amihan(c): return bupanda(c.h, "shemagh#2b2a2c#8c8576", c.B, 1., 3, False), sinturon(c.co, c.waist, "tela#1f1f22", "goma#111112", c.B, bulsa=((1.25, .08, .12, .04, "tela#28282b"), (-1.25, .08, .12, .04, "tela#28282b"))), guwantes(c.body, c.B, "balat#191717"), holster(c.pants, c.B, "tela#232326", "goma#141415")
def bagay_liwayway(c): return sinturon(c.co, c.waist, "balat#4a2e18", "bakal#9a8a60", c.B, w=.036, bulsa=((-1.3, .12, .13, .05, "balat#5b3a20"),)), guwantes(c.body, c.B, "tela#4c3b2a"), strap(c.top, c.B, "balat#5b3a20", .014)
def bagay_bituin(c): return tuhuran(c.binti, c.B, "tela#1b1b1e", "goma#b04a70", "r"), sinturon(c.co, c.waist, "balat#141416", "bakal#b8b8bc", c.B, w=.030, bulsa=((-1.4, .09, .10, .045, "tela#4a3f63"),)), guwantes(c.body, c.B, "balat#161517"), braso(c.body, c.B, "tela#4a3f63", "r", .02, .74, .003), [balot(c.body, lambda q: .006 - abs(q.z - (c.B["neck"][0].z + .055 - .25 * (q.y - c.B["neck"][0].y))) if abs(q.x) < .085 else -1., .002, "balat#121214", "choker")]
def bagay_kidlat(c): return sombrero(c.U, "band", "tela#17171a", .006), braso(c.body, c.B, "tela#141416", "r", -.55, .90, .0018), braso(c.body, c.B, "tela#ece9e2", "l", .74, .95, .004), sinturon(c.co, c.waist, "tela#26251f", "goma#151514", c.B, bulsa=((-1.35, .09, .12, .045, "tela#2d2c26"),))
def bagay_sinag(c): return braso(c.body, c.B, "tela#ece9e2", "lr", .76, .95, .004), tuhuran(c.binti, c.B, "tela#17171a", "goma#e0dcd2"), sinturon(c.co, c.waist, "tela#26251f", "goma#151514", c.B, bulsa=((1.35, .09, .12, .045, "tela#2d2c26"),)), guwantes(c.body, c.B, "tela#1a1a1c")
WHO = dict(
    lakan=dict(mukha="m1", buhok="ponytail", dye=(36, 26, 27), kinang=(104, 80, 78), tali="tela#2a2a26", outfit="male_casualsuit05", tex=lambda: hue(C05, "lakan.png", jacket((92, 96, 72), (44, 44, 42))), pants=("camo", "#6a6248", "#3d4329", "#2a241b"), shoes="shoes04", shoe="#4a3624", gear=bagay_lakan),
    dagitab=dict(mukha="m2", buhok="gulo", dye=(36, 26, 27), kinang=(104, 80, 78), outfit="male_casualsuit04", tex=lambda: tee(C04, TEE_M, (226, 222, 210), (30, 32, 38), "dagitab.png", tatak="kidlat"), pants=("plain", "#7a6a4c", .8), shoes="shoes06", shoe="#4a4a50", gear=bagay_dagitab),
    bantay=dict(mukha="m5", buhok="gulo_tulis", dye=(138, 138, 148), kinang=(214, 214, 224), outfit="male_casualsuit06", top=("#1b1c1f", 0.), pants=("camo", "#6d6f70", "#46494c", "#232528"), shoes="shoes04", shoe="#1c1b1b", gear=bagay_bantay),
    panday=dict(mukha="m3", buhok="kalahati", dye=(36, 26, 27), kinang=(104, 80, 78), tali="balat#3a2416", outfit="male_worksuit01", tex=lambda: hue("outfit_male_worksuit01.jpg", "panday.png", lambda im, h, x, y: np.where((h[..., 1:2] > 50), im.mean(-1, keepdims=True) * rgb(74, 88, 104) * 1.9, im * rgb(186, 178, 160))), shoes="shoes04", shoe="#5a4228", gear=bagay_panday),
    tala=dict(mukha="f1", buhok="ponytail", dye=(36, 26, 27), kinang=(104, 80, 78), tali="tela#8f7b5a", outfit="female_casualsuit01", tex=lambda: tee("outfit_female_casualsuit01.jpg", TEE_F, (92, 112, 124), (44, 58, 70), "tala.png"), pants=("plain", "#8f7d5c", .7), shoes="shoes04", shoe="#6b5338", shorts=.50, gear=bagay_tala),
    amihan=dict(mukha="f4", buhok="kalahati", dye=(36, 26, 27), kinang=(104, 80, 78), tali="tela#1f1f22", outfit="male_casualsuit05", tex=lambda: hue(C05, "amihan.png", jacket((52, 54, 60), (84, 30, 30))), pants=("plain", "#26272b", .8), shoes="shoes04", shoe="#1d1c1c", gear=bagay_amihan),
    liwayway=dict(mukha="f2", buhok="kalahati", dye=(36, 26, 27), kinang=(104, 80, 78), tali="inabel#9c2f26#e7d9b4", outfit="female_casualsuit01", tex=lambda: tee("outfit_female_casualsuit01.jpg", TEE_F, (156, 47, 38), (231, 217, 180), "liwayway.png"), pants=("plain", "#4d4a34", .8), shoes="shoes04", shoe="#50351f", sando=("inabel#9c2f26#e7d9b4", "#e7d9b4"), gear=bagay_liwayway),
    bituin=dict(mukha="f5", buhok="bun", dye=(52, 27, 26), kinang=(124, 78, 70), tali="tela#4a3f63", outfit="female_casualsuit01", tex=lambda: tee("outfit_female_casualsuit01.jpg", TEE_F, (212, 158, 46), (40, 36, 48), "bituin.png", tatak="araw"), pants=("plain", "#46607e", 1.2), shorts=.40, sando=("tela#d49e2e", "#2a2530"), shoes="shoes06", shoe="#c9c4ba", gear=bagay_bituin),
)
# ---- jersey: itim, may habing gilid, pangalan at numero sa likod
APELYIDO, NUMERO = "MENDIOLA", "27"
WHO |= dict(
    kidlat=dict(mukha="m4", buhok="gulo_mahaba", dye=(36, 26, 27), kinang=(104, 80, 78), outfit="male_casualsuit04", jersey=True, tex=lambda: tee(C04, TEE_M, (30, 30, 32), (30, 30, 32), "kidlat.png"), pants=("plain", "#2d2c2a", .8), shoes="shoes06", gear=bagay_kidlat),
    sinag=dict(mukha="f3", buhok="ponytail_bangs", dye=(36, 26, 27), kinang=(104, 80, 78), tali="tela#a8322a", outfit="male_casualsuit04", jersey=True, tex=lambda: tee(C04, TEE_M, (30, 30, 32), (30, 30, 32), "sinag.png"), pants=("plain", "#1b1b1e", .8), shorts=.66, luwag=.20, shoes="shoes05", gear=bagay_sinag),
)
def hiwa(h):
    """Mga hiwa ng jersey: (d ng braso, d ng leeg); positibo = labas, walang tela"""
    a = np.abs(np.array(h.bones["upperarm01.R"][0])); n0 = np.array(h.bones["neck01"][0]); c, s_ = math.cos(math.radians(9)), math.sin(math.radians(9)); xa, za = a[0] - .030, a[2]
    return (c, s_, xa * c + za * s_, a[2] - .165), (.45, 7., n0[2] - .040 + .45 * n0[1])   # braso: |x| c + z s - d;  leeg: z + a y - b x^2 - d
def jersey(o, h):
    (c, s_, d, zb), (ky, kz, dn) = hiwa(h); bm = bmesh.new(); bm.from_mesh(o.data)
    for sg in (1, -1):
        f = [f for f in bm.faces if f.calc_center_median().z > zb and f.calc_center_median().x * sg > .07]; g = list({e for q in f for e in q.edges}) + list({v for q in f for v in q.verts}) + f
        bmesh.ops.bisect_plane(bm, geom=g, plane_co=(sg * d * c, 0, d * s_), plane_no=(sg * c, 0, s_), clear_outer=True)
    # leeg: kurbadong hiwa; hatiin ang bawat gilid na tumatawid, saka ang mga mukha
    G = lambda c: c.z + ky * c.y - kz * c.x * c.x - dn; near = lambda c: abs(c.x) < .16 and c.z > zb; new = set()
    for e in [e for e in bm.edges if near(e.verts[0].co) and near(e.verts[1].co)]:
        a, b = G(e.verts[0].co), G(e.verts[1].co)
        if a * b < 0 and min(abs(a), abs(b)) > 1e-5: new.add(bmesh.utils.edge_split(e, e.verts[0], a / (a - b))[1])
    for f in list(bm.faces):
        v = [x for x in f.verts if x in new]
        if len(v) == 2 and not any(v[1] in e.verts for e in v[0].link_edges): bmesh.utils.face_split(f, v[0], v[1])
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if near(f.calc_center_median()) and G(f.calc_center_median()) > 0], context="FACES")
    # tanggalin ang naiwang piraso ng manggas
    seen, best = set(), []
    for v0 in bm.verts:
        if v0 in seen: continue
        q, st = [v0], [v0]; seen.add(v0)
        while st:
            for e in st.pop().link_edges:
                for v in e.verts:
                    if v not in seen: seen.add(v); st.append(v); q.append(v)
        c0 = sum((v.co for v in q), Vector()) / len(q)
        if c0.z > zb - .12 and abs(c0.x) > .19: best += q
    bmesh.ops.delete(bm, geom=best, context="VERTS"); bm.to_mesh(o.data); bm.free()
def balat(h, dele):
    """Ibalik ang balat na hindi na natatakpan"""
    (c, s_, d, zb), (ky, kz, dn) = hiwa(h); X = h.co; a = (np.abs(X[:, 0]) * c + X[:, 2] * s_ - d > -.022) & (X[:, 2] > zb - .01); b = (X[:, 2] + ky * X[:, 1] - kz * X[:, 0] ** 2 - dn > -.022) & (np.abs(X[:, 0]) < .14) & (X[:, 2] > zb); return {i for i in dele if not (a[i] or b[i])}
def sukat_sando(h):
    """(|x| ng strap, kilikili z, hiling ng strap), (hiwa ng leeg gaya ng sa jersey)"""
    a = np.abs(np.array(h.bones["upperarm01.R"][0])); n0 = np.array(h.bones["neck01"][0]); return (a[0] - .040, a[2], a[2] - .070, .16), (.45, 7., n0[2] - .045 + .45 * n0[1])
def sando(o, h):
    """Gawing sando ang T-shirt: pabilog na butas ng braso hanggang kilikili (sarado ang gilid), at mababang leeg"""
    (xa, za, zb, t), (ky, kz, dn) = sukat_sando(h); gi = {g.index for g in o.vertex_groups if g.name.startswith(("upperarm", "lowerarm"))}
    def butas(c): p, q = abs(c.x) - xa + t * (c.z - za), c.z - zb; return .5 * (p + q - math.sqrt((p - q) ** 2 + .05 ** 2))
    leeg = lambda c: c.z + ky * c.y - kz * c.x * c.x - dn if abs(c.x) < .16 and c.z > zb else -1.
    me = o.data; W = [sum(g.weight for g in v.groups if g.group in gi) for v in me.vertices]; bm = bmesh.new(); bm.from_mesh(me); bm.verts.ensure_lookup_table(); lw = bm.verts.layers.float.new("braso")
    for _ in range(5): W = [.4 * W[v.index] + .6 * sum(W[e.other_vert(v).index] for e in v.link_edges) / max(1, len(v.link_edges)) for v in bm.verts]   # pantay na gilid sa kilikili
    for v, x in zip(bm.verts, W): v[lw] = x
    for F in (lambda v: (v[lw] - (.30 + .16 * min(1., max(0., (v.co.z - zb) / .03)))) * .1, lambda v: butas(v.co), lambda v: leeg(v.co)):
        new = set()
        for e in list(bm.edges):
            a, b = F(e.verts[0]), F(e.verts[1])
            if a * b < 0 and min(abs(a), abs(b)) > 1e-5 and max(abs(a), abs(b)) < .9: new.add(bmesh.utils.edge_split(e, e.verts[0], a / (a - b))[1])
        for f in list(bm.faces):
            v = [x for x in f.verts if x in new or abs(F(x)) <= 1e-5]
            if len(v) == 2 and not any(v[1] in e.verts for e in v[0].link_edges): bmesh.utils.face_split(f, v[0], v[1])
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if sum(F(v) for v in f.verts) > 0 and max(F(v) for v in f.verts) > 1e-5], context="FACES")
    bm.verts.layers.float.remove(lw); bm.to_mesh(me); bm.free()
def balat_sando(h, dele):
    """Ibalik ang balat na nakalabas na: balikat, braso at leeg, pati kaunti sa ilalim ng tupi"""
    (xa, za, zb, t), (ky, kz, dn) = sukat_sando(h); X = h.co; ax, z = np.abs(X[:, 0]), X[:, 2]; p, q = ax - xa + t * (z - za), z - zb; g = .5 * (p + q - np.sqrt((p - q) ** 2 + .05 ** 2)); leeg = (z + ky * X[:, 1] - kz * ax ** 2 - dn > -.016) & (ax < .16) & (z > zb)
    bukas = (g > -.016) | leeg | ((ax > xa + .034) & (z > zb - .32)) | (np.hypot(np.hypot(ax - xa - .028, z - zb + .015), X[:, 1] - h.bones["upperarm01.R"][0][1]) < .060); return {i for i in dele if not bukas[i]}
def ikli(h, w, dele):
    """Ibalik ang balat sa ibaba ng shorts at sa labas ng tube"""
    B = skeleton(h); X = h.co; lo = -9.
    if w.get("shorts"): a, b = B["thigh_r"][0].z, B["shin_r"][0].z; lo = a - (a - b) * w["shorts"] + .055
    hi = B["thigh_r"][0].z + .070 if w.get("tube") else 9.; return {i for i in dele if lo < X[i, 2] < hi}
def larawan(name):
    """Harap (kaliwa) at likod (kanan) ng jersey, 0.66 m bawat panig; may habing disenyo na halos kakulay ng tela"""
    import cairocffi as C; S = 2048; H = S // 2; u = H / .66; sf = C.ImageSurface(C.FORMAT_RGB24, S, H); c = C.Context(sf); K, W_ = (.022, .022, .025), (.93, .93, .92); c.set_source_rgb(*K); c.paint(); G = (.050, .050, .056)
    for ox in (0, H):   # habi: hanay ng tatsulok, diyamante at guhit
        for col, kind in ((-.16, 0), (-.075, 1), (0, 0), (.075, 1), (.16, 0)):
            for i in range(9):
                x, y, r = ox + H / 2 + col * u, (i + .5) * H / 9, H / 18 * .8; c.set_source_rgb(*G); c.set_line_width(2.6)
                for k in (1, .68, .36):
                    if kind: c.move_to(x, y - r * k); c.line_to(x + r * .62 * k, y); c.line_to(x, y + r * k); c.line_to(x - r * .62 * k, y); c.close_path()
                    else: c.move_to(x - r * k, y + r * .7 * k); c.line_to(x, y - r * .8 * k); c.line_to(x + r * k, y + r * .7 * k); c.close_path()
                    c.stroke()
            for dx in (-.040, .040): c.move_to(ox + H / 2 + (col + dx) * u, 0); c.line_to(ox + H / 2 + (col + dx) * u, H); c.set_dash([5, 5]); c.stroke(); c.set_dash([])
    def T(t, x, z, hh, f, w, skew=0., it=False):
        c.save(); c.select_font_face(f, C.FONT_SLANT_NORMAL, C.FONT_WEIGHT_NORMAL if f == "Anton" else C.FONT_WEIGHT_BOLD); c.set_font_size(100); xb, yb, tw, th, xa, _ = c.text_extents(t); Hh = c.text_extents("H")[3]; k = hh * u / Hh; kx = min(k, w * u / tw); c.translate(x, z * u); c.transform(C.Matrix(1, 0, -skew, 1, 0, 0)); c.scale(kx, k); c.move_to(-xb - tw / 2, Hh / 2); c.set_source_rgb(*W_); c.show_text(t); c.restore()
    x = H / 2; T("Zone 2", x, .205, .024, "Fira Sans", .15, .2); T("Basketball", x, .240, .024, "Fira Sans", .22, .2)
    # sariling titik na 3X3 at maliit na sagisag na Z2
    y0, hh, w = .285, .078, .070; c.new_path()
    for sx in (-1, 1):
        c.save(); c.translate(x + sx * .088 * u, (y0 + hh / 2) * u); c.scale(u * w / 2, u * hh / 2); P_ = [(-1, -1), (.55, -1), (1, -.62), (1, -.22), (.72, 0), (1, .22), (1, .62), (.55, 1), (-1, 1), (-1, .52), (.30, .52), (.30, .24), (-.45, .24), (-.45, -.24), (.30, -.24), (.30, -.52), (-1, -.52)]; [c.line_to(px, py) for px, py in P_]; c.close_path(); c.set_source_rgb(*W_); c.fill(); c.restore()
    c.new_path(); c.save(); c.translate(x, (y0 + hh / 2) * u); c.scale(u * .038, u * hh / 2)
    for P_ in ([(-1, -1), (-.35, -1), (1, 1), (.35, 1)], [(1, -1), (.35, -1), (.06, -.55), (.40, -.08)], [(-1, 1), (-.35, 1), (-.06, .55), (-.40, .08)]): [c.line_to(*q) for q in P_]; c.close_path(); c.set_source_rgb(*W_); c.fill()
    c.restore(); T("Z2", x + .095 * u, .165, .026, "Anton", .05, .25)
    x = H * 1.5; T(APELYIDO, x, .150, .044, "Anton", .27); T(NUMERO, x, .300, .165, "Anton", .22)
    a = np.ndarray((H, S, 4), np.uint8, bytes(sf.get_data()))[..., :3]; cv2.imwrite(TMP + name + "_jersey.png", a)
    # habing gilid: puting baytang-baytang na diyamante
    n = 16; b = np.zeros((n * 2, n, 3), np.uint8); 
    for j in range(n * 2):
        for i in range(n): q = abs((j % n) - n / 2 + .5) + abs(i - n / 2 + .5); b[j, i] = 232 if (q < n * .62 and int(q) % 4 != 3) or (i in (0, n - 1) and j % 2) else 10
    cv2.imwrite(TMP + name + "_gilid.png", cv2.resize(b, (n * 24, n * 48), interpolation=cv2.INTER_NEAREST)); m = np.zeros((1024, 1024), np.uint8); yy, xx = np.mgrid[0:1024, 0:1024] / 1024; m[TEE_M(xx, yy)] = 255; cv2.imwrite(TMP + name + "_tee.png", m)
def damit_jersey(n, name, h, base, x, y, z):
    larawan(name); (c, s_, d, zb), (ky, kz, dn) = hiwa(h); zn = h.bones["neck01"][0][2] + .035; M_ = lambda op, a, b: n.math(op, a, b); ax = M_("ABSOLUTE", x, 0) if False else n.math("ABSOLUTE", x)
    nrm = n("SeparateXYZ"); n.t.links.new(n.g.outputs["Normal"], nrm.inputs[0]); front = n.ramp(nrm.outputs[1], -.02, .02)
    v = n.math("ADD", n.math("MULTIPLY", n.math("SUBTRACT", z, zn), 1 / .66), 1.)
    def im(f, uu, vv, cs="sRGB"): t = n("TexImage"); t.image = bpy.data.images.load(TMP + name + f, check_existing=True); t.image.colorspace_settings.name = cs; k = n("CombineXYZ"); [n.t.links.new(q, k.inputs[i]) for i, q in enumerate((uu, vv))]; n.t.links.new(k.outputs[0], t.inputs[0]); return t.outputs[0]
    uf = n.math("ADD", n.math("MULTIPLY", x, -.5 / .66), .25); ub = n.math("ADD", n.math("MULTIPLY", x, .5 / .66), .75); c0 = n.mix(front, im("_jersey.png", ub, v), im("_jersey.png", uf, v))
    side = n.ramp(n.math("ABSOLUTE", nrm.outputs[0]), .80, .84); side = n.math("MULTIPLY", side, n.ramp(z, zb - .005, zb - .012)); c0 = n.mix(side, c0, im("_gilid.png", n.math("MULTIPLY", y, 1 / .055), n.math("MULTIPLY", z, 1 / .11)))
    # tahi sa braso at leeg: puti, itim, puti
    da = n.math("SUBTRACT", d, n.math("ADD", n.math("MULTIPLY", ax, c), n.math("MULTIPLY", z, s_))); da = n.math("ADD", da, n.math("MULTIPLY", n.ramp(z, zb + .004, zb), 1.)); db = n.math("SUBTRACT", n.math("ADD", dn, n.math("MULTIPLY", n.math("MULTIPLY", x, x), kz)), n.math("ADD", z, n.math("MULTIPLY", y, ky))); e = n.math("MINIMUM", da, db)
    band = lambda a, b: n.math("MULTIPLY", n.ramp(e, a - .0006, a + .0006), n.ramp(e, b + .0006, b - .0006)); w_ = n.math("MAXIMUM", band(-.05, .009), band(.0155, .0215)); k_ = n.ramp(e, .0305, .0290); c0 = n.mix(k_, c0, (.022, .022, .025)); c0 = n.mix(w_, c0, (.90, .90, .89))
    t = n("TexImage"); t.image = bpy.data.images.load(TMP + name + "_tee.png", check_existing=True); t.image.colorspace_settings.name = "Non-Color"; t.interpolation = "Closest"; q = n("UVMap", uv_map="UVMap"); n.t.links.new(q.outputs[0], t.inputs[0]); return n.mix(t.outputs[0], base, c0)
def imgnode(n, path, cs="sRGB", ext="REPEAT"): t = n("TexImage"); t.image = bpy.data.images.load(path, check_existing=True); t.image.colorspace_settings.name = cs; u = n("UVMap", uv_map="UVMap"); n.t.links.new(u.outputs[0], t.inputs[0]); return t.outputs[0]
def define(name, w, h):
    """-> kulay, roughness, metallic, height, laki ng bump, normal"""
    n = N(mat(name)); x, y, z = n.xyz(); cav = n.ramp(n.ao(.03), .35, .95); grit = n.noise(38, 6, .62); big_ = n.noise(5, 4); fine = n.noise(1500, 2); nm = None; dust = L(130, 112, 88)
    def nmap(path, k): q = imgnode(n, path, "Non-Color"); m = n("NormalMap", uv_map="UVMap"); m.inputs["Strength"].default_value = k; n.t.links.new(q, m.inputs["Color"]); return m.outputs[0]
    if "#" in name:
        out = tela(n, name, x, y, z, cav, grit, big_, fine, dust)
        if w.get("sando") and name == w["sando"][0]:   # tupi sa paligid ng braso at leeg
            (xa, za, zb, t), (ky, kz, dn) = sukat_sando(h); S = n.math; p = S("ADD", S("SUBTRACT", S("ABSOLUTE", x), xa), S("MULTIPLY", S("SUBTRACT", z, za), t)); q = S("SUBTRACT", z, zb); g = S("MULTIPLY", S("SUBTRACT", S("ADD", p, q), S("SQRT", S("ADD", S("POWER", S("SUBTRACT", p, q), 2.), .05 ** 2))), .5)
            db = S("SUBTRACT", S("ADD", z, S("MULTIPLY", y, ky)), S("ADD", dn, S("MULTIPLY", S("MULTIPLY", x, x), kz))); k = n.ramp(S("MAXIMUM", g, db), -.0110, -.0098)
            out = (n.mix(k, out[0], L(*(v * 255 for v in X(w["sando"][1])))), out[1], out[2], n.math("ADD", out[3], n.math("MULTIPLY", k, 3.)), *out[4:])
        return out
    if name in ("outfit", "shoes", "pants"):
        kind = name; name = "outfit" if name == "pants" else name
        it = item("outfits" if name == "outfit" else "shoes", w[name])["material"]; c = imgnode(n, w["tex"]() if name == "outfit" and w.get("tex") else TX + it["diffuse"]); lum = lambda k, lo=.14: n.math("POWER", n.math("DIVIDE", n.math("MAXIMUM", bw(n, c), .004), lo), k)
        if kind == "shoes" and w.get("shoe"): q = L(*(v * 255 for v in X(w["shoe"]))); c = n.mix(1., n.mix(n.ramp(lum(.6), 0., 2.2), (0, 0, 0), (2.2, 2.2, 2.2)), q, "MULTIPLY")
        if kind == "outfit" and w.get("top"): c = L(*(v * 255 for v in X(w["top"][0])))
        if kind == "pants" and w.get("pants"):
            k, *q = w["pants"]
            if k == "camo": n1, n2 = n.noise(8.5, 3, .5), n.noise(11., 3, .5, n.shift((3.1, 7.7, 1.3))); a_, b_, d_ = [L(*(v * 255 for v in X(t))) for t in q]; q = n.mix(n.ramp(n2, .555, .575), n.mix(n.ramp(n1, .49, .51), a_, b_), d_); g = .35
            else: g = q[1]; q = L(*(v * 255 for v in X(q[0])))
            c = n.mix(n.ramp(bw(n, c), .48, .54), c, (.15, .15, .15)); lum = lambda k, lo=.14, c=c: n.math("POWER", n.math("DIVIDE", n.math("MAXIMUM", bw(n, c), .004), lo), k); c = n.mix(1., n.mix(n.ramp(lum(g), 0., 3.), (0, 0, 0), (3., 3., 3.)), q, "MULTIPLY")
        if it.get("normal"): nm = nmap(TX + it["normal"], 1.25 if name == "outfit" else .8)
        if kind == "outfit" and w.get("jersey"): c = damit_jersey(n, next(k for k, q in WHO.items() if q is w), h, c, x, y, z)
        # habi: dalawang direksyon ng sinulid
        thr = n.math("ADD", n.math("MULTIPLY", n.math("SINE", n.math("MULTIPLY", n.math("ADD", x, z), 5200.)), .5), n.math("MULTIPLY", n.math("SINE", n.math("MULTIPLY", n.math("SUBTRACT", x, z), 5200.)), .3)); ht = n.math("ADD", thr, n.math("ADD", n.math("MULTIPLY", n.noise(70, 4, .6), 5.), n.math("MULTIPLY", n.noise(17, 3), 12.)))
        c = n.mix(.22, c, n.mix(n.ramp(big_, .35, .65), (.68, .68, .68), (1.2, 1.18, 1.14)), "MULTIPLY"); c = n.mix(n.ramp(cav, 0, 1, .55, 0), c, (.12, .11, .10), "MULTIPLY"); c = n.mix(n.ramp(fine, .3, .7, 0, .16), c, (.5, .5, .5), "MULTIPLY")
        d = n.math("MAXIMUM", n.math("MULTIPLY", n.ramp(grit, .55, .8), .16), n.math("MULTIPLY", n.ramp(z, .30, .0, 0, .55), n.ramp(grit, .34, .66))); c = n.mix(d, c, dust); return c, .87 if name == "outfit" else n.ramp(grit, .3, .7, .5, .72), 0., ht if name == "outfit" else n.math("MULTIPLY", n.noise(300, 3), 3.), .00016, nm
    if name == "eye": return imgnode(n, TX + w.get("eyes", "eyes_darkbrown.png")), .05, 0., None, 0, None
    c = imgnode(n, MUKHA + w["mukha"] + ".jpg"); e = h.bones["eye.R"][0]; ax = n.math("ABSOLUTE", x)
    c = n.mix(n.ramp(n.noise(60, 4), .4, .7, 0, .12), c, L(150, 84, 66)); c = n.mix(n.ramp(n.ao(.022), .3, .95, .5, 0), c, (.46, .27, .20), "MULTIPLY"); c = n.mix(n.math("MULTIPLY", n.ramp(grit, .60, .82), .16), c, L(104, 84, 62))
    lips = n.math("MULTIPLY", n.ramp(ax, .030, .016), n.math("MULTIPLY", n.ramp(z, e[2] - .083, e[2] - .078), n.ramp(z, e[2] - .062, e[2] - .067))); rg = n.math("ADD", n.ramp(n.noise(90, 5), .3, .7, .40, .56), n.math("MULTIPLY", lips, -.10))
    return c, rg, 0., n.math("ADD", n.math("MULTIPLY", n.noise(1100, 3), 1.), n.math("MULTIPLY", n.noise(260, 3), .9)), .00032, None
def bw(n, c): q = n("RGBToBW"); n.t.links.new(c, q.inputs[0]); return q.outputs[0]
def shift(n, d): q = n("VectorMath", operation="ADD"); n.t.links.new(n.pos, q.inputs[0]); q.inputs[1].default_value = d; return q.outputs[0]
N.shift = shift
def anit(n, e, y, z):
    """Hangganan ng buhok ng semi-kalbo: noo, sentido, likod ng tainga"""
    g = n.math("SUBTRACT", z, n.math("ADD", e[2] + .064, n.math("MULTIPLY", n.math("SUBTRACT", y, e[1]), .62))); return n.math("MULTIPLY", n.ramp(g, -.004, .010), n.ramp(z, e[2] - .05, e[2] - .02))
def batok(n, c, h, x, y, z):
    """Batok: mga guhit-guhit at tatsulok na paikot sa bisig (sariling disenyo)"""
    B = skeleton(h); p, d, l = biyas(B, "fore_r", "hand_r"); a0 = B["arm_r"][0]; ax = n.math("ABSOLUTE", x); px, dx = abs(p.x), d.x if p.x > 0 else -d.x; S = n.math; out = None
    def seg(px, dx, py, dy, pz, dz, lo, hi):
        t = S("ADD", S("ADD", S("MULTIPLY", S("SUBTRACT", ax, px), dx), S("MULTIPLY", S("SUBTRACT", y, py), dy)), S("MULTIPLY", S("SUBTRACT", z, pz), dz)); u = V3((dx, dy, dz)).cross(V3((0, 1, 0))).normalized(); v = V3((dx, dy, dz)).cross(u); P = lambda q: S("ADD", S("ADD", S("MULTIPLY", S("SUBTRACT", ax, px), q.x), S("MULTIPLY", S("SUBTRACT", y, py), q.y)), S("MULTIPLY", S("SUBTRACT", z, pz), q.z)); an = S("MULTIPLY", S("ARCTAN2", P(u), P(v)), 9 / math.tau)
        f = S("FRACT", S("DIVIDE", t, .052)); tri = S("MULTIPLY", S("ABSOLUTE", S("SUBTRACT", S("FRACT", an), .5)), 2.); g = lambda a, b: S("MULTIPLY", n.ramp(f, a - .012, a + .012), n.ramp(f, b + .012, b - .012)); saw = S("MULTIPLY", g(.10, .52), n.ramp(S("SUBTRACT", tri, S("DIVIDE", S("SUBTRACT", f, .10), .42)), -.03, .03)); q = S("MAXIMUM", saw, S("MAXIMUM", g(.58, .63), S("MAXIMUM", g(.68, .73), S("MULTIPLY", g(.79, .93), n.ramp(S("FRACT", S("MULTIPLY", an, 2.)), .46, .54))))); r2 = S("ADD", S("POWER", P(u), 2.), S("POWER", P(v), 2.))
        return S("MULTIPLY", S("MULTIPLY", q, n.ramp(r2, .0085, .0080)), S("MULTIPLY", n.ramp(t, lo - .001, lo + .001), n.ramp(t, hi + .001, hi - .001)))
    m = seg(px, dx, p.y, d.y, p.z, d.z, .025, l * .84); q = (p - a0); ln = q.length; q.normalize(); m2 = seg(abs(a0.x), q.x if a0.x > 0 else -q.x, a0.y, q.y, a0.z, q.z, ln * .42, ln * .90); m = S("MAXIMUM", m, m2); m = S("MULTIPLY", m, n.ramp(n.noise(420, 2), .2, .5, .55, .85)); return n.mix(m, c, L(26, 30, 34))
def tela(n, name, x, y, z, cav, grit, big_, fine, dust):
    k, *cs = name.split("#"); cs = [L(*(v * 255 for v in X(q))) for q in cs]; c = cs[0]; wv = n.math("ADD", n.math("SINE", n.math("MULTIPLY", n.math("ADD", x, z), 3600.)), n.math("SINE", n.math("MULTIPLY", n.math("SUBTRACT", n.math("ADD", y, z), x), 3600.))); wear = n.math("MULTIPLY", n.edge(), n.ramp(grit, .35, .6))
    if k == "lente": return c, .05, 0., None, 0, None
    if k == "bakal": return n.mix(n.ramp(grit, .5, .8, 0, .3), c, (.05, .045, .04)), n.ramp(grit, .3, .7, .25, .45), .9, None, 0, None
    if k == "goma": c = n.mix(n.math("MULTIPLY", wear, .45), c, tuple(min(1, v * 2.4 + .05) for v in c)); c = n.mix(n.math("MULTIPLY", n.ramp(grit, .55, .8), .35), c, dust); return n.mix(n.ramp(cav, 0, 1, .5, 0), c, (.2, .18, .16), "MULTIPLY"), n.ramp(grit, .3, .7, .45, .7), 0., n.noise(900, 2), .00015, None
    if k == "balat": h = n.math("ADD", n.noise(420, 4), n.math("MULTIPLY", n.noise(60, 3), 1.6)); c = n.mix(n.math("MULTIPLY", wear, .6), c, tuple(min(1, v * 2.6 + .03) for v in c)); c = n.mix(n.ramp(n.noise(30, 4), .35, .7, 0, .35), c, tuple(v * .5 for v in cs[0])); return n.mix(n.ramp(cav, 0, 1, .55, 0), c, (.2, .17, .14), "MULTIPLY"), n.ramp(grit, .3, .7, .48, .68), 0., h, .0004, None
    f = lambda p, w, a, b=.06: n.ramp(n.math("FRACT", n.math("DIVIDE", p, w)), a, a + b)
    if k == "shemagh": u, v = n.math("ADD", x, n.math("MULTIPLY", z, .4)), n.math("SUBTRACT", z, n.math("MULTIPLY", n.math("ADD", x, y), .4)); q = n.math("ABSOLUTE", n.math("SUBTRACT", f(u, .017, .55), f(v, .017, .55))); c = n.mix(q, cs[0], cs[1]); wv = n.math("ADD", n.noise(1100, 1), n.math("MULTIPLY", q, .8))
    if k == "inabel": an = n.math("ARCTAN2", x, y); s_ = n.math("ABSOLUTE", n.math("SUBTRACT", n.math("FRACT", n.math("MULTIPLY", an, 26 / math.tau)), .5)); t = n.math("FRACT", n.math("DIVIDE", z, .024)); d = n.math("ADD", s_, n.math("ABSOLUTE", n.math("SUBTRACT", t, .5))); q = n.math("MAXIMUM", n.math("MULTIPLY", n.ramp(d, .24, .22), n.ramp(d, .10, .12)), n.math("MULTIPLY", n.ramp(t, .10, .08), n.ramp(t, .02, .04))); c = n.mix(q, cs[0], cs[1])
    c = n.mix(.25, c, n.mix(n.ramp(big_, .35, .65), (.7, .7, .7), (1.25, 1.22, 1.16)), "MULTIPLY"); c = n.mix(n.ramp(cav, 0, 1, .6, 0), c, (.12, .11, .10), "MULTIPLY"); c = n.mix(n.math("MULTIPLY", wear, .28), c, tuple(min(1, v * 1.8 + .04) for v in cs[0])); c = n.mix(n.math("MULTIPLY", n.ramp(grit, .52, .78), .16), c, dust); c = n.mix(n.ramp(fine, .3, .7, 0, .2), c, (.5, .5, .5), "MULTIPLY"); return c, .88, 0., n.math("ADD", n.math("MULTIPLY", wv, .6), n.math("MULTIPLY", n.noise(60, 4), 3.)), .00025, None
def bake(low, name, defs, res):
    S = bpy.context.scene; S.render.engine = "CYCLES"; S.cycles.device = "CPU"; S.cycles.use_adaptive_sampling = False; S.render.bake.use_selected_to_active = False; S.render.bake.margin = 8; R = {}
    for k in defs: nt = mat(k).node_tree; t = nt.nodes.new("ShaderNodeTexImage"); t.name = "OUT"; nt.nodes.active = t
    bpy.ops.object.select_all(action="DESELECT"); low.select_set(True); bpy.context.view_layer.objects.active = low; low.data.uv_layers.active = low.data.uv_layers["atlas"]
    R["m"] = np.zeros((res, res, 3), np.float16)
    for ch, spp, ty, rs in (("c", 3, "EMIT", res), ("r", 2, "EMIT", res // 2), ("n", 3, "NORMAL", res), ("ao", 20, "AO", res // 4)):
        t0 = time.time(); img = bpy.data.images.new("b", rs, rs, float_buffer=True)
        for k in defs: mat(k).node_tree.nodes["OUT"].image = img
        for k, (c, r, me, h, bs, nm) in defs.items():
            nt = mat(k).node_tree; o = next(q for q in nt.nodes if q.type == "OUTPUT_MATERIAL").inputs[0]
            if ch == "n":
                b = nt.nodes.new("ShaderNodeBsdfPrincipled"); nt.links.new(b.outputs[0], o)
                if h is not None:
                    u = nt.nodes.new("ShaderNodeBump"); u.inputs["Distance"].default_value = bs; nt.links.new(h, u.inputs["Height"]); nt.links.new(u.outputs[0], b.inputs["Normal"]); nm is not None and nt.links.new(nm, u.inputs["Normal"])
            elif ch != "ao":
                e = nt.nodes.new("ShaderNodeEmission"); v = dict(c=c, r=r, m=me)[ch]; nt.links.new(e.outputs[0], o)
                if hasattr(v, "links"): nt.links.new(v, e.inputs[0])
                else: e.inputs[0].default_value = (*v, 1) if isinstance(v, tuple) else (v, v, v, 1)
        if ch == "ao": S.world = S.world or bpy.data.worlds.new("w"); S.world.light_settings.distance = .20
        S.cycles.samples = spp; bpy.ops.object.bake(type=ty); a = np.empty(rs * rs * 4, np.float32); img.pixels.foreach_get(a); a = a.reshape(rs, rs, 4)[::-1, :, :3]; R[ch] = (a if rs == res else cv2.resize(a, (res, res), interpolation=cv2.INTER_LINEAR)).astype(np.float16); del a; bpy.data.images.remove(img); print("  bake", name, ch, round(time.time() - t0), "s", flush=True)
    fill_and_save(R, name, res)
def hairtex(w, name, path=None):
    """Buhok, kilay at pilik sa iisang larawan (alpha)."""
    A_ = np.zeros((2048, 2048, 4), np.float32); ramp = lambda im: im[..., :3].mean(-1, keepdims=True) if im.shape[-1] >= 3 else im
    def put(f, x, y, s, col, k, lo): 
        im = cv2.imread(TX + f, -1).astype(np.float32) / 255; im = im if im.ndim == 3 else np.repeat(im[..., None], 3, 2); al = im[..., 3:] if im.shape[2] == 4 else np.ones(im.shape[:2] + (1,), np.float32); g = im[..., :3].mean(-1, keepdims=True); md = np.median(g[al[..., 0] > .5]); g = np.clip(g / max(md, .02), 0, 2.4) ** k; c = np.concatenate([np.clip(np.array(col[::-1], np.float32) / 255 * (lo + (1 - lo) * g) * 1.25, 0, 1), al], -1); A_[y:y + s, x:x + s] = cv2.resize(c, (s, s), interpolation=cv2.INTER_AREA)
    larawan_buhok(A_, w["dye"], w["kinang"]); put(item("eyelashes", "eyelashes02")["material"]["diffuse"], 1536, 512, 512, (10, 9, 9), .2, .6)
    # kulay sa ilalim ng alpha para walang puting gilid
    m = (A_[..., 3] > .3).astype(np.uint8); fil = cv2.inpaint((cv2.resize(A_[..., :3], (512, 512), interpolation=cv2.INTER_AREA) * 255).astype(np.uint8), 1 - cv2.resize(m, (512, 512), interpolation=cv2.INTER_NEAREST), 4, cv2.INPAINT_TELEA); fil = cv2.resize(fil, (2048, 2048)).astype(np.float32) / 255; A_[..., :3] = np.where(m[..., None] > 0, A_[..., :3], fil); cv2.imwrite(path or OUT + f"{name}_hair.webp", (np.clip(A_, 0, 1) * 255).astype(np.uint8), [] if path else [cv2.IMWRITE_WEBP_QUALITY, 88])
def regroup(o):
    """Weights ng 163 buto -> 59 buto ng laro, hanggang 4 bawat vertex"""
    gi = {g.index: g.name for g in o.vertex_groups}; W = []
    for v in o.data.vertices:
        d = {}
        for g in v.groups: b = game(gi[g.group]); d[b] = d.get(b, 0) + g.weight
        d = sorted(d.items(), key=lambda q: -q[1])[:4] or [("chest", 1.)]; s = sum(x for _, x in d) or 1; W.append([(k, x / s) for k, x in d])
    o.vertex_groups.clear(); G = {k: o.vertex_groups.new(name=k) for k in BONES}
    for i, d in enumerate(W):
        for k, x in d: x > .004 and G[k].add([i], x, "REPLACE")
def trim(o, keep):
    bm = bmesh.new(); bm.from_mesh(o.data); bmesh.ops.delete(bm, geom=[f for f in bm.faces if not keep(f)], context="FACES"); bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS"); bm.to_mesh(o.data); bm.free(); return o
def tris(o): return sum(len(p.vertices) - 2 for p in o.data.polygons)
def dec(o, n):
    t = tris(o)
    if t > n: m = o.modifiers.new("d", "DECIMATE"); m.ratio = n / t; m.use_collapse_triangulate = True; bpy.context.view_layer.objects.active = o; bpy.ops.object.modifier_apply(modifier=m.name)
    return o
for w in WHO.values(): w.update(KATAWAN[w["mukha"][0]])
def assemble(name):
    w = WHO[name]; K = KATAWAN[w["mukha"][0]]; h = Human(K["t"], K["h"]); h.co = h.co + np.load(MUKHA + w["mukha"] + ".npz")["usog"].astype(float)
    dele = set(); P = []
    for part, kind in (("outfit", "outfits"), ("shoes", "shoes")): o, d = fit(h, item(kind, w[part])["file"], part, part); dele |= ikli(h, w, balat(h, d) if w.get("jersey") else balat_sando(h, d) if w.get("sando") else d) if part == "outfit" else d; P.append(o)
    if w.get("jersey"): jersey(P[0], h)
    if w.get("sando"): sando(P[0], h)
    # talampakan sa z=0
    z = min(v.co.z for v in P[1].data.vertices); h.co[:, 2] -= z; h.bones = {n: (a - np.array([0, 0, z]), b - np.array([0, 0, z]), p) for n, (a, b, p) in h.bones.items()}; [o.data.transform(Matrix.Translation((0, 0, -z))) for o in P]
    b = h.mesh("body", "skin", "skin"); src = list(b.data["src"]); trim(b, lambda f: not all(src[v.index] in dele for v in f.verts)); bibig(b, h.bones["eye.R"][0][2] - .13); al = cv2.imread(TX + "eyes_darkbrown.png", -1)[..., 3]; _, EA = pack(CAT["eyeMesh"]); st = np.r_[0, np.cumsum(EA["faceSizes"].astype(int))]; EU = EA["uvs"].reshape(-1, 2)
    def clear(i, c): u = EU[EA["faceUVs"][st[i]:st[i + 1]]].mean(0) % 1; return al[min(int((1 - u[1]) * al.shape[0]), al.shape[0] - 1), min(int(u[0] * al.shape[1]), al.shape[1] - 1)] < 128   # kornea: malinaw, tanggalin
    eyes = [fit(h, CAT["eyeMesh"], "eyes", "eye", clear)[0]]
    s = P[0].modifiers.new("s", "SUBSURF"); s.levels = 1; bpy.context.view_layer.objects.active = P[0]; bpy.ops.object.modifier_apply(modifier="s"); full = P[0]; hati(P[0], w["h"]); pants = piraso(P[0], "pants"); top = piraso(P[0], "outfit"); hair = []
    if w.get("sando"): top.data.materials[0] = mat(w["sando"][0])
    o, _ = fit(h, item("eyelashes", "eyelashes02")["file"], "eyelashes", "hair")
    for l in o.data.uv_layers[0].data: u, v = l.uv; l.uv = (.75 + min(max(u, 0), 1) * .25, 1 - .25 - (1 - min(max(v, 0), 1)) * .25)
    B = skeleton(h); U = Ulo(h, b); hr, tali, _ = ayos(w["buhok"], h, b, w["mukha"][0], sum(map(ord, w["mukha"])), w.get("tali")); w["O"], w["K"] = _.O, _.K; o.data.color_attributes.new("Color", "FLOAT_COLOR", "POINT").data.foreach_set("color", [1.] * (4 * len(o.data.vertices))); hair += [hr, o]
    class c: pass
    takip = []; c.binti = pants; c.cut = 0
    if w.get("tube"):
        m, lo, hi, *m2 = w["tube"]; bpy.data.objects.remove(top); (top, *hem), f = tube(h, B, m, B["thigh_r"][0].z + lo, B["arm_r"][0].z - hi, *m2); takip += hem; n0 = len(b.data.polygons); trim(b, lambda q: not all(f(v.co) > .012 for v in q.verts)); assert n0 - len(b.data.polygons) > 150, "walang natakpan"
    if w.get("shorts"):
        c.cut = shorts(pants, B, w["shorts"], w.get("luwag", .10)); takip.append(laylayan(pants, c.cut))
        c.binti = dup(b); m = c.binti.modifiers.new('s', 'SUBSURF'); m.levels = 1; bpy.context.view_layer.objects.active = c.binti; bpy.ops.object.modifier_apply(modifier='s'); trim(c.binti, lambda q: q.calc_center_median().z < c.cut + .05)
        for v in b.data.vertices:   # ang hita sa loob ng shorts ay mas maliit nang kaunti para hindi tumagos
            t = max(0., min(1., (v.co.z - c.cut + .012) / .03)) if v.co.z < B["thigh_r"][0].z + .08 and abs(v.co.x) < .30 else 0
            if t > 0: q = V3((v.normal.x, v.normal.y, 0)); v.co = v.co - q * .007 * t
    if w.get("tube"):
        A_ = {}; [A_.__setitem__(k, max(A_.get(k, 0), v.co.z)) for v in pants.data.vertices for k in (int((math.atan2(v.co.x, v.co.y) + math.pi) / math.tau * 23.99),)]; zt = min(A_.values()); print("baywang ng pantalon %.3f-%.3f" % (zt, max(A_.values())))
        for v in b.data.vertices:   # tiyan sa loob ng pantalon at sinturon
            zk = A_.get(int((math.atan2(v.co.x, v.co.y) + math.pi) / math.tau * 23.99), zt); t = max(0., min(1., (zk + .003 - v.co.z) / .012)) if B["thigh_r"][0].z - .02 < v.co.z < zk + .003 and abs(v.co.x) < .24 else 0
            if t > 0: v.co = v.co - V3((v.normal.x, v.normal.y, 0)) * .005 * t
            if -.012 < f(v.co) < .04 and v.co.z > B["thigh_r"][0].z + lo + .06: v.co = v.co - V3((v.normal.x, v.normal.y, 0)) * .009 * min(1., (f(v.co) + .012) / .012)
    c.h, c.body, c.top, c.pants, c.B, c.U, c.hair, c.co, c.waist = h, b, top, pants, B, U, hr, walang_braso([top, pants]), B["thigh_r"][0].z + .085; c.zs = max(v.co.z for v in P[1].data.vertices)
    if w.get("tube"): c.waist = zt - .008
    gear = list(tali) + takip; [setattr(o, 'name', 'hat_tali') for o in tali]; q = [w["gear"](c)] if w.get("gear") else []
    while q: k = q.pop(); (q.extend(k) if isinstance(k, (list, tuple)) else gear.append(k))
    [bigkis(o, {"head": 1.}) for o in gear if not o.vertex_groups]; big = sum(tris(o) for o in gear); [dec(o, max(60, int(tris(o) * min(1, 8000 / big)))) for o in gear if tris(o) > 260]
    # balat sa ilalim ng pantalon: hindi na kailangan, at sumisilip lang sa manipis na tela
    lo, hi = min(v.co.z for v in pants.data.vertices) + .035, B["shin_r"][0].z + .12; lo < .28 and min(v.co.z for v in pants.data.vertices) < .25 and (trim(b, lambda f: not all(lo < v.co.z < hi for v in f.verts)), trim(P[1], lambda f: not all(v.co.z > lo - .010 for v in f.verts)))
    e = U.e; c.binti is not pants and bpy.data.objects.remove(c.binti)
    bpy.data.objects.remove(full); dec(top, 6500); dec(pants, 6500); dec(P[1], 2600)
    print("pantalon z %.3f-%.3f sinturon %.3f top %.3f-%.3f singit %.3f" % (*(g(v.co.z for v in pants.data.vertices) for g in (min, max)), c.waist, *(g(v.co.z for v in top.data.vertices) for g in (min, max)), B["thigh_r"][0].z)); return w, h, [b, top, pants, P[1], *eyes], hair, gear
def bibig(b, z):
    """Alisin ang loob ng bibig, dila at ngipin: nakasara ang labi"""
    uv = b.data.uv_layers[0].data; inn = lambda u, v: (u < .155 and .53 < v < .645) or (u > .745 and v < .145) or (.25 < u < .445 and .165 < v < .365); bad = {p.index for p in b.data.polygons if p.center.z > z and abs(p.center.x) < .06 and all(inn(*uv[i].uv) for i in p.loop_indices)}; bm = bmesh.new(); bm.from_mesh(b.data); bm.faces.ensure_lookup_table(); bmesh.ops.delete(bm, geom=[bm.faces[i] for i in bad], context="FACES"); bm.to_mesh(b.data); bm.free()
def hati(o, taas):
    """Bawat magkakadikit na piraso ng damit: pantalon kung umaabot sa ibaba ng tuhod"""
    if len(o.data.materials) < 2: o.data.materials.append(mat("pants"))
    n = len(o.data.vertices); par = list(range(n))
    def fd(a):
        while par[a] != a: par[a] = par[par[a]]; a = par[a]
        return a
    for e in o.data.edges: par[fd(e.vertices[0])] = fd(e.vertices[1])
    lo, hi = {}, {}
    for v in o.data.vertices: k = fd(v.index); lo[k] = min(lo.get(k, 9), v.co.z); hi[k] = max(hi.get(k, 0), v.co.z)
    for p in o.data.polygons: k = fd(p.vertices[0]); p.material_index = 1 if lo[k] < taas * .30 else 0
def walang_braso(obs):
    out = []
    for o in obs: g = {x.index for x in o.vertex_groups if x.name.startswith(("upperarm", "lowerarm", "wrist", "finger", "metacarpal"))}; out += [v.co[:] for v in o.data.vertices if sum(q.weight for q in v.groups if q.group in g) < .25]
    return np.array(out)
def piraso(o, name):
    k = [m.name for m in o.data.materials].index(name); q = dup(o); bm = bmesh.new(); bm.from_mesh(q.data); bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index != k], context="FACES"); bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    for f in bm.faces: f.material_index = 0
    bm.to_mesh(q.data); bm.free(); q.data.materials.clear(); q.data.materials.append(mat(name)); q.name = name; return q
def build(name, res=4096, do_bake=True):
    t0 = time.time(); reset(); w, h, body, hair, gear = assemble(name); [regroup(o) for o in body + hair + gear if not all(g.name in BONES or g.name.startswith("buhok_") for g in o.vertex_groups)]; B = skeleton(h)
    for o in body + gear: a = o.data.attributes.new("hat", "INT", "FACE"); a.data.foreach_set("value", [int(o.name.startswith("hat"))] * len(o.data.polygons))
    helm = sukat_ulo(body[0], B)
    one = join(body + gear, "body"); hr = join(hair, "hair")
    for o in (one, hr): bm = bmesh.new(); bm.from_mesh(o.data); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(o.data); bm.free(); shade_(o)
    src = one.data.uv_layers[0]; src.name = "UVMap"; a = one.data.uv_layers.new(name="atlas"); a.active = True; ez = h.bones["eye.R"][0][2]; atlas(one, B, ez); print(name, "tris", tris(one), tris(hr), flush=True)
    names = [m.name for m in one.data.materials]
    if do_bake: bake(one, name, {k: define(k, w, h) for k in names}, res)
    itagong_balat(one, names); do_bake and (hairtex(w, name), paliitin(name)); one.data.uv_layers.remove(one.data.uv_layers["UVMap"]); one.data.uv_layers[0].name = "UVMap"; one.data.materials.clear(); one.data.materials.append(mat(name)); [setattr(p, "material_index", 0) for p in one.data.polygons]; hr.data.materials.clear(); hr.data.materials.append(mat(name + "_hair"))
    arm = bpy.data.armatures.new("rig"); rig = bpy.data.objects.new("rig", arm); bpy.context.scene.collection.objects.link(rig); bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode="EDIT")
    for n in BONES: p0, p1, p = B[n]; eb = arm.edit_bones.new(n); eb.head, eb.tail = p0, p1; p and setattr(eb, "parent", arm.edit_bones[p])
    buto_buhok(arm, hr, w["K"])
    bpy.ops.object.mode_set(mode="OBJECT"); out = []
    def add(o, nm): o.name = o.data.name = nm; o.parent = rig; m = o.modifiers.new("arm", "ARMATURE"); m.object = rig; out.append(o); return o
    hat = dup(one); hati_hat(hat, 1); hati_hat(one, 0); hats = [hat, dec(dup(hat), 700), dec(dup(hat), 220)] if len(hat.data.polygons) else bpy.data.objects.remove(hat) or []
    g = {x.index: x.name for x in one.vertex_groups}; ARM = tuple(f"{b}_{s}" for s in "rl" for b in ("armt", "fore", "foret", "hand", *FINGERS)); isarm = [sum(q.weight for q in v.groups if g[q.group] in ARM) > .5 for v in one.data.vertices]
    fp = dup(one); trim(fp, lambda f: all(isarm[v.index] for v in f.verts)); l1, l2 = dec(dup(one), 9500), dec(dup(one), 2500); P = bahagi_buhok(hr, *helm, w["O"])
    for o, nm in ((one, "lod0"), *((o, n) for n, o in P), (l1, "lod1"), (l2, "lod2"), *((o, f"hat{i}") for i, o in enumerate(hats))): add(o, nm)
    export(f"{MODELS}/{name}.glb", [rig, *out], export_apply=False); out.clear(); [bpy.data.objects.remove(o) for o in (*(o for _, o in P), l1, l2, one, *hats)]; add(fp, "arms"); print("braso", tris(fp)); export(f"{MODELS}/{name}_fp.glb", [rig, fp], export_apply=False); print("tapos", name, round(time.time() - t0), "s", flush=True)
def itagong_balat(o, names):
    """Burahin ang balat na natatakpan ng tela (maliban sa gilid) para hindi ito sumilip kapag yumuyuko o umaabot"""
    from mathutils.bvhtree import BVHTree
    me = o.data; hat = [a.value for a in me.attributes["hat"].data]; V = [v.co.copy() for v in me.vertices]; sk = [p for p in me.polygons if names[p.material_index] == "skin"]; T = BVHTree.FromPolygons(V, [tuple(p.vertices) for p in me.polygons if names[p.material_index] not in ("skin", "eye") and not hat[p.index]])
    vs = {i for p in sk for i in p.vertices}; hid = set()
    for i in vs:
        n = me.vertices[i].normal
        hits = [T.ray_cast(V[i] + d * .0004, d, .045)[0] is not None for d in (n, (n + V3((0, 0, .45))).normalized(), (n - V3((0, 0, .45))).normalized())]
        if hits[0] and any(hits[1:]) or (T.find_nearest(V[i], .007)[0] is not None and T.ray_cast(V[i] - n * .012, n, .03)[0] is not None): hid.add(i)
    N0 = {i: me.vertices[i].normal.copy() for i in hid}; near = set(hid); out = {j for p in sk if any(k not in hid for k in p.vertices) for j in p.vertices}
    for i in near - out: me.vertices[i].co = V[i] - N0[i] * .006   # ipasok nang kaunti ang natitira sa ilalim ng gilid
    for _ in range(1): bad = {j for p in sk for j in p.vertices if any(k not in hid for k in p.vertices)}; hid -= bad
    dele = {p.index for p in sk if all(i in hid for i in p.vertices)}; bm = bmesh.new(); bm.from_mesh(me); bm.faces.ensure_lookup_table(); bmesh.ops.delete(bm, geom=[bm.faces[i] for i in dele], context="FACES"); bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS"); bm.to_mesh(me); bm.free(); print("itagong balat", len(dele), "ng", len(sk), flush=True)
def buto_buhok(arm, hr, K):
    """Mga butong gumagalaw ng buhok, anak ng ulo: buhok_KADENA_BILANG_HABA(mm)"""
    for nm, P in K.items():
        up = "head"
        for i in range(len(P) - 1):
            n = f"buhok_{nm}_{i}"; q = f"{n}_{round((P[i + 1] - P[i]).length * 1000)}"; eb = arm.edit_bones.new(q); eb.head, eb.tail = P[i], P[i + 1]; eb.parent = arm.edit_bones[up]; up = q; g = hr.vertex_groups.get(n)
            if g: g.name = q
            else: hr.vertex_groups.new(name=q)
def buhok_lang(name, out):
    """Buhok lang ng tapos nang tauhan (hindi ginagalaw ang katawan at mga larawan)"""
    reset(); w, h, body, hair, gear = assemble(name); [regroup(o) for o in hair if not all(g.name in BONES or g.name.startswith("buhok_") for g in o.vertex_groups)]; B = skeleton(h); helm = sukat_ulo(body[0], B); hr = join(hair, "hair"); [bpy.data.objects.remove(o) for o in body + gear]
    bm = bmesh.new(); bm.from_mesh(hr.data); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(hr.data); bm.free(); shade_(hr); hr.data.uv_layers[0].name = "UVMap"; hr.data.materials.clear(); hr.data.materials.append(mat(name + "_hair"))
    arm = bpy.data.armatures.new("rig"); rig = bpy.data.objects.new("rig", arm); bpy.context.scene.collection.objects.link(rig); bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode="EDIT")
    for n in BONES: p0, p1, p = B[n]; eb = arm.edit_bones.new(n); eb.head, eb.tail = p0, p1; p and setattr(eb, "parent", arm.edit_bones[p])
    buto_buhok(arm, hr, w["K"])
    bpy.ops.object.mode_set(mode="OBJECT"); L = bahagi_buhok(hr, *helm, w["O"])
    for n, o in L: o.name = o.data.name = n; o.parent = rig; o.modifiers.new("arm", "ARMATURE").object = rig
    export(out, [rig, *(o for _, o in L)], export_apply=False); print("buhok", name, [(n, tris(o)) for n, o in L])
def paliitin(name): p = OUT + f"{name}_n.jpg"; im = cv2.imread(p); im.shape[0] > 2048 and cv2.imwrite(p, cv2.resize(im, (2048, 2048), interpolation=cv2.INTER_AREA), [1, 90])
def hati_hat(o, keep):
    bm = bmesh.new(); bm.from_mesh(o.data); l = bm.faces.layers.int["hat"]; bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[l] != keep], context="FACES"); bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS"); bm.to_mesh(o.data); bm.free(); o.data.attributes.remove(o.data.attributes["hat"])
def sukat_ulo(b, B):
    """Gitna at laki ng helmet (kapareho ng sa gamit.py)"""
    h = B["head"][0]; H = np.array([v.co for v in b.data.vertices if v.co.z > h.z + .06]); t = H[:, 2].max(); q = H[H[:, 2] > t - .12]; return np.array((0., (q[:, 1].min() + q[:, 1].max()) / 2, t - .105)), np.array((H[:, 0].max() + .022, np.ptp(q[:, 1]) / 2 + .026))
def laylay(hr, C, E):
    """Buhok na lampas sa gilid ng helmet: ito lang ang nakikita kapag may suot na helmet, at isinisiksik sa loob ng gilid"""
    def gilid(p): d = p - Vector(C); k = d.y / max(1e-4, math.hypot(d.x, d.y)); return C[2] + .012 * max(k, 0) - .075 * max(0, min(1, (.55 - k) / .5))
    q = dup(hr); trim(q, lambda f: (lambda c: c.z < gilid(c) + (.022 if c.y < C[1] + .05 else -.006))(sum((v.co for v in f.verts), Vector()) / len(f.verts)))
    for v in q.data.vertices:
        t = max(0., min(1., (v.co.z - gilid(v.co) + .050) / .030)); d = math.hypot(v.co.x / E[0], (v.co.y - C[1]) / E[1])
        if t > 0 and d > .88: k = 1 + (.88 / d - 1) * t; v.co.x *= k; v.co.y = C[1] + (v.co.y - C[1]) * k
    return q
def bahagi_buhok(hr, C, E, O):
    ll = laylay(hr, C, E); L = [("hair0", hr), ("hair1", dec(dup(hr), 2600)), ("hair2", dec(dup(hr), 800)), ("laylay0", ll), ("laylay1", dec(dup(ll), 1600)), ("laylay2", dec(dup(ll), 500))]; [normal_buhok(o, O) for _, o in L]; return L
def shade_(o): [setattr(p, "use_smooth", True) for p in o.data.polygons]
def atlas(o, B, ez):
    """Bagong UV: mas malaki ang lugar ng mukha at mga kamay"""
    o.data.uv_layers.active = o.data.uv_layers["atlas"]; bpy.ops.object.select_all(action="DESELECT"); o.select_set(True); bpy.context.view_layer.objects.active = o; src = o.data.uv_layers["UVMap"].data; dst = o.data.uv_layers["atlas"].data
    # panimula: ang orihinal na UV (kaunti ang tahi) na inihiwalay ang bawat materyal, tapos pantayin ang texel density
    for p in o.data.polygons:
        for i in p.loop_indices: dst[i].uv = (src[i].uv[0] + 3 * p.material_index, src[i].uv[1])
    bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.context.scene.tool_settings.use_uv_select_sync = True; bpy.ops.uv.average_islands_scale(); bpy.ops.object.mode_set(mode="OBJECT"); dst = o.data.uv_layers["atlas"].data
    import collections; par = list(range(len(o.data.polygons)))
    def fd(a):
        while par[a] != a: par[a] = par[par[a]]; a = par[a]
        return a
    seen = {}
    for p in o.data.polygons:
        for i in p.loop_indices: k = (o.data.loops[i].vertex_index, round(dst[i].uv[0], 5), round(dst[i].uv[1], 5)); q = seen.setdefault(k, p.index); par[fd(p.index)] = fd(q)
    isl = collections.defaultdict(list); [isl[fd(p.index)].append(p) for p in o.data.polygons]; names = [m.name for m in o.data.materials]; hz = {s: B[f"hand_{s}"][0] for s in "rl"}
    for ps in isl.values():
        c = sum((p.center for p in ps), Vector()) / len(ps); n = names[ps[0].material_index]; k = 2.2 if n == "eye" else 1.
        if n == "skin": k = 1.75 if c.z > ez - .16 or min((c - q).length for q in hz.values()) < .22 else .9
        if n == "shoes" or "#" in n: k = .8
        if k != 1:
            for p in ps:
                for i in p.loop_indices: dst[i].uv = dst[i].uv * k
    bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.select_all(action="SELECT"); bpy.ops.uv.pack_islands(rotate=True, margin=.0016, scale=True); bpy.ops.object.mode_set(mode="OBJECT")
if __name__ == "__main__":
    hubog = "hubog" in sys.argv; a = [x for x in sys.argv[1:] if not x.isdigit() and x != "hubog"] or list(WHO); r = [int(x) for x in sys.argv[1:] if x.isdigit()] or [4096]
    for n in a: build(n, r[0], not hubog)   # hubog = mesh lang, walang bagong larawan
