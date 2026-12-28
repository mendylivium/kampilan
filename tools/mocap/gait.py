"""Isang siklo ng lakad at takbo mula sa CMU Graphics Lab Motion Capture Database (mocap.cs.cmu.edu) -> crates/client/src/gait.rs
Takbo: python3 gait.py FOLDER_NG_CMU_BVH   (github.com/una-dinosauria/cmu-mocap)"""
import sys, os, numpy as np
def load(p):
    J, st, L = [], [], open(p).read().split("\n"); i = 0
    while True:
        t = L[i].split(); i += 1
        if not t: continue
        if t[0] in ("ROOT", "JOINT"): J.append(dict(n=t[1], p=st[-1] if st else -1, off=None, ch=[])); st.append(len(J) - 1)
        elif t[0] == "End": st.append(-9)
        elif t[0] == "OFFSET" and st[-1] != -9: J[st[-1]]["off"] = np.array([float(x) for x in t[1:4]])
        elif t[0] == "CHANNELS": J[st[-1]]["ch"] = t[2:]
        elif t[0] == "}": st.pop()
        elif t[0] == "MOTION": break
    n = int(L[i].split()[1]); dt = float(L[i + 1].split()[2]); D = np.array([[float(x) for x in l.split()] for l in L[i + 2:i + 2 + n]])[1:]
    R1 = lambda a, k: (lambda c, s: np.stack([np.stack(r, -1) for r in ({"X": [[1 + 0 * c, 0 * c, 0 * c], [0 * c, c, -s], [0 * c, s, c]], "Y": [[c, 0 * c, s], [0 * c, 1 + 0 * c, 0 * c], [-s, 0 * c, c]], "Z": [[c, -s, 0 * c], [s, c, 0 * c], [0 * c, 0 * c, 1 + 0 * c]]}[k])], -2))(np.cos(np.radians(a)), np.sin(np.radians(a)))
    k = 0; P, R = {}, {}
    for q, j in enumerate(J):
        r = np.tile(np.eye(3), (len(D), 1, 1)); pos = np.tile(j["off"], (len(D), 1))
        for c in j["ch"]:
            if "position" in c: pos[:, "XYZ".index(c[0])] = D[:, k] + j["off"]["XYZ".index(c[0])]
            else: r = r @ R1(D[:, k], c[0])
            k += 1
        if j["p"] < 0: P[j["n"]], R[j["n"]] = pos, r
        else: pn = J[j["p"]]["n"]; P[j["n"]] = P[pn] + np.einsum("nij,nj->ni", R[pn], pos); R[j["n"]] = R[pn] @ r
    return P, R, dt
