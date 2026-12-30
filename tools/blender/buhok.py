"""Buhok na gawa sa mga laso (hair cards): nakapusod, nakatali sa kalahati, bun, at magulong maikli. Sumusunod sa mismong hugis ng ulo.
Atlas ng laso: x 0-1536, anim na lapad na 256; ang una at ikalawa ay makapal (takip), ang iba ay paubos ang dulo."""
import sys, os; sys.path.insert(0, os.path.dirname(__file__))
from gayak import *; from mathutils.bvhtree import BVHTree
PI = math.pi
# taas ng tubo ng buhok mula sa mata ayon sa ikot sa ulo (0 = noo, pi = batok)
LINYA = dict(f=((0, .071), (.35, .069), (.62, .055), (.85, .034), (1.08, .010), (1.28, -.012), (1.42, .014), (1.62, .012), (1.80, -.012), (2.15, -.050), (2.6, -.066), (PI, -.070)), m=((0, .073), (.30, .076), (.55, .064), (.80, .040), (1.05, .016), (1.27, -.008), (1.42, .014), (1.62, .012), (1.80, -.010), (2.15, -.048), (2.6, -.062), (PI, -.066)))
def hermite(P, n):
    """Makinis na kurba sa mga punto"""
    P = [V3(p) for p in P]; out = []; m = len(P) - 1
    for i in range(n):
        t = i / (n - 1) * m; k = min(int(t), m - 1); f = t - k; a, b = P[k], P[k + 1]; ta = (P[k + 1] - P[k - 1]) / 2 if k else b - a; tb = (P[k + 2] - P[k]) / 2 if k + 2 <= m else b - a; out.append(a * (2 * f ** 3 - 3 * f * f + 1) + ta * (f ** 3 - 2 * f * f + f) + b * (-2 * f ** 3 + 3 * f * f) + tb * (f ** 3 - f * f))
    return out
