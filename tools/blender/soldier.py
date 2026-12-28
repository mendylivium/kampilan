"""LIBRARY na ngayon ng people.py at guns.py (material nodes, unwrap, bake). Dati: sundalo ng dalawang team: high-poly -> low-poly na may naka-bake na kulay, normal at ORM (assets/textures/soldier_*).
Takbo: KMP_SRC=... python3 soldier.py [alpha|bravo ...] [laki ng atlas]"""
import sys, os; sys.path.insert(0, os.path.dirname(__file__))
from soldier_parts import *; import numpy as np, cv2, time, subprocess
SKIN = SRC + "/ara3d-data/assets/textures/"
class N:
    """Maikling pagsulat ng shader nodes."""
    def __init__(s, m): m.use_nodes = True; s.t = m.node_tree; s.t.nodes.clear(); s.out = s("OutputMaterial"); g = s("NewGeometry"); s.g = g; s.pos = s("TexCoord").outputs["Object"]
    def __call__(s, k, **kw):
        n = s.t.nodes.new("ShaderNode" + k)
        for a, b in kw.items(): setattr(n, a, b)
        return n
    def link(s, a, b): b.default_value = a if not hasattr(a, "links") else b.default_value; s.t.links.new(a, b) if hasattr(a, "links") else None
    def math(s, op, a, b=0., c=None): n = s("Math", operation=op); s.link(a, n.inputs[0]); s.link(b, n.inputs[1]); c is not None and s.link(c, n.inputs[2]); return n.outputs[0]
    def noise(s, sc, det=4, rough=.55, v=None): n = s("TexNoise"); n.inputs["Scale"].default_value = sc; n.inputs["Detail"].default_value = det; n.inputs["Roughness"].default_value = rough; s.t.links.new(v or s.pos, n.inputs["Vector"]); return n.outputs[0]
    def ramp(s, x, a, b, lo=0., hi=1.): n = s("MapRange"); s.link(x, n.inputs[0]); [n.inputs[i].__setattr__("default_value", q) for i, q in ((1, a), (2, b), (3, lo), (4, hi))]; return n.outputs[0]
    def mix(s, f, a, b, op="MIX"): n = s("MixRGB", blend_type=op); s.link(f, n.inputs[0]); s.link(a if hasattr(a, "links") or len(a) == 4 else (*a, 1), n.inputs[1]); s.link(b if hasattr(b, "links") or len(b) == 4 else (*b, 1), n.inputs[2]); return n.outputs[0]
    def xyz(s): n = s("SeparateXYZ"); s.t.links.new(s.pos, n.inputs[0]); return n.outputs
    def box(s, path, tile, cs="sRGB"): t = s("TexImage", projection="BOX", projection_blend=.25); t.image = bpy.data.images.load(path, check_existing=True); t.image.colorspace_settings.name = cs; m = s("Mapping"); m.inputs["Scale"].default_value = (1 / tile,) * 3; s.t.links.new(s.pos, m.inputs[0]); s.t.links.new(m.outputs[0], t.inputs[0]); return t.outputs[0]
    def img(s, path, cs="sRGB"): t = s("TexImage"); t.image = bpy.data.images.load(path, check_existing=True); t.image.colorspace_settings.name = cs; u = s("UVMap", uv_map="UVMap"); s.t.links.new(u.outputs[0], t.inputs[0]); return t.outputs[0]
    def ao(s, d=.05, inside=False): n = s("AmbientOcclusion", samples=12); n.inside = inside; n.inputs["Distance"].default_value = d; return n.outputs["AO"]
    def edge(s): """1 sa matutulis na kanto""" ; return s.ramp(s.ao(.007, True), .93, .55)
