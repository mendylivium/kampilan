"""Karatula ng proyekto at mga babala -> assets/textures/trapal_{c,n,orm}.jpg; graba_{c,n,orm}.jpg. Kathang-isip ang ahensya at proyekto.
Itaas na 3/4: trapal (2.6 x 2.4 m). Ibabang 1/4: apat na babalang diyamante."""
import cairocffi as C, cv2, numpy as np, math, os, sys, glob
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures"); N, SS = 2048, 2; S = N * SS
s = C.ImageSurface(C.FORMAT_RGB24, S, S); c = C.Context(s); c.scale(SS, SS); c.set_source_rgb(.93, .93, .92); c.paint(); K = (.05, .05, .07); BU = (.16, .16, .48)
def T(txt, x, y, z, a="l", col=K, w=None, f="Liberation Sans"):
    if not txt: return x
    c.save(); c.select_font_face(f, C.FONT_SLANT_NORMAL, C.FONT_WEIGHT_BOLD); c.set_font_size(z); L = c.text_extents(txt)[4]; k = min(1, w / L) if w else 1; c.set_source_rgb(*col); c.translate(x - L * k * dict(l=0, c=.5, r=1)[a], y); c.scale(k, 1); c.move_to(0, 0); c.show_text(txt); c.restore(); return x + L * k
def ln(x0, y0, x1, y1, w=3., col=K): c.set_source_rgb(*col); c.set_line_width(w); c.move_to(x0, y0); c.line_to(x1, y1); c.stroke()
def field(lab, val, x, y, x1, z=42):
    e = T(lab, x, y, z) + 16; ln(e, y + 8, x1, y + 8); T(val, e + 14, y - 1, z * .93, w=x1 - e - 20)
c.set_source_rgb(.25, .25, .4); c.set_line_width(2); c.rectangle(46, 46, 1956, 1444); c.stroke()
# sariling sagisag: araw at kampilan sa ibabaw ng dagat
x, y, r = 420, 190, 116; c.arc(x, y, r, 0, 7); c.set_source_rgb(*BU); c.set_line_width(7); c.stroke(); c.arc(x, y, r * .80, 0, 7); c.set_source_rgb(.10, .42, .52); c.fill()
for i in range(12): a = i * math.tau / 12; c.move_to(x + math.cos(a) * r * .72, y + math.sin(a) * r * .72); c.line_to(x + math.cos(a + .14) * r * .36, y + math.sin(a + .14) * r * .36); c.line_to(x + math.cos(a - .14) * r * .36, y + math.sin(a - .14) * r * .36); c.close_path(); c.set_source_rgb(.98, .80, .18); c.fill()
c.arc(x, y, r * .38, 0, 7); c.fill(); c.save(); c.translate(x, y); c.rotate(-.8); c.move_to(-r * .6, -r * .05); c.line_to(r * .5, -r * .12); c.line_to(r * .62, r * .1); c.line_to(-r * .6, r * .05); c.set_source_rgb(.95, .95, .95); c.fill(); c.restore()
for i, q in enumerate(("Isla Kampilan", "TANGGAPAN NG MGA KALSADA AT TULAY", "Sangay ng San Pedro", "Bayan ng San Pedro, Isla Kampilan")): T(q, 1150, 118 + i * 48, 44 if i != 1 else 47, "c", BU)
field("Project:", "PAGSESEMENTO NG KALSADA, SAN PEDRO - PANTALAN", 90, 390, 1950); ln(300, 452, 1950, 452); T("(PHASE 1 NG 12)", 314, 444, 40)
field("Location:", "SAN PEDRO", 90, 512, 1010); field("Cost:", "P 88,888,888.88", 1080, 512, 1950); field("Fund Source/s:", "", 1080, 574, 1950); ln(300, 574, 1010, 574)
field("Implementing Agency/ies:", "T.K.T. - SAN PEDRO", 90, 636, 1500); field("Development Partner/s:", "", 90, 694, 1500); field("Contractor/ Supplier:", "BUKAS NA LANG CONSTRUCTION & TRADING", 90, 752, 1500); field("Brief Description of Project:", "", 90, 810, 1500); T("Project Details:", 86, 890, 56)
X = [90, 305, 535, 745, 985, 1165, 1400, 1640, 1950]; Y = [915, 990, 1130, 1200, 1262, 1324]; V = (.55, .55, .78)
for a, b, d, e in ((90, 1640, 915, 990), (1640, 1950, 915, 1130)): c.rectangle(a, d, b - a, e - d); c.set_source_rgb(*V); c.fill()
for y in Y: ln(90, y, 1950 if y != 990 else 1640, y, 4)
for i, x in enumerate(X): ln(x, 915 if i in (0, 3, 7, 8) else 990, x, 1324, 4)
T("Project Date", 418, 968, 46, "c"); T("Project Status", 1192, 968, 46, "c"); T("Remarks", 1795, 1040, 44, "c")
for i, q in enumerate((("Duration",), ("Started",), ("Target Date", "of Completion"), ("Percentage of", "Completion"), ("As of", "(Date)"), ("Cost Incurred", "to Date"), ("Date", "Completed"))): [T(w, (X[i] + X[i + 1]) / 2, 1070 + (j - (len(q) - 1) / 2) * 42, 36, "c", w=X[i + 1] - X[i] - 14) for j, w in enumerate(q)]
for i, q in enumerate(("65 C.D.", "2/18/2019", "4/24/2019", "12%", "12/2026", "P 88,888,000", "", "MALAPIT NA")): T(q, (X[i] + X[i + 1]) / 2, 1181, 40, "c", w=X[i + 1] - X[i] - 14)
T("Para sa reklamo tungkol sa proyektong ito, makipag-ugnayan sa tanggapan na may sakop dito:", 100, 1376, 36, w=1840); field("Tanggapan:", "", 150, 1420, 1500, 34); field("Contact No.:", "", 150, 1464, 1100, 34); T("o sumigaw nang malakas", 1130, 1464, 34)
# mga babala
c.rectangle(0, 1536, N, 512); c.set_source_rgb(.95, .52, .05); c.fill()
for i, q in enumerate((("MAG-INGAT", "MAY", "GUMAGAWA"), ("SARADO", "ANG", "KALSADA"), ("DAHAN", "DAHAN"), ("BABALA",))):
    x, y = 256 + i * 512, 1792; c.set_source_rgb(*K); c.set_line_width(12); c.move_to(x, y - 222); c.line_to(x + 222, y); c.line_to(x, y + 222); c.line_to(x - 222, y); c.close_path(); c.stroke(); [T(w, x, y + 24 + (j - (len(q) - 1) / 2) * 74, 60 if len(w) < 7 else 44, "c", f="Anton") for j, w in enumerate(q)]