class Buhok:
    def __init__(s, h, body, sex, seed):
        s.h, s.sex = h, sex; e = V3(h.bones["eye.R"][0]); s.e = V3((abs(e.x), e.y, e.z)); s.rnd = random.Random(seed); co = h.co[:13380]; m = co[co[:, 2] > e.z + .03]; s.top = m[:, 2].max(); s.O = V3((0, (m[:, 1].min() + m[:, 1].max()) / 2, e.z + .026)); s.T = BVHTree.FromPolygons([v.co[:] for v in body.data.vertices], [list(p.vertices) for p in body.data.polygons]); s.v, s.f, s.uv, s.w = [], [], [], []; s.nk = V3(h.bones["neck01"][0])
    def d(s, a, el): return V3((math.sin(a) * math.cos(el), math.cos(a) * math.cos(el), math.sin(el)))
    def S(s, d, off=0.):
        """Balat ng ulo sa direksyong d mula sa gitna"""
        r = s.T.ray_cast(s.O + d.normalized() * .132, -d.normalized(), .20); p = r[0] if r[0] is not None else s.O + d.normalized() * .09; return p + d.normalized() * off
    def hl(s, a):
        a = abs((a + PI) % TAU - PI); L = LINYA[s.sex]; i = next((k for k in range(1, len(L)) if L[k][0] >= a), len(L) - 1); (x0, y0), (x1, y1) = L[i - 1], L[i]; t = (a - x0) / (x1 - x0); t = t * t * (3 - 2 * t); z = s.e.z + y0 + (y1 - y0) * t; lo, hi = -1.3, 1.5
        for _ in range(16):
            md = (lo + hi) / 2; lo, hi = (md, hi) if s.S(s.d(a, md)).z < z else (lo, md)
        return (lo + hi) / 2
    def H(s, a): return s.d(a, s.hl(a))
    def ulo(s, k=1.): return lambda t: {"head": 1.}
    def mahaba(s, t):   # mahabang buhok: ang dulo ay sumusunod sa likod
        k = max(0, (t - .30) / .70) ** 1.2 * .72; return {"head": 1 - k, "neck": k * .25, "chest": k * .75}
    def laso(s, P, w, col, out=None, prof=None, W=None, n=8, curl=.0, v0=0., v1=1., twist=0.):
        """Isang laso sa kahabaan ng mga puntong P; w = lapad; col = hanay sa atlas; out(p) = direksyon palabas"""
        P = hermite(P, n) if len(P) != n else [V3(p) for p in P]; b = len(s.v); W = W or (lambda t: {"head": 1.}); prof = prof or (lambda t: .75 + .25 * math.sin(PI * min(1, t * 1.3)) if t < .6 else 1 - .45 * ((t - .6) / .4) ** 2); fl = s.rnd.random() < .5
        for i, p in enumerate(P):
            t = i / (n - 1); T_ = (P[min(i + 1, n - 1)] - P[max(i - 1, 0)]).normalized(); o = out(p) if out else (p - s.O).normalized(); o = (o - T_ * o.dot(T_)).normalized(); sd = T_.cross(o); a = twist * t; sd, o = sd * math.cos(a) + o * math.sin(a), o * math.cos(a) - sd * math.sin(a); r = w * prof(t) / 2
            for j, x in enumerate((-1, 0, 1)): s.v.append(p + sd * x * r - o * (abs(x) * r * (.28 + curl))); s.uv.append(((col + (.03 + .94 * ((x if not fl else -x) + 1) / 2)) / 6, 1 - (v0 + (v1 - v0) * t))); s.w.append(W(t))
        for i in range(n - 1):
            for j in range(2): q = b + i * 3 + j; s.f.append((q, q + 1, q + 4, q + 3))
    def takip(s, T, off=.0045, na=56, nr=11, sag=.0, part=None):
        """Makinis na takip mula sa tubo ng buhok hanggang sa tali (o tuktok) T"""
        b = len(s.v); dT = T.normalized(); lap = 6
        for i in range(na + 1):
            a = TAU * i / na; H = s.H(a); an = max(.05, math.acos(max(-1, min(1, H.dot(dT)))))
            for k in range(nr + 1):
                t = k / nr; q = (H * math.sin((1 - t) * an) + dT * math.sin(t * an)) / math.sin(an); rid = .0016 * math.sin(a * 23 + 2 * math.sin(a * 5)) * min(1, t * 4); s.v.append(s.S(q, (off + rid + sag * math.sin(PI * t)) * min(1, .15 + t * 5))); c = i / na * 14; s.uv.append(((c % 2 if i < na else 2 - 1e-3) / 6, 1 - (.03 + .62 * t))); s.w.append({"head": 1.})
        for i in range(na):
            c0, c1 = i / na * 14, (i + 1) / na * 14
            for k in range(nr): q = b + i * (nr + 1) + k; s.f.append((q, q + nr + 1, q + nr + 2, q + 1))
        s.capq = (b, na, nr)
    def suklay(s, T, n, off=(.007, .013), w=.030, a0=-PI, a1=PI, inn=.02, end=1., skip=None, W=None):
        """Mga laso mula sa tubo ng buhok pabalik sa tali"""
        dT = T.normalized()
        for i in range(n):
            a = a0 + (a1 - a0) * (i + s.rnd.uniform(.2, .8)) / n
            if skip and skip(a): continue
            H = s.H(a); an = max(.05, math.acos(max(-1, min(1, H.dot(dT))))); o1 = s.rnd.uniform(*off); P = []
            for k in range(7): t = -inn + (end + inn) * k / 6; q = (H * math.sin((1 - t) * an) + dT * math.sin(t * an)) / math.sin(an); P.append(s.S(q, .0015 + o1 * min(1, .25 + t * 2.4) * (1 - .35 * max(0, t - .7) / .3)))
            s.laso(P, w * s.rnd.uniform(.8, 1.25), s.rnd.choice((0, 1, 1, 2)), prof=lambda t: .16 + .84 * min(1, t * 4.5) - .35 * max(0, t - .75) / .25, W=W, v0=.02, v1=.80)
    def buntot(s, T, dr, L, n=46, r=.022, fan=.075, wave=.012, w=.030, back=.10, tie=None):
        """Nakapusod: mula sa tali T, palabas sa dr, saka laylay"""
        p0 = s.S(T.normalized(), .012); up = V3((0, 0, 1)); y = V3((0, -1, 0))
        for i in range(n):
            q = math.sqrt(s.rnd.random()); a = s.rnd.uniform(0, TAU); ox, oy = q * math.cos(a), q * math.sin(a); l = L * s.rnd.uniform(.72, 1.05); side = V3((1, 0, 0)); n1 = dr.cross(side).normalized(); st = p0 + side * ox * r * .55 + n1 * oy * r * .55; P = [st, st + dr * .045 + side * ox * r * .9 + n1 * oy * r * .9]
            m = 6
            for k in range(1, m + 1): t = k / m; P.append(p0 + dr * (.045 + .045 * math.sin(min(1, t * 1.6) * PI / 2)) + y * (back * (1 - (1 - t) ** 2) * .55) - up * (l * t ** 1.12) + side * (ox * (r + fan * t ** 1.2) + wave * math.sin(t * 7 + a)) + n1 * 0 + y * (oy * (r + fan * .55 * t)))
            C = p0 + dr * .05; s.laso(P, w * s.rnd.uniform(.8, 1.3), s.rnd.choice((2, 3, 3, 4)), out=lambda p, ox=ox, oy=oy: (V3((ox, 0, 0)) + y * (oy + .25) + V3((0, 0, .05))).normalized(), W=s.mahaba, n=11, prof=lambda t: (.6 + .4 * min(1, t * 5)) * (1 - .55 * max(0, t - .62) / .38))
    def tali(s, T, dr, m, r=.019, th=.0075):
        p = s.S(T.normalized(), .012) + dr * .012; a = dr.cross(V3((1, 0, 0))).normalized(); x = V3((1, 0, 0)); o = tubo([p + (x * math.cos(t) + a * math.sin(t)) * r for t in (TAU * k / 20 for k in range(20))], th, m, 8, close=True); return bigkis(o, {"head": 1.})
    def bun(s, T, r=.034, n=26, w=.026):
        c = s.S(T.normalized(), r * .72); ax = T.normalized(); u = ax.orthogonal().normalized(); v = ax.cross(u)
        for i in range(n):
            a = TAU * i / n * 3 + s.rnd.uniform(-.2, .2); el = s.rnd.uniform(-.55, .95); P = []
            for k in range(7): t = a + k * .34; q = el + .25 * math.sin(k * .9 + i); P.append(c + (u * math.cos(t) * math.cos(q) + v * math.sin(t) * math.cos(q)) * r * 1.08 + ax * math.sin(q) * r * .86)
            s.laso(P, w, s.rnd.choice((0, 1)), out=lambda p: (p - c).normalized(), prof=lambda t: .8 + .2 * math.sin(PI * t), n=7, v0=.1, v1=.7)
        b = len(s.v)   # punong bilog sa ilalim
        for i in range(9):
            for j in range(15): q = -PI / 2 + PI * i / 8; t = TAU * j / 14; s.v.append(c + (u * math.cos(t) + v * math.sin(t)) * math.cos(q) * r * .98 + ax * math.sin(q) * r * .80); s.uv.append(((.1 + .8 * j / 14) / 6, 1 - (.1 + .5 * i / 8))); s.w.append({"head": 1.})
        for i in range(8):
            for j in range(14): q = b + i * 15 + j; s.f.append((q, q + 1, q + 16, q + 15))
    def bangs(s, a0, a1, n, z, w=.017, lift=.010, sweep=0., gap=.0, col=(3, 4, 5), puff=.010, jit=.010, root=.10):
        """Buhok sa noo hanggang taas na z mula sa mata"""
        for i in range(n):
            a = a0 + (a1 - a0) * (i + s.rnd.uniform(.15, .85)) / n; el = s.hl(a); z1 = s.e.z + z + s.rnd.uniform(-jit, jit); a_ = a + sweep * s.rnd.uniform(.6, 1.2) + gap * (1 if a > 0 else -1); f = puff * s.rnd.uniform(.6, 1.15)
            P = [s.S(s.d(a * 1.05, el + .62 + root), .004), s.S(s.d(a * 1.02, el + .42 + root * .7), .008 + f * .35), s.S(s.d(a, el + .22 + root * .4), .009 + f * .75), s.S(s.d(a, el + .06), .009 + f * .95)]; zt = P[-1].z
            for k in (.30, .64, 1.): zz = zt + (z1 - zt) * k; aa = a + (a_ - a) * k ** 1.2; P.append(s.gilid(aa, zz, lift * (1.15 - .45 * k) + f * .55 * (1 - k) + .002 * s.rnd.random()))
            s.laso(P, w * s.rnd.uniform(.75, 1.3), s.rnd.choice(col), n=11, prof=lambda t: (.25 + .75 * min(1, t * 3.2)) * (1 - .66 * max(0, t - .55) / .45))
    def gilid(s, a, z, off):
        """Punto sa mukha sa ikot na a at taas na z"""
        d = V3((math.sin(a), math.cos(a), 0)); o = V3((0, s.O.y, z)); r = s.T.ray_cast(o + d * .22, -d, .25); p = r[0] if r[0] is not None else o + d * .085; return p + d * off
    def tagiliran(s, sd, z, n=5, a=(.62, 1.02), w=.013, off=.010, col=(4, 5, 5), fwd=.0, W=None, wave=.006, inn=.0):
        """Mga hiblang nakalaylay sa magkabilang gilid ng mukha hanggang taas na z"""
        for i in range(n):
            q = sd * s.rnd.uniform(*a); el = s.hl(q); H = s.S(s.d(q, el + .12), .007); H2 = s.S(s.d(q, el - .02), .013); z1 = s.e.z + z * s.rnd.uniform(.75, 1.08); P = [H, H2]; m = 5
            for k in range(1, m + 1): t = k / m; zz = H2.z + (z1 - H2.z) * t; p = s.gilid(sd * max(.40, abs(q) - fwd * t), max(zz, s.e.z - .085), off + .004 * t); p.z = zz; p.x += sd * (wave * math.sin(t * 5 + i) + (.012 * max(0, (s.e.z - .085 - zz) / .08))) - sd * inn * t; P.append(p)
            s.laso(P, w * s.rnd.uniform(.7, 1.3), s.rnd.choice(col), n=10, out=lambda p: V3((sd, .35, 0)).normalized(), W=W, prof=lambda t: 1 - .62 * max(0, t - .45) / .55)
    def laylay(s, T, n, L, a0=1.05, w=.034, off=.012, fan=.0):
        """Mahabang buhok na nakaladlad sa likod: mula sa gilid ng tuktok pababa sa likod"""
        for i in range(n):
            a = PI + (i / (n - 1) - .5) * 2 * (PI - a0) + s.rnd.uniform(-.05, .05); el = s.rnd.uniform(.25, .75); o = off * s.rnd.uniform(.6, 1.5); o *= .55; P = [s.S(s.d(a, el + .35), .005), s.S(s.d(a, el + .12), .008 + o * .4), s.S(s.d(a, el - .15), .010 + o * .8)]; sd = math.sin(a); p = s.S(s.d(a, min(-.12, el - .42)), .010 + o); P.append(p); l = L * s.rnd.uniform(.82, 1.05); zb = s.nk.z
            for k in range(1, 6): t = k / 5; zz = p.z - l * t; back = -.062 - .050 * min(1, max(0, (zb + .03 - zz) / .12)) - .010 * s.rnd.random(); x = p.x * (1 - t) ** 1.5 + sd * (.066 + .022 * t) * (1 - (1 - t) ** 1.5) + s.rnd.uniform(-.004, .004); yy = s.O.y + (p.y - s.O.y) * (1 - t) ** 2 + (s.nk.y + back * (1 - .30 * abs(sd)) - s.O.y) * (1 - (1 - t) ** 2); P.append(V3((x, yy, zz)))
            s.laso(P, w * s.rnd.uniform(.85, 1.25), s.rnd.choice((2, 3, 3, 4)), n=14, out=lambda p, sd=sd: V3((sd * .9, -1, .1)).normalized(), W=s.mahaba, prof=lambda t: .8 + .2 * min(1, t * 3) - .45 * max(0, t - .65) / .35)
    def gulo(s, n, L=(.07, .12), w=.030, crown=(PI, 1.15), lift=(.010, .024), tip=.020, a0=-PI, a1=PI, nape=.0, fwd=.35):
        """Magulong maikling buhok: patong-patong na kumpol mula sa puyo, nakalapat sa ulo at bahagyang nakaangat ang dulo"""
        C = s.d(*crown).normalized(); u = C.orthogonal().normalized(); v = C.cross(u)
        for i in range(n):
            q = ((i + .5) / n) ** .62; ph = TAU * ((i * .6180339) % 1) + s.rnd.uniform(-.2, .2); an = .10 + q * 1.55; d0 = (C * math.cos(an) + (u * math.cos(ph) + v * math.sin(ph)) * math.sin(an)).normalized(); az = math.atan2(d0.x, d0.y); H = s.hl(az); el = math.asin(max(-1, min(1, d0.z)))
            if el < H + .10: d0 = s.d(az, H + .10 + .10 * s.rnd.random())
            flow = d0 - C * 1.0; flow = flow - d0 * flow.dot(d0); flow = flow.normalized() if flow.length > .02 else s.d(az, 0); back = abs(az) > 2.0
            # sa harap: pahawi sa gilid; may kaunting likot bawat kumpol
            side = d0.cross(flow).normalized(); flow = (flow + side * s.rnd.uniform(-.55, .55) + (V3((math.copysign(fwd, d0.x if abs(d0.x) > .01 else s.rnd.uniform(-1, 1)), 0, 0)) if d0.y > .3 else V3())).normalized()
            l = s.rnd.uniform(*L) * (1 + (nape if back and q > .55 else 0)); r0 = .092; up = s.rnd.uniform(*lift) * (1.35 if d0.y > .25 else 1); tp = tip * s.rnd.uniform(.3, 1.3); curl = s.rnd.uniform(-.5, .5)
            def habi(l):
                P, p, T_ = [], None, flow
                for k in range(7):
                    t = k / 6; an_ = l * t / r0; f = (flow + side * curl * t).normalized(); d = (d0 * math.cos(an_) + f * math.sin(an_)).normalized(); az2 = math.atan2(d.x, d.y); off = .005 + up * math.sin(PI * min(1, t * .75 + .06)) + tp * t ** 2.2
                    if math.asin(d.z) > s.hl(az2) - .02 or p is None: q_ = s.S(d, off); T_ = (q_ - p) if p is not None else f
                    else: T_ = (T_.normalized() * .75 + V3((d.x * .16, d.y * .16, -.55))).normalized() * l / 6; q_ = p + T_
                    P.append(q_); p = q_
                return P
            hu = s.rnd.uniform(.020, .064)
            for _ in range(9):   # paikliin hanggang hindi na umaabot sa mata (harap) o lampas ng tainga (gilid)
                P = habi(l); z_ = P[-1]; hr = abs(math.atan2(z_.x, z_.y - s.O.y)); lim = s.e.z + (hu if hr < .75 else hu - (hr - .75) * .14 if hr < 1.25 else -.032 - (nape > .6) * .03 if hr < 2.0 else -9)
                if z_.z > lim: break
                l *= .84
            fr = d0.y > .25; s.laso(P, w * s.rnd.uniform(.7, 1.3) * (.72 if fr else 1), s.rnd.choice((2, 3, 3, 4) if fr else (1, 2, 2, 3, 3)), n=8, curl=.10, prof=lambda t: (.70 + .30 * min(1, t * 4)) * (1 - .86 * max(0, t - .30) / .70))
    def tapos(s, name="hair"):
        for k, f in enumerate(s.f):
            a, b, c, d = (s.v[i] for i in f); m = (a + b + c + d) / 4; q = m - s.O; q.z = q.z if q.z > 0 else q.z * .15
            if (c - a).cross(d - b).dot(q) < 0: s.f[k] = f[::-1]
        me = bpy.data.meshes.new(name); me.from_pydata([tuple(v) for v in s.v], [], s.f); l = me.uv_layers.new(name="UVMap"); l.data.foreach_set("uv", [x for f in s.f for i in f for x in (s.uv[i][0] * .75, .25 + s.uv[i][1] * .75)]); o = link(me, name, "hair")
        for i, w in enumerate(s.w):
            for b, k in w.items(): k > .003 and (o.vertex_groups.get(b) or o.vertex_groups.new(name=b)).add([i], k, "REPLACE")
        return o