L = lambda r, g, b: tuple((x / 255) ** 2.2 for x in (r, g, b))
def define(name, team):
    """-> (kulay, roughness, metallic, height, taas ng bump sa metro)"""
    n = N(mat(name)); P = n.pos; x, y, z = n.xyz(); cav = n.ramp(n.ao(.035), .35, .95); grit = n.noise(38, 6, .62); big = n.noise(5, 4); fine = n.noise(900, 2); dust = L(134, 116, 90)
    def fabric(c, rough=.88, h=None, bs=.0006, dirt=.35, low=True, fade=.25):
        c = n.mix(fade, c, n.mix(n.ramp(big, .35, .65), (.72, .72, .72), (1.2, 1.18, 1.12)), "MULTIPLY"); c = n.mix(n.ramp(cav, 0, 1, .55, 0), c, (.10, .09, .07), "MULTIPLY"); d = n.math("MULTIPLY", n.ramp(grit, .48, .72), dirt)
        if low: d = n.math("MAXIMUM", d, n.math("MULTIPLY", n.ramp(z, .5, .02, 0, .8), n.ramp(grit, .30, .62)))
        c = n.mix(d, c, dust); c = n.mix(n.ramp(fine, .3, .7, 0, .22), c, (.45, .45, .45), "MULTIPLY"); return c, rough, 0., h if h is not None else fine, bs
    def grid(p, w, a, b=.06):  # guhit bawat w metro
        q = n.math("FRACT", n.math("DIVIDE", p, w)); return n.ramp(q, a, a + b)
    if name == "camo":
        c = n.box(f"/tmp/camo_{'a' if team == 'alpha' else 'b'}.png", .95 if team == "alpha" else .85); rip = n.math("ADD", n.math("MULTIPLY", n.math("ADD", grid(x, .0062, .86), grid(z, .0062, .86)), .5), n.math("MULTIPLY", fine, .7)); return fabric(c, .9, rip, .00035)
    if name in ("molle", "molle_b", "strap", "strap_b", "strap_o", "nylon_dark", "headset"):
        base = dict(molle=L(96, 92, 66), molle_b=L(46, 45, 44), strap=L(84, 80, 56), strap_b=L(36, 35, 34), strap_o=L(176, 66, 22), nylon_dark=L(34, 34, 33), headset=L(78, 80, 60) if team == "alpha" else L(52, 50, 46))[name]; weave = n.math("MULTIPLY", n.noise(1500, 1), .5); h = weave
        if name.startswith("molle"):
            q = n.math("FRACT", n.math("DIVIDE", n.math("ADD", z, .012), .0385)); band = n.math("MULTIPLY", n.ramp(q, .02, .07), n.ramp(q, .66, .61)); st = n.math("ABSOLUTE", n.math("SUBTRACT", n.math("FRACT", n.math("DIVIDE", x, .038)), .5)); tack = n.ramp(st, .485, .46); h = n.math("ADD", n.math("MULTIPLY", band, n.math("ADD", n.math("MULTIPLY", tack, .7), .9)), n.math("MULTIPLY", weave, .35)); c = n.mix(n.math("MULTIPLY", band, .28), base, (1.5, 1.45, 1.35), "MULTIPLY"); c = n.mix(n.math("MULTIPLY", n.math("SUBTRACT", 1., tack), n.math("MULTIPLY", band, .5)), c, (.35, .35, .35), "MULTIPLY"); return fabric(c, .86, h, .0016, .30, False)
        if name.startswith("strap"): h = n.math("ADD", weave, n.math("MULTIPLY", grid(n.math("ADD", x, z), .0022, .5, .3), .4))
        if name == "headset": return n.mix(n.math("MULTIPLY", n.edge(), .5), base, L(120, 114, 96)), n.ramp(grit, .3, .7, .55, .75), 0., grit, .0002
        return fabric(n.mix(n.math("MULTIPLY", n.edge(), .35), base, L(150, 140, 118)), .84, h, .0005, .25, False)
    if name in ("cover", "cover_b"): return fabric(n.box("/tmp/camo_a.png", .8), .9, n.math("ADD", n.math("MULTIPLY", n.noise(26, 3), 6.), fine), .0009, .25, False)
    if name in ("gaiter", "shemagh"):
        if name == "gaiter": return fabric(L(88, 84, 62), .95, n.math("ADD", grid(z, .003, .5, .3), fine), .0005, .2, False)
        ck = n.math("MULTIPLY", grid(n.math("ADD", x, n.math("MULTIPLY", z, .35)), .021, .55, .05), grid(n.math("SUBTRACT", z, n.math("MULTIPLY", x, .35)), .021, .55, .05)); return fabric(n.mix(ck, L(150, 128, 94), L(58, 48, 38)), .96, n.math("ADD", n.noise(1100, 1), n.math("MULTIPLY", ck, .4)), .0009, .25, False)
    if name == "hat": return fabric(n.mix(.35, n.img(glob_hat()), L(150, 126, 92), "MIX"), .92, fine, .0004, .25, False)
    if name == "glove": pl = n.noise(260, 3); return fabric(n.mix(n.ramp(n.noise(14, 2), .45, .55), L(92, 82, 60) if team == "alpha" else L(48, 46, 43), L(74, 66, 50) if team == "alpha" else L(38, 37, 35)), .78, n.math("ADD", pl, fine), .0007, .45, False)
    if name == "boot": return fabric(n.mix(n.math("MULTIPLY", n.edge(), .5), L(112, 86, 56), L(170, 146, 110)), .72, n.math("ADD", n.noise(420, 3), n.math("MULTIPLY", n.noise(60, 4), 1.4)), .0011, .5)
    if name == "lace": return fabric(L(70, 58, 40), .9)
    if name in ("polymer", "rubber", "metal_k"):
        c = dict(polymer=L(40, 39, 37), rubber=L(27, 27, 28), metal_k=L(60, 60, 62))[name]; e = n.math("MULTIPLY", n.edge(), n.ramp(grit, .35, .6)); c = n.mix(e, c, L(104, 100, 92) if name != "rubber" else L(66, 62, 56)); c = n.mix(n.math("MULTIPLY", n.ramp(grit, .52, .75), .35 if name != "rubber" else .6), c, dust)
        return n.mix(n.ramp(cav, 0, 1, .4, 0), c, (.2, .18, .15), "MULTIPLY"), n.ramp(grit, .3, .7, .42 if name != "rubber" else .7, .66 if name != "rubber" else .9), .85 if name == "metal_k" else 0., n.noise(700, 2), .00025
    if name in ("lens", "lens_b"): return L(16, 18, 22) if name == "lens" else L(30, 20, 12), .06, 0., None, 0
    if name in ("patch_a", "patch_b"): # guhit-guhit na sagisag
        q = n.ramp(n.math("FRACT", n.math("DIVIDE", z, .012)), .5, .56); return fabric(n.mix(q, L(60, 84, 60) if name == "patch_a" else L(140, 46, 34), L(150, 146, 120)), .9, q, .0006, .2, False)
    if name == "eye": return n.img(SKIN + "eyes_brown.png"), .06, 0., None, 0
    if name == "skin":
        c = n.img(SKIN + ("skin_young_asian_male.jpg" if team == "alpha" else "skin_middleage_asian_male.jpg")); c = n.mix(1., c, (.80, .72, .66), "MULTIPLY"); b = BODY[0]; e = b.j["eye.R"][0]; ax = n.math("ABSOLUTE", x)
        # balbas (tuldok) at kilay
        hair = n.noise(2600, 1); low = n.math("MULTIPLY", n.ramp(z, e.z - .052, e.z - .072), n.ramp(y, .045, .08)); low = n.math("MULTIPLY", low, n.ramp(n.noise(30, 3), .2, .5)); c = n.mix(n.math("MULTIPLY", low, n.ramp(hair, .45, .62, .28, .8)), c, L(50, 40, 34))
        arc = n.math("ADD", e.z + .0205, n.math("MULTIPLY", n.math("ABSOLUTE", n.math("SUBTRACT", ax, .040)), -.32)); br = n.math("MULTIPLY", n.ramp(n.math("ABSOLUTE", n.math("SUBTRACT", z, arc)), .0062, .0015), n.math("MULTIPLY", n.ramp(ax, .012, .018), n.ramp(ax, .062, .050))); c = n.mix(n.math("MULTIPLY", br, n.ramp(n.noise(1500, 2), .35, .55, .35, .95)), c, L(26, 20, 17))
        c = n.mix(n.ramp(n.noise(60, 4), .4, .7, 0, .18), c, L(150, 82, 66)); c = n.mix(n.ramp(n.ao(.03), .3, .95, .55, 0), c, (.42, .24, .18), "MULTIPLY"); c = n.mix(n.math("MULTIPLY", n.ramp(grit, .56, .78), .35), c, L(96, 78, 60)); return c, n.ramp(n.noise(90, 5), .3, .7, .38, .62), 0., n.math("ADD", n.noise(900, 3), n.math("MULTIPLY", n.noise(240, 3), .8)), .0005
    raise SystemExit(name)
