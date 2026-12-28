"""Lahat ng tunog ay na-synthesize. Takbo: python3 tools/audio/sounds.py"""
import os, zlib, numpy as np
from scipy.signal import butter, sosfilt, fftconvolve
from scipy.io import wavfile
SR = 44100; OUT = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "sounds"); os.makedirs(OUT, exist_ok=True); rng = np.random.default_rng(7)
t = lambda d: np.arange(int(d * SR)) / SR
nz = lambda d: rng.standard_normal(int(d * SR))
def bp(x, lo, hi, o=2): return sosfilt(butter(o, [lo, hi], "band", fs=SR, output="sos"), x)
def lp(x, f, o=2): return sosfilt(butter(o, f, "low", fs=SR, output="sos"), x)
def hp(x, f, o=2): return sosfilt(butter(o, f, "high", fs=SR, output="sos"), x)
ex = lambda d, k: np.exp(-t(d) * k)
def mix(L, *parts):
    y = np.zeros(int(L * SR))
    for at, x in parts: i = int(at * SR); n = min(len(x), len(y) - i); y[i:i + n] += x[:n]
    return y
def room(x, L=.5, k=9, wet=.25, lo=300, hi=3500):
    ir = bp(nz(L), lo, hi) * ex(L, k); ir /= np.sqrt((ir ** 2).sum()); return np.concatenate([x, np.zeros(int(L * SR))]) + wet * fftconvolve(np.concatenate([x, np.zeros(1)]), ir)[:len(x) + int(L * SR)]
