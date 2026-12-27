"""bodega.json -> map.glb, lightmaps at reflection probes.
Takbo:  python3 map.py export | preview LABAS.png kamera.. | bake [laki] [samples] | probes"""
import sys, os, json, math, random; sys.path.insert(0, os.path.dirname(__file__))
from common import *
import numpy as np, cv2
import dressing as DR
TAG = {}
D = json.load(open(ROOT + "/assets/maps/bodega.json")); rnd = random.Random(4)
MODE = sys.argv[1] if len(sys.argv) > 1 else "export"; RES = int(sys.argv[2]) if MODE == "bake" and len(sys.argv) > 2 else 4096; SPP = int(sys.argv[3]) if len(sys.argv) > 3 and MODE == "bake" else 48
SUN = Vector((-.62, -.55, .47)).normalized()   # papunta sa araw (Blender axes); kapareho ng SUN_DIR sa client
def conv(p): return (p[0], -p[2], p[1])        # Bevy -> Blender
def container(c):
    L, H, W = D["sizes"]["container"]; m = f"container{c}"; o = []; bm = bmesh.new(); h0, h1 = .14, H - .1
    def wave(length, place):
        n = int(length / .28); st = length / n; pr = []
        for k in range(n): x = -length / 2 + k * st; pr += [(x + st * .1, 0), (x + st * .4, 0), (x + st * .5, .034), (x + st * .9, .034)]
        pr = [(-length / 2, 0)] + pr + [(length / 2, 0)]; a = [bm.verts.new(place(x, d, h0)) for x, d in pr]; b = [bm.verts.new(place(x, d, h1)) for x, d in pr]
        for i in range(len(pr) - 1): bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
    wave(L - .24, lambda x, d, z: (x, -W / 2 + .012 + d, z)); wave(L - .24, lambda x, d, z: (-x, W / 2 - .012 - d, z)); wave(W - .24, lambda x, d, z: (-L / 2 + .012 + d, -x, z))
    r = obj_from_bm(bm, "side", m, 20); bm = bmesh.new(); bm.from_mesh(r.data)
    for f in bm.faces:   # tiyaking palabas ang harap
        c0 = f.calc_center_median(); n = f.normal; out = c0.x * n.x * 2.4 / L + c0.y * n.y
        if out < 0: f.normal_flip()
    bm.to_mesh(r.data); bm.free(); o.append(r)
    for x in (-1, 1):
        for y in (-1, 1): o.append(box((min(x * L / 2, x * (L / 2 - .14)), min(y * W / 2, y * (W / 2 - .14)), 0), (max(x * L / 2, x * (L / 2 - .14)), max(y * W / 2, y * (W / 2 - .14)), H), m, .012, 1))
    for y in (-1, 1):
        for z in ((0, .16), (H - .12, H)): o.append(box((-L / 2 + .1, min(y * W / 2, y * (W / 2 - .1)), z[0]), (L / 2 - .1, max(y * W / 2, y * (W / 2 - .1)), z[1]), m, .01, 1))
    o += [box((-L / 2 + .02, -W / 2 + .02, H - .06), (L / 2 - .02, W / 2 - .02, H - .015), m, 0), box((-L / 2, -W / 2 + .1, 0), (-L / 2 + .1, W / 2 - .1, .16), m, .01, 1), box((-L / 2, -W / 2 + .1, H - .12), (-L / 2 + .1, W / 2 - .1, H), m, .01, 1)]
    o.append(box((L / 2 - .06, -W / 2 + .12, .05), (L / 2 - .02, W / 2 - .12, H - .06), m, .01, 1))
    for y in (-.85, -.3, .3, .85): o.append(cyl((L / 2 - .0, y, .1), (L / 2 - .0, y, H - .12), .022, "steel", seg=8, bevel=0)); o.append(box((L / 2 - .02, y - .05, 1.05), (L / 2 + .02, y + .05, 1.12), "steel", .006, 1))
    o.append(box((L / 2 - .021, -.012, .06), (L / 2 - .016, .012, H - .07), "dark", 0)); return o
