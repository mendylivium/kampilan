"""Mga karatula at paskil ng abandonadong sari-sari store -> assets/textures/tinda_{c,n,orm}.jpg. Kathang-isip lahat ng pangalan.
Apat na mahabang karatula (hilera ng 384 px), tapos apat na paskil (512 x 512)."""
import cairocffi as C, cv2, numpy as np, math, os
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures"); N, SS = 2048, 2; S = N * SS
s = C.ImageSurface(C.FORMAT_RGB24, S, S); c = C.Context(s); c.scale(SS, SS)
def R(x, y, w, h, col): c.rectangle(x, y, w, h); c.set_source_rgb(*col); c.fill()
def T(t, x, y, h, f, col, w=None, out=None, ow=6):
    c.save(); c.select_font_face(f); c.set_font_size(100); xb, yb, tw, th, xa, _ = c.text_extents(t); H = c.text_extents("H")[3]; k = h / H; kx = min(k, w / tw) if w else k; c.translate(x, y); c.scale(kx, k); c.move_to(-xb - tw / 2, H / 2); c.text_path(t); p = c.copy_path(); c.new_path(); c.set_line_join(C.LINE_JOIN_ROUND)
    if out: c.append_path(p); c.set_source_rgb(*out); c.set_line_width(ow * 2 / k); c.stroke()
    c.append_path(p); c.set_source_rgb(*col); c.fill(); c.restore()
R(0, 0, N, N, (.8, .78, .72)); W, K = (.97, .96, .92), (.06, .06, .08)
for i, (t, sub, bg, side, col) in enumerate((("ALING BEBANG", "SARI-SARI STORE", (.80, .10, .10), (.97, .78, .12), W), ("KUYA DODONG", "TINDAHAN AT KAPIHAN", (.10, .30, .62), (.95, .95, .92), (1., .86, .2)), ("J & M STORE", "BIGAS  *  ITLOG  *  YELO", (.12, .46, .22), (.98, .86, .25), W), ("LOLA PACING", "SARI-SARI  *  MERYENDA", (.95, .62, .10), (.75, .10, .12), (.55, .05, .08)))):
    y = i * 384; R(0, y, N, 384, bg); R(0, y, 330, 384, side); R(N - 330, y, 330, 384, side)
    for q in (165, N - 165):   # bote sa magkabilang dulo
        c.save(); c.translate(q, y + 192); c.scale(1.25, 1.25); c.move_to(-14, -120); c.line_to(14, -120); c.line_to(16, -60); c.curve_to(42, -30, 44, -10, 42, 30); c.line_to(42, 110); c.line_to(-42, 110); c.line_to(-42, 30); c.curve_to(-44, -10, -42, -30, -16, -60); c.close_path(); c.set_source_rgb(*bg); c.fill_preserve(); c.set_source_rgb(*K); c.set_line_width(4); c.stroke(); c.rectangle(-42, 10, 84, 46); c.set_source_rgb(*W); c.fill(); c.restore()
    T(t, N / 2, y + 150, 150, "Bungee", col, 1300, K, 5); T(sub, N / 2, y + 306, 74, "Alfa Slab One", W if col != W else (1., .9, .3), 1180, K, 3)
P = lambda i: i * 512
R(P(0), 1536, 512, 512, W); T("SARADO", 256, 1700, 110, "Anton", (.78, .08, .08), 440); T("LUMIPAT NA KAMI", 256, 1850, 44, "Fira Sans", K, 420); T("SALAMAT PO", 256, 1940, 44, "Fira Sans", K, 420)
R(P(1), 1536, 512, 512, (.10, .35, .75)); T("LOAD", 768, 1690, 120, "Bungee", (1., .88, .15), 430, K); T("NA DITO", 768, 1840, 80, "Bungee", W, 430, K); T("LAHAT NG NETWORK", 768, 1960, 36, "Fira Sans", W, 420)
R(P(2), 1536, 512, 512, (.93, .95, .97)); T("YELO", 1280, 1680, 120, "Alfa Slab One", (.10, .45, .80), 430); T("5 PESOS", 1280, 1830, 78, "Alfa Slab One", (.80, .1, .1), 430); T("ICE CANDY  *  ICE WATER", 1280, 1950, 34, "Fira Sans", K, 440)
R(P(3), 1536, 512, 512, (.98, .90, .25)); T("BAWAL UTANG", 1792, 1680, 72, "Anton", K, 450); T("NGAYON", 1792, 1790, 84, "Anton", (.8, .08, .08), 450); T("BUKAS PWEDE", 1792, 1930, 66, "Anton", K, 450)
a = np.ndarray((S, S, 4), np.uint8, bytes(s.get_data()))[..., :3].astype(np.float32) / 255; a = cv2.resize(a, (N, N), interpolation=cv2.INTER_AREA)
r = np.random.default_rng(8)
def nz(k, o=5):
    q = np.zeros((N, N), np.float32); g = 1.
    for i in range(o): n = k * 2 ** i; q += g * cv2.resize(r.random((n, n), np.float32), (N, N), interpolation=cv2.INTER_CUBIC); g *= .55
    return cv2.normalize(q, None, 0, 1, cv2.NORM_MINMAX)
n1, n2, n3 = nz(4), nz(9), nz(40, 4)
grey = a.mean(-1, keepdims=True); a = a * .62 + grey * .20 + .14 * np.array([.78, .86, .90], np.float32)   # kupas ng araw
peel = np.clip((n2 * .6 + n3 * .5 - .66) * 7, 0, 1)[..., None]; a = a * (1 - peel) + np.array([.42, .52, .60], np.float32) * (.7 + .5 * n3[..., None]) * peel   # tuklap
rust = np.clip((n1 * .5 + n3 * .6 - .68) * 5, 0, 1)[..., None]; a = a * (1 - rust * .85) + np.array([.10, .20, .36], np.float32) * rust * .85
run = cv2.resize(r.random((6, 420), np.float32), (N, N), interpolation=cv2.INTER_CUBIC); a *= 1 - np.clip(run - .55, 0, 1)[..., None] * .8
cv2.imwrite(OUT + "/tinda_c.jpg", (a * 255).clip(0, 255).astype(np.uint8), [1, 90]); h = cv2.GaussianBlur(n3 * 2 - peel[..., 0] * 1.5, (0, 0), 1.5); gx, gy = cv2.Sobel(h, cv2.CV_32F, 1, 0) * .5, cv2.Sobel(h, cv2.CV_32F, 0, 1) * .5; L = np.sqrt(gx ** 2 + gy ** 2 + 1)
cv2.imwrite(OUT + "/tinda_n.jpg", cv2.resize(((np.dstack([1 / L, gy / L, -gx / L]) * .5 + .5) * 255).astype(np.uint8), (1024, 1024)), [1, 88]); o = np.dstack([np.zeros((N, N)), .62 + .3 * peel[..., 0], np.ones((N, N))]); cv2.imwrite(OUT + "/tinda_orm.jpg", cv2.resize((o * 255).clip(0, 255).astype(np.uint8), (512, 512)), [1, 88])
