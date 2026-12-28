"""Hatiin at linisin ang totoong tunog ng jeep na ni-record ni Mendy (tala/muffler.mp3, tala/preno.mp3).
Labas: bomba1, bomba2, arangkada, makina_jeep (loop) at preno. Takbo: python3 tools/audio/muffler.py"""
import os, subprocess, numpy as np
from scipy.io import wavfile
from scipy.signal import stft, istft, butter, sosfiltfilt
from scipy.ndimage import median_filter, gaussian_filter
SR = 44100; H = os.path.dirname(os.path.abspath(__file__)); OUT = f"{H}/../../assets/sounds"; rng = np.random.default_rng(4)
def basa(f): return np.frombuffer(subprocess.run(["ffmpeg", "-loglevel", "error", "-i", f, "-ac", "1", "-ar", str(SR), "-f", "f32le", "-"], capture_output=True, check=True).stdout, np.float32).astype(float)
def linis(x):
    """Spectral subtraction: ang ingay sa paligid ay ang pinakamahinang antas ng bawat dalas sa buong record."""
    N = 2048; f, t, S = stft(x, SR, nperseg=N, noverlap=N * 3 // 4); M = np.abs(S)
    act = M[:, M[(f > 60) & (f < 1500)].mean(0) > 1e-4]
    noise = np.percentile(act, 12, axis=1); noise = gaussian_filter(noise, 3)[:, None]
    # huni at tiktik sa itaas ng 2.5 kHz: ibaba sa karaniwang lakas ng mga katabing dalas
    lim = median_filter(M, (61, 1)) * 1.6; hi = f > 2500; M2 = np.where(hi[:, None], np.minimum(M, lim), M)
    G = np.maximum(1 - (1.9 * noise / np.maximum(M2, 1e-9)) ** 1.5, 0); G = gaussian_filter(G, (1.5, 1.0))
    # ang ingay ay lalong bawas sa mataas na dalas kung saan walang makina
    low = np.interp(f, [0, 700, 2500, 7000, 22050], [.5, .30, .10, .04, .02])[:, None]
    G = np.maximum(G, low) * M2 / np.maximum(M, 1e-9)
    _, y = istft(S * G, SR, nperseg=N, noverlap=N * 3 // 4); y = y[:len(x)]
    return sosfiltfilt(butter(2, 9000, "low", fs=SR, output="sos"), sosfiltfilt(butter(2, 38, "high", fs=SR, output="sos"), y))
def sulat(n, x, peak): wavfile.write(f"{OUT}/{n}.wav", SR, (np.clip(x / np.abs(x).max() * peak, -1, 1) * 32767).astype(np.int16))
def kuha(y, a, b, inn=.012, out=.25):
    z = y[int(a * SR):int(b * SR)].copy(); i, o = int(inn * SR), int(out * SR); z[:i] *= np.linspace(0, 1, i); z[-o:] *= np.cos(np.linspace(0, np.pi / 2, o)) ** 2; return z
raw = basa(f"{H}/tala/muffler.mp3"); y = linis(raw)
def siksik(x, k): x = x / np.abs(x).max(); return np.tanh(x * k) / np.tanh(k)   # mas buo sa speaker ng laptop
sulat("bomba1", siksik(kuha(y, 3.04, 4.26), 1.6), .95); sulat("bomba2", siksik(kuha(y, 4.27, 6.02, out=.5), 1.6), .95)
z = kuha(y, 7.92, 13.2, out=1.6); T = np.arange(len(z)) / SR; z *= np.interp(T, [0, 1.6, 3.6, 5.3], [1, 1.1, 1.8, 2.6])   # palayo ang jeep sa record; pantayin ang lakas
sulat("arangkada", siksik(z, 1.7), .92)
# ---- loop ng makina: pagdugtung-dugtungin ang magkakaparehong siklo mula sa bahaging pantay ang ikot
g = y[int(10.62 * SR):int(11.22 * SR)]; ac = np.correlate(g, g, "full")[len(g) - 1:]; lo, hi = int(SR / 45), int(SR / 16); P = lo + int(np.argmax(ac[lo:hi])); print("ikot", SR / P, "Hz")
W = int(.20 * SR); X = int(.06 * SR); L = round(2.2 * SR / P) * P; out = np.zeros(L + W + X); ref = None; at = 0
while at < L + X:
    best = None
    for _ in range(60):
        s = rng.integers(0, len(g) - W - X)
        q = g[s:s + W + X]
        c = 1 if at == 0 else np.dot(q[:X], out[at:at + X] / np.linspace(1, .02, X)) / (np.linalg.norm(q[:X]) * np.linalg.norm(out[at:at + X]) + 1e-9)
        if best is None or c > best[0]: best = (c, q)
    q = best[1].copy(); q[:X] *= np.linspace(0, 1, X) if at else 1; n = min(len(q), len(out) - at); q[-X:] *= np.linspace(1, 0, X); out[at:at + n] += q[:n]; at += W
k = X; o = out[:L + k].copy(); o[:k] = o[:k] * np.linspace(0, 1, k) + o[L:L + k] * np.linspace(1, 0, k); sulat("makina_jeep", siksik(o[:L], 1.3), .7)
p = basa(f"{H}/tala/preno.mp3"); sulat("preno", kuha(p, .84, 6.0, .008, .07), .8)
def r(a): return np.sqrt((a ** 2).mean())
for a, b in ((3.2, 3.5), (9.3, 9.6), (12.5, 13.1)): i, j = int(a * SR), int(b * SR); print(f"{a}-{b}s bago {20*np.log10(r(raw[i:j])):.1f} dB, linis {20*np.log10(r(y[i:j])):.1f} dB")