def save(n, x, peak=.9, drive=0):
    if drive: x = np.tanh(x / np.abs(x).max() * drive)
    x = x / np.abs(x).max() * peak; f = min(400, len(x) // 4); x[-f:] *= np.linspace(1, 0, f); wavfile.write(f"{OUT}/{n}.wav", SR, (x * 32767).astype(np.int16))
def shot(crack, body, f0, tail, bright, wet, mech=.12):
    d = .3; T = t(d); th = np.sin(2 * np.pi * (f0 * .5 * T + f0 * .06 * (1 - np.exp(-T * 28)))) * ex(d, 17)
    x = mix(d, (0, hp(nz(.02), 2500) * ex(.02, 260) * crack), (0, bp(nz(d), 180, bright) * ex(d, body)), (0, th * 1.7), (.045, bp(nz(.03), 2500, 7000) * ex(.03, 150) * mech), (.07, bp(nz(.02), 1800, 5000) * ex(.02, 200) * mech * .8))
    return room(x, tail, 5.5 / tail, wet)
for n, a in dict(ar4=(1.4, 26, 120, .55, 6500, .5), rk7=(1.2, 20, 92, .6, 4800, .6), sm9=(.9, 38, 150, .35, 5200, .32), lr7=(1.8, 12, 70, 1.3, 6000, .95), p12=(1.1, 32, 135, .4, 5600, .4)).items(): save(n, shot(*a), .95, 2.6)
def click(f, d=.035, k=140, g=1): return (np.sin(2 * np.pi * f * t(d)) * .5 + bp(nz(d), f * .7, min(f * 2.4, 18000))) * ex(d, k) * g
def slide(d, lo, hi): return bp(nz(d), lo, hi) * np.sin(np.pi * t(d) / d) ** 2
save("mag_out", mix(.3, (0, click(2100)), (.04, slide(.16, 900, 3500) * .5), (.2, click(900, .05, 90, .6))), .55)
save("mag_in", mix(.3, (0, slide(.1, 900, 3000) * .5), (.1, click(700, .07, 60, 1.4)), (.105, click(2400, .03, 160))), .65)
save("bolt", mix(.35, (0, click(2600)), (.03, slide(.09, 1500, 6000) * .7), (.15, click(1500, .05, 90, 1.5)), (.155, click(3800, .03, 170))), .6)
save("draw", mix(.3, (0, slide(.16, 400, 2600) * .7), (.13, click(1900, .04, 120, .7))), .45); save("dry", click(2700, .05, 120), .4)
save("swing", bp(nz(.26), 500, 2600) * np.sin(np.pi * t(.26) / .26) ** 3, .5); save("throw", mix(.3, (0, click(3200, .03, 180, .7)), (.06, slide(.2, 400, 1800))), .45)
for k in range(4):
    f = rng.uniform(.9, 1.1); save(f"step_c{k}", mix(.16, (0, lp(nz(.1), 420 * f) * ex(.1, 48) * 3), (.005, bp(nz(.09), 1200 * f, 4200) * ex(.09, 60) * .6), (.045, bp(nz(.08), 1500, 5200) * ex(.08, 60) * .3)), .5)
    T = t(.3); r = sum(np.sin(2 * np.pi * q * f * T + k) * ex(.3, 18 + i * 9) / (i + 1) for i, q in enumerate((310, 540, 873, 1390))); save(f"step_m{k}", mix(.3, (0, r * .5), (0, lp(nz(.1), 500) * ex(.1, 50) * 2), (0, bp(nz(.05), 2000, 6000) * ex(.05, 100) * .5)), .5)
save("land", mix(.25, (0, lp(nz(.2), 260) * ex(.2, 26) * 4), (.01, bp(nz(.15), 800, 3000) * ex(.15, 35) * .5)), .6)
save("hit", mix(.07, (0, np.sin(2 * np.pi * 1900 * t(.05)) * ex(.05, 90)), (0, bp(nz(.02), 3000, 9000) * ex(.02, 250) * .5)), .45)
save("headshot", mix(.3, (0, np.sin(2 * np.pi * 2650 * t(.3)) * ex(.3, 22)), (0, np.sin(2 * np.pi * 3975 * t(.3)) * ex(.3, 32) * .5), (0, click(3000))), .5)
save("kill", mix(.35, (0, np.sin(2 * np.pi * 880 * t(.12)) * ex(.12, 30)), (.08, np.sin(2 * np.pi * 1320 * t(.25)) * ex(.25, 18))), .4)
save("hurt", mix(.22, (0, lp(nz(.2), 600) * ex(.2, 28) * 3), (0, np.sin(2 * np.pi * (110 * t(.2) - 120 * t(.2) ** 2)) * ex(.2, 18) * 1.2)), .7)
for k in range(3): save(f"impact{k}", mix(.2, (0, bp(nz(.15), 900 + 500 * k, 6000) * ex(.15, 48)), (.03, bp(nz(.12), 2500, 9000) * ex(.12, 40) * .3)), .45)
save("impact_m", mix(.35, (0, sum(np.sin(2 * np.pi * q * t(.35)) * ex(.35, 20 + i * 6) for i, q in enumerate((1240, 1987, 3120, 4450)))), (0, bp(nz(.05), 2000, 8000) * ex(.05, 80))), .4)
save("bounce", mix(.15, (0, click(1300, .08, 60)), (0, lp(nz(.05), 700) * ex(.05, 60))), .5)
d = 1.3; T = t(d); save("boom", room(mix(d, (0, hp(nz(.03), 1500) * ex(.03, 160) * 1.3), (0, lp(nz(d), 900) * ex(d, 5) * 3.2), (0, np.sin(2 * np.pi * (42 * T + 3.2 * (1 - np.exp(-T * 14)))) * ex(d, 4) * 2), (.12, bp(nz(1.1), 700, 5000) * ex(1.1, 6) * .25)), 1.4, 3.5, .5, 120, 2000), .98, 2.6)
save("ui", mix(.05, (0, np.sin(2 * np.pi * 1250 * t(.04)) * ex(.04, 90))), .25)
def tone(f, d, k=6): T = t(d); return sum(np.sin(2 * np.pi * f * m * T) / m ** 1.4 for m in (1, 2, 3, 4)) * ex(d, k) * np.minimum(1, T * 90)
save("start", mix(1.1, (0, tone(392, .4)), (.16, tone(523, .8, 4))), .4); save("win", mix(2, *[(i * .15, tone(f, 1.2, 3)) for i, f in enumerate((392, 494, 587, 784))]), .45); save("lose", mix(2, *[(i * .22, tone(f, 1.2, 3)) for i, f in enumerate((440, 392, 330, 262))]), .4)
L = 12; T = t(L); w = np.fft.irfft(np.fft.rfft(nz(L)) * np.r_[0, np.fft.rfftfreq(L * SR, 1 / SR)[1:] ** -.9] * (np.fft.rfftfreq(L * SR, 1 / SR) < 900)); w *= .75 + .25 * np.sin(2 * np.pi * T / L * 2)
x = w / np.abs(w).max() + .05 * sum(np.sin(2 * np.pi * f * T) for f in (60, 120)); x = x / np.abs(x).max() * .35; wavfile.write(f"{OUT}/ambient.wav", SR, (x * 32767).astype(np.int16))
# ---- Battle Royale: dagdag na baril, kapaligiran at mga gamit ----
for n, a in dict(au5=(1.3, 28, 128, .5, 6200, .45), mg5=(1.3, 21, 98, .65, 5200, .6), dm14=(1.6, 18, 88, .9, 6200, .75), k30=(1.7, 14, 78, 1.15, 5600, .85), vk12=(1.0, 13, 74, .8, 3800, .7), s38=(1.0, 26, 112, .5, 4800, .45)).items(): save(n, shot(*a), .95, 2.6)
for k in range(4):
    f = rng.uniform(.9, 1.1); save(f"step_d{k}", mix(.2, (0, lp(nz(.12), 300 * f) * ex(.12, 40) * 2.6), (.0, bp(nz(.17), 1700 * f, 6500) * np.sin(np.pi * np.minimum(1, t(.17) / .17)) ** 1.5 * .55), (.05, bp(nz(.1), 2600, 8000) * ex(.1, 40) * .3)), .42)
    T = t(.22); save(f"step_w{k}", mix(.22, (0, np.sin(2 * np.pi * 128 * f * T) * ex(.22, 26) * 1.4), (0, np.sin(2 * np.pi * 236 * f * T) * ex(.22, 34) * .6), (0, lp(nz(.08), 700) * ex(.08, 55) * 1.6), (.01, bp(nz(.05), 1200, 3800) * ex(.05, 90) * .4)), .5)
def loop(n, x, peak):   # walang putol na pag-uulit: ihalo ang dulo sa simula
    k = SR // 2; w = np.linspace(0, 1, k); x[:k] = x[:k] * w + x[-k:] * (1 - w); x = x[:-k]; x = x / np.abs(x).max() * peak; wavfile.write(f"{OUT}/{n}.wav", SR, (x * 32767).astype(np.int16))
L = 6; T = t(L); loop("wind", bp(nz(L), 180, 2600) * (.8 + .2 * np.sin(2 * np.pi * T * 1.3)) + lp(nz(L), 260) * 2.2, .8)
p = 17.5; h = sum(np.sin(2 * np.pi * p * m * T + m * m) / m ** .75 for m in range(3, 26)); loop("hum", h * (.85 + .15 * np.sin(2 * np.pi * p * T)) + sum(np.sin(2 * np.pi * (p + .23) * m * T + m) / m ** .75 for m in range(3, 26)) + lp(nz(L), 700) * 2.4, .8)
save("chute", mix(1.1, (0, bp(nz(.5), 200, 3200) * np.sin(np.pi * np.minimum(1, t(.5) / .5)) ** 2 * 1.1), (.30, lp(nz(.4), 420) * ex(.4, 12) * 4.5), (.32, bp(nz(.7), 700, 4200) * ex(.7, 7) * .8)), .8)
save("heal", mix(1.9, *[(i * .30, slide(.24, 1400, 6200) * .7) for i in range(6)], (.05, click(1800, .03, 160, .4))), .4)
save("pick", mix(.24, (0, slide(.09, 700, 3200) * .8), (.08, click(1150, .06, 80, 1.)), (.10, click(2300, .03, 170, .5))), .5)
save("splash", mix(.6, (0, bp(nz(.5), 350, 5200) * ex(.5, 9) * np.minimum(1, t(.5) * 60)), (.05, bp(nz(.5), 1500, 7000) * ex(.5, 12) * .5)), .6)
save("hiss", mix(2.6, (0, click(2100, .05, 80)), (.05, bp(nz(2.5), 1800, 9000) * np.minimum(1, t(2.5) * 8) * ex(2.5, 1.3))), .5)
save("zone", mix(.5, (0, np.sin(2 * np.pi * (240 * t(.45) - 130 * t(.45) ** 2)) * ex(.45, 9)), (0, bp(nz(.4), 2500, 9000) * ex(.4, 14) * .35)), .5)
save("alarm", mix(2.4, *[(i * .6, tone(f, .55, 3.2)) for i, f in enumerate((587, 466, 587, 466))]), .4)
