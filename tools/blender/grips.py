"""Kapit ng kamay sa bawat armas: isinasara ang mga daliri hanggang sumayad ang balat sa mismong modelo ng baril, at inaabot ng hintuturo ang gatilyo.
Lumalabas sa assets/grips.json (Bevy axes): posisyon ng pulso at ikot ng kamay sa espasyo ng baril, at ikot ng 15 buto ng daliri. Takbo: KMP_SRC=... python3 grips.py"""
import sys, os; sys.path.insert(0, os.path.dirname(__file__))
from people import *; from mathutils import Quaternion; from mathutils.bvhtree import BVHTree; V = Vector
class Solid:
    """Signed distance sa maraming magkakapatong na sarado na mesh"""
    def __init__(s, objs, extra=None):
        v, f = [], []
        for o in objs: k = len(v); v += [o.matrix_world @ x.co for x in o.data.vertices]; f += [[k + i for i in p.vertices] for p in o.data.polygons]
        if extra: k = len(v); v += extra[0]; f += [[k + i for i in p] for p in extra[1]]
        s.t = BVHTree.FromPolygons(v, f)
    def d(s, p):
        q = s.t.find_nearest(p, .08)
        if q[0] is None: return .08
        if (p - q[0]).dot(q[1]) > 0 and q[3] > .004: return q[3]
        n, o, up = 0, p.copy(), V((.13, .21, .97)).normalized()
        for _ in range(24):
            h = s.t.ray_cast(o, up)
            if h[0] is None: break
            n += 1 if h[1].dot(up) > 0 else -1; o = h[0] + up * 2e-5
        return -q[3] if n > 0 else q[3]
class Hand:
    def __init__(s, who, side):
        reset(); w = WHO[who]; h = Human(w["t"], w["h"]); B = skeleton(h); s.side = side; s.sg = 1 if side == "r" else -1; s.W = B[f"hand_{side}"][0]; s.J = {n: B[f"{n}_{side}"][0] for n in FINGERS}; s.E = {n: B[f"{n}_{side}"][1] for n in FINGERS}; o = h.mesh("body", "b", "skin"); regroup(o); g = {x.index: x.name for x in o.vertex_groups}; s.pts = {n: [] for n in ["hand", *FINGERS]}; nm = {}
        a, b = s.J["f21"] - s.W, s.J["f51"] - s.W; n = a.cross(b).normalized() * (-1 if side == "r" else 1); s.f = (s.J["f31"] - s.W).normalized(); s.u = (n - s.f * n.dot(s.f)).normalized()   # u = likod ng kamay
        me = o.data; idx = {}; s.vs, s.vw = [], []
        for v in me.vertices:
            W = {g[x.group]: x.weight for x in v.groups}; k, x = max(W.items(), key=lambda q: q[1]); b = k[:-2]
            if k[-2:] == "_" + side and (b in s.pts):
                idx[v.index] = len(s.vs); s.vs.append(v.co.copy()); s.vw.append(b)
                pal = (v.normal.dot(s.u) < -.25) if b in ("hand",) or b[1] != "1" else True
                if pal and x > .55: s.pts[b].append(v.co.copy())
        s.faces = [[idx[i] for i in p.vertices] for p in me.polygons if all(i in idx for i in p.vertices)]
        s.ax = {}
        for n in FINGERS:
            d = (s.E[n] - s.J[n]).normalized()
            if n[1] == "1": t = (s.J["f31"] * .5 + s.J["f41"] * .5 - s.u * .035 - s.J[n]); s.ax[n] = d.cross(t).normalized()   # hinlalaki: papunta sa harap ng palad
            else: s.ax[n] = d.cross(-s.u).normalized()
        s.web = s.J["f12"].lerp(s.J["f21"], .42); s.pts["web"] = [v for v, b in zip(s.vs, s.vw) if (v - s.web).length < .024 and b in ("hand", "f11", "f21")]
    def pose(s, ang):
        """ang = {daliri: (buka, b1, b2, b3)} degrees -> {buto: (posisyon, ikot)} sa rest space ng kamay"""
        P = {"hand": (s.W, Quaternion())}
        for f in "12345":
            sp, *a = ang[f]; q = Quaternion(s.u, math.radians(sp)); p = s.J[f"f{f}1"].copy()
            for i in (1, 2, 3):
                n = f"f{f}{i}"
                if i > 1: p = p + q @ (s.J[n] - s.J[f"f{f}{i - 1}"])
                q = q @ Quaternion(s.ax[n], math.radians(a[i - 1])); P[n] = (p.copy(), q.copy())
        return P
    def frame(s, F, U):
        F, U = V(F).normalized(), V(U).normalized(); U = (U - F * U.dot(F)).normalized(); m = lambda f, u: Matrix((f, u, f.cross(u))).transposed(); return (m(F, U) @ m(s.f, s.u).inverted()).to_quaternion()