def glob_hat(): import glob; return sorted(glob.glob(SRC + "/polyhaven-models-*/fishermans_hat/1k/textures/*diff*"))[0]
BODY = []
def bake_maps(hi, low, res, name, defs, ext=.006, final=None):
    """Isa-isang channel sa pamamagitan ng Emission; normal mula sa Principled."""
    S = bpy.context.scene; S.render.engine = "CYCLES"; S.cycles.device = "CPU"; S.render.bake.use_selected_to_active = True; S.render.bake.cage_extrusion = ext; S.render.bake.max_ray_distance = ext * 2.2; S.render.bake.margin = 6; S.cycles.use_adaptive_sampling = False; img = bpy.data.images.new("b", res, res, float_buffer=True); lm = low.data.materials[0]; lm.use_nodes = True; t = lm.node_tree.nodes.new("ShaderNodeTexImage"); t.image = img; lm.node_tree.nodes.active = t; R = {}
    def wire(ch):
        for m, (c, r, me, h, bs) in defs.items():
            nt = mat(m).node_tree; o = next(q for q in nt.nodes if q.type == "OUTPUT_MATERIAL").inputs[0]
            if ch == "n":
                b = nt.nodes.new("ShaderNodeBsdfPrincipled"); nt.links.new(b.outputs[0], o)
                if h is not None: u = nt.nodes.new("ShaderNodeBump"); u.inputs["Distance"].default_value = bs; u.inputs["Strength"].default_value = 1; nt.links.new(h, u.inputs["Height"]); nt.links.new(u.outputs[0], b.inputs["Normal"])
            else:
                e = nt.nodes.new("ShaderNodeEmission"); v = dict(c=c, r=r, m=me)[ch]; nt.links.new(e.outputs[0], o)
                if hasattr(v, "links"): nt.links.new(v, e.inputs[0])
                else: e.inputs[0].default_value = (*v, 1) if isinstance(v, tuple) else (v, v, v, 1)
    bpy.ops.object.select_all(action="DESELECT"); hi.select_set(True); low.select_set(True); bpy.context.view_layer.objects.active = low
    for ch, spp, ty in (("c", 6, "EMIT"), ("r", 4, "EMIT"), ("m", 1, "EMIT"), ("n", 6, "NORMAL"), ("ao", 20, "AO")):
        t0 = time.time(); ch != "ao" and wire(ch); S.cycles.samples = spp; S.render.bake.use_clear = True
        if ch == "ao" and not S.world: S.world = bpy.data.worlds.new("w")
        if ch == "ao": S.world.light_settings.distance = .25
        bpy.ops.object.bake(type=ty); a = np.empty(res * res * 4, np.float32); img.pixels.foreach_get(a); R[ch] = a.reshape(res, res, 4)[::-1, :, :3].astype(np.float16); del a; print("  bake", name, ch, round(time.time() - t0), "s", flush=True)
    lm.node_tree.nodes.remove(t); bpy.data.images.remove(img); fill_and_save(R, name, res)
