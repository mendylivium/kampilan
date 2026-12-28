"""Mga puno, saging, kawayan, palumpong at bato: lod0, lod1 at patag na larawan (lod2) sa malayo.
Takbo: KMP_SRC=... python3 tools/isla/plants.py -> assets/models/h_*.glb, assets/textures/{billboard,rock_*}.*"""
import sys, os; D = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, os.path.join(D, "..", "blender"))
import dressing as DR; from common import *; import numpy as np, cv2, random, glob
from mathutils import noise as mn
SRC = os.environ.get("KMP_SRC", os.path.expanduser("~/kampilan-src")); TX = ROOT + "/assets/textures/"; NAMES = ["niyog", "mangga", "akasya", "saging", "bato1", "bato2", "palumpong", "kawayan"]
def cards(): DR.FOL = DR.Cards("foliage"); return DR.FOL
def tcol(o, c=(1, 1, 1)):
    if not o.data.color_attributes: a = o.data.color_attributes.new("Color", "FLOAT_COLOR", "POINT"); a.data.foreach_set("color", [x for _ in o.data.vertices for x in (*c, 1)])
    return o
def bark(p, q, r0, r1, seg): return tcol(cyl(p, q, r0, "bark", r2=r1, seg=seg, bevel=0), (.8, .78, .75))
def limb(o, p, d, L, r, seg, n=4, bend=.25):
    """Baluktot na sanga; ibinabalik ang mga punto"""
    P = [p.copy()]; d = d.normalized()
    for i in range(n): d = (d + Vector((DR.R.uniform(-bend, bend), DR.R.uniform(-bend, bend), DR.R.uniform(-bend * .3, bend * .6)))).normalized(); q = P[-1] + d * L / n; o.append(bark(P[-1], q, r * (1 - i / n * .7), r * (1 - (i + 1) / n * .7), seg)); P.append(q)
    return P
def puff(c, rad, n, size, kind=2, flat=.7, low=.35):
    """Kumpol ng dahon: mga parisukat na nakaharap palabas"""
    for _ in range(n):
        d = Vector((DR.R.gauss(0, 1), DR.R.gauss(0, 1), DR.R.gauss(0, 1))).normalized(); rr = DR.R.uniform(.5, 1.); p = c + Vector((d.x, d.y, d.z * flat)) * rad * rr; s = size * DR.R.uniform(.75, 1.2); q = (d + Vector((DR.R.uniform(-.7, .7), DR.R.uniform(-.7, .7), DR.R.uniform(-.7, .7)))).to_track_quat("Z", "Y"); u, v = q @ Vector((s, 0, 0)), q @ Vector((0, s, 0)); nn = (d * .8 + Vector((0, 0, .6))).normalized(); t = max(low, min(1.05, low + .5 * rr * (1.1 + d.z) * .8)); f = DR.fuv(kind, 0); DR.FOL.quad([p - u - v, p + u - v, p + u + v, p - u + v], f, nn, ((t, t, t * .92),) * 4)
def niyog(l):
    F = cards(); DR.R.seed(5); h, o = 9., []; p = Vector((0, 0, -.4)); lean = .75; pts = []; n = (9, 5)[l]
    for i in range(n + 1): t = i / n; pts.append(Vector((lean * t ** 1.8 * 1.6, .1 * math.sin(t * 3), -.4 + (h + .4) * t)))
    for i in range(n): o.append(bark(pts[i], pts[i + 1], (.19 if i else .27) - .008 * i * 9 / n, .185 - .008 * (i + 1) * 9 / n, (10, 6)[l]))
    p = pts[-1]
    for k in range((24, 13)[l]): b = k * 2.4 + DR.R.uniform(-.2, .2); t = k / (24, 13)[l]; DR.strip(p, (math.cos(b), math.sin(b)), DR.R.uniform(3.2, 4.1), (1.25, 1.6)[l], 1.5 + t * .7, DR.fuv(0, 1, 2), (7, 3)[l], .5, .55, 1.25 - 1.75 * t)
    for k in range(6 if l == 0 else 0): b = k * 1.05; c = tcol(lathe([(.02, -.13), (.1, -.07), (.115, 0), (.09, .08), (.02, .12)], "coconut", 8)); c.data.transform(Matrix.Translation(p + Vector((math.cos(b) * .2, math.sin(b) * .2, -.2)))); o.append(c)
    return o + [F.build("f")]
