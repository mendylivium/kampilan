"""Mga larawang guhit-kamay ng code: damo, talon ng zone, at tubig na alon (normal map)."""
import os, math, random; import numpy as np, cv2
T = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "assets", "textures")); R = random.Random(4)
# ---- damo: 4 na kumpol sa isang hilera, 2048 x 512 ----
S = 2; W, H = 2048 * S, 512 * S; c = np.zeros((H, W, 3), np.float32); a = np.zeros((H, W), np.float32)
for k in range(4):
    dry = (0, 0, .55, 1.)[k]; n = (150, 105, 120, 60)[k]; x0 = k * 512 * S
    B = []
    for i in range(n): B.append((R.random(), R.gauss(.5, .16), R.uniform(.45, .97) * (1 if k != 1 else .8), R.gauss(0, .20), R.uniform(2.6, 6.2) * S * (1.5 if k == 1 else 1)))
    for z, bx, h, lean, w in sorted(B):
        g = np.array((.055, .175, .085)) if dry < .3 else np.array((.13, .27, .29)); g = g * (1 - dry * .0) * R.uniform(.62, 1.25) * (.45 + .55 * z); g = g + np.array((0, R.uniform(-.015, .02), R.uniform(-.01, .035)))
        pts = [];
        for t in np.linspace(0, 1, 14): x = bx + lean * t ** 1.9 * h; y = h * (t - .16 * abs(lean) * 2 * t ** 3); pts.append((x0 + (x * .88 + .06) * 512 * S, H - 1 - y * (H - 4 * S), w * (1 - t ** 1.6) + .5 * S))
        pts[0] = (pts[0][0], H + 9 * S, pts[0][2])
        for i in range(13): (x, y, r), (u, v, q) = pts[i], pts[i + 1]; t = i / 13; col = np.clip(g * (.42 + .95 * t), 0, 1); d = np.array((u - x, v - y)); L = np.hypot(*d) + 1e-6; m = np.array((-d[1], d[0])) / L; P = np.array([(x + m[0] * r, y + m[1] * r), (u + m[0] * q, v + m[1] * q), (u, v), (x, y)]); Q = np.array([(x, y), (u, v), (u - m[0] * q, v - m[1] * q), (x - m[0] * r, y - m[1] * r)]); [(cv2.fillPoly(c, [np.int32(p * 16)], tuple(float(e) for e in col * f), cv2.LINE_8, 4), cv2.fillPoly(a, [np.int32(p * 16)], 1., cv2.LINE_8, 4)) for p, f in ((P, 1.12), (Q, .86))]
        if k == 3 and R.random() < .8: x, y, _ = pts[-1]; [(cv2.circle(c, (int(x), int(y + j * 5 * S)), 3 * S, (.30, .52, .60), -1), cv2.circle(a, (int(x), int(y + j * 5 * S)), 3 * S, 1., -1)) for j in range(9)]
c = cv2.resize(c, (2048, 512), interpolation=cv2.INTER_AREA); a = cv2.resize(a, (2048, 512), interpolation=cv2.INTER_AREA); 
b = c.copy(); w = a.copy()   # ikalat ang kulay sa labas ng dahon para walang itim na gilid
for _ in range(7): b2, w2 = cv2.blur(b, (9, 9)), cv2.blur(w, (9, 9)); m = w < .02; b[m] = b2[m]; w[m] = w2[m]
rgb = np.where(w[..., None] > 1e-4, b / np.maximum(w[..., None], 1e-4), (.06, .16, .08)); srgb = np.where(rgb <= .0031308, rgb * 12.92, 1.055 * np.clip(rgb, 1e-6, 1) ** (1 / 2.4) - .055)
cv2.imwrite(f"{T}/damo.png", np.uint8(np.clip(np.dstack([srgb, a]), 0, 1) * 255 + .5))
# ---- pader ng zone: mga guhit na umaakyat ----
n = 512; x, y = np.meshgrid(np.arange(n) / n, np.arange(n) / n); f = np.zeros((n, n), np.float32)
for i in range(26): p, q, w = R.random(), R.randint(1, 3), R.uniform(.002, .010); d = (x - p + .03 * np.sin((y * q + p) * math.tau)); d -= np.round(d); f += np.exp(-(d / w) ** 2) * R.uniform(.15, .8) * (.55 + .45 * np.sin((y * R.randint(1, 4) + R.random()) * math.tau))
g = np.exp(-((np.abs((x * 8) % 1 - .5) - .5) / .018) ** 2) * .5 + np.exp(-((np.abs((y * 8) % 1 - .5) - .5) / .018) ** 2) * .5; f = np.clip(f * .75 + g * .55 + .16, 0, 1); cv2.imwrite(f"{T}/zone.png", np.uint8(np.dstack([np.full_like(f, 255), np.clip(120 + f * 135, 0, 255), np.clip(20 + f * 190, 0, 255), f * 255])))
# ---- alon: normal map na umuulit ----
n = 512; h = np.zeros((n, n)); k = np.arange(n) / n * math.tau; X, Y = np.meshgrid(k, k)
for i in range(70): a_, b_ = R.randint(-14, 14), R.randint(-14, 14); m = math.hypot(a_, b_); h += 0 if m < 2 else np.sin(a_ * X + b_ * Y + R.random() * 9) * m ** -1.15
h = h / h.std(); h = np.sign(h) * np.abs(h) ** .9; dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * 3.2; dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * 3.2; N = np.dstack([-dx, -dy, np.ones_like(h)]); N /= np.linalg.norm(N, axis=2, keepdims=True); hh = (h - h.min()) / (h.max() - h.min()); cv2.imwrite(f"{T}/alon.png", np.uint8(np.dstack([hh * 255, N[..., 1] * 127.5 + 127.5, N[..., 0] * 127.5 + 127.5])))