def fill_and_save(R, name, res, ns=1.):
    """Punan ang mga pixel na walang laman mula sa pinakamalapit na katabi, tapos i-save ang tatlong mapa."""
    from scipy.ndimage import distance_transform_edt as edt; bad = (R["c"].max(-1) <= 0) | (R["n"].max(-1) <= 0); ix = edt(bad, return_distances=False, return_indices=True)
    for k in R: R[k] = R[k][ix[0], ix[1]]
    del ix, bad; T = ROOT + "/assets/textures/"; w = lambda f, a, q, sub=0x221111: cv2.imwrite(T + f, (np.clip(a, 0, 1)[..., ::-1] * 255 + .5).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, q, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, sub]); F = lambda k: R[k].astype(np.float32)
    c = np.clip(F("c"), 0, 1); c = np.where(c < .0031308, c * 12.92, 1.055 * np.maximum(c, 1e-6) ** (1 / 2.4) - .055); w(f"{name}_c.jpg", c, 91); del c; w(f"{name}_n.jpg", F("n"), 88, 0x111111); o = np.dstack([cv2.GaussianBlur(F("ao")[..., 0], (0, 0), 1.2), F("r")[..., 0], F("m")[..., 0]]); w(f"{name}_orm.jpg", cv2.resize(o, (res // 2, res // 2), interpolation=cv2.INTER_AREA), 88)
def unwrap(o, boost=None, margin=.0016):
    """Isang atlas; boost = {material: laki}"""
    while o.data.uv_layers: o.data.uv_layers.remove(o.data.uv_layers[0])
    o.data.uv_layers.new(name="UVMap"); bpy.ops.object.select_all(action="DESELECT"); o.select_set(True); bpy.context.view_layer.objects.active = o; bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=0, area_weight=.4, scale_to_bounds=False); bpy.ops.object.mode_set(mode="OBJECT")
    uv = o.data.uv_layers[0].data; names = [m.name for m in o.data.materials]
    for p in o.data.polygons:
        k = (boost or {}).get(names[p.material_index], 1)
        if k != 1:
            for i in p.loop_indices: uv[i].uv = uv[i].uv * k
    bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.uv.select_all(action="SELECT"); bpy.ops.uv.pack_islands(rotate=True, margin=margin, scale=True); bpy.ops.object.mode_set(mode="OBJECT")
def dup(o): q = o.copy(); q.data = o.data.copy(); bpy.context.scene.collection.objects.link(q); return q
def weights(low, b, B):
    """Damit at bota: weights ng MakeHuman mula sa pinakamalapit na balat; gamit: isang buto."""
    sk = b.skin; T = bvh(sk); gi = {g.index: g.name for g in sk.vertex_groups}; vw = [[(gi[g.group], g.weight) for g in v.groups] for v in sk.data.vertices]; return T, vw
def build(team, res=4096):
    t0 = time.time(); reset(); subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), "camo.py")], check=True); b = Body(); BODY[:] = [b]; B = bones16(b.j); cloth = uniform(b); parts = boots(b) + gloves(b) + vest(b, cloth, team) + headgear(b, cloth, team); cloth["bone"] = "@cloth"; print("mga bahagi", len(parts), round(time.time() - t0), "s", flush=True)
    ez = b.j["eye.R"][0].z; nz = b.j["neck01"][0].z; sk0 = dup(b.skin); hd = b.skin; full = sk0; bm = bmesh.new(); bm.from_mesh(hd.data); bmesh.ops.delete(bm, geom=[v for v in bm.verts if v.co.z < nz - .06 or abs(v.co.x) > .2 or v.co.z > ez + (.056 if team == "alpha" else .060)], context="VERTS"); bm.to_mesh(hd.data); bm.free(); hd["bone"] = "@head"; [bone(e, "head") for e in b.eyes]; parts += [hd, cloth, *b.eyes]
    # weights mula sa buong katawan
    T = bvh(full); gi = {g.index: g.name for g in full.vertex_groups}; me = full.data
    def skinw(p):
        q = T.find_nearest(p); f = me.polygons[q[2]]; W = {}; tot = 0
        for i in f.vertices:
            k = 1 / (1e-4 + (me.vertices[i].co - q[0]).length); tot += k
            for g in me.vertices[i].groups:
                for n16, r in bone16(gi[g.group]): W[n16] = W.get(n16, 0) + g.weight * k * r
        return {a: x / tot for a, x in W.items()}
    lows = []; BUD = dict(camo=8500, skin=4600, boot=900, glove=1300, shemagh=2200, gaiter=600, hat=3200, cover=1100, molle=420, molle_b=420)
    for o in parts:
        if not o.vertex_groups or o["bone"][:1] != "@": o.vertex_groups.clear()
        l = dup(o); n = o.data.materials[0].name; t = sum(len(p.vertices) - 2 for p in l.data.polygons); big = o is cloth; decimate(l, (BUD["camo"] if big else 260) if n == "camo" else BUD.get(n, 9999) if n not in ("molle", "molle_b") else max(90, int(t * .55)) if n not in BUD else max(80, int(t * .38))) if n in BUD else decimate(l, max(30, int(t * .42))); bn = o["bone"]; l.vertex_groups.clear(); G = {k: l.vertex_groups.new(name=k) for k in B}
        if bn[:1] != "@": G[bn].add(range(len(l.data.vertices)), 1, "REPLACE")
        else:
            for v in l.data.vertices:
                W = skinw(v.co)
                if bn == "@leg": W = {k: x for k, x in W.items() if k[:4] in ("shin", "foot")}
                if bn in ("@head", "@neck"): W = {k: x for k, x in W.items() if k in ("head", "chest")}
                if bn == "@cloth": W = {k: x for k, x in W.items() if k != "head"}
                W = sorted(W.items(), key=lambda q: -q[1])[:4] or [("chest", 1.)]; s = sum(x for _, x in W) or 1
                for k, x in W: G[k].add([v.index], x / s, "REPLACE")
        lows.append(l)
    bpy.data.objects.remove(full); hi = join(parts, "hi"); low = join(lows, "soldier"); hi.modifiers.clear(); low.modifiers.clear()
    bm = bmesh.new(); bm.from_mesh(low.data); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(low.data); bm.free(); print(team, "low", len(low.data.polygons), "hi", len(hi.data.polygons), flush=True)
    unwrap(low, dict(skin=1.7, eye=1.5, lens=1.3, lens_b=1.3, glove=1.15)); hi_m = [m.name for m in hi.data.materials]; defs = {n: define(n, team) for n in hi_m}
    low.data.materials.clear(); low.data.materials.append(mat(f"soldier_{team}")); [setattr(p, "material_index", 0) for p in low.data.polygons]; shade(low, 180); R = bake_maps(hi, low, res, f"soldier_{team}", defs)
    bpy.data.objects.remove(hi); arm = bpy.data.armatures.new("rig"); rig = bpy.data.objects.new("rig", arm); bpy.context.scene.collection.objects.link(rig); bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode="EDIT")
    for n, (a, e, p) in B.items(): eb = arm.edit_bones.new(n); eb.head, eb.tail = a, e; p and setattr(eb, "parent", arm.edit_bones[p])
    bpy.ops.object.mode_set(mode="OBJECT"); low.parent = rig; md = low.modifiers.new("arm", "ARMATURE"); md.object = rig; export(f"{MODELS}/soldier_{team}.glb", [rig, low], export_apply=False)
    # para sa soldiers.rs: direksyon ng mga daliri at palad sa rest pose (Bevy axes)
    q = lambda v: (round(v.x, 4), round(v.z, 4), round(-v.y, 4))
    for L in "RL": w, a, e = b.j[f"wrist.{L}"][0], b.j[f"finger3-1.{L}"][0], b.j[f"finger2-1.{L}"][0] - b.j[f"finger5-1.{L}"][0]; print("KAMAY", L, "daliri", q((a - w).normalized()), "hintuturo-hinliliit", q(e.normalized()), "likod", q(b.back(L)), "haba", round((a - w).length, 4))
    print("tapos", team, round(time.time() - t0), "s", flush=True); return low
if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if not x.isdigit()] or ["alpha", "bravo"]; r = [int(x) for x in sys.argv[1:] if x.isdigit()] or [4096]
    for t in a: build(t, r[0])