def crate(s, m="wood"):
    t = s * .085; h = s / 2; o = [box((-h + t * .45, -h + t * .45, t * .45), (h - t * .45, h - t * .45, s - t * .45), m, 0)]
    for a in (-1, 1):
        for b in (-1, 1):
            lo = lambda v: min(v * h, v * (h - t)); hi = lambda v: max(v * h, v * (h - t))
            o.append(box((lo(a), lo(b), 0), (hi(a), hi(b), s), m, .008, 1)); zz = (0, t) if b < 0 else (s - t, s)
            o.append(box((-h + t, lo(a), zz[0]), (h - t, hi(a), zz[1]), m, .008, 1)); o.append(box((lo(a), -h + t, zz[0]), (hi(a), h - t, zz[1]), m, .008, 1))
    L = (s - 2 * t) * 1.38
    for rz in (0, 90):
        q = box((-L / 2, -h + .004, -t * .55), (L / 2, -h + t * .45, t * .55), m, .006, 1)
        for w in (0, 180):
            c = q if w == 180 else bpy.data.objects.new("d", q.data.copy()); 
            if w == 0: bpy.context.scene.collection.objects.link(c)
            c.data.transform(Matrix.Rotation(math.radians(rz + w), 4, "Z") @ Matrix.Translation((0, 0, h)) @ Matrix.Rotation(math.radians(44.6), 4, "Y")); o.append(c)
    return o
def barrel():
    p = [(.27, 0), (.288, .01), (.288, .03), (.275, .04), (.275, .29), (.29, .3), (.29, .315), (.275, .325), (.275, .58), (.29, .59), (.29, .605), (.275, .615), (.275, .86), (.288, .87), (.288, .895), (.268, .895), (.262, .875)]
    return [lathe(p, "barrel", 22), cyl((.14, 0, .87), (.14, 0, .892), .035, "steel", seg=10, bevel=.004)]
def barrier(): return [plate([(-.3, 0), (.3, 0), (.3, .1), (.19, .32), (.1, .95), (-.1, .95), (-.19, .32), (-.3, .1)], 2.38, "concrete", bevel=.018, seg=2)]
def sandbags():
    o = []; z = 0; r = 0
    while z < 1.0:
        n = 4 if r % 2 == 0 else 3; w = 2.36 / 4
        for row in (0, 1):
            for k in range(n):
                x = (k - (n - 1) / 2) * w + rnd.uniform(-.015, .015); bm = bmesh.new(); bmesh.ops.create_uvsphere(bm, u_segments=16, v_segments=10, radius=1)
                for v in bm.verts:
                    c = v.co; p = lambda a, e: math.copysign(abs(a) ** e, a); v.co = Vector((p(c.x, .55) * w * .515, p(c.y, .6) * .182, p(c.z, .7) * .096))
                bmesh.ops.transform(bm, matrix=Matrix.Translation((x, (row - .5) * .33 + rnd.uniform(-.01, .01), z + .09)) @ Matrix.Rotation(rnd.uniform(-.07, .07), 4, "Z"), verts=bm.verts); o.append(obj_from_bm(bm, "bag", "burlap", 180))
        z += .16; r += 1
    return o
def pallets():
    o = []
    for l in range(5):
        z = l * .15
        for k in range(6): o.append(box((-.6 + k * .204, -.5, z + .115), (-.6 + k * .204 + .17, .5, z + .14), "wood", .004, 1))
        for y in (-.5, -.05, .4): o.append(box((-.6, y, z), (.6, y + .1, z + .115), "wood", .004, 1))
    return o
def lamp():
    return [cyl((0, 0, 0), (0, 0, 6), .085, "steel", r2=.05, seg=12), box((-.12, -.12, 0), (.12, .12, .06), "steel", .01, 1), cyl((0, 0, 5.9), (0, -1.1, 6.05), .035, "steel", seg=8), box((-.12, -1.55, 5.97), (.12, -1.0, 6.08), "steel", .02), box((-.1, -1.52, 5.955), (.1, -1.03, 5.975), "lampglow", 0)]