def world(H, P, n, x, T): p, q = P["hand" if n == "web" else n]; return T[0] + T[1] @ (p + q @ (x - H.J[n] if n not in ("hand", "web") else x - H.W) - H.W)
def gap(H, P, n, T, S, skip=1): return min((S.d(world(H, P, n, x, T)) for x in H.pts[n][::skip]), default=.08)
SQ = -.0016  # lambot ng balat
OPEN = {"1": (0, -8, 0, 0), "2": (0, 8, 14, 8), "3": (0, 8, 14, 8), "4": (0, 8, 14, 8), "5": (0, 8, 14, 8)}
def close(H, S, T, ang, fingers, lim=(88, 100, 62)):
    for f in fingers:
        a = list(ang[f])
        for i in (1, 2, 3):
            n = [f"f{f}{k}" for k in range(i, 4)]; step = 3. if f != "1" else 2.; L_ = lim[i - 1] if f != "1" else (34, 38, 52)[i - 1]; st0 = a[i]; free = False
            def ok(): P = H.pose({**ang, f: tuple(a)}); return gap(H, P, n[0], T, S) >= SQ and (i == 3 or min(gap(H, P, q, T, S, 2) for q in n[1:]) >= SQ * 2.2)
            while a[i] < L_:
                if ok(): free = True
                elif free: a[i] -= step * .6; break
                a[i] += step
            if not free: a[i] = max(st0, (34, 50, 30)[i - 1]) if f != "1" else st0   # nakabaon sa simula: karaniwang baluktot
            ang[f] = tuple(a)
    return ang
def spread(ang, k, sg): return {f: (a[0] + sg * k * {"1": 0, "2": -1.2, "3": 0, "4": 1.1, "5": 2.4}[f], *a[1:]) for f, a in ang.items()}
def reach(H, S, T, ang, f, target, pad=.55):
    """Abutin ang target gamit ang laman ng dulo ng daliri"""
    import itertools; n = f"f{f}3"; tip = H.J[n].lerp(H.E[n], pad); c = [x for x in H.pts[n]]; pd = min(c, key=lambda x: (x - (tip - H.u * .008)).length); best = None; a0 = ang[f]
    def cost(a):
        A = dict(ang); A[f] = a; P = H.pose(A); e = (world(H, P, n, pd, T) - target).length; pen = sum(max(0, -gap(H, P, f"f{f}{i}", T, S, 2) - (.0035 if i == 1 else .0022)) for i in (1, 2, 3)); return e + pen * 1.6 + abs(a[0]) * 2e-5 + (max(0, a[3] - a[2]) * 6e-5 if f != "1" else sum(abs(x) for x in a[1:]) * 2e-5)
    G_ = ((-14, -4, 6), (-24, -12, 0, 14, 34), (6, 22, 40, 60), (6, 26, 46)) if f != "1" else ((-20, -8, 4, 16), (-14, 4, 20, 36), (0, 18, 36), (0, 18, 36)); best = min(((cost(a), a) for a in itertools.product(*G_)), key=lambda q: q[0]); st = [8, 9, 10, 9]
    for _ in range(26):
        im = False
        for k in range(4):
            for sg in (1, -1):
                a = list(best[1]); a[k] += sg * st[k]; lo, hi = ((-20, -32, 2, 0), (16, 88, 100, 60)) if f != "1" else ((-28, -22, -6, -4), (28, 44, 46, 56)); a = [min(max(x, l), h) for x, l, h in zip(a, lo, hi)]; c_ = cost(tuple(a))
                if c_ < best[0]: best = (c_, tuple(a)); im = True
        if not im: st = [x * .5 for x in st]
    ang[f] = best[1]; return ang, best[0]
def slide(H, S, T, d, lim=.09, names=("hand",), ang=None):
    """Itulak ang kamay sa direksyon d hanggang sumayad ang palad"""
    P = H.pose(ang or OPEN); p = T[0].copy(); t = 0
    while t < lim:
        g = min(gap(H, P, n, (p, T[1]), S) for n in names)
        if g < SQ * .6: break
        m = max(min(g, .012) * .7, .0008); p = p + d * m; t += m
    return (p, T[1])
