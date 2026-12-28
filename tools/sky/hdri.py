"""Poly Haven HDRI (CC0) -> /tmp/sky4k.f32 (4096x2048, linear, langit at ulap lang, walang disk ng araw) na nakatapat sa araw ng laro.
Takbo: KMP_SRC=... python3 tools/sky/hdri.py; tapos cubes.py langit /tmp/sky4k.f32"""
import os, glob, numpy as np, cv2
SRC = os.environ.get("KMP_SRC", os.path.expanduser("~/kampilan-src")); f = sorted(glob.glob(SRC + "/polyhaven-hdris-pure-skies/kloofendal_38d*/*2k.hdr"))[0]
a = cv2.imread(f, cv2.IMREAD_UNCHANGED)[..., ::-1].astype(np.float32); h, w = a.shape[:2]; y = a.sum(-1); i = np.unravel_index(cv2.GaussianBlur(y, (0, 0), 3).argmax(), y.shape)
el = (.5 - (i[0] + .5) / h) * 180; az = ((i[1] + .5) / w - .5) * 360; print("araw: el %.1f az %.1f" % (el, az), a.shape, "max", y.max(), "median langit", np.median(a[:h // 2], (0, 1)))
S = np.array([-.62, 0, .55]); want = np.degrees(np.arctan2(S[0], -S[2])); r = np.cos(np.radians(el)) / np.hypot(S[0], S[2]); print("SUN_DIR = (%.3f, %.3f, %.3f)" % (S[0] * r, np.sin(np.radians(el)), S[2] * r))
a = np.roll(a, int(round((want - az) / 360 * w)), 1); q = cv2.resize(np.concatenate([a[:, -8:], a, a[:, :8]], 1), ((w + 16) * 2, h * 2), interpolation=cv2.INTER_CUBIC)[:, 16:-16]
# ang araw ay DirectionalLight na; hanggang glow lang ang naiiwan dito
sky = np.median(q[:h]); q = np.clip(q, 0, sky * 26)
# pinong detalye sa ulap para hindi malabo ang 2K na pinagkunan
rng = np.random.default_rng(1); n = sum(cv2.resize(rng.standard_normal((2048 // k, 4096 // k), np.float32), (4096, 2048), interpolation=cv2.INTER_CUBIC) * g for k, g in ((2, .25), (4, .5), (8, .8))); l = q.mean(-1); s = np.clip(1 - (q[..., 2] - q[..., 0]) / np.maximum(q[..., 2], 1e-4) * 2.2, 0, 1); q *= (1 + .02 * n * s)[..., None]
# mas bughaw: langit ng tropiko
l = q @ np.array([.25, .62, .13], np.float32); g = np.clip((q[..., 2] - q[..., 0]) / np.maximum(q[..., 2], 1e-4), 0, 1)[..., None]; q = np.clip(l[..., None] + (q - l[..., None]) * (1.12 + .75 * np.minimum(g * 2.5, 1)), 0, None); q *= np.array([.96, 1.02, 1.06], np.float32)
q *= float(os.environ.get("SKYK", 1.45)); q.astype(np.float32).tofile("/tmp/sky4k.f32"); print("mean", q[:1024].mean((0, 1))); cv2.imwrite("/tmp/sky.jpg", (np.clip(cv2.resize(q, (1600, 800), interpolation=cv2.INTER_AREA)[..., ::-1] * 1.2, 0, 1) ** (1 / 2.2) * 255).astype(np.uint8))