def pack_lightmap(meshes, res, pad=3):
    """Isang chart bawat magkakadikit na mukha na iisa ang direksyon, tapos shelf packing sa pantay na density."""
    VI, CO, base = [], [], 0
    for me in meshes:
        v = np.zeros(len(me.loops), np.int64); me.loops.foreach_get("vertex_index", v); c = np.zeros(len(me.vertices) * 3, np.float32); me.vertices.foreach_get("co", c); VI.append(v.reshape(-1, 3) + base); CO.append(c.reshape(-1, 3)); base += len(me.vertices)
    vi, co = np.concatenate(VI), np.concatenate(CO); nt = len(vi); P = co[vi]
    n = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]); ax = np.abs(n).argmax(1); key = ax * 2 + (np.take_along_axis(n, ax[:, None], 1)[:, 0] > 0)
    from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
    e = np.concatenate([vi[:, [0, 1]], vi[:, [1, 2]], vi[:, [2, 0]]]); e.sort(1); f = np.tile(np.arange(nt), 3); k = np.concatenate([key] * 3)
    code = (e[:, 0] * (len(co) + 1) + e[:, 1]) * 6 + k; o = np.argsort(code, kind="stable"); same = code[o][1:] == code[o][:-1]; a, b = f[o][:-1][same], f[o][1:][same]
    nc, ch = connected_components(coo_matrix((np.ones(len(a)), (a, b)), shape=(nt, nt)), directed=False)
    U = np.array([1, 0, 0])[ax]; Vv = np.array([2, 2, 1])[ax]; q = np.stack([np.take_along_axis(P, U[:, None, None], 2)[..., 0], np.take_along_axis(P, Vv[:, None, None], 2)[..., 0]], -1)
    lo = np.full((nc, 2), 1e9, np.float32); hi = -lo; c3 = np.repeat(ch, 3); np.minimum.at(lo, c3, q.reshape(-1, 2)); np.maximum.at(hi, c3, q.reshape(-1, 2)); size = hi - lo
    rot = size[:, 1] > size[:, 0]; sz = np.where(rot[:, None], size[:, ::-1], size); order = np.lexsort((-sz[:, 0], -sz[:, 1]))
    def attempt(d):
        w = np.ceil(sz * d).astype(int) + 1 + pad; pos = np.zeros((nc, 2), int); x = y = h = 0
        if w[:, 0].max() > res: return None
        for i in order:
            if x + w[i, 0] > res: x, y, h = 0, y + h, 0
            if h == 0: h = w[i, 1]
            if y + h > res: return None
            pos[i] = x, y; x += w[i, 0]
        return pos
    a, b = 1., 60.
    for _ in range(14):
        m = (a + b) / 2
        if attempt(m) is not None: a = m
        else: b = m
    pos = attempt(a); r = (q - lo[ch][:, None]) * a; r = np.where(rot[ch][:, None, None], r[..., ::-1], r); print("charts", nc, "density %.1f texel/m" % a, flush=True)
    uv = (pos[ch][:, None] + r + .5 + pad / 2) / res; uv = uv.astype(np.float32); return np.split(uv, np.cumsum([len(v) for v in VI])[:-1])
GEN = dict(crate=lambda c: crate(1.2), crate_big=lambda c: crate(1.8), container=container, barrel=lambda c: barrel(), barrier=lambda c: barrier(), sandbags=lambda c: sandbags(), pallets=lambda c: pallets(), lamp=lambda c: lamp())
def vnoise(p):
    i = np.floor(p).astype(np.int64); f = p - i; f = f * f * (3 - 2 * f); h = lambda a, b, c: ((((i[:, 0] + a) * 374761393 + (i[:, 1] + b) * 668265263 + (i[:, 2] + c) * 1274126177) ^ ((i[:, 0] + a) * 97 + (i[:, 1] + b) * 1013)) * 1103515245 >> 7 & 65535) / 65535.
    L = lambda a, b, t: a + (b - a) * t; x, y, z = f.T; return L(L(L(h(0, 0, 0), h(1, 0, 0), x), L(h(0, 1, 0), h(1, 1, 0), x), y), L(L(h(0, 0, 1), h(1, 0, 1), x), L(h(0, 1, 1), h(1, 1, 1), x), y), z)