def cycle(p, N=24):
    P, R, dt = load(p); hip = P["Hips"]; v = hip[-1] - hip[0]; v[1] = 0; T = np.linalg.norm(v); f = v / T; r = np.cross(f, [0, 1, 0]); leg = np.linalg.norm(P["RightUpLeg"] - P["RightLeg"], axis=1).mean() + np.linalg.norm(P["RightLeg"] - P["RightFoot"], axis=1).mean(); S = lambda a: np.stack([a @ r, a[:, 1], a @ f], 1) / leg
    a = {s: S(P[s + "Foot"] - P[s + "UpLeg"]) for s in ("Right", "Left")}; k = a["Right"][:, 2]; pk = [i for i in range(4, len(k) - 4) if k[i] == k[max(0, i - 25):i + 26].max()]; i0, i1 = pk[0], pk[1]; t = np.linspace(i0, i1, N, endpoint=False); smp = lambda x: np.stack([np.interp(t, np.arange(len(x)), x[:, c]) for c in range(x.shape[1])], 1)
    stride = (hip[i1] - hip[i0]) @ f / leg; per = (i1 - i0) * dt; ang = lambda M: np.stack([np.arctan2(M[:, :, 2] @ r, M[:, :, 2] @ f), np.arcsin(np.clip(-M[:, 1, 2], -1, 1)), np.arcsin(np.clip((M[:, :, 0])[:, 1], -1, 1))], 1)   # yaw, pitch, roll
    kn = {s: S(P[s + "Leg"] - P[s + "UpLeg"]) for s in a}; toe = {s: (P[s + "ToeBase"] - P[s + "Foot"]) for s in a}; ft = {s: np.arcsin(np.clip(toe[s][:, 1] / np.linalg.norm(toe[s], axis=1), -1, 1))[:, None] for s in a}; h = N // 2
    A, B = smp(a["Right"]), np.roll(smp(a["Left"]), -h, 0) * [-1, 1, 1]; foot = (A + B) / 2; KA, KB = smp(kn["Right"]), np.roll(smp(kn["Left"]), -h, 0) * [-1, 1, 1]; knee = (KA + KB) / 2; fp = (smp(ft["Right"]) + np.roll(smp(ft["Left"]), -h, 0)) / 2; z0 = next(i for i in range(N) if foot[i, 2] <= 0); fp -= fp[z0]
    hy = smp((hip[:, 1:2] - hip[i0:i1, 1].mean()) / leg); hy = (hy + np.roll(hy, h, 0)) / 2; H, C = smp(ang(R["Hips"])), smp(ang(R["Spine1"])); odd = lambda x: (x - np.roll(x, h, 0)) / 2; even = lambda x: (x + np.roll(x, h, 0)) / 2
    G = lambda M: np.stack([odd(M[:, 0]), even(M[:, 1]) - even(M[:, 1]).mean(), odd(M[:, 2])], 1); return dict(foot=foot, knee=knee, pitch=fp[:, 0], bob=hy[:, 0], hips=G(H), chest=G(C), stride=stride, period=per, lean=even(C[:, 1]).mean(), speed=stride / per)
if __name__ == "__main__":
    D = sys.argv[1]; out = ["//! Awtomatikong ginawa ng tools/mocap/gait.py mula sa CMU Graphics Lab Motion Capture Database.", "//! Isang siklo, 24 na sample; ang haba ay hinati sa haba ng binti, ang anggulo ay radians.", "pub struct Gait {", "    /// Bukung-bukong mula sa balakang: kanan, taas, pasulong.", "    pub foot: [[f32; 3]; 24],", "    pub pitch: [f32; 24],", "    pub bob: [f32; 24],", "    /// yaw, pitch, roll", "    pub hips: [[f32; 3]; 24],", "    pub chest: [[f32; 3]; 24],", "    pub stride: f32,", "}"]
    for n, f in (("WALK", "007/07_01"), ("RUN", "009/09_01")):
        g = cycle(f"{D}/data/{f}.bvh"); print(n, {k: round(float(g[k]), 3) for k in ("stride", "period", "speed", "lean")}, "foot z", g["foot"][:, 2].round(2).tolist(), "y", g["foot"][:, 1].round(2).tolist(), "x", g["foot"][:, 0].round(2).tolist(), "pitch", g["pitch"].round(2).tolist(), "hips", np.abs(g["hips"]).max(0).round(2), "chest", np.abs(g["chest"]).max(0).round(2), "bob", np.ptp(g["bob"]).round(3)); a3 = lambda a: "[" + ", ".join("[" + ", ".join(f"{x:.3f}" for x in r) + "]" for r in a) + "]"; a1 = lambda a: "[" + ", ".join(f"{x:.3f}" for x in a) + "]"
        out.append(f"#[rustfmt::skip]\npub const {n}: Gait = Gait {{\n    foot: {a3(g['foot'])},\n    pitch: {a1(g['pitch'])},\n    bob: {a1(g['bob'])},\n    hips: {a3(g['hips'])},\n    chest: {a3(g['chest'])},\n    stride: {g['stride']:.3f},\n}};")
    open(os.path.join(os.path.dirname(__file__), "..", "..", "crates/client/src/gait.rs"), "w").write("\n".join(out) + "\n")
