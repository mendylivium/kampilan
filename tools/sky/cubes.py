"""Equirect HDR -> cubemaps para sa laro (KTX2, rgb9e5, zstd): langit, at specular/diffuse ng bawat reflection probe.
Takbo:  python3 cubes.py langit /tmp/sky4k.f32 | python3 cubes.py probe NAME /tmp/probe_NAME.exr"""
import os, sys, struct, numpy as np, cv2, zstandard
OUT = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "env"); os.makedirs(OUT, exist_ok=True)
def e5(a):
    a = np.clip(a, 0, 65000).astype(np.float32); m = np.maximum(a.max(-1), 1e-9); e = np.clip(np.floor(np.log2(m)).astype(int) + 1, -15, 16); q = np.minimum(a * np.exp2(9. - e)[..., None] + .5, 511).astype(np.uint32); return q[..., 0] | q[..., 1] << 9 | q[..., 2] << 18 | (e + 15).astype(np.uint32) << 27
def ktx2(path, mips):
    """mips = [array (6, n, n, 3)], pinakamalaki muna"""
    n = mips[0].shape[1]; raw = [e5(m).astype("<u4").tobytes() for m in mips]; z = [zstandard.ZstdCompressor(level=19).compress(r) for r in raw]
    smp = b"".join(struct.pack("<HBBBBBBII", o, l, c, 0, 0, 0, 0, 0, 8448 if l == 8 else 31) for o, l, c in ((0, 8, 0), (27, 4, 0x20), (9, 8, 1), (27, 4, 0x21), (18, 8, 2), (27, 4, 0x22)))
    bl = 24 + len(smp); dfd = struct.pack("<I", bl + 4) + struct.pack("<IHHBBBBBBBB8B", 0, 2, bl, 1, 1, 1, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0) + smp
    hd = 12 + 36 + 32 + 24 * len(mips); off = hd + len(dfd); lv = [None] * len(mips)
    for i in reversed(range(len(mips))): lv[i] = (off, len(z[i]), len(raw[i])); off += len(z[i])
    with open(path, "wb") as f:
        f.write(b"\xabKTX 20\xbb\r\n\x1a\n" + struct.pack("<9I", 123, 4, n, n, 0, 0, 6, len(mips), 2) + struct.pack("<4I2Q", hd, len(dfd), 0, 0, 0, 0)); [f.write(struct.pack("<3Q", *l)) for l in lv]; f.write(dfd); [f.write(z[i]) for i in reversed(range(len(mips)))]
    print(path, os.path.getsize(path) // 1024, "KB")
def dirs(n):
    t, s = np.meshgrid((np.arange(n) + .5) / n * 2 - 1, (np.arange(n) + .5) / n * 2 - 1, indexing="ij"); o = np.ones_like(s)
    d = np.stack([np.stack(f, -1) for f in ((o, -t, -s), (-o, -t, s), (s, o, t), (s, -o, -t), (s, -t, o), (-s, -t, -o))]); d = d / np.linalg.norm(d, axis=-1, keepdims=True); return (d * [1, 1, -1]).astype(np.float32)  # binabaligtad ng Bevy ang z
def sample(eq, d):
    h, w = eq.shape[:2]; u = (np.arctan2(d[..., 0], -d[..., 2]) / (2 * np.pi) + .5) * w - .5; v = (.5 - np.arcsin(np.clip(d[..., 1], -1, 1)) / np.pi) * h - .5
    sh = u.shape; e = np.concatenate([eq[:, -2:], eq, eq[:, :2]], 1); m = lambda a: a.reshape(-1, sh[-1]).astype(np.float32); u, v = m(u + 2), m(np.clip(v, 0, h - 1)); R = 16000
    return np.concatenate([cv2.remap(e, u[i:i + R], v[i:i + R], cv2.INTER_LINEAR) for i in range(0, len(u), R)]).reshape(*sh, 3)
def pyramid(eq): p = [eq]; [p.append(cv2.resize(p[-1], (p[-1].shape[1] // 2, p[-1].shape[0] // 2), interpolation=cv2.INTER_AREA)) for _ in range(7)]; return p
def prefilter(name, eq, base=256):
    P = pyramid(eq); mips = []; L = 7
    for k in range(L):
        n = base >> k; D = dirs(n); r = k / (L - 1)
        if k == 0: mips.append(sample(P[1] if eq.shape[1] > 1024 else P[0], D)); continue
        a = r * r; N = 192; i = np.arange(N); x = (i + .5) / N; y = np.array([int(bin(j)[2:].zfill(32)[::-1], 2) / 2 ** 32 for j in i]); c = np.sqrt((1 - x) / (1 + (a * a - 1) * x)); s = np.sqrt(1 - c * c); ph = 2 * np.pi * y
        up = np.where(np.abs(D[..., 2:3]) < .9, [0, 0, 1.], [1., 0, 0]); T = np.cross(up, D); T /= np.linalg.norm(T, axis=-1, keepdims=True); B = np.cross(D, T); acc = np.zeros_like(D); wt = np.zeros(D.shape[:-1])
        for j in range(N):
            H = T * (s[j] * np.cos(ph[j])) + B * (s[j] * np.sin(ph[j])) + D * c[j]; nl = 2 * c[j] * c[j] - 1
            if nl <= 0: continue
            l = 2 * c[j] * H - D; pdf = a * a / (np.pi * ((c[j] ** 2) * (a * a - 1) + 1) ** 2) / 4; lod = .5 * np.log2(max(1, (1 / (N * pdf)) / (4 * np.pi / (eq.shape[0] * eq.shape[1])))) + .5; acc += sample(P[int(np.clip(round(lod), 0, 7))], l) * nl; wt += nl
        mips.append(acc / wt[..., None])
    ktx2(f"{OUT}/{name}_spec.ktx2", mips); q = P[int(np.log2(eq.shape[1] / 64))]; h, w = q.shape[:2]; el = (.5 - (np.arange(h) + .5) / h) * np.pi; az = ((np.arange(w) + .5) / w * 2 - 1) * np.pi; A, E = np.meshgrid(az, el); S = np.stack([np.sin(A) * np.cos(E), np.sin(E), -np.cos(A) * np.cos(E)], -1).reshape(-1, 3)
    W = np.cos(E).ravel() * (np.pi / h) * (2 * np.pi / w); D = dirs(16); k = np.clip(D.reshape(-1, 3) @ S.T, 0, None) * W; ktx2(f"{OUT}/{name}_diff.ktx2", [(k @ q.reshape(-1, 3) / k.sum(1, keepdims=True)).reshape(6, 16, 16, 3)])
if __name__ == "__main__":
    if sys.argv[1] == "langit":
        a = np.fromfile(sys.argv[2], np.float32).reshape(2048, 4096, 3); lo = a.copy(); lo[1024 + 8:] = np.array([.30, .27, .22]); D = dirs(1024); ktx2(f"{OUT}/langit.ktx2", [sample(a, D)]); prefilter("langit", np.minimum(cv2.resize(lo, (1024, 512), interpolation=cv2.INTER_AREA), 20))
    else:
        import bpy; im = bpy.data.images.load(os.path.abspath(sys.argv[3])); im.colorspace_settings.name = "Linear Rec.709"; w, h = im.size; a = np.empty(w * h * 4, np.float32); im.pixels.foreach_get(a); a = a.reshape(h, w, 4)[::-1, :, :3].copy(); np.save(f"/tmp/pr_{sys.argv[2]}.npy", a); prefilter(sys.argv[2], np.minimum(a, 12))