def fbm(p): return (vnoise(p) + .5 * vnoise(p * 2.1 + 5) + .25 * vnoise(p * 4.3 + 9)) / 1.75
def grime(ob, inside):
    """Malawakang dumi sa vertex colors: sumisira sa paulit-ulit na tile at nagpapadilim malapit sa lupa."""
    me = ob.data; n = len(me.vertices); co = np.zeros(n * 3, np.float32); me.vertices.foreach_get("co", co); co = co.reshape(-1, 3); no = np.zeros(n * 3, np.float32); me.vertices.foreach_get("normal", no); no = no.reshape(-1, 3)
    a, b = fbm(co * .33), fbm(co * 1.4 + 31); up = no[:, 2]; wall = np.clip(1 - np.abs(up) * 1.6, 0, 1); k = 1 - .42 * np.clip((a - .38) * 1.9, 0, 1) - .14 * b; low = np.exp(-np.clip(co[:, 2], 0, 9) / .38) * wall * (.25 + .6 * b); c = np.stack([k, k, k], 1)
    c *= 1 - low[:, None] * np.array([.62, .70, .82]); dust = np.clip((up - .6) * 2.5, 0, 1) * (co[:, 2] > .1) * (.25 + .6 * a); c = c * (1 - dust[:, None] * .45) + dust[:, None] * np.array([.62, .55, .44]) * .45
    ca = me.color_attributes.new("Color", "FLOAT_COLOR", "POINT"); ca.data.foreach_set("color", np.concatenate([np.clip(c * 1.06, 0, 1), np.ones((n, 1))], 1).astype(np.float32).ravel())
def tri(ob): bm = bmesh.new(); bm.from_mesh(ob.data); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(ob.data); bm.free()
reset(); near, cache = [], {}
for b in D["blocks"]:
    a, e = conv(b["min"]), conv(b["max"]); lo = [min(a[i], e[i]) for i in range(3)]; hi = [max(a[i], e[i]) for i in range(3)]
    if b["decor"] or b["mat"] == "corrugated": continue   # palamuti at bubong: nasa dressing.py
    if b["mat"] == "rail":
        y = (lo[1] + hi[1]) / 2; n = 9
        for z in (.5, .93): near.append(cyl((lo[0], y, lo[2] + z), (hi[0], y, lo[2] + z), .024, "rail", seg=10, bevel=0))
        for k in range(n + 1): x = lo[0] + .03 + (hi[0] - lo[0] - .06) * k / n; near.append(cyl((x, y, lo[2]), (x, y, lo[2] + .93), .022, "rail", seg=10, bevel=0))
        near.append(box((lo[0], y - .012, lo[2]), (hi[0], y + .012, lo[2] + .11), "rail", 0)); continue
    near.append(box(lo, hi, b["mat"], .008, 1) if b["mat"] == "metal" else grid_box(lo, hi, b["mat"], .7 if hi[2] > .1 else 1.))
for p in D["props"]:
    k = (p["kind"], p["color"])
    if k not in cache: cache[k] = join(GEN[p["kind"]](p["color"]), "proto"); bpy.context.scene.collection.objects.unlink(cache[k])
    ob = bpy.data.objects.new("i", cache[k].data.copy()); bpy.context.scene.collection.objects.link(ob); x, y, z = conv(p["pos"]); r = math.pi / 2 * p["rot"]
    if p["kind"] in ("crate", "crate_big"): r += rnd.choice([0, math.pi / 2])
    if p["kind"] == "container": r += rnd.choice([0, math.pi]); DR.container_decals((x, y, z), p["rot"], 0, p["color"], D["sizes"]["container"])
    if p["kind"] == "barrel": r = rnd.random() * 6
    if p["kind"] == "lamp": r = 0 if y < 0 else math.pi
    ob.data.transform(Matrix.Translation((x, y, z)) @ Matrix.Rotation(r, 4, "Z")); l = ob.data.uv_layers[0]; du = rnd.random(), rnd.random()
    for q in l.data: q.uv = (q.uv[0] + du[0], q.uv[1] + (0 if p["kind"] in ("crate", "crate_big") else du[1]))
    near.append(ob)