def larawan_buhok(A, dye, sheen):
    """Iguhit ang anim na laso sa kaliwang-taas ng atlas A (2048, BGRA float, 1536 na parisukat)"""
    N, c0, c1 = 1536, np.array(dye[::-1], np.float32) / 255, np.array(sheen[::-1], np.float32) / 255; rnd = np.random.default_rng(7); y = np.linspace(0, 1, N, dtype=np.float32)
    for col in range(6):
        w = 256; im = np.zeros((N, w, 4), np.float32); cnt = (1500, 1300, 620, 420, 240, 130)[col]; solid = col < 2; base = np.array([0, 0, 0, 0], np.float32)
        if solid: im[..., :3] = c0 * .55; im[..., 3] = 1; im[:int(N * .10), :, 3] = np.linspace(0, 1, int(N * .10))[:, None] ** 1.5
        elif col == 2: im[..., :3] = c0 * .6; X = np.abs(np.linspace(-1, 1, w)); im[..., 3] = np.clip((.82 - X) * 6, 0, 1)[None] * np.clip((.60 - y) * 6, 0, 1)[:, None] * np.clip(y * 14, 0, 1)[:, None]
        for i in np.argsort(rnd.random(cnt)):
            x0 = rnd.random() if solid else .5 + (rnd.random() - .5) * rnd.random() ** .25 * .94; cl = (.5 - x0) * (.0 if solid else rnd.uniform(0, .55)); ph, am = rnd.uniform(0, 6.3), rnd.uniform(0, .018); a, b = (0 if solid else rnd.uniform(0, .10) ** 1.2), (1 if solid else 1 - rnd.random() ** 1.6 * (.45 if col < 4 else .55)); tn = rnd.normal(.5, .23); cc = c0 * (.45 + 1.0 * tn) + (c1 - c0) * max(0, tn - .45) * .55; k = (y >= a) & (y <= b); yy = np.where(k)[0]; tt = (y[yy] - a) / max(b - a, 1e-3); X = (x0 + cl * tt ** 1.6 + am * np.sin(ph + tt * 5)) * w; th = rnd.uniform(.7, 1.8) * (1 - .75 * np.clip((tt - .6) / .4, 0, 1)); hi = 1 + .35 * np.exp(-((y[yy] - .24 - .02 * np.sin(ph * 3)) / .07) ** 2) + .18 * np.exp(-((y[yy] - .62) / .1) ** 2)
            for q in range(-2, 3):
                xi = np.floor(X).astype(int) + q; al = np.clip(th - np.abs(xi + .5 - X), 0, 1); g = (xi >= 2) & (xi < w - 2) & (al > 0) if not solid else (al > 0); xi = xi % w; o = im[yy[g], xi[g]]; al = al[g][:, None]; im[yy[g], xi[g], :3] = o[:, :3] * (1 - al) + cc * hi[g][:, None] * al; im[yy[g], xi[g], 3] = np.maximum(o[:, 3], al[:, 0])
        A[0:N, col * w:(col + 1) * w] = np.clip(im, 0, 1)
