"""Sundalo (skinned) at first-person na mga kamay. Balot ang mukha (balaclava + goggles) kaya hindi kailangan ng facial model."""
import sys, os, math; sys.path.insert(0, os.path.dirname(__file__))
from common import *
from mathutils.kdtree import KDTree
V = Vector
def ball(bm, c, r):
    m = Matrix.Translation(V(c)) @ Matrix.Diagonal((*(r if hasattr(r, "__len__") else (r, r, r)), 1)); bmesh.ops.create_uvsphere(bm, u_segments=20, v_segments=12, radius=1, matrix=m)
def chain(bm, pts):
    """pts = [((x,y,z), r)]: tuloy-tuloy na bilog mula punto hanggang punto"""
    for (a, ra), (b, rb) in zip(pts, pts[1:]):
        a, b = V(a), V(b); n = max(2, int((b - a).length / (min(ra, rb) * .3)))
        for i in range(n + 1): t = i / n; ball(bm, a.lerp(b, t), ra + (rb - ra) * t)
def fuse(bm, name, material, voxel, smooth=6, tris=4000):
    me = bpy.data.meshes.new(name); bm.to_mesh(me); bm.free(); o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o)
    r = o.modifiers.new("r", "REMESH"); r.mode = "VOXEL"; r.voxel_size = voxel; s = o.modifiers.new("s", "SMOOTH"); s.iterations = smooth; s.factor = .5
    apply_mods(o); n = sum(len(p.vertices) - 2 for p in o.data.polygons)
    if n > tris: d = o.modifiers.new("d", "DECIMATE"); d.ratio = tris / n; apply_mods(o)
    bm = bmesh.new(); bm.from_mesh(o.data); bpy.data.objects.remove(o); return obj_from_bm(bm, name, material, smooth=180)
from mathutils import noise as mn
def folds(o, amp, spots, dens=1.):
    """Kusot ng tela: matutulis na tupi, mas malalim malapit sa mga kasukasuan."""
    me = o.data; no = [v.normal.copy() for v in me.vertices]
    for v, n in zip(me.vertices, no):
        p = v.co; k = .45 + sum(1.5 * math.exp(-((p - V(c)).length / r) ** 2) for c, r in spots); w = mn.noise_vector(p * 5 * dens) * .35; q = V((p.x * 6, p.y * 6, p.z * 17)) * dens + w * 3
        r1 = 1 - abs(mn.noise(q)) * 2.2; r2 = 1 - abs(mn.noise(q * 2.1 + V((7, 3, 1)))) * 2.2; v.co = p + n * amp * k * (max(r1, 0) ** 2 * .8 + max(r2, 0) ** 2 * .35 - .35)
    return o
SH, EL = V((.185, 0, 1.425)), None
D = V((.55, .05, -.83)).normalized(); EL = SH + D * .28; WR = EL + V((.42, .22, -.88)).normalized() * .255; HE = WR + V((.38, .3, -.87)).normalized() * .09
BONES = {"pelvis": ((0, 0, .95), (0, 0, 1.08), None), "spine": ((0, 0, 1.08), (0, 0, 1.24), "pelvis"), "chest": ((0, 0, 1.24), (0, 0, 1.47), "spine"), "head": ((0, 0, 1.49), (0, 0, 1.75), "chest")}
for s, k in ((1, "r"), (-1, "l")):
    m = lambda v: (v[0] * s, v[1], v[2])
    BONES[f"arm_{k}"] = (m(SH), m(EL), "chest"); BONES[f"fore_{k}"] = (m(EL), m(WR), f"arm_{k}"); BONES[f"hand_{k}"] = (m(WR), m(HE), f"fore_{k}")
    BONES[f"thigh_{k}"] = (m((.1, 0, .92)), m((.108, .012, .5)), "pelvis"); BONES[f"shin_{k}"] = (m((.108, .012, .5)), m((.112, -.012, .1)), f"thigh_{k}"); BONES[f"foot_{k}"] = (m((.112, -.012, .1)), m((.125, .14, .03)), f"shin_{k}")