solid = [(b["min"][0], -b["max"][2], b["max"][0], -b["min"][2]) for b in D["blocks"] if not b["decor"] and b["max"][1] > .3 and b["min"][1] < .8]
for p in D["props"]:
    if p["pos"][1] < .5: s = D["sizes"][p["kind"]]; w, d = (s[2], s[0]) if p["rot"] else (s[0], s[2]); solid.append((p["pos"][0] - w / 2, -p["pos"][2] - d / 2, p["pos"][0] + w / 2, -p["pos"][2] + d / 2))
blocked = lambda x, y, r: any(a - r < x < c + r and b - r < y < d + r for a, b, c, d in solid)
LAMPS = [(x, y) for x in (-8.6, -3.2, 3.2, 8.6) for y in (-3.4, 3.4)]
for x, y in LAMPS: near += [box((x - .6, y - .11, 5.10), (x + .6, y + .11, 5.17), "steel", .01, 1), box((x - .57, y - .07, 5.085), (x + .57, y + .07, 5.101), "lampglow", 0)] + [cyl((x + a, y, 5.17), (x + a, y, 5.9), .008, "dark", seg=6, bevel=0) for a in (-.45, .45)]
near += DR.warehouse() + DR.perimeter(); far = DR.wire_fence() + DR.ground(blocked) + DR.outside()
world = join(near, "map"); detail = join(far, "detail"); dec, pud, fol = DR.DEC.build("decals"), DR.PUD.build("puddles"), DR.FOL.build("halaman")
bm = bmesh.new(); bm.from_mesh(world.data); kill = [f for f in bm.faces if f.normal.z < -.9 and f.calc_center_median().z < .02]; bmesh.ops.delete(bm, geom=kill, context="FACES"); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(world.data); bm.free()
grime(world, None); grime(detail, None); [tri(o) for o in (detail, dec, pud, fol)]
if "Color" not in [c.name for c in detail.data.color_attributes]: raise SystemExit("walang kulay")
for o in (world, dec, pud): o.data.uv_layers.new(name="LM")
for o, u in zip((world, dec, pud), pack_lightmap([o.data for o in (world, dec, pud)], RES if RES >= 2048 else 2048)): o.data.uv_layers[1].data.foreach_set("uv", u.ravel()); o.data.uv_layers.active_index = 0; o.data.uv_layers[0].active_render = True
ALLO = [world, dec, pud, detail, fol]; print("tris", {o.name: len(o.data.polygons) for o in ALLO}, flush=True)
if MODE == "export": export(MODELS + "/map.glb", ALLO); sys.exit()
# --- Cycles
S = bpy.context.scene; TEX = ROOT + "/assets/textures/"; K = .3
def world_light(sky=1., sune=1., lamp=1.):
    W = S.world or bpy.data.worlds.new("w"); S.world = W; W.use_nodes = True; nt = W.node_tree; bg = nt.nodes["Background"]
    if "sky" not in nt.nodes:
        a = np.fromfile("/tmp/sky4k.f32", np.float32).reshape(2048, 4096, 3); a = np.roll(cv2.resize(a, (2048, 1024), interpolation=cv2.INTER_AREA), -512, 1)[::-1]; im = bpy.data.images.new("sky", 2048, 1024, float_buffer=True); im.colorspace_settings.name = "Linear Rec.709"; im.pixels.foreach_set(np.dstack([a, np.ones((1024, 2048), np.float32)]).astype(np.float32).ravel()); im.pack()
        t = nt.nodes.new("ShaderNodeTexEnvironment"); t.name = "sky"; t.image = im; nt.links.new(t.outputs[0], bg.inputs[0])
        l = bpy.data.lights.new("sun", "SUN"); l.color = (1, .885, .648); l.angle = .009; so = bpy.data.objects.new("sun", l); so.rotation_euler = SUN.to_track_quat("Z", "Y").to_euler(); S.collection.objects.link(so)
        for x, y in LAMPS: q = bpy.data.lights.new("lampa", "AREA"); q.shape = "RECTANGLE"; q.size, q.size_y = 1.1, .14; q.color = (1, .80, .55); qo = bpy.data.objects.new("lampa", q); qo.location = (x, y, 5.07); S.collection.objects.link(qo)
    bg.inputs[1].default_value = K * sky
    for l in bpy.data.lights: l.energy = 18 * K * sune if l.type == "SUN" else 80 * lamp