def spread_tree(l, seed, h, crown, hub, limbs, leafs, size, flat):
    F = cards(); DR.R.seed(seed); o = []; r = .34; p = limb(o, Vector((0, 0, -.5)), Vector((0, 0, 1)), hub + .5, r, (11, 6)[l], 4, .06); top = p[-1]; ends = []
    for k in range(limbs):
        a = k / limbs * math.tau + DR.R.uniform(-.3, .3); d = Vector((math.cos(a), math.sin(a), DR.R.uniform(.45, .9))); q = limb(o, top - Vector((0, 0, DR.R.uniform(0, .5))), d, crown * DR.R.uniform(.75, 1.), r * .5, (7, 4)[l], 4, .2); ends += q[2:]
        for j in (2, 3): e = limb(o, q[j], d + Vector((DR.R.uniform(-1, 1), DR.R.uniform(-1, 1), .5)), crown * .45, r * .2, (5, 3)[l], 2, .3) if l == 0 or j == 2 else [q[j]]; ends += e[1:]
    ends.append(top + Vector((0, 0, h - hub - 1)))
    for e in ends: puff(e, crown * .42, max(1, int(leafs / len(ends))), size * (1, 1.65)[l], 2, flat)
    return o + [F.build("f")]
def mangga(l): return spread_tree(l, 21, 7.5, 3.4, 2.4, 6, (560, 170)[l], .62, .8)
def akasya(l): return spread_tree(l, 33, 9.5, 5.0, 3.6, 7, (640, 190)[l], .72, .42)
def saging(l):
    F = cards(); DR.R.seed(8); o = []
    for x, y, h in ((0, 0, 3.6), (.55, .3, 2.6), (-.4, .5, 2.2))[: (3, 2)[l]]:
        o.append(tcol(cyl((x, y, -.3), (x + .06, y, h * .55), .14, "foliage_stem", r2=.075, seg=(9, 5)[l], bevel=0)))
        for k in range((9, 6)[l]): b = k * 2.4 + x * 3; DR.strip((x + .06, y, h * .53), (math.cos(b), math.sin(b)), h * DR.R.uniform(.5, .68), .85, 1.9, DR.fuv(2, 1, 2), (6, 3)[l], .3, .6, 1.3 - k * .08)
    return o + [F.build("f")]
def kawayan(l):
    F = cards(); DR.R.seed(13); o = []
    for k in range((22, 10)[l]):
        a, r = k * 2.4, .12 + .42 * (k / 22) ** .5; b = Vector((math.cos(a) * r, math.sin(a) * r, -.3)); h = DR.R.uniform(6., 8.8); d = Vector((math.cos(a), math.sin(a), 0)); P = [b + Vector((0, 0, (h + .3) * t)) + d * (t ** 2.4) * h * .30 - Vector((0, 0, max(0, t - .75) * h * .35)) for t in np.linspace(0, 1, (6, 4)[l])]
        for i, (p, q) in enumerate(zip(P, P[1:])): o.append(tcol(cyl(p, q, .045 * (1 - .13 * i), "foliage_stem", r2=.045 * (1 - .13 * (i + 1)), seg=(6, 4)[l], bevel=0), (1.3, 1.25, .8)))
        for p in P[2:] if l == 0 else P[1:]: puff(p, .75, (6, 3)[l], (.42, .8)[l], 2, .8, .4)
    return o + [F.build("f")]
def palumpong(l):
    F = cards(); DR.R.seed(17)
    for c, r in ((Vector((0, 0, .45)), .62), (Vector((.5, .2, .3)), .42), (Vector((-.35, .4, .32)), .45)): puff(c, r, (34, 11)[l], (.34, .55)[l], 2, .75, .42)
    if l == 0:
        for k in range(10): a = k * .63; DR.grass(math.cos(a) * .8, math.sin(a) * .8, DR.R.uniform(.35, .6), k % 2)
    return [F.build("f")]
