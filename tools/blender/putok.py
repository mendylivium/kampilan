"""Atlas ng apoy sa dulo ng baril: 8 buga na nakaharap (hilera 0-1) at 8 dila na pahaba (hilera 2-3), 256 px bawat isa. Lahat ay iba-iba.
Takbo: python3 tools/blender/putok.py  ->  assets/textures/putok.png"""
import numpy as np, cv2, math, os
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."); S = 256; K = 2; N = S * K
def fbm(h, w, cy, cx, r, oct=5):
    o = np.zeros((h, w), np.float32); a = 1.; t = 0
    for i in range(oct): g = r.random((max(2, int(cy * 2 ** i)) + 3, max(2, int(cx * 2 ** i)) + 3)).astype(np.float32); o += a * cv2.resize(g, (w, h), interpolation=cv2.INTER_CUBIC); t += a; a *= .55
    return o / t
def kulay(I):
    """Init: pula-kahel sa gilid, dilaw, saka puti sa gitna"""
    s = [(0, (0, 0, 0)), (.10, (70, 14, 2)), (.28, (190, 62, 8)), (.50, (250, 140, 34)), (.74, (255, 218, 120)), (1., (255, 250, 232))]; x = [a for a, _ in s]; return np.dstack([np.interp(I, x, [c[k] for _, c in s]) for k in range(3)])
def buga(seed):
    r = np.random.default_rng(seed); y, x = np.mgrid[0:N, 0:N].astype(np.float32); x = (x / N - .5) * 1.5; y = (y / N - .5) * 1.5; q = fbm(N, N, 4, 4, r) - .5; p = fbm(N, N, 4, 4, r) - .5; x2, y2 = x + q * .42, y + p * .42; R = np.hypot(x2, y2); A = np.arctan2(y2, x2)
    n = int(r.integers(3, 8)); L = np.full_like(R, .20 + r.uniform(0, .10))
    for i in range(n): a = r.uniform(-math.pi, math.pi); w = r.uniform(.10, .30); l = r.uniform(.28, .74) * (1 if i < 3 else .7); d = np.abs((A - a + math.pi) % math.tau - math.pi); L = np.maximum(L, .16 + l * np.exp(-(d / w) ** 1.5))
    # hibla na palabas sa gitna
    pol = cv2.warpPolar(fbm(N, N, 26, 3, r), (N, N), (N / 2, N / 2), N * .75, cv2.WARP_INVERSE_MAP + cv2.INTER_LINEAR); t = R / L; I = np.clip(1.12 - t, 0, 1) ** 1.25 * (.62 + .85 * pol); hole = np.exp(-(np.hypot(x, y) / .10) ** 2) * r.uniform(0, .5); I = I * (1 - hole) + .75 * np.exp(-(R / .16) ** 2) * (1 - hole); I *= np.clip((.74 - np.hypot(x, y)) * 9, 0, 1); return I
def dila(seed):
    """Dulo ng baril sa kaliwa, gitna ng taas; pakanan ang apoy"""
    r = np.random.default_rng(seed); y, x = np.mgrid[0:N, 0:N].astype(np.float32); x /= N; y = (y / N - .5) * 2; q = fbm(N, N, 5, 4, r) - .5; p = fbm(N, N, 7, 5, r) - .5; yy = y + q * (.10 + .75 * x); xx = x + p * .16; I = np.zeros_like(x)
    for i in range(int(r.integers(1, 4))):
        a = r.uniform(-.38, .38) if i else r.uniform(-.10, .10); l = r.uniform(.45, .90) if i else r.uniform(.66, .96); w = r.uniform(.12, .24) if i else r.uniform(.22, .36); t = np.clip(xx / l, 0, 1); prof = w * (np.sqrt(np.clip(t * 5, 0, 1)) * .42 + .95 * np.maximum(np.sin(np.clip(t, 0, 1) * math.pi), 0) ** .9) * (1 - t ** 5); d = np.abs(yy - a * xx) / np.maximum(prof, 1e-3); I = np.maximum(I, np.clip(1.15 - d, 0, 1) ** 1.2 * np.clip((1 - xx / l) * 3.2, 0, 1) * (1.05 - .45 * t))
    st = fbm(N, N, 34, 3, r); gap = fbm(N, N, 6, 8, r); I = I * (.55 + .85 * st) * np.clip(1.25 - np.clip((gap - .52) * 7, 0, 1) * np.clip(xx * 2.4 - .5, 0, 1), 0, 1); I = np.maximum(I, .95 * np.exp(-((x - .03) / .07) ** 2 - (y / .15) ** 2)); I *= np.clip(x * 60, 0, 1) * np.clip((1 - x) * 12, 0, 1) * np.clip((1 - np.abs(y)) * 8, 0, 1); return I
im = np.zeros((1024, 1024, 4), np.float32)
for k in range(16):
    I = np.clip(buga(100 + k) if k < 8 else dila(300 + k), 0, 1); I = cv2.resize(cv2.GaussianBlur(I, (0, 0), 1.2), (S, S), interpolation=cv2.INTER_AREA); b = 4; I[:b] = I[-b:] = 0; I[:, -b:] = 0; a = np.clip(I * 1.5, 0, 1); j, i = divmod(k, 4); im[j * S:(j + 1) * S, i * S:(i + 1) * S] = np.dstack([kulay(I)[..., ::-1], a * 255])
cv2.imwrite(ROOT + "/assets/textures/putok.png", im.clip(0, 255).astype(np.uint8), [cv2.IMWRITE_PNG_COMPRESSION, 9])
if os.path.isdir("/tmp/w"): cv2.imwrite("/tmp/w/putok.jpg", (im[..., :3] * im[..., 3:] / 255).clip(0, 255).astype(np.uint8))
