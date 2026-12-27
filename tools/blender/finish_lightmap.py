"""Denoise at i-save ang bake bilang 8-bit sqrt PNG (0..4)."""
import numpy as np, cv2, os
R = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "maps") + "/"; d = np.load("/tmp/lm.npz"); f, s = d["full"].astype(np.float32), d["direct"].astype(np.float32)
def den(x):
    try:
        import oidn
        x = np.ascontiguousarray(x); o = np.zeros_like(x); dev = oidn.NewDevice(); oidn.CommitDevice(dev); fl = oidn.NewFilter(dev, "RTLightmap")
        oidn.SetSharedFilterImage(fl, "color", x, oidn.FORMAT_FLOAT3, x.shape[1], x.shape[0]); oidn.SetSharedFilterImage(fl, "output", o, oidn.FORMAT_FLOAT3, x.shape[1], x.shape[0])
        oidn.CommitFilter(fl); oidn.ExecuteFilter(fl); print("oidn", oidn.GetDeviceError(dev)); assert o.mean() > .3 * x.mean(); return o
    except Exception as e:
        print("walang oidn:", e); return cv2.bilateralFilter(x, 7, .08, 2)
ind = den(np.clip(f - s, 0, None)); full = ind + s
def save(n, x): cv2.imwrite(R + n, (np.sqrt(np.clip(x, 0, 4) / 4)[..., ::-1] * 255 + .5).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, 95, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, 0x111111])
save("bodega_full.jpg", full); save("bodega_indirect.jpg", ind); print(ind.mean(), full.mean())