def rock(name, model, tris, size):
    import props as PR; PR._scene.clear(); PR._cache.clear(); f = sorted(glob.glob(f"{SRC}/polyhaven-models-*/{model}/1k/*.gltf"))[0]; before = set(bpy.data.objects); bpy.ops.import_scene.gltf(filepath=f); o = next(o for o in bpy.data.objects if o not in before and o.type == "MESH"); o.data.transform(o.matrix_world); o.matrix_world = Matrix.Identity(4); c = [v.co for v in o.data.vertices]; lo = Vector([min(q[i] for q in c) for i in range(3)]); hi = Vector([max(q[i] for q in c) for i in range(3)]); k = size / max(hi - lo); o.data.transform(Matrix.Scale(k, 4) @ Matrix.Translation((-(lo.x + hi.x) / 2, -(lo.y + hi.y) / 2, -lo.z - (hi.z - lo.z) * .16)))
    im = {n.image.name.split(".")[0]: n.image for m in o.data.materials for n in m.node_tree.nodes if n.type == "TEX_IMAGE"}; d = os.path.dirname(f) + "/textures/"
    for s, q in (("diff", "c"), ("nor_gl", "n"), ("arm", "orm")):
        p = [x for x in glob.glob(d + "*") if f"_{s}" in x]; i = cv2.imread(p[0]) if p else None
        if i is None and q == "orm": i = np.dstack([np.zeros((1024, 1024), np.uint8), np.full((1024, 1024), 215, np.uint8), np.full((1024, 1024), 255, np.uint8)])
        if q == "c": g = i.astype(np.float32); y = g.mean(-1, keepdims=True); i = np.clip((y + (g - y) * .75) * 1.0, 0, 255).astype(np.uint8)
        cv2.imwrite(f"{TX}{name}_{q}.jpg", i, [cv2.IMWRITE_JPEG_QUALITY, 88])
    o.data.materials.clear(); o.data.materials.append(mat(name)); r = []
    for l, t in enumerate(tris): q = o.copy(); q.data = o.data.copy(); bpy.context.scene.collection.objects.link(q); m = q.modifiers.new("d", "DECIMATE"); m.ratio = min(1, t / len(q.data.polygons)); apply_mods(q); q.name = q.data.name = f"lod{l}"; [setattr(p, "use_smooth", True) for p in q.data.polygons]; [q.data.color_attributes.remove(c) for c in list(q.data.color_attributes)]; r.append(q)
    print("BATO", name, [len(q.data.polygons) for q in r], [round(x, 2) for x in r[0].dimensions]); export(f"{MODELS}/h_{name}.glb", r)