def rigid(o, bone): o["bone"] = bone; return o
def curl_hand(bm, wr, he, s):
    d = (V(he) - V(wr)).normalized(); f = V((-.25 * s, 1, 0)); f = (f - d * f.dot(d)).normalized(); side = d.cross(f)
    p = lambda a, b, c: V(wr) + d * a + f * b + side * c
    chain(bm, [(p(-.01, 0, 0), .027), (p(.05, .004, 0), .034)])
    for k in range(4):
        c = (k - 1.5) * .019; chain(bm, [(p(.075, .0, c), .0115), (p(.108, .012, c), .0105), (p(.112, .038, c), .0095), (p(.088, .05, c), .009)])
    chain(bm, [(p(.02, .02, -.022 * s), .0125), (p(.055, .045, -.028 * s), .011), (p(.085, .055, -.012 * s), .0095)])
def soldier(team):
    camo, gear = f"camo_{team}", "nylon" if team == "alpha" else "nylon_dark"; parts = []
    bm = bmesh.new()
    ball(bm, (0, -.005, .98), (.155, .112, .1)); ball(bm, (0, 0, 1.12), (.142, .104, .13)); ball(bm, (0, .0, 1.29), (.17, .118, .15)); ball(bm, (0, -.01, 1.42), (.14, .085, .06))
    for s in (1, -1):
        m = lambda v: (v[0] * s, v[1], v[2])
        chain(bm, [(m((.075, -.005, .96)), .1), (m((.102, .0, .8)), .094), (m((.108, .012, .52)), .076), (m((.111, -.012, .38)), .079), (m((.113, -.014, .24)), .078), (m((.112, -.012, .185)), .062)])
        chain(bm, [(m((.12, 0, 1.425)), .066), (m(SH), .066), (m(SH.lerp(EL, .5)), .063), (m(EL), .058), (m(EL.lerp(WR, .45)), .056), (m(EL.lerp(WR, .9)), .043)])
    sp = [((s * .108, 0, .5), .1) for s in (1, -1)] + [((s * .112, 0, .2), .09) for s in (1, -1)] + [((s * EL.x, EL.y, EL.z), .09) for s in (1, -1)] + [((0, 0, 1.03), .13), ((.1, 0, .85), .1), ((-.1, 0, .85), .1)]; parts.append(folds(fuse(bm, "cloth", camo, .0095, 5, 13000), .0085, sp))
    bm = bmesh.new(); ball(bm, (0, .012, 1.635), (.078, .097, .115)); chain(bm, [((0, -.005, 1.44), .062), ((0, .0, 1.57), .058)]); ball(bm, (0, .06, 1.585), (.045, .04, .04)); ball(bm, (0, .1, 1.63), (.016, .02, .028))
    parts.append(rigid(fuse(bm, "face", "nylon_dark", .01, 4, 1500), "head"))
    for s, k in ((1, "r"), (-1, "l")):
        m = lambda v: (v[0] * s, v[1], v[2])
        bm = bmesh.new(); curl_hand(bm, m(WR), m(HE), s); parts.append(rigid(fuse(bm, "hand", "leather", .0065, 3, 1300), f"hand_{k}"))
        bm = bmesh.new(); chain(bm, [(m((.112, -.014, .23)), .055), (m((.112, -.016, .09)), .046)]); chain(bm, [(m((.112, -.034, .058)), .045), (m((.114, .03, .062)), .046), (m((.118, .085, .05)), .044), (m((.121, .125, .044)), .040)])
        b = fuse(bm, "boot", "leather", .011, 4, 900)
        for v in b.data.vertices: v.co.z = max(v.co.z, .012)
        parts.append(rigid(b, f"foot_{k}"))
        lo, hi = m((.074, -.074, 0)), m((.158, .158, .026)); parts.append(rigid(box((min(lo[0], hi[0]), lo[1], 0), (max(lo[0], hi[0]), hi[1], .026), "dark", .012, 4), f"foot_{k}"))
        parts.append(rigid(plate([(.062, .435), (.09, .45), (.099, .5), (.09, .55), (.064, .572), (.047, .5)], .104, "polymer", x=.108 * s, bevel=.014, seg=3), f"shin_{k}"))
        parts.append(rigid(box((.108 * s - .078, -.068, .488), (.108 * s + .078, .082, .510), gear, .010, 3) if False else cyl((.108 * s, .006, .486), (.109 * s, .007, .510), .0815, gear, seg=26, bevel=.004), f"shin_{k}"))
        e = EL + V((0, -.03, 0)); parts.append(rigid(box((e.x * s - .036, e.y - .03, e.z - .045), (e.x * s + .036, e.y + .012, e.z + .045), "polymer", .014, 3), f"fore_{k}"))
    # vest at mga lalagyan
    c = lambda o: rigid(o, "chest")
    parts += [c(plate([(.075, 1.09), (.128, 1.1), (.14, 1.25), (.125, 1.4), (.085, 1.43)], .27, gear, bevel=.018, seg=3)), c(plate([(-.075, 1.08), (-.125, 1.09), (-.14, 1.25), (-.13, 1.42), (-.085, 1.44)], .28, gear, bevel=.018, seg=3)),
              c(box((-.183, -.105, 1.1), (.183, .11, 1.235), gear, .045, 4))]
    for x in (-.095, .095): parts.append(c(plate([(-.12, 1.4), (-.09, 1.47), (.0, 1.492), (.075, 1.465), (.12, 1.39), (.1, 1.38), (.06, 1.44), (0, 1.465), (-.08, 1.45), (-.1, 1.38)], .058, gear, x=x, bevel=.006)))
    for x in (-.083, 0, .083): parts += [c(box((x - .037, .125, 1.095), (x + .037, .172, 1.215), gear, .009)), c(box((x - .038, .128, 1.185), (x + .038, .178, 1.222), gear, .007)), c(box((x - .012, .17, 1.165), (x + .012, .1795, 1.2), "polymer", .002, 1))]
    for x in (-.083, 0, .083):
        for z in (1.112, 1.142): parts.append(c(box((x - .036, .1705, z), (x + .036, .1745, z + .012), "nylon_dark", .001, 1)))
    for z in (1.27, 1.30, 1.33, 1.36, 1.39): parts.append(c(box((-.105, -.2385, z), (.105, -.2345, z + .013), "nylon_dark", .001, 1)))
    for x in (-.115, .115): parts.append(c(box((x - .008, -.2385, 1.14), (x + .008, -.228, 1.41), "nylon_dark", .002, 1)))
    for s_, k_ in ((1, "r"), (-1, "l")):
        m_ = SH.lerp(EL, .38); parts.append(rigid(box((m_.x * s_ + (.047 if s_ > 0 else -.056), m_.y - .032, m_.z - .025), (m_.x * s_ + (.056 if s_ > 0 else -.047), m_.y + .032, m_.z + .025), "patch", .003, 2), f"arm_{k_}"))
        w_ = V(EL).lerp(WR, .9); parts.append(rigid(cyl((w_.x * s_ - .004 * s_, w_.y, w_.z + .012), (w_.x * s_ + .004 * s_, w_.y + .003, w_.z - .014), .043, "nylon_dark", seg=18, bevel=.004), f"fore_{k_}"))
        for q_ in range(5): parts.append(rigid(box((.112 * s_ - .026, .036 - q_ * .006, .075 + q_ * .022), (.112 * s_ + .026, .046 - q_ * .008, .081 + q_ * .022), "nylon_dark", .002, 1), f"foot_{k_}" if q_ < 2 else f"shin_{k_}"))
    parts += [c(box((.05, .13, 1.28), (.12, .162, 1.36), gear, .008)), c(box((-.13, .118, 1.27), (-.07, .165, 1.4), "polymer", .008)), c(cyl((-.115, .14, 1.39), (-.12, .1, 1.58), .0035, "dark", seg=8, bevel=0)),
              c(box((-.12, -.235, 1.13), (.12, -.13, 1.41), gear, .032, 4)), c(box((-.085, -.265, 1.15), (.085, -.225, 1.28), gear, .016, 3)), rigid(box((-.172, -.125, .985), (.172, .118, 1.03), "nylon_dark", .03, 3), "pelvis"), rigid(box((-.025, .108, .988), (.025, .124, 1.028), "gunmetal", .004), "pelvis"),
              rigid(box((.165, -.035, .7), (.205, .05, .86), "polymer", .012, 3), "thigh_r"), rigid(box((.17, -.05, .84), (.2, -.0, .91), "gunmetal", .006), "thigh_r"), rigid(box((-.21, -.05, .72), (-.165, .055, .86), gear, .014, 3), "thigh_l"),
              rigid(box((-.21, -.07, .97), (-.155, .03, 1.07), gear, .014, 3), "pelvis"), rigid(box((.15, -.07, .97), (.205, .03, 1.07), gear, .014, 3), "pelvis")]
    # ulo
    h = lambda o: rigid(o, "head")
    parts += [h(box((-.075, .085, 1.632), (.075, .122, 1.682), "polymer", .014, 3)), h(box((-.066, .112, 1.638), (.066, .1275, 1.676), "lens", .011, 3)), h(box((-.092, -.095, 1.645), (.092, .1, 1.668), "dark", .04, 4))]
    if team == "alpha":
        bm = bmesh.new(); bmesh.ops.create_uvsphere(bm, u_segments=28, v_segments=18, radius=1, matrix=Matrix.Translation((0, -.004, 1.675)) @ Matrix.Diagonal((.112, .134, .118, 1)))
        for v in bm.verts:
            cut = 1.676 + max(0, v.co.y) * .16 - (.05 if v.co.y < .035 else .05 * max(0, 1 - (v.co.y - .035) / .03)); v.co.z = max(v.co.z, cut)
        parts += [h(obj_from_bm(bm, "helmet", camo, 60)), h(box((-.018, .118, 1.715), (.018, .14, 1.752), "polymer", .004)), h(box((-.012, .134, 1.722), (.012, .148, 1.744), "dark", .003))]
        for s in (1, -1): parts += [h(box((s * .112 - .006, -.045, 1.7), (s * .112 + .006, .045, 1.716), "polymer", .003)), h(cyl((s * .1, -.0, 1.63), (s * .115, -.0, 1.63), .034, "polymer", seg=18, bevel=.006))]
    else:
        parts += [h(lathe([(.03, 1.6), (.158, 1.692), (.162, 1.697), (.158, 1.702), (.106, 1.71), (.101, 1.762), (.09, 1.782), (.03, 1.79)], camo, 30)), h(lathe([(.1, 1.709), (.1085, 1.711), (.107, 1.733), (.1, 1.735)], "nylon_dark", 30))]
        for v in parts[-2].data.vertices:
            a = abs(v.co.x) / .16; v.co.z = v.co.z + (.022 * a * a if v.co.z < 1.705 else 0); v.co.y = v.co.y * 1.13
        for v in parts[-1].data.vertices: v.co.y *= 1.13
        bm = bmesh.new()
        for k in range(26): a = k / 26 * math.tau; ball(bm, (math.cos(a) * .088, math.sin(a) * .09 + .005, 1.47 + .014 * math.sin(a * 3)), (.036, .036, .034))
        parts.append(c(fuse(bm, "scarf", "burlap", .012, 4, 700)))
    bake_vertex_ao(parts, .16, 24, .5)
    # weights: rigid ang gamit, malambot ang tela
    seg = {b: (V(a), V(e)) for b, (a, e, _) in BONES.items()}
    for o in parts:
        gs = {b: o.vertex_groups.new(name=b) for b in BONES}; b = o.get("bone")
        if b: gs[b].add(range(len(o.data.vertices)), 1, "REPLACE"); continue
        for v in o.data.vertices:
            ws = []
            for n, (a, e) in seg.items():
                if n[-2:] in ("_r", "_l") and v.co.x * (1 if n[-1] == "r" else -1) < -.02: continue
                if n.startswith(("foot", "hand", "head")): continue
                ab = e - a; t = max(0, min(1, (v.co - a).dot(ab) / ab.length_squared)); d = (v.co - (a + ab * t)).length; rad = dict(pelvis=.1, spine=.1, chest=.12, thigh=.08, shin=.06, arm=.055, fore=.045)[n.split("_")[0]]
                ws.append((max(d - rad * .7, .004) ** -2.6, n))
            ws = sorted(ws, reverse=True)[:4]; T = sum(w for w, _ in ws)
            for w, n in ws: gs[n].add([v.index], w / T, "REPLACE")
    body = join(parts, "soldier"); bm = bmesh.new(); bm.from_mesh(body.data); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(body.data); bm.free(); arm = bpy.data.armatures.new("rig"); rig = bpy.data.objects.new("rig", arm); bpy.context.scene.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode="EDIT")
    for n, (a, e, p) in BONES.items():
        eb = arm.edit_bones.new(n); eb.head, eb.tail = a, e
        if p: eb.parent = arm.edit_bones[p]
    bpy.ops.object.mode_set(mode="OBJECT"); body.parent = rig; md = body.modifiers.new("arm", "ARMATURE"); md.object = rig
    print(team, sum(len(p.vertices) - 2 for p in body.data.polygons), "tris"); return rig, body