TRIG = dict(ar4=(.018, -.028), rk7=(0, -.029), sm9=(.008, -.031), lr7=(-.025, -.042), p12=(.034, -.010), vk12=(0, -.028), mg5=(-.015, -.030), dm14=(-.002, -.028), au5=(.0145, -.028), k30=(-.006, -.024), s38=(.017, .003), rpg=(.016, -.029), mortar=(.016, -.028), kal50=(.016, -.062))
CUP = dict(ar4=.225, rk7=.235, lr7=.150, vk12=.290, mg5=.262, dm14=.255, k30=.215, mortar=.215); FIST = dict(sm9=(.118, -.056), au5=(.108, -.045), rpg=(.152, -.045), kal50=(.129, -.098))
THUMB = dict(p12=(-.0145, .038, .010), s38=(-.0135, .020, .010), k30=(-.020, -.052, .012), lr7=(-.024, -.085, -.020), bolo=None)
def back(S, y, z, x=0.):
    """Likod ng hawakan sa taas na z: unang labas pagkatapos ng loob, mula sa gatilyo paurong"""
    inside = False
    for i in range(140):
        d = S.d(V((x, y - .012 - i * .001, z)))
        if d < 0: inside = True
        elif inside: return y - .012 - i * .001
    return y - .06
def right(H, g, S):
    ty, tz = TRIG[g]; pist = g in ("p12", "s38"); F, U = ((-.30, .94, .10), (.92, .32, -.04)) if pist else ((-.38, .89, .24), (.89, .40, -.13))
    if g == "k30": F, U = (-.40, .90, -.02), (.80, .38, .42)
    if g == "lr7": F, U = (-.42, .89, .14), (.87, .44, .02)
    q = H.frame(F, U); dz = .020 if pist else .010; yb = back(S, ty, tz - (.004 if pist else .016)); kn = q @ (H.J["f21"] - H.W); wb = q @ (H.web - H.W); T = (V((.085, yb - .020 - wb.y, tz + dz - kn.z)), q)
    T = (V((.003 - wb.x, yb - .030 - wb.y, tz + dz - kn.z)), q); T = slide(H, S, T, V((0, 1, 0)), .050, ("web",)); P = H.pose(OPEN)
    for _ in range(24):   # palad: ilabas kung nakabaon, idikit kung nakalutang
        g_ = gap(H, P, "hand", T, S)
        if g_ < -.0022: T = (T[0] + V((.0010, -.0004, 0)), q)
        elif g_ > -.0006: T = (T[0] + V((-.0008, 0, 0)), q)
        else: break
    Q = {**OPEN, "2": (0, -16, 14, 4)}
    for _ in range(16):   # lugar para sa hintuturo sa gilid ng hawakan
        if gap(H, H.pose(Q), "f21", T, S) < -.0030: T = (T[0] + V((.0009, 0, 0)), q)
        else: break
    A = spread(dict(OPEN), 1, H.sg); A["2"] = (0, 2, 6, 4); A = close(H, S, T, A, "345"); t = THUMB.get(g, (-.0165, ty - .034, tz - .004)); A["1"] = (0, 6, 6, 6); A, _ = reach(H, S, T, A, "1", V(t)); A, c = reach(H, S, T, A, "2", V((.002, ty + .002, tz)), .45); return T, A, c
def left_cup(H, g, S):
    q = H.frame((.72, .66, .10), (.12, .04, -1)); T = (V((0, CUP[g], -.12)) - q @ ((H.J["f31"] - H.W) * .62 - H.u * .012), q); T = (T[0] + V((-.012, 0, 0)), q); T = slide(H, S, T, V((0, 0, 1)), .16); A = spread(dict(OPEN), 3, H.sg); A = close(H, S, T, A, "2345"); A, _ = reach(H, S, T, A, "1", V((-.030, CUP[g] + .012, .030 if g not in ("vk12",) else .010))); return T, A, 0
def fist(H, S, c, F, U, d, lim=.09, sp=1, th=None):
    q = H.frame(F, U); T = (V(c) - V(d) * .055 - q @ ((H.J["f31"] - H.W) * .66 - H.u * .010), q); T = slide(H, S, T, V(d).normalized(), lim); A = spread(dict(OPEN), sp, H.sg); A = close(H, S, T, A, "2345"); A["1"] = (0, -6, 0, 0); A = close(H, S, T, A, "1") if th is None else reach(H, S, T, A, "1", V(th))[0]; return T, A, 0