def normal_buhok(o, O):
    """Malambot na liwanag: ang normal ay halo ng sa laso at palayo sa gitna ng ulo"""
    me = o.data; me.calc_loop_triangles(); N = []
    for v in me.vertices: q = v.co - O; q.z = q.z if q.z > 0 else q.z * .25; r = (q.normalized() * 1.5 + v.normal * (1 if v.normal.dot(q) > 0 else -1) * .6).normalized(); N.append(r)
    me.normals_split_custom_set_from_vertices(N)
def ayos(kind, h, body, sex, seed, tali_m=None):
    """-> (buhok, [mga tali])"""
    s = Buhok(h, body, sex, seed); X = []; hi, mid, low = s.d(PI, .98), s.d(PI, .62), s.d(PI, .42); f = V3((0, -.93, .36)).normalized()
    if kind in ("ponytail", "ponytail_bangs"):
        s.takip(hi, .006, sag=.006); s.suklay(hi, 58, (.009, .016), .030); s.buntot(hi, V3((0, -.88, .47)).normalized(), .58 if sex == "f" else .50); X = [s.tali(hi, V3((0, -.88, .47)).normalized(), tali_m)] if tali_m else []
        if kind == "ponytail_bangs": s.bangs(-.62, .62, 34, .020, .016, .008, puff=.013); [s.tagiliran(sd, -.115, 6) for sd in (-1, 1)]
        elif sex == "f": s.bangs(-.50, .50, 13, .024, .014, .009, puff=.014, gap=.06, jit=.014); [s.tagiliran(sd, -.135, 8) for sd in (-1, 1)]
        else: [s.bangs(*sorted((sd * .10, sd * .62)), 9, -.012, .015, .012, sweep=sd * .42, puff=.020, jit=.022) for sd in (-1, 1)]; [s.tagiliran(sd, -.085, 6, a=(.55, .95)) for sd in (-1, 1)]
    elif kind == "kalahati":
        s.takip(mid, .006, sag=.008); s.suklay(mid, 50, (.009, .018), .031, skip=lambda a: abs(a) > 2.0); s.laylay(mid, 58 if sex == "f" else 48, .46 if sex == "f" else .40, a0=1.62); s.buntot(mid, V3((0, -.80, -.25)).normalized(), .40, n=18, fan=.05, back=.02); X = [s.tali(mid, V3((0, -.95, -.2)).normalized(), tali_m, .015, .006)] if tali_m else []
        [s.bangs(*sorted((sd * .04, sd * .60)), 10, -.010 if sex == "f" else -.02, .015, .012, sweep=sd * .50, puff=.020, jit=.018) for sd in (-1, 1)]; [s.tagiliran(sd, -.150 if sex == "f" else -.105, 9, a=(.60, 1.05), W=None) for sd in (-1, 1)]
    elif kind == "bun":
        s.takip(hi, .006, sag=.006); s.suklay(hi, 56, (.009, .015), .030); s.bun(hi); X = [s.tali(hi, hi.normalized(), tali_m, .030, .006)] if tali_m else []; s.bangs(-.60, .60, 28, .022, .016, .008, puff=.013); [s.tagiliran(sd, -.125, 8) for sd in (-1, 1)]
    elif kind.startswith("gulo"):
        lg, tl = kind == "gulo_mahaba", kind == "gulo_tulis"; C = s.d(PI, 1.18); s.takip(C, .008, sag=.010); s.gulo(185, (.085, .130), .032, (PI, 1.18), (.012, .026), .030 if tl else .022, nape=1.0 if lg else .30)
        [s.bangs(*sorted((sd * .06, sd * .66)), 11, .020, .019, .012, sweep=sd * .46, puff=.024, jit=.014, root=.26) for sd in (-1, 1)]; [s.tagiliran(sd, -.050 if not lg else -.075, 7, a=(.80, 1.12), w=.015, off=.011) for sd in (-1, 1)]; s.bangs(-.30, .34, 9, .004, .010, .012, sweep=.16, puff=.024, jit=.016, col=(3, 4, 5), root=.26); s.bangs(-.62, -.34, 4, -.006, .010, .012, sweep=-.14, puff=.022, jit=.014, col=(3, 4, 5), root=.26)
    return s.tapos(), X, s