def materials(real, target=None):
    for m in bpy.data.materials:
        n = m.name.split(".")[0]; base = n.rstrip("0123"); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); L = nt.links.new; out = nt.nodes.new("ShaderNodeOutputMaterial"); bs = nt.nodes.new("ShaderNodeBsdfPrincipled"); L(bs.outputs[0], out.inputs[0]); tint = (1, 1, 1)
        const = dict(dark=(.012, .012, .014), mountain=(.05, .09, .05), coconut=(.16, .15, .04), foliage_stem=(.12, .17, .05), brass=(.6, .4, .14)); f = TEX + base; alpha = n in ("decals", "puddle", "foliage"); bs.inputs["Roughness"].default_value = .8
        def im(p, cs): t = nt.nodes.new("ShaderNodeTexImage"); t.image = bpy.data.images.load(p, check_existing=True); t.image.colorspace_settings.name = cs; return t
        if n == "lampglow": bs.inputs["Emission Color"].default_value = (1, .8, .55, 1); bs.inputs["Emission Strength"].default_value = 12 if real else 0
        elif n in const: bs.inputs["Base Color"].default_value = (*const[n], 1)
        elif alpha:
            t = im(f + ".png", "sRGB"); va = nt.nodes.new("ShaderNodeVertexColor"); mx = nt.nodes.new("ShaderNodeVectorMath"); mx.operation = "MULTIPLY"; L(t.outputs[0], mx.inputs[0]); L(va.outputs[0], mx.inputs[1]); L(mx.outputs[0], bs.inputs["Base Color"]); L(t.outputs[1], bs.inputs["Alpha"]); bs.inputs["Roughness"].default_value = .06 if n == "puddle" else .75
        elif not real: c = ((cv2.imread(TEX + n + "_c.jpg")[::16, ::16, ::-1] / 255.) ** 2.2).mean((0, 1)); bs.inputs["Base Color"].default_value = (*(c * tint * .85), 1); bs.inputs["Specular IOR Level"].default_value = 0
        else:
            c, nn, orm = im(TEX + n + "_c.jpg", "sRGB"), im(f + "_n.jpg", "Non-Color"), im(f + "_orm.jpg", "Non-Color"); va = nt.nodes.new("ShaderNodeVertexColor"); mx = nt.nodes.new("ShaderNodeVectorMath"); mx.operation = "MULTIPLY"; m2 = nt.nodes.new("ShaderNodeVectorMath"); m2.operation = "MULTIPLY"; m2.inputs[1].default_value = tint
            L(c.outputs[0], mx.inputs[0]); L(va.outputs[0], mx.inputs[1]); L(mx.outputs[0], m2.inputs[0]); L(m2.outputs[0], bs.inputs["Base Color"]); nm = nt.nodes.new("ShaderNodeNormalMap"); nm.uv_map = "UVMap"; L(nn.outputs[0], nm.inputs["Color"]); L(nm.outputs[0], bs.inputs["Normal"]); sp = nt.nodes.new("ShaderNodeSeparateColor"); L(orm.outputs[0], sp.inputs[0]); L(sp.outputs[1], bs.inputs["Roughness"]); L(sp.outputs[2], bs.inputs["Metallic"])
        if target: t = nt.nodes.new("ShaderNodeTexImage"); t.image = target; u = nt.nodes.new("ShaderNodeUVMap"); u.uv_map = "LM"; L(u.outputs[0], t.inputs[0]); nt.nodes.active = t