BB = {}
def billboard(i, name, objs):
    """Dalawang magkakrus na larawan mula sa lod0"""
    S = bpy.context.scene; S.render.engine = "CYCLES"; S.cycles.samples = 12; S.render.film_transparent = True; S.cycles.transparent_max_bounces = 32; S.render.image_settings.color_mode = "RGBA"; S.view_settings.view_transform = "Standard"; T = TX
    for m in bpy.data.materials:
        t = m.name.split(".")[0]; m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); L = nt.links.new; o = nt.nodes.new("ShaderNodeOutputMaterial"); e = nt.nodes.new("ShaderNodeEmission"); vc = nt.nodes.new("ShaderNodeVertexColor"); vc.layer_name = "Color"; f = T + ("foliage.png" if t == "foliage" else t + "_c.jpg"); mx = nt.nodes.new("ShaderNodeMixRGB"); mx.blend_type = "MULTIPLY"; mx.inputs[0].default_value = 1; L(vc.outputs[0], mx.inputs[2]); L(mx.outputs[0], e.inputs[0])
        if os.path.exists(f):
            q = nt.nodes.new("ShaderNodeTexImage"); q.image = bpy.data.images.load(f, check_existing=True); L(q.outputs[0], mx.inputs[1])
            if t == "foliage": gt = nt.nodes.new("ShaderNodeMath"); gt.operation = "GREATER_THAN"; gt.inputs[1].default_value = .42; L(q.outputs[1], gt.inputs[0]); tr = nt.nodes.new("ShaderNodeBsdfTransparent"); ms = nt.nodes.new("ShaderNodeMixShader"); L(gt.outputs[0], ms.inputs[0]); L(tr.outputs[0], ms.inputs[1]); L(e.outputs[0], ms.inputs[2]); L(ms.outputs[0], o.inputs[0]); continue
        else: mx.inputs[1].default_value = dict(coconut=(.16, .15, .04, 1), foliage_stem=(.12, .17, .05, 1)).get(t, (.2, .2, .2, 1))
        L(e.outputs[0], o.inputs[0])
    bb = [o.matrix_world @ Vector(c) for o in objs for c in o.bound_box]; r = max(max(abs(v.x), abs(v.y)) for v in bb) * 1.02; h = max(v.z for v in bb) * 1.01; Z = 512; out = []
    for k, (p, rot) in enumerate((((0, -30, h / 2), 0), ((30, 0, h / 2), math.pi / 2))):
        c = bpy.data.cameras.new("c"); c.type = "ORTHO"; c.ortho_scale = max(2 * r, h); co = bpy.data.objects.new("c", c); co.location = p; co.rotation_euler = (math.pi / 2, 0, rot); S.collection.objects.link(co); S.camera = co; m = max(2 * r, h); S.render.resolution_x, S.render.resolution_y = Z, Z; c.shift_x = 0; S.render.filepath = "/tmp/bb.png"; bpy.ops.render.render(write_still=True); a = cv2.imread("/tmp/bb.png", -1).astype(np.float32) / 255; w = int(Z * 2 * r / m); hh = int(Z * h / m); x0 = (Z - w) // 2; y0 = (Z - hh) // 2; a = a[y0:y0 + hh, x0:x0 + w]; a = cv2.resize(a, (256, 256), interpolation=cv2.INTER_AREA); al = a[..., 3:]; g = a[..., :3]
        for _ in range(60): q = cv2.blur(np.dstack([g * al, al]), (5, 5)); g = np.where(al > .02, g, q[..., :3] / np.maximum(q[..., 3:], 1e-4)); al = np.maximum(al, (q[..., 3:] > 1e-3) * .03)
        out.append(np.dstack([g, np.clip(a[..., 3] * 1.25, 0, 1)]))
    BB[name] = (i, r, h); return out
def main():
    atlas = np.zeros((1024, 1024, 4), np.float32); cell = 0
    for name in NAMES:
        if name.startswith("bato"): reset(); rock(name, dict(bato1="namaqualand_boulder_02", bato2="rock_07")[name], dict(bato1=(3200, 700, 160), bato2=(1400, 380, 90))[name], dict(bato1=4.0, bato2=2.2)[name]); continue
        fn = globals()[name]; lods = []
        reset(); 
        for l in (0, 1): o = join(fn(l), f"lod{l}"); [setattr(p, "use_smooth", True) for p in o.data.polygons]; lods.append(o); o.hide_render = l > 0
        im = billboard(cell, name, [lods[0]]); i, r, h = BB[name]
        for k, a in enumerate(im): y, x = divmod(cell * 2 + k, 4); atlas[y * 256:(y + 1) * 256, x * 256:(x + 1) * 256] = a
        C = DR.Cards("billboard"); 
        for k in range(2):
            y, x = divmod(cell * 2 + k, 4); u0, u1, v0, v1 = x / 4 + .004, (x + 1) / 4 - .004, 1 - (y + 1) / 4 + .004, 1 - y / 4 - .004; e = Vector((r, 0, 0)) if k == 0 else Vector((0, r, 0)); C.quad([-e, e, e + Vector((0, 0, h)), -e + Vector((0, 0, h))], [(u0, v0), (u1, v0), (u1, v1), (u0, v1)], Vector((0, 0, 1)))
        b = C.build("lod2"); b.name = b.data.name = "lod2"; print("PUNO", name, [sum(len(p.vertices) - 2 for p in o.data.polygons) for o in (*lods, b)], "r", round(r, 2), "h", round(h, 2), flush=True); [m.node_tree.nodes.clear() for m in bpy.data.materials if m.node_tree]; export(f"{MODELS}/h_{name}.glb", [*lods, b]); cell += 1
    cv2.imwrite(TX + "billboard.png", (np.clip(atlas, 0, 1) * 255).astype(np.uint8))
if __name__ == "__main__": main()