def skin(H, P, T): return [world(H, P, n, v, T) for v, n in zip(H.vs, H.vw)]
def out(H, T, A):
    P = H.pose(A); b = lambda v: [round(v.x, 5), round(v.z, 5), round(-v.y, 5)]; bq = lambda q: [round(q.x, 5), round(q.z, 5), round(-q.y, 5), round(q.w, 5)]; return dict(p=b(T[0]), q=bq(T[1]), f=[bq(P[n][1]) for n in FINGERS])
def main(only=None):
    """only = ilang armas o pangalan ng tauhan; bawat tauhan ay may sariling kapit dahil magkakaiba ang laki ng kamay"""
    f = ROOT + "/assets/grips.json"; sino = [x for x in only or [] if x in WHO] or list(WHO); only = [x for x in only or [] if x not in WHO]; R = json.load(open(f)) if os.path.exists(f) else {}; R = {k: v for k, v in R.items() if k in WHO}
    for sex in sino:
        who = sex
        HR, HL = Hand(who, "r"), Hand(who, "l"); D = R.setdefault(sex, {})
        for g in only or [*TRIG, "drone", "bolo", "frag", "smoke", "balisong", "molotov", "c4", "trip", "remote"]:
            reset(); bpy.ops.import_scene.gltf(filepath=f"{MODELS}/{dict(drone='kontrol').get(g, g)}.glb"); O = [o for o in bpy.data.objects if o.type == "MESH"]; bpy.context.view_layer.update(); S = Solid(O); mag = [o for o in O if o.name.startswith("mag")]; E = {}
            if g in TRIG: r = right(HR, g, S)
            elif g == "drone": r = fist(HR, S, (.079, -.030, -.002), (-.16, .92, .10), (.96, .10, .30), (-1, 0, 0), th=(.048, .010, .047))
            elif g == "bolo": r = fist(HR, S, (0, -.085, 0), (-.12, .48, -.86), (1, .05, -.05), (-1, 0, 0))
            elif g == "balisong": r = fist(HR, S, (0, -.062, 0), (-.10, .40, -.90), (1, .05, -.05), (-1, 0, 0), th=(-.012, -.018, .004))
            elif g == "molotov": r = fist(HR, S, (0, 0, -.020), (-.30, .94, .10), (.90, .30, .10), (-1, 0, 0), sp=2)
            elif g == "remote": r = fist(HR, S, (0, .002, -.022), (-.30, .94, .10), (.90, .30, .10), (-1, 0, 0), sp=2, th=(0, -.006, .062))
            elif g in ("c4", "trip"): r = fist(HR, S, (.012, .004, -.020), (-.34, .93, .12), (.88, .34, .10), (-1, 0, 0), sp=3, th=(.026, -.020, .012 if g == "c4" else .000))
            else: r = fist(HR, S, (0, 0, 0), (-.12, .42, .90), (.30, -.86, .36), (-.25, .9, -.1), sp=3)
            E["r"] = out(HR, *r[:2])
            if g in CUP: l = left_cup(HL, g, S)
            elif g == "drone": l = fist(HL, S, (-.079, -.030, -.002), (.16, .92, .10), (-.96, .10, .30), (1, 0, 0), th=(-.048, .010, .047))
            elif g in FIST: y, z = FIST[g]; l = fist(HL, S, (0, y, z), (.16, .97, .12), (-.95, .26, -.08), (1, 0, 0), th=(.016, y - .012, z + .030))
            elif g in ("p12", "s38"):
                S2 = Solid(O, (skin(HR, HR.pose(r[1]), r[0]), HR.faces)); l = fist(HL, S2, (-.006, TRIG[g][0] - .036, TRIG[g][1] - .036), (.40, .86, -.30), (-.88, .44, .10), (1, 0, 0), sp=0, th=(-.0150, TRIG[g][0] + .020, TRIG[g][1] + .016))
            else: l = None
            if l: E["l"] = out(HL, *l[:2])
            if mag and g not in ("lr7", "k30", "vk12", "p12", "s38"):
                bb = [o.matrix_world @ V(c) for o in mag for c in o.bound_box]; c = sum(bb, V()) / len(bb); lo = min(b.z for b in bb); m = fist(HL, Solid(mag), (c.x, c.y, lo + .055), (.30, .62, .72), (-.90, .10, .30), (1, .1, 0)); E["m"] = out(HL, *m[:2])
            D[g] = E; print(sex, g, "gatilyo mm", round(r[2] * 1000, 1), "hintuturo", [round(x) for x in r[1]["2"]], "gitna", [round(x) for x in r[1]["3"]], "hinlalaki", [round(x) for x in r[1]["1"]], flush=True)
    json.dump(R, open(f, "w"), separators=(",", ":"))
if __name__ == "__main__": main(sys.argv[1:] or None)