S.render.engine = "CYCLES"; S.cycles.device = "CPU"; S.cycles.max_bounces = 6; S.cycles.diffuse_bounces = 4; S.cycles.use_adaptive_sampling = False; S.cycles.sample_clamp_indirect = 6; S.cycles.transparent_max_bounces = 16; S.view_settings.view_transform = "AgX"; S.view_settings.look = "AgX - Medium High Contrast"
CAMS = dict(labas=((-30, -14, 6.5), (0, 4, 1)), loob=((-9.8, -6.6, 2.2), (3, 3.5, 1.6)), lane=((-24, 14.5, 1.65), (10, 16.5, 1.6)), spawn=((-30, 3, 1.65), (0, 0, 2.)), sulok=((30, -20, 1.65), (5, -14, 1.8)))
if MODE == "preview":
    world_light(); materials(True); S.cycles.samples = 20; S.cycles.use_denoising = True; S.render.resolution_x, S.render.resolution_y = 960, 540; S.view_settings.exposure = .55
    for n in sys.argv[2:]:
        p, t = CAMS[n]; c = bpy.data.cameras.new("c"); c.lens = 21; co = bpy.data.objects.new("c", c); S.collection.objects.link(co); co.location = p; co.rotation_euler = (Vector(t) - Vector(p)).to_track_quat("-Z", "Y").to_euler(); S.camera = co; S.render.filepath = f"/tmp/prev_{n}.png"; bpy.ops.render.render(write_still=True)
    sys.exit()
if MODE == "probes":
    # panorama (equirect) sa bawat lugar; ginagawang cubemap ng tools/sky/cubes.py
    world_light(); materials(True); S.cycles.samples = 48; S.cycles.use_denoising = True; S.render.resolution_x, S.render.resolution_y = 1024, 512; S.render.image_settings.media_type = "IMAGE"; S.render.image_settings.file_format = "OPEN_EXR"; S.render.image_settings.color_depth = "16"
    for n, p in dict(hilaga=(0, 16, 3.5), timog=(0, -16, 3.5), kanluran=(-21.5, 0, 3.5), silangan=(21.5, 0, 3.5), loob=(0, 4, 3), loob2=(0, -4, 3)).items():
        c = bpy.data.cameras.new("c"); c.type = "PANO"; c.panorama_type = "EQUIRECTANGULAR"; co = bpy.data.objects.new("c", c); S.collection.objects.link(co); co.location = p; co.rotation_euler = (math.pi / 2, 0, 0); S.camera = co; S.render.filepath = f"/tmp/probe_{n}.exr"; bpy.ops.render.render(write_still=True); print("probe", n, flush=True)
    sys.exit()
# --- bake: ang decals ay hindi dapat humarang sa liwanag ng nasa ilalim nila
img = bpy.data.images.new("lm", RES, RES, float_buffer=True, alpha=False); materials(False, img)
for o in (dec, pud): o.visible_diffuse = o.visible_shadow = o.visible_glossy = o.visible_transmission = False
S.render.bake.margin = 3; S.render.bake.use_pass_color = False
def bake(spp, sky, sune, lamp, passes):
    S.cycles.samples = spp; world_light(sky, sune, lamp); S.render.bake.use_pass_direct = "DIRECT" in passes; S.render.bake.use_pass_indirect = "INDIRECT" in passes
    for i, o in enumerate((world, dec, pud)):
        o.data.uv_layers.active_index = 1; bpy.ops.object.select_all(action="DESELECT"); o.select_set(True); bpy.context.view_layer.objects.active = o; S.render.bake.use_clear = i == 0; bpy.ops.object.bake(type="DIFFUSE", pass_filter=passes); print("baked", o.name, flush=True)
    b = np.empty(RES * RES * 4, np.float32); img.pixels.foreach_get(b); return b.reshape(RES, RES, 4)[::-1, :, :3].copy()
direct = bake(12, 0, 1, 0, {"DIRECT"}); full = bake(SPP, 1, 1, 1, {"DIRECT", "INDIRECT"}); np.savez("/tmp/lm.npz", full=full, direct=direct); print("BAKED", full.mean((0, 1)), np.percentile(full, [50, 90, 99.5]))
