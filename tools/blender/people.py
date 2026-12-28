"""Mga character ng Battle Royale: 4 na lalaki at 4 na babae, sibilyan ang damit. Katawan, damit, sapatos at buhok ay MakeHuman (CC0);
isinusukat, kinukulayan at iniluluto sa isang atlas bawat tao: assets/textures/<pangalan>_{c,n,orm}.jpg at <pangalan>_hair.png
Takbo: KMP_SRC=... python3 people.py [pangalan ...] [laki ng atlas]"""
import sys, os; sys.path.insert(0, os.path.dirname(__file__))
from mhfit import *; from soldier import N, L, fill_and_save, unwrap, dup; import cv2, time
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
def tee(src, y1, tint, trim, name, pants=None):
    """Alisin ang logo at palitan ang kulay ng T-shirt; y1 = saan nakalagay ang mga piraso ng damit"""
    im = cv2.imread(TX + src).astype(np.float32) / 255; hsv = cv2.cvtColor((im * 255).astype(np.uint8), cv2.COLOR_BGR2HSV); H, S_ = [hsv[..., i].astype(np.float32) for i in range(2)]; yy, xx = np.mgrid[0:im.shape[0], 0:im.shape[1]] / im.shape[0]; reg = y1(xx, yy); g = im.max(-1)
    blue = (H > 90) & (H < 125) & (S_ > 150); org = (H < 25) & (S_ > 130); logo = cv2.dilate(big(cv2.dilate(org.astype(np.uint8), np.ones((3, 3))) > 0).astype(np.uint8), np.ones((9, 9))) > 0; B = lambda x, k: cv2.blur(x.astype(np.float32), (k, k))
    det = 1 + cv2.GaussianBlur(cv2.randn(np.zeros(g.shape, np.float32), 0, .11), (0, 0), .8); tr = cv2.GaussianBlur((org & ~logo).astype(np.float32), (0, 0), 1.2)[..., None]; neck = cv2.GaussianBlur((blue & (B(g, 41) < .56)).astype(np.float32), (0, 0), 1.5)[..., None]
    c = rgb(*tint) * (1 - tr) + rgb(*trim) * tr; c = c * (1 - .22 * neck); out = im * (rgb(*pants) * 2 if pants else 1); im = np.where(reg[..., None], c * det[..., None], out); cv2.imwrite(TMP + name, (np.clip(im, 0, 1) * 255).astype(np.uint8)); return TMP + name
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
FACE = "head/head-oval head/head-round nose/nose-scale-horiz-incr nose/nose-width1-incr nose/nose-hump-decr chin/chin-width-incr chin/chin-prominent-incr mouth/mouth-lowerlip-volume-incr mouth/mouth-upperlip-volume-incr eyes/r-eye-height2-incr cheek/l-cheek-volume-incr".split()
M, F = MALE, FEMALE; A = "skin_young_asian_"
WHO = dict(
    lakan=dict(t=M, h=1.77, skin=A + "male", tone=(.90, .78, .68), outfit="male_casualsuit05", tex=lambda: hue("outfit_male_casualsuit05.jpg", "lakan.png", jacket((92, 96, 72), (120, 38, 34), (215, 205, 190))), shoes="shoes01", hair="short01", dye=(20, 17, 16), stubble=.5, brow="eyebrow003", face=dict(zip(FACE, (.5, 0, .2, .3, .2, .4, .3)))),
    dagitab=dict(t=M, h=1.72, skin=A + "male", tone=(.80, .66, .55), outfit="male_casualsuit04", tex=lambda: tee("outfit_male_casualsuit04.jpg", TEE_M, (46, 48, 52), (196, 52, 38), "dagitab.png"), shoes="shoes06", hair="short02", dye=(26, 21, 18), stubble=.15, brow="eyebrow001", face=dict(zip(FACE, (0, .45, .35, .4, 0, .1, 0, .3, .3)))),
    bantay=dict(t=M | {"macrodetails/universal-male-young-maxmuscle-averageweight": .8, "macrodetails/universal-male-young-averagemuscle-averageweight": .1, "macrodetails/universal-male-young-averagemuscle-maxweight": .18}, h=1.80, skin=A + "male", tone=(.84, .71, .60), outfit="male_casualsuit01", tex=lambda: TX + "outfit_male_casualsuit01.jpg", shoes="shoes01", hair="short01", dye=(38, 34, 32), stubble=1., brow="eyebrow002", face=dict(zip(FACE, (.2, .3, .5, .5, 0, .6, .5)))),
    panday=dict(t=M, h=1.74, skin=A + "male", tone=(.74, .60, .48), outfit="male_worksuit01", tex=lambda: hue("outfit_male_worksuit01.jpg", "panday.png", lambda im, h, x, y: np.where((h[..., 1:2] > 50), im.mean(-1, keepdims=True) * rgb(98, 88, 66) * 1.75, im * rgb(196, 190, 176))), shoes="shoes04", hair="culturalibre_hair_02", dye=(22, 19, 18), stubble=.35, brow="eyebrow003", face=dict(zip(FACE, (.4, .2, .5, .6, .2, .3, .2, .4)))),
    tala=dict(t=F, h=1.65, skin=A + "female", tone=(.93, .81, .71), outfit="female_casualsuit01", tex=lambda: tee("outfit_female_casualsuit01.jpg", TEE_F, (206, 200, 188), (38, 118, 116), "tala.png", (74, 74, 80)), shoes="shoes05", hair="ponytail01", dye=(30, 21, 17), stubble=0, brow="eyebrow008", face=dict(zip(FACE, (.6, 0, 0, .1, .3, 0, 0, .3, .2, .3)))),
    amihan=dict(t=F, h=1.67, skin=A + "female", tone=(.86, .72, .61), outfit="male_casualsuit05", tex=lambda: hue("outfit_male_casualsuit05.jpg", "amihan.png", jacket((118, 42, 38), (52, 52, 56), (120, 118, 122))), shoes="shoes01", hair="long01", dye=(22, 18, 17), stubble=0, brow="eyebrow010", face=dict(zip(FACE, (.3, .2, .15, .2, .2, 0, 0, .4, .3, .2)))),
    liwayway=dict(t=F, h=1.61, skin=A + "female", tone=(.80, .66, .55), outfit="male_casualsuit03", tex=lambda: hue("outfit_male_casualsuit03.jpg", "liwayway.png", stripes((96, 150, 158))), shoes="shoes06", hair="toigo_inverted_bob", dye=(24, 20, 20), stubble=0, brow="eyebrow009", face=dict(zip(FACE, (0, .5, .2, .2, .2, 0, 0, .4, .4, .3, .3)))),
    bituin=dict(t=F, h=1.63, skin=A + "female", tone=(.90, .77, .66), outfit="female_casualsuit02", tex=lambda: tee("outfit_female_casualsuit02.jpg", TEE_S, (186, 134, 44), (60, 52, 46), "bituin.png"), shoes="shoes04", hair="braid01", dye=(66, 34, 24), stubble=0, brow="eyebrow008", face=dict(zip(FACE, (.4, .1, .1, .1, .4, 0, 0, .2, .2, .4)))),
)
# ---- jersey: itim, may habing gilid, pangalan at numero sa likod
APELYIDO, NUMERO = "MENDIOLA", "27"
WHO |= dict(
    kidlat=dict(t=M, h=1.79, skin=A + "male", tone=(.82, .68, .57), outfit="male_casualsuit04", jersey=True, tex=lambda: tee("outfit_male_casualsuit04.jpg", TEE_M, (30, 30, 32), (30, 30, 32), "kidlat.png", (70, 58, 46)), shoes="shoes06", hair="short01", dye=(18, 15, 14), stubble=.25, brow="eyebrow003", face=dict(zip(FACE, (.3, .3, .25, .35, .1, .5, .2, .2)))),
    sinag=dict(t=F, h=1.66, skin=A + "female", tone=(.88, .75, .64), outfit="male_casualsuit04", jersey=True, tex=lambda: tee("outfit_male_casualsuit04.jpg", TEE_M, (30, 30, 32), (30, 30, 32), "sinag.png", (70, 58, 46)), shoes="shoes05", hair="ponytail01", dye=(24, 18, 16), stubble=0, brow="eyebrow009", face=dict(zip(FACE, (.5, .1, .1, .1, .2, 0, 0, .3, .3, .2)))),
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
    if name in ("outfit", "shoes"):
        it = item("outfits" if name == "outfit" else "shoes", w[name])["material"]; c = imgnode(n, w["tex"]() if name == "outfit" else TX + it["diffuse"])
        if it.get("normal"): nm = nmap(TX + it["normal"], 1.25 if name == "outfit" else .8)
        if name == "outfit" and w.get("jersey"): c = damit_jersey(n, next(k for k, q in WHO.items() if q is w), h, c, x, y, z)
        # habi: dalawang direksyon ng sinulid
        thr = n.math("ADD", n.math("MULTIPLY", n.math("SINE", n.math("MULTIPLY", n.math("ADD", x, z), 5200.)), .5), n.math("MULTIPLY", n.math("SINE", n.math("MULTIPLY", n.math("SUBTRACT", x, z), 5200.)), .3)); ht = n.math("ADD", thr, n.math("ADD", n.math("MULTIPLY", n.noise(70, 4, .6), 5.), n.math("MULTIPLY", n.noise(17, 3), 12.)))
        c = n.mix(.22, c, n.mix(n.ramp(big_, .35, .65), (.68, .68, .68), (1.2, 1.18, 1.14)), "MULTIPLY"); c = n.mix(n.ramp(cav, 0, 1, .55, 0), c, (.12, .11, .10), "MULTIPLY"); c = n.mix(n.ramp(fine, .3, .7, 0, .16), c, (.5, .5, .5), "MULTIPLY")
        d = n.math("MAXIMUM", n.math("MULTIPLY", n.ramp(grit, .55, .8), .16), n.math("MULTIPLY", n.ramp(z, .30, .0, 0, .55), n.ramp(grit, .34, .66))); c = n.mix(d, c, dust); return c, .87 if name == "outfit" else n.ramp(grit, .3, .7, .5, .72), 0., ht if name == "outfit" else n.math("MULTIPLY", n.noise(300, 3), 3.), .00016, nm
    if name == "eye": return imgnode(n, TX + "eyes_darkbrown.png"), .05, 0., None, 0, None
    c = imgnode(n, TX + w["skin"] + ".jpg"); c = n.mix(1., c, w["tone"], "MULTIPLY"); e = h.bones["eye.R"][0]; ax = n.math("ABSOLUTE", x); hv = n.noise(2600, 1)
    if w["stubble"]:
        low = n.math("MULTIPLY", n.ramp(z, e[2] - .050, e[2] - .074), n.ramp(y, e[1] - .075, e[1] - .035)); low = n.math("MULTIPLY", low, n.ramp(z, e[2] - .155, e[2] - .125)); low = n.math("MULTIPLY", low, n.ramp(n.noise(30, 3), .15, .5)); c = n.mix(n.math("MULTIPLY", low, n.ramp(hv, .45, .62, .22 * w["stubble"], .85 * w["stubble"])), c, L(46, 38, 34))
    c = n.mix(n.ramp(n.noise(60, 4), .4, .7, 0, .12), c, L(150, 84, 66)); c = n.mix(n.ramp(n.ao(.022), .3, .95, .5, 0), c, (.46, .27, .20), "MULTIPLY"); c = n.mix(n.math("MULTIPLY", n.ramp(grit, .60, .82), .16), c, L(104, 84, 62))
    lips = n.math("MULTIPLY", n.ramp(ax, .030, .016), n.math("MULTIPLY", n.ramp(z, e[2] - .083, e[2] - .078), n.ramp(z, e[2] - .062, e[2] - .067))); rg = n.math("ADD", n.ramp(n.noise(90, 5), .3, .7, .40, .56), n.math("MULTIPLY", lips, -.10))
    return c, rg, 0., n.math("ADD", n.math("MULTIPLY", n.noise(1100, 3), 1.), n.math("MULTIPLY", n.noise(260, 3), .9)), .00032, None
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
def hairtex(w, name):
    """Buhok, kilay at pilik sa iisang larawan (alpha)."""
    A_ = np.zeros((2048, 2048, 4), np.float32); ramp = lambda im: im[..., :3].mean(-1, keepdims=True) if im.shape[-1] >= 3 else im
    def put(f, x, y, s, col, k, lo): 
        im = cv2.imread(TX + f, -1).astype(np.float32) / 255; al = im[..., 3:] if im.shape[2] == 4 else np.ones(im.shape[:2] + (1,), np.float32); g = im[..., :3].mean(-1, keepdims=True); md = np.median(g[al[..., 0] > .5]); g = np.clip(g / max(md, .02), 0, 2.4) ** k; c = np.concatenate([np.clip(np.array(col[::-1], np.float32) / 255 * (lo + (1 - lo) * g) * 1.25, 0, 1), al], -1); A_[y:y + s, x:x + s] = cv2.resize(c, (s, s), interpolation=cv2.INTER_AREA)
    hm = item("hair", w["hair"])["material"]; put(hm.get("dye") or hm["diffuse"], 0, 0, 1536, w["dye"], 2.0, .05); put(item("eyebrows", w["brow"])["material"]["diffuse"], 1536, 0, 512, tuple(x * .8 for x in w["dye"]), .4, .5); put(item("eyelashes", "eyelashes02")["material"]["diffuse"], 1536, 512, 512, (10, 9, 9), .2, .6)
    # kulay sa ilalim ng alpha para walang puting gilid
    m = (A_[..., 3] > .3).astype(np.uint8); fil = cv2.inpaint((cv2.resize(A_[..., :3], (512, 512), interpolation=cv2.INTER_AREA) * 255).astype(np.uint8), 1 - cv2.resize(m, (512, 512), interpolation=cv2.INTER_NEAREST), 4, cv2.INPAINT_TELEA); fil = cv2.resize(fil, (2048, 2048)).astype(np.float32) / 255; A_[..., :3] = np.where(m[..., None] > 0, A_[..., :3], fil); cv2.imwrite(OUT + f"{name}_hair.png", (np.clip(A_, 0, 1) * 255).astype(np.uint8))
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
def assemble(name):
    w = WHO[name]; T = dict(w["t"]); T |= {f"expression/units/asian/eyebrows-{q}": v for q, v in (("left-inner-up", .45), ("right-inner-up", .45), ("left-up", .25), ("right-up", .25))}; T |= {q: v for k, v in w["face"].items() for q in {k, k.replace("/r-", "/l-"), k.replace("/l-", "/r-")}}; h = Human(T, w["h"])
    dele = set(); P = []
    for part, kind in (("outfit", "outfits"), ("shoes", "shoes")): o, d = fit(h, item(kind, w[part])["file"], part, part); dele |= balat(h, d) if w.get("jersey") and part == "outfit" else d; P.append(o)
    if w.get("jersey"): jersey(P[0], h)
    # talampakan sa z=0
    z = min(v.co.z for v in P[1].data.vertices); h.co[:, 2] -= z; h.bones = {n: (a - np.array([0, 0, z]), b - np.array([0, 0, z]), p) for n, (a, b, p) in h.bones.items()}; [o.data.transform(Matrix.Translation((0, 0, -z))) for o in P]
    b = h.mesh("body", "skin", "skin"); src = list(b.data["src"]); trim(b, lambda f: not all(src[v.index] in dele for v in f.verts)); al = cv2.imread(TX + "eyes_darkbrown.png", -1)[..., 3]; _, EA = pack(CAT["eyeMesh"]); st = np.r_[0, np.cumsum(EA["faceSizes"].astype(int))]; EU = EA["uvs"].reshape(-1, 2)
    def clear(i, c): u = EU[EA["faceUVs"][st[i]:st[i + 1]]].mean(0) % 1; return al[min(int((1 - u[1]) * al.shape[0]), al.shape[0] - 1), min(int(u[0] * al.shape[1]), al.shape[1] - 1)] < 128   # kornea: malinaw, tanggalin
    eyes = [fit(h, CAT["eyeMesh"], "eyes", "eye", clear)[0]]
    s = P[0].modifiers.new("s", "SUBSURF"); s.levels = 1; bpy.context.view_layer.objects.active = P[0]; bpy.ops.object.modifier_apply(modifier="s"); dec(P[0], 12500); dec(P[1], 1700)
    hair = []
    for kind, i, (ox, oy, s_) in (("hair", w["hair"], (0, 0, .75)), ("eyebrows", w["brow"], (.75, 0, .25)), ("eyelashes", "eyelashes02", (.75, .25, .25))):
        o, _ = fit(h, item(kind, i)["file"], kind, "hair"); 
        for l in o.data.uv_layers[0].data: u, v = l.uv; l.uv = (ox + min(max(u, 0), 1) * s_, 1 - oy - (1 - min(max(v, 0), 1)) * s_)
        if kind == "hair": dec(o, 7000)
        hair.append(o)
    return w, h, [b, *P, *eyes], hair
def build(name, res=4096, do_bake=True):
    t0 = time.time(); reset(); w, h, body, hair = assemble(name); [regroup(o) for o in body + hair]; B = skeleton(h); one = join(body, "body"); hr = join(hair, "hair")
    for o in (one, hr): bm = bmesh.new(); bm.from_mesh(o.data); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(o.data); bm.free(); shade_(o)
    src = one.data.uv_layers[0]; src.name = "UVMap"; a = one.data.uv_layers.new(name="atlas"); a.active = True; ez = h.bones["eye.R"][0][2]; atlas(one, B, ez); print(name, "tris", tris(one), tris(hr), flush=True)
    names = [m.name for m in one.data.materials]
    if do_bake: bake(one, name, {k: define(k, w, h) for k in names}, res)
    hairtex(w, name); one.data.uv_layers.remove(one.data.uv_layers["UVMap"]); one.data.uv_layers[0].name = "UVMap"; one.data.materials.clear(); one.data.materials.append(mat(name)); [setattr(p, "material_index", 0) for p in one.data.polygons]; hr.data.materials.clear(); hr.data.materials.append(mat(name + "_hair"))
    arm = bpy.data.armatures.new("rig"); rig = bpy.data.objects.new("rig", arm); bpy.context.scene.collection.objects.link(rig); bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode="EDIT")
    for n in BONES: p0, p1, p = B[n]; eb = arm.edit_bones.new(n); eb.head, eb.tail = p0, p1; p and setattr(eb, "parent", arm.edit_bones[p])
    bpy.ops.object.mode_set(mode="OBJECT"); out = []
    def add(o, nm): o.name = o.data.name = nm; o.parent = rig; m = o.modifiers.new("arm", "ARMATURE"); m.object = rig; out.append(o); return o
    g = {x.index: x.name for x in one.vertex_groups}; ARM = tuple(f"{b}_{s}" for s in "rl" for b in ("armt", "fore", "foret", "hand", *FINGERS)); isarm = [sum(q.weight for q in v.groups if g[q.group] in ARM) > .5 for v in one.data.vertices]
    fp = dup(one); trim(fp, lambda f: all(isarm[v.index] for v in f.verts)); l1, l2 = dec(dup(one), 8500), dec(dup(one), 2200); h1, h2 = dec(dup(hr), 2600), dec(dup(hr), 800)
    for o, nm in ((one, "lod0"), (hr, "hair0"), (l1, "lod1"), (h1, "hair1"), (l2, "lod2"), (h2, "hair2")): add(o, nm)
    export(f"{MODELS}/{name}.glb", [rig, *out], export_apply=False); out.clear(); [bpy.data.objects.remove(o) for o in (hr, l1, l2, h1, h2, one)]; add(fp, "arms"); print("braso", tris(fp)); export(f"{MODELS}/{name}_fp.glb", [rig, fp], export_apply=False); print("tapos", name, round(time.time() - t0), "s", flush=True)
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
        if n == "shoes": k = .8
        if k != 1:
            for p in ps:
                for i in p.loop_indices: dst[i].uv = dst[i].uv * k
    bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.select_all(action="SELECT"); bpy.ops.uv.pack_islands(rotate=True, margin=.0016, scale=True); bpy.ops.object.mode_set(mode="OBJECT")
if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.isdigit()] or list(WHO); r = [int(x) for x in sys.argv[1:] if x.isdigit()] or [4096]
    for n in a: build(n, r[0])