def fp_hands():
    out = []
    def hand(name, fn, wrist, elbow, mir=1):
        bm = bmesh.new(); fn(bm); w, e = V(wrist), V(elbow); d = (e - w).normalized(); chain(bm, [(w - d * .015, .03), (w + d * .035, .031)])
        g = fuse(bm, name, "leather", .0034, 3, 9000)
        bm = bmesh.new(); chain(bm, [(w + d * .03, .034), (w + d * .1, .042), (w.lerp(e, .7), .05), (e, .054)]); sl = folds(fuse(bm, name + "_s", "camo", .0055, 5, 5200), .0075, [(tuple(w.lerp(e, .25)), .07), (tuple(w.lerp(e, .8)), .1)], 1.7)
        cu = cyl(w + d * .022, w + d * .05, .0365, "nylon_dark", seg=24, bevel=.005); o = join([g, sl, cu], name); bm = bmesh.new(); bm.from_mesh(o.data); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(o.data); bm.free()
        if mir < 0:
            bm = bmesh.new(); bm.from_mesh(o.data); bmesh.ops.scale(bm, vec=(-1, 1, 1), verts=bm.verts); bmesh.ops.reverse_faces(bm, faces=bm.faces); bm.to_mesh(o.data); bm.free()
        bake_vertex_ao([o], .03, 24, .45); out.append(o)
    def wrap(index_on_trigger):
        def f(bm):
            chain(bm, [((.031, -.006, .03), .0175), ((.033, -.004, -.03), .0165)]); chain(bm, [((.024, -.03, .028), .0195), ((.026, -.03, -.028), .018)]); chain(bm, [((.012, -.045, .02), .0205), ((.014, -.045, -.022), .019)]); chain(bm, [((.02, -.035, 0), .027), ((.022, -.07, -.015), .028)])
            for k, z in enumerate((.031, .011, -.009, -.028)):
                r = .0098 - .0006 * k
                if k == 0 and index_on_trigger: chain(bm, [((.036, .004, .034), .0105), ((.03, .036, .046), .0098), ((.013, .053, .048), .0088), ((.004, .05, .047), .008)]); continue
                chain(bm, [((.037, .004, z), r + .001), ((.032, .032, z - .001), r), ((.008, .0425, z - .003), r - .0006), ((-.017, .034, z - .004), r - .0012), ((-.021, .018, z - .004), r - .0016)])
            chain(bm, [((.008, -.042, .022), .0165), ((-.018, -.03, .036), .0128), ((-.026, -.002, .036), .011), ((-.025, .018, .033), .0095)])
        return f
    def cup(bm):
        chain(bm, [((-.012, .034, -.045), .017), ((-.012, -.034, -.045), .018)]); chain(bm, [((.012, .034, -.045), .0145), ((.012, -.032, -.045), .0145)]); chain(bm, [((-.022, .012, -.046), .019), ((-.024, -.05, -.056), .026)])
        for k, y in enumerate((.034, .0135, -.0065, -.0255)): r = .0099 - .0005 * k; chain(bm, [((.016, y, -.045), r + .0014), ((.037, y + .003, -.031), r), ((.0425, y + .004, -.004), r - .0006), ((.034, y + .004, .016), r - .0014)])
        chain(bm, [((-.026, -.022, -.044), .0165), ((-.0425, .002, -.024), .0125), ((-.042, .024, .0), .0108), ((-.036, .036, .013), .0092)])
    hand("hand_r", wrap(True), (.026, -.09, -.02), (.1, -.36, -.13)); hand("hand_l_grip", wrap(False), (.026, -.09, -.02), (.13, -.36, -.16), -1); hand("hand_l_cup", cup, (-.034, -.082, -.066), (-.15, -.36, -.2)); return out
if __name__ == "__main__":
    for t in ("alpha", "bravo"): reset(); r, b = soldier(t); export(f"{MODELS}/soldier_{t}.glb", [r, b], export_apply=False)
    reset(); export(f"{MODELS}/hands.glb", fp_hands())
