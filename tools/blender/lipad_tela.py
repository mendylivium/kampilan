"""Mga larawan ng C-130 at ng parachute: sariling tatak ng laro (kampilan sa harap ng araw), walang tunay na logo.
Takbo: python3 tools/blender/lipad_tela.py  ->  assets/textures/{c130,parasyut}_{c,n,orm}.jpg at assets/textures/elisi_d.png"""
import numpy as np, cv2, math, os
from PIL import Image, ImageDraw, ImageFont, ImageFilter
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."); TX = ROOT + "/assets/textures/"; F = lambda s: ImageFont.truetype(ROOT + "/assets/fonts/display.ttf", s)
def fbm(h, w, cell, seed, oct=5):
    r = np.random.default_rng(seed); o = np.zeros((h, w), np.float32); a = 1.; t = 0
    for i in range(oct): c = max(2, int(cell / 2 ** i)); g = r.random((h // c + 3, w // c + 3)).astype(np.float32); o += a * cv2.resize(g, None, fx=c, fy=c, interpolation=cv2.INTER_CUBIC)[:h, :w]; t += a; a *= .5
    return o / t
def espada(S, angle=0):
    """Kampilan: talim na lumalapad sa dulo, may tinik, at pugong na parang nakabukang bunganga. Puting hugis sa S x S."""
    im = Image.new("L", (S * 2, S * 2), 0); d = ImageDraw.Draw(im); k = S * 2 / 100
    blade = [(47, 66), (45.6, 10), (43, 5), (49, 7.5), (50, 2.5), (52.5, 9), (55.5, 13), (53.6, 66)]; hilt = [(44, 66), (56, 66), (56, 69), (52.5, 70), (52.2, 82), (56, 88), (60.5, 97), (53.5, 91.5), (51, 90), (48.5, 92), (45, 98), (45.5, 90), (48, 83), (47.6, 70), (44, 69)]
    for p in (blade, hilt): d.polygon([(x * k, y * k) for x, y in p], fill=255)
    d.line([(49.6 * k, 14 * k), (50.4 * k, 62 * k)], fill=90, width=max(1, int(.7 * k))); d.rectangle([40 * k, 65.4 * k, 60 * k, 68 * k], fill=255); return im.rotate(angle, resample=Image.BICUBIC).resize((S, S), Image.LANCZOS)
def sagisag(S, sun, sword, ring=None):
    """Bilog na sagisag: araw na walong sinag, at nakahilig na kampilan sa harap."""
    im = Image.new("RGBA", (S * 2, S * 2), (0, 0, 0, 0)); d = ImageDraw.Draw(im); c = S
    if ring: d.ellipse([S * .06, S * .06, S * 1.94, S * 1.94], outline=ring, width=int(S * .07))
    for i in range(8):
        a = i * math.tau / 8 + math.tau / 16
        for off, r in ((-.16, .70), (0, .82), (.16, .70)): x = a + off; d.polygon([(c + S * .42 * math.cos(x - .075), c + S * .42 * math.sin(x - .075)), (c + S * r * math.cos(x), c + S * r * math.sin(x)), (c + S * .42 * math.cos(x + .075), c + S * .42 * math.sin(x + .075))], fill=sun)
    d.ellipse([c - S * .36, c - S * .36, c + S * .36, c + S * .36], fill=sun); im = im.resize((S, S), Image.LANCZOS)
    m = espada(S, -38); big = m.filter(ImageFilter.MaxFilter(max(3, S // 40 * 2 + 1))); im.paste((0, 0, 0, 0), (0, 0), big); q = Image.new("RGBA", (S, S), sword); im.paste(q, (0, 0), m); return im
def sulat(t, size, col, slant=.18, gap=0):
    f = F(size); w = sum(f.getlength(c) + gap for c in t); im = Image.new("RGBA", (int(w + size), int(size * 1.5)), (0, 0, 0, 0)); d = ImageDraw.Draw(im); x = size * .3
    for c in t: d.text((x, size * .02), c, font=f, fill=col); x += f.getlength(c) + gap
    im = im.transform(im.size, Image.AFFINE, (1, slant, -slant * size * .7, 0, 1, 0), Image.BICUBIC); return im.crop(im.getbbox())
def normal(H, s): gx = cv2.Sobel(H, cv2.CV_32F, 1, 0, ksize=3) * s; gy = cv2.Sobel(H, cv2.CV_32F, 0, 1, ksize=3) * s; n = np.dstack([-gx, gy, np.ones_like(H)]); n /= np.linalg.norm(n, axis=2, keepdims=True); return n * .5 + .5
def save(name, c, n, orm): cv2.imwrite(TX + name + "_c.jpg", np.clip(c, 0, 255).astype(np.uint8)[..., ::-1], [1, 88]); cv2.imwrite(TX + name + "_n.jpg", (n * 255).astype(np.uint8)[..., ::-1], [1, 90]); cv2.imwrite(TX + name + "_orm.jpg", np.clip(orm * 255, 0, 255).astype(np.uint8)[..., ::-1], [1, 86])

def c130():
    """2048 x 2048: hilera 0 at 1 = kaliwa at kanang gilid ng katawan (30 m x 7.5 m); 2 = pakpak at buntot; 3 = palikpik, makina, madilim."""
    W = 2048; P = W / 30.; base = np.array((94, 101, 104), np.float32); dark = np.array((52, 57, 60), np.float32); H = np.zeros((W, W), np.float32); c = np.ones((W, W, 3), np.float32) * base
    yy = np.arange(W)[:, None].repeat(W, 1); xx = np.arange(W)[None].repeat(W, 0)
    # malalaking tagpi ng dalawang kulay-abo sa katawan at pakpak
    q = fbm(W, W, 420, 3, 3); m = np.clip((q - .53) * 26, 0, 1) * (yy < 1536); c = c * (1 - m[..., None]) + dark * m[..., None]
    im = Image.fromarray(c.astype(np.uint8)).convert("RGBA"); d = ImageDraw.Draw(im); gold, red, white = (224, 168, 52, 255), (150, 26, 22, 255), (226, 224, 214, 255)
    for r in (0, 1):   # y ng gitna ng katawan = 256 mula sa itaas ng hilera; 0 m sa ilong
        o = r * 512; flip = r == 1; X = lambda m_: int(m_ * P) if not flip else int(W - m_ * P)
        def dikit(q, m_, y): im.alpha_composite(q, (X(m_) - q.width // 2, o + y - q.height // 2))
        # guhit na pula at ginto mula ilong hanggang buntot, saka pangalan at sagisag
        a = [(0, 300), (5.2, 300), (6.6, 262), (21.5, 262), (23.5, 214), (30, 160), (30, 176), (23.7, 236), (21.7, 282), (6.8, 282), (5.4, 322), (0, 322)]; d.polygon([(X(x), o + y) for x, y in a], fill=red); b = [(5.3, 326), (6.9, 287), (21.8, 287), (23.9, 240), (30, 182), (30, 187), (24, 246), (21.9, 292), (7., 292), (5.5, 331)]; d.polygon([(X(x), o + y) for x, y in b], fill=gold)
        dikit(sulat("KAMPILAN", 118, white, .18 if not flip else .18, 10), 13.6, 196); dikit(sagisag(150, gold, white, red), 21.0, 200); dikit(sagisag(92, gold, white), 3.5, 374); dikit(sulat("0046", 44, white, 0, 3), 26.3, 268); dikit(sulat("ISLA KAMPILAN AIR DROP", 26, white, 0, 2), 13.6, 312)
        # bintana ng gilid at pinto
        for x in (7.6, 10.4, 18.2): d.ellipse([X(x) - 13, o + 236, X(x) + 13, o + 262], fill=(16, 19, 22, 255), outline=(60, 62, 62, 255), width=3)
        for x, w in ((5.4, 34), (19.6, 40)): d.rounded_rectangle([X(x) - w, o + 226, X(x) + w, o + 366], 10, outline=(44, 48, 50, 255), width=3)
        d.text((X(8.2), o + 366), "DANGER  PROPELLER", font=F(17), fill=red, anchor="mm")
    # pakpak: guhit ng flap, sagisag; hilera 2
    for x in (512, 1536): im.alpha_composite(sagisag(230, gold, white, red).rotate(90), (x - 115, 1024 + 120))
    d.rectangle([0, 1024 + 400, W, 1024 + 404], fill=(48, 52, 54, 255)); d.rectangle([0, 1024 + 40, W, 1024 + 72], fill=(34, 37, 39, 255))
    # hilera 3: palikpik (0-767), makina (768-1407), madilim (1408-)
    d.rectangle([0, 1536, 767, 2047], fill=(94, 101, 104, 255)); d.polygon([(0, 1536 + 60), (767, 1536 + 60), (767, 1536 + 128), (0, 1536 + 128)], fill=red); d.polygon([(0, 1536 + 134), (767, 1536 + 134), (767, 1536 + 150), (0, 1536 + 150)], fill=gold); im.alpha_composite(sagisag(230, gold, white, red), (384 - 115, 1536 + 172)); im.alpha_composite(sulat("KMP", 70, white, 0, 4), (384 - 62, 1536 + 412))
    d.rectangle([768, 1536, 1407, 2047], fill=(84, 90, 93, 255)); d.rectangle([768, 1536, 1407, 1536 + 26], fill=red); d.rectangle([768, 1536 + 30, 1407, 1536 + 36], fill=gold); d.rectangle([1408, 1536, W, 2047], fill=(20, 21, 22, 255)); d.rectangle([1408, 1536, W, 1536 + 100], fill=(210, 170, 40, 255))
    c = np.asarray(im.convert("RGB")).astype(np.float32)
    # dugtungan ng plato at mga rivet
    for y in range(0, W, 64): H[y:y + 2] -= 1
    for x in range(0, W, 128): H[:, x:x + 2] -= 1
    for y in range(0, 1536, 64): H[(y + 7) % W, ::9] += .7; H[(y + 57) % W, ::9] += .7
    for x in range(0, W, 128): H[:1536:9, (x + 7) % W] += .7
    seam = np.clip(-H, 0, 1); c *= (1 - .20 * cv2.GaussianBlur(seam, (0, 0), .8) * 1.6)[..., None]; g = fbm(W, W, 260, 8); st = cv2.blur(np.random.default_rng(2).random((W, W)).astype(np.float32), (1, 181)); st = (st - st.mean()) / st.std(); c *= (.86 + .28 * g)[..., None] * (1 + .035 * st)[..., None]
    soot = np.exp(-((xx % 1024 - 512) / 300.) ** 2) * ((yy > 1536) & (xx >= 768) & (xx < 1408)) * np.clip((yy - 1800) / 200, 0, 1); c *= (1 - .55 * soot)[..., None]
    lum = .30 + .20 * g; orm = np.dstack([1 - .35 * cv2.GaussianBlur(seam, (0, 0), 1.2), np.clip(.46 + .22 * g + .04 * st, .3, .85), np.full((W, W), .12, np.float32)]); save("c130", c, normal(cv2.GaussianBlur(H, (0, 0), .7), .55), orm)

def parasyut(N=13):
    """Taas ng larawan: ibabaw (u = lapad, v = bunganga hanggang buntot); ibaba nito ang ilalim. 2048 x 1024."""
    W, Ht = 2048, 1024; T = 512; yy, xx = np.mgrid[0:Ht, 0:W].astype(np.float32); u = xx / W; top = yy < T; v = np.where(top, yy / T, (yy - T) / (Ht - T))
    red, brown, ash = np.array((128, 22, 20), np.float32), np.array((70, 34, 32), np.float32), np.array((52, 40, 40), np.float32); q = fbm(Ht, W, 300, 21, 4); k = np.clip((v * 1.25 - .12 + (q - .5) * 1.3), 0, 1)[..., None]; c = red * (1 - k) + brown * k; k2 = np.clip((np.abs(u - .5) * 2 - .62 + (q - .5)) * 2.4, 0, 1)[..., None]; c = c * (1 - k2 * .6) + ash * k2 * .6
    im = Image.fromarray(np.clip(c, 0, 255).astype(np.uint8)).convert("RGBA"); d = ImageDraw.Draw(im); white, gold, blood = (212, 204, 192, 235), (206, 150, 54, 235), (176, 28, 24, 235)
    # tatak sa gitna: guhit, sagisag, at pangalan; sa ilalim ay nakabaligtad para mabasa ng nakatingala mula sa likod
    layer = Image.new("RGBA", (W, 704), (0, 0, 0, 0)); e = ImageDraw.Draw(layer); e.polygon([(300, 250), (1748, 250), (1700, 470), (348, 470)], fill=(24, 18, 18, 215)); e.polygon([(300, 236), (1752, 236), (1749, 250), (300, 250)], fill=gold); e.polygon([(345, 470), (1703, 470), (1700, 484), (348, 484)], fill=blood)
    t = sulat("KAMPILAN", 178, white, .16, 16); s = sagisag(330, gold, white, blood); layer.alpha_composite(s, (330, 360 - 165)); layer.alpha_composite(t, (330 + 345, 360 - t.height // 2)); q = layer.resize((W, T), Image.LANCZOS); im.alpha_composite(q, (0, 0)); im.alpha_composite(q.transpose(Image.FLIP_TOP_BOTTOM), (0, T))
    c = np.asarray(im.convert("RGB")).astype(np.float32)
    # silid: umbok sa gitna, malalim ang tahi, at mga kulubot na palayo sa tahi
    cell = (u * N) % 1; puff = np.sin(cell * math.pi); r = np.random.default_rng(5); H = np.zeros((Ht, W), np.float32) + puff ** .5 * 7
    wr = fbm(Ht, W, 46, 31, 4); big = fbm(Ht, W, 130, 37, 3); H += (wr - .5) * 10 * (1.25 - puff) + (big - .5) * 9
    for i in range(N * 26):   # maliliit na tupi mula sa tahi
        x = (i // 26) * W / N + r.normal(0, 6); y = r.uniform(0, Ht); L = r.uniform(24, 80) * r.choice([-1, 1]); a = r.uniform(-.7, .7); cv2.line(H, (int(x), int(y)), (int(x + L), int(y + L * a)), float(H[int(y), int(min(max(x, 0), W - 1))] - 3), 2, cv2.LINE_AA)
    seam = np.exp(-(np.minimum(cell, 1 - cell) * W / N / 3.2) ** 2); cross = np.zeros_like(v)
    for t_ in (.012, .33, .66, .985): cross = np.maximum(cross, np.exp(-((v - t_) * T / 2.6) ** 2))
    H = cv2.GaussianBlur(H, (0, 0), 1.6) - seam * 5 - cross * 2.5; ao = np.clip(.52 + .48 * puff ** .45, 0, 1) * (.80 + .30 * wr); wear = fbm(Ht, W, 24, 41, 4); c = c * (.55 + .62 * ao)[..., None]; c += (np.clip((wear - .60) * 7, 0, 1) * (.25 + .75 * puff) * 26)[..., None]; c = c * (1 - .45 * seam)[..., None] * (1 - .25 * cross)[..., None]; c[T:] *= .80
    st = (np.abs(((xx * (np.minimum(cell, 1 - cell) * W / N < 9)) % 1)) < 2) & (np.abs(np.minimum(cell, 1 - cell) * W / N - 7) < 1.1) & ((yy % 9) < 5); c[st] = c[st] * .5 + 60
    save("parasyut", c, normal(H, .22), np.dstack([np.clip(ao, 0, 1), np.clip(.60 + .22 * wear, 0, 1), np.zeros_like(u)]))

def elisi():
    """Malabong bilog ng umiikot na elisi."""
    S = 512; y, x = np.mgrid[0:S, 0:S].astype(np.float32); r = np.hypot(x - 255.5, y - 255.5) / 255.5; a = np.arctan2(y - 255.5, x - 255.5); f = .10 + .20 * np.abs(np.sin(a * 3 + r * .6)) ** 5; al = f * np.clip((1 - r) * 30, 0, 1) * np.clip((r - .10) * 9, 0, 1); tip = np.exp(-((r - .955) / .018) ** 2); c = np.dstack([np.full_like(r, 40), np.full_like(r, 42), np.full_like(r, 44)]) * (1 - tip[..., None]) + np.array((214, 170, 46)) * tip[..., None]; al = np.maximum(al, tip * .42); cv2.imwrite(TX + "elisi_d.png", np.dstack([c[..., ::-1], al * 255]).clip(0, 255).astype(np.uint8))
c130(); parasyut(); elisi()
if os.path.isdir("/tmp/w"): cv2.imwrite("/tmp/w/tela.jpg", np.vstack([cv2.resize(cv2.imread(TX + "c130_c.jpg"), (1400, 1400)), cv2.resize(cv2.imread(TX + "parasyut_c.jpg"), (1400, 700))]))