a = np.ndarray((S, S, 4), np.uint8, bytes(s.get_data()))[..., :3].astype(np.float32) / 255; a = cv2.resize(a, (N, N), interpolation=cv2.INTER_AREA)
r = np.random.default_rng(3); nz = lambda k, q: cv2.GaussianBlur(cv2.resize(r.random((k, k), np.float32), (N, N), interpolation=cv2.INTER_CUBIC), (0, 0), q); g1, g2 = nz(9, 9), nz(26, 9); stain = np.clip(g1 * .6 + g2 * .5 - .45, 0, 1); a *= (1 - stain * .30)[..., None]; edge = np.linspace(0, 1, 1536)[:, None] ** 4 * .22; a[:1536] = a[:1536] * (1 - edge[..., None]) + np.array([.22, .32, .40]) * edge[..., None]
cv2.imwrite(OUT + "/trapal_c.jpg", (a * 255).clip(0, 255).astype(np.uint8), [1, 92]); h = nz(14, 4) * 26 + nz(40, 3) * 6; gx, gy = cv2.Sobel(h, cv2.CV_32F, 1, 0, ksize=5) / 40, cv2.Sobel(h, cv2.CV_32F, 0, 1, ksize=5) / 40; L = np.sqrt(gx ** 2 + gy ** 2 + 1); n = np.dstack([1 / L, gy / L, -gx / L]) * .5 + .5; n[1536:] = (1, .5, .5)
cv2.imwrite(OUT + "/trapal_n.jpg", cv2.resize((n * 255).astype(np.uint8), (1024, 1024)), [1, 90]); cv2.imwrite(OUT + "/trapal_orm.jpg", np.full((64, 64, 3), (0, 120, 255), np.uint8))
# graba (CC0, Poly Haven rocks_ground_02)
G = os.environ.get("KMP_SRC", "/home/claude/ext/z") + "/polyhaven-textures-ground-and-terrain-4/rocks_ground_02/1k/rocks_ground_02_"; q = lambda k: cv2.imread(G + k + "_1k.jpg")
g = q("col").astype(np.float32); g = g.mean(-1, keepdims=True) * .75 + g * .25; cv2.imwrite(OUT + "/graba_c.jpg", (g * 1.25).clip(0, 255).astype(np.uint8), [1, 92]); cv2.imwrite(OUT + "/graba_n.jpg", q("nor_gl"), [1, 92]); a = q("arm"); a[..., 0] = 0; cv2.imwrite(OUT + "/graba_orm.jpg", a, [1, 90])
