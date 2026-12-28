"""Mga litratong materials (Poly Haven, ambientCG; CC0) -> assets/textures/<pangalan>_{c,n,orm}.jpg
Takbo: KMP_SRC=... python3 tools/photo/textures.py [pangalan..]"""
import cv2, numpy as np, os, sys, glob
SRC = os.environ.get("KMP_SRC", os.path.expanduser("~/kampilan-src")) + "/"; OUT = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "textures") + "/"; N = 2048
def rd(p, g=False): i = cv2.imread(p, cv2.IMREAD_GRAYSCALE if g else cv2.IMREAD_COLOR); assert i is not None, p; return i.astype(np.float32) / 255
def ph(name):
    d = glob.glob(SRC + f"polyhaven-textures-*/{name}/*k")[0]; k = os.path.basename(d); f = lambda s: f"{d}/{name}_{s}_{k}.jpg"; return rd(f("diff")), rd(f("nor_gl")), rd(f("arm"))
def ac(name):
    d = glob.glob(SRC + f"ambientcg-*/{name}/*K-JPG")[0]; k = os.path.basename(d); f = lambda s: f"{d}/{name}_{k}_{s}.jpg"; c, n, r = rd(f("Color")), rd(f("NormalGL")), rd(f("Roughness"), 1); o = np.ones_like(r); a = np.stack([rd(f("Metalness"), 1) if os.path.exists(f("Metalness")) else o * 0, r, rd(f("AmbientOcclusion"), 1) if os.path.exists(f("AmbientOcclusion")) else o], -1); return c, n, a
def size(i, n): return i if i.shape[0] == n else cv2.resize(i, (n, n), interpolation=cv2.INTER_AREA if i.shape[0] > n else cv2.INTER_CUBIC)
def save(name, c, n, a, res=N, shared=None):
    # Ang Bevy/glTF ay +Y (OpenGL) na normal map, kapareho ng nor_gl
    q = lambda f, i, g: cv2.imwrite(OUT + f, (np.clip(size(i, res), 0, 1) * 255 + .5).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, g, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, 0x111111 if f[-5] == "n" else 0x221111])
    q(f"{name}_c.jpg", c, 90); q(f"{shared or name}_n.jpg", n, 90); q(f"{shared or name}_orm.jpg", a, 86); print(name, [round(float(x), 3) for x in c.mean((0, 1))[::-1]])
def lin(c): return np.clip(c, 0, 1) ** 2.2
def srgb(c): return np.clip(c, 0, None) ** (1 / 2.2)
def expose(c, target):  # ilapit sa makatotohanang albedo (linear luminance)
    l = lin(c); y = (l @ np.array([.07, .72, .21], np.float32)).mean(); return srgb(l * target / y)
