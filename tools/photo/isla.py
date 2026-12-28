"""Textures ng isla: 8 layer ng lupa (assets/terrain) at mga materyales ng bahay (assets/textures). Takbo: KMP_SRC=... python3 tools/photo/isla.py"""
import os, sys; sys.path.insert(0, os.path.dirname(__file__)); from textures import *; from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."); TR = ROOT + "/assets/terrain/"; os.makedirs(TR, exist_ok=True); Y = np.array([.07, .72, .21], np.float32)
def flat(c, k=.7):  # alisin ang malalaking pagbabago ng liwanag para hindi halata ang ulit
    l = lin(c); q = cv2.resize(l, (128, 128), interpolation=cv2.INTER_AREA); b = cv2.resize(cv2.GaussianBlur(np.tile(q, (3, 3, 1)), (0, 0), 18), None, fx=c.shape[0] / 128, fy=c.shape[0] / 128)[c.shape[0]:2 * c.shape[0], c.shape[1]:2 * c.shape[1]]; return srgb(l * (l.mean((0, 1)) / np.maximum(b, 1e-3)) ** k)
def layer(name, src, target, s=1., tint=(1, 1, 1), rough=0.):
    c, n, a = ph(src); c, n, a = (size(x, 1024) for x in (c, n, a)); c = expose(sat(flat(c), s) * np.array(tint[::-1], np.float32), target); h = c @ Y; h = cv2.GaussianBlur(h, (0, 0), 1.5); h = np.clip((h - h.mean()) / (h.std() * 5) + .5, 0, 1); c = c * (.72 + .28 * a[..., :1] * 0 + .28 * a[..., 2:])
    q = lambda f, i: cv2.imwrite(TR + f, (np.clip(i, 0, 1) * 255 + .5).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, 90, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, 0x111111]); q(name + "_c.jpg", c); q(name + "_n.jpg", np.dstack([np.clip(a[..., 1] + rough, .3, 1), n[..., 1], n[..., 2]])); print("lupa", name, c.mean((0, 1))[::-1].round(3))
layer("0", "leafy_grass", .075, .9, (.74, 1.02, .52)); layer("1", "grass_path_2", .115, .9, (.92, 1.02, .66)); layer("2", "forrest_ground_01", .062, .9); layer("3", "gray_rocks", .14, .75); layer("4", "coast_sand_01", .40, .85, (1.02, 1, .95)); layer("5", "dirt_aerial_02", .17, .9); layer("6", "aerial_asphalt_01", .115, .5) if glob.glob(SRC + "polyhaven-textures-*/aerial_asphalt_01/*k") else layer("6", "asphalt_02", .115, .5); layer("7", "brown_mud_02", .075, .9, rough=-.25)
def neutral(c, target, k=.12): y = (c @ Y)[..., None]; return expose(y + (c - y) * k, target)
c, n, a = ph("painted_plaster_wall"); save("paint", neutral(flat(c, .3), .62), n, a, 1024)
c, n, a = ph("grey_plaster_02"); save("wallin", neutral(c, .50, .3) * np.array([.93, .98, 1.02], np.float32), n, a, 1024)
c, n, a = ph("concrete_block_wall"); save("hollow", expose(sat(c, .6), .26), n, a, 1024)
c, n, a = ph("bamboo_wall_02"); save("bamboo", expose(sat(c, .85), .22), n, a, 1024)
c, n, a = ph("corrugated_iron_03"); w, wn, wa = ph("worn_corrugated_iron"); save("roof", neutral(c, .42, .55), n, a, 1024); save("yero", expose(sat(w, .8), .17), wn, wa, 1024)
c, n, a = ph("large_floor_tiles_02"); save("tiles", expose(sat(c, .5), .42), n, a, 1024)
c, n, a = ph("wood_floor_worn"); save("planks", expose(sat(c, .9), .15), n, a, 1024)
# pawid: maninipis na hibla na nakasapin
r = np.random.default_rng(4); S = 1024; im = np.zeros((S, S), np.float32); hh = np.zeros((S, S), np.float32)
for k in range(30000):
    y0 = int(r.integers(0, S)); row = (y0 // 128) * 128 + 128; x = r.integers(0, S); L = int(r.integers(70, 190)); dx = r.normal(0, .10); v = r.uniform(.35, 1.); w_ = int(r.integers(1, 4))
    for o in ((0, 0), (S, 0), (-S, 0), (0, S), (0, -S)): cv2.line(im, (int(x + o[0]), int(y0 + o[1])), (int(x + dx * L + o[0]), int(y0 + L + o[1])), float(v), w_, cv2.LINE_AA)
yy = np.arange(S)[:, None] % 128 / 128; hh = (im * .5 + (1 - yy) * .5).astype(np.float32); sh = .45 + .55 * np.clip((1 - yy) * 1.2 + .1, 0, 1); col = np.stack([im * .30 + .10, im * .46 + .16, im * .56 + .20], -1) * sh[..., None]; gx = cv2.Sobel(cv2.GaussianBlur(hh, (0, 0), 1), cv2.CV_32F, 1, 0) * 1.6; gy = cv2.Sobel(cv2.GaussianBlur(hh, (0, 0), 1), cv2.CV_32F, 0, 1) * 1.6; nn = np.dstack([np.ones_like(gx), gy, -gx]); nn /= np.linalg.norm(nn, axis=2, keepdims=True); save("pawid", expose(col, .15), nn * .5 + .5, np.dstack([im * 0, im * 0 + .92, .5 + .5 * im * sh]), 1024)
# mga karatula: 4 hanay x 8 hilera ng 512x256
F = lambda s: ImageFont.truetype(ROOT + "/assets/fonts/display.ttf", s); B = lambda s: ImageFont.truetype(ROOT + "/assets/fonts/body.ttf", s); im = Image.new("RGBA", (2048, 2048), (128, 128, 128, 0)); d = ImageDraw.Draw(im)
def sign(i, j, w, bg, fg, big, small=None, bs=110, border=None):
    x, y = i * 512, j * 256; d.rectangle((x + 4, y + 4, x + w * 512 - 5, y + 251), fill=bg + (255,)); border and d.rectangle((x + 14, y + 14, x + w * 512 - 15, y + 241), outline=border + (255,), width=6); f = F(bs)
    while d.textlength(big, font=f) > w * 512 - 70: bs -= 4; f = F(bs)
    b = d.textbbox((0, 0), big, font=f); cy = y + (112 if small else 128); d.text((x + w * 256 - (b[2] - b[0]) / 2 - b[0], cy - (b[3] + b[1]) / 2), big, font=f, fill=fg + (255,))
    if small: g = B(34); s = d.textlength(small, font=g); d.text((x + w * 256 - s / 2, y + 186), small, font=g, fill=fg + (255,))
W, K = (238, 234, 222), (26, 28, 30)
sign(0, 0, 2, (196, 40, 34), W, "ALING NENA", "SARI-SARI STORE  *  LOAD  *  BIGAS  *  YELO", 130, (246, 206, 70)); sign(2, 0, 2, (30, 84, 150), W, "BARANGAY SAN PEDRO", "BULWAGAN NG BARANGAY", 110, W); sign(0, 1, 2, (24, 96, 62), W, "PAARALANG ELEMENTARYA", "NG ISLA KAMPILAN  *  EST. 1964", 100, W); sign(2, 1, 2, (232, 232, 226), (190, 34, 30), "GASOLINAHAN NI KUYA", "UNLEADED  *  DIESEL  *  VULCANIZING", 100, (190, 34, 30))
sign(0, 2, 2, (84, 60, 40), (240, 222, 180), "SIMBAHAN NG SAN PEDRO", "MISA  LINGGO  6:00  AT  9:00", 90); sign(2, 2, 2, (40, 60, 44), W, "KAMPO KALASAG", "BAWAL PUMASOK ANG WALANG PAHINTULOT", 110); sign(0, 3, 2, (20, 120, 132), W, "TALA BEACH RESORT", "COTTAGE  *  VIDEOKE  *  HALO-HALO", 110, W); sign(2, 3, 2, (222, 164, 40), K, "PANTALAN  -  PIER 7", "INGAT SA MABIBIGAT NA SASAKYAN", 110, K)
sign(0, 4, 1, W, (190, 34, 30), "PANADERYA", "MAINIT NA PANDESAL", 90, (190, 34, 30)); sign(1, 4, 1, (246, 206, 70), K, "BOTIKA", "BUKAS 24 ORAS", 100); sign(2, 4, 1, (120, 30, 90), W, "KARINDERYA", "LUTONG BAHAY", 90); sign(3, 4, 1, W, K, "BAWAL UMIHI DITO", None, 60, (190, 34, 30))
a_ = np.array(im).astype(np.float32); nz = cv2.resize(np.random.default_rng(7).random((40, 40), np.float32), (2048, 2048), interpolation=cv2.INTER_CUBIC); f2 = cv2.GaussianBlur(np.random.default_rng(8).random((2048, 2048), np.float32), (0, 0), 1.3); a_[..., :3] *= (.72 + .3 * nz + (f2 - .5) * .9)[..., None]; rust = np.clip((nz - .90) * 9, 0, 1)[..., None] * .6; a_[..., :3] = a_[..., :3] * (1 - rust) + np.array([92, 54, 32]) * rust; Image.fromarray(np.clip(a_, 0, 255).astype(np.uint8)).save(ROOT + "/assets/textures/signs.png")