def sat(c, k): g = (c @ np.array([.07, .72, .21], np.float32))[..., None]; return g + (c - g) * k
def paint(rgb, src, rust=.5, seed=0, rough=.0):
    """Pintura na may totoong gasgas at kalawang: ang detalye ay galing sa scan, ang kulay ay sa atin."""
    c, n, a = ph(src); c, n, a = size(c, N), size(n, N), size(a, N); l = lin(c); base = np.median(l.reshape(-1, 3), 0); d = np.linalg.norm(srgb(l) - srgb(base), axis=-1); detail = (l @ np.array([.07, .72, .21], np.float32)) / (base @ np.array([.07, .72, .21])); new = lin(np.array(rgb[::-1], np.float32) / 255) * np.clip(detail, .25, 2.2)[..., None]
    m = np.clip((d - .16) / .14, 0, 1)[..., None]; out = new * (1 - m) + l * m
    rc, rn, ra = (size(x, N) for x in ac("Rust004")); mc = rd(glob.glob(SRC + "ambientcg-*/PaintedMetal006/2K-JPG/*_Color.jpg")[0]); mc = np.tile(size(mc, N // 2), (2, 2, 1)); mc = np.roll(mc, (seed * 311, seed * 173), (0, 1))
    k = np.clip((mc[..., 2] - mc[..., 1] + .02) / .12, 0, 1); wrap = lambda q: np.pad(q, 2, mode="wrap"); big = cv2.resize(wrap(np.random.default_rng(seed + 5).random((9, 9), np.float32)), (N * 13 // 9, N * 13 // 9), interpolation=cv2.INTER_CUBIC); o = big.shape[0] * 2 // 13; big = big[o:o + N, o:o + N]
    # paliitin ang tuklap ng pintura ayon sa lugar: malinaw ang gilid, hindi malabo
    k = np.clip((cv2.GaussianBlur(k, (0, 0), 5) - np.clip(1.25 - big * rust * 2, .3, 1.2)) * 9, 0, 1)[..., None]; edge = np.clip(cv2.GaussianBlur(k, (0, 0), 12)[..., None] * 1.6 - k, 0, 1) * .6
    chalk = (.82 + .36 * cv2.GaussianBlur(big, (0, 0), 30))[..., None]; g = out.mean(-1, keepdims=True); out = (out * .86 + g * .14) * chalk
    out = out * (1 - edge) + out * np.array([.30, .48, .75], np.float32) * edge; out = out * (1 - k) + lin(rc) * .9 * k; nn = n * (1 - k) + rn * k; aa = a.copy(); aa[..., 1] = np.clip(aa[..., 1] + rough, .28, 1); aa[..., 0] = 0; aa = aa * (1 - k) + np.dstack([ra[..., 2] * 0, ra[..., 1] * 0 + .85, ra[..., 2]]) * k; return srgb(out), nn, aa
T = {}
def tex(f): T[f.__name__] = f; return f
@tex
def asphalt():
    c, n, a = ph("asphalt_02"); c2 = size(ph("aerial_asphalt_01")[0], c.shape[0]); y = (c2 @ np.array([.07, .72, .21], np.float32)); y = y / cv2.GaussianBlur(y, (0, 0), 300); save("asphalt", expose(sat(c, .75) * np.clip(y, .6, 1.4)[..., None] ** 1.2, .105), n, a)
@tex
def floor():
    c, n, a = ph("concrete_floor_worn_001"); f = size(ph("concrete_floor_02")[0], c.shape[0]); y = f @ np.array([.07, .72, .21], np.float32); y = cv2.GaussianBlur(y, (0, 0), 2) / y.mean(); a = a.copy(); a[..., 1] = np.clip(a[..., 1] * (.72 + .3 * y), .25, 1); save("floor", expose(c * (np.array([.93, .98, 1.02], np.float32)) * (.55 + .45 * y[..., None]), .20), n, a)
@tex
def concrete():
    c, n, a = ph("concrete_wall_008"); d = size(ph("concrete_wall_007")[0], c.shape[0]); y = d @ np.array([.07, .72, .21], np.float32); save("concrete", expose(sat(c, .7) * (y / y.mean())[..., None] ** .8, .27), n, a)
@tex
def brick(): c, n, a = ph("brick_4"); save("brick", expose(sat(c, .85), .145), n, a)
@tex
def plaster(): c, n, a = ph("concrete_wall_003"); save("plaster", expose(sat(c, .7), .36), n, a)
@tex
def container():
    for i, (rgb, s) in enumerate((((122, 44, 38), "green_metal_rust"), ((44, 68, 90), "blue_metal_plate"), ((66, 82, 64), "green_metal_rust"), ((150, 106, 48), "green_metal_rust"))): save(f"container{i}", *paint(rgb, s if i != 1 else "green_metal_rust", (.40, .37, .38, .41)[i], 0), shared="container")
@tex
def steel(): save("steel", *paint((104, 108, 107), "green_metal_rust", .38, 3), 1024)
@tex
def rail(): save("rail", *paint((176, 134, 44), "green_metal_rust", .46, 4), 1024)
@tex
def sheet():
    c, n, a = ph("rusty_metal_sheet"); a = a.copy(); a[..., 0] = np.clip(a[..., 0], 0, .4); save("sheet", expose(sat(c, .75), .25), n, a)
@tex
def metal(): c, n, a = ph("metal_plate"); a = a.copy(); a[..., 0] *= .8; save("metal", expose(sat(c, .4), .12), n, a)
@tex
def dirt(): c, n, a = ph("gravelly_sand"); save("dirt", expose(sat(c, .8), .2), n, a, 1024)
@tex
def wood(): c, n, a = ph("rough_wood"); save("wood", expose(sat(c, .9) * np.array([.88, .98, 1.1], np.float32), .17), n, a)
@tex
def bark(): c, n, a = ph("palm_tree_bark"); save("bark", expose(c, .16), n, a, 1024)
@tex
def burlap(): c, n, a = ph("hessian_230"); save("burlap", expose(sat(c, .55), .20), n, a, 1024)
if __name__ == "__main__":
    for k in sys.argv[1:] or T: T[k]()
