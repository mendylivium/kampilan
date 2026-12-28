"""Halaman na na-render mula sa mga scan ng Poly Haven (CC0) papunta sa itaas na hanay ng foliage.png (damo, damo, dahon ng puno, baging).
Ang ibabang hanay (niyog, saging) ay galing sa tools/texgen/decals.py. Takbo: KMP_SRC=... python3 tools/photo/foliage.py"""
import sys, os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "blender"))
from common import *; import glob, random, numpy as np, cv2
SRC = os.environ.get("KMP_SRC", os.path.expanduser("~/kampilan-src")); R = random.Random(3); from mathutils import noise as _n; NZ = _n.noise; OUT = ROOT + "/assets/textures/foliage.png"; Z = 1024
def scene(): reset(); S = bpy.context.scene; S.render.engine = "CYCLES"; S.cycles.samples = 24; S.render.film_transparent = True; S.cycles.transparent_max_bounces = 48; S.render.resolution_x = S.render.resolution_y = Z; S.view_settings.view_transform = "Standard"; S.render.image_settings.color_mode = "RGBA"; return S
def imp(m):
    b = set(bpy.data.objects); bpy.ops.import_scene.gltf(filepath=sorted(glob.glob(f"{SRC}/polyhaven-models-*/{m}/1k/*.gltf"))[0]); r = [o for o in bpy.data.objects if o not in b and o.type == "MESH"]
    for o in r:
        o.data = o.data.copy(); o.data.transform(o.matrix_world); o.matrix_world = Matrix.Identity(4); c = [v.co for v in o.data.vertices]; o.data.transform(Matrix.Translation((-(min(v.x for v in c) + max(v.x for v in c)) / 2, -(min(v.y for v in c) + max(v.y for v in c)) / 2, -min(v.z for v in c)))); o.hide_render = True
    return {o.name.split(".")[0]: o for o in r}
def inst(o, m): q = bpy.data.objects.new("i", o.data); q.matrix_world = m; bpy.context.scene.collection.objects.link(q); return q
def shoot(S, name, w, cz):
    """Albedo x AO lang (walang araw) para pantay ang ilaw sa laro."""
    for m in bpy.data.materials:
        if not m.node_tree: continue
        nt = m.node_tree; bs = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if not bs: continue
        e = nt.nodes.new("ShaderNodeEmission"); ao = nt.nodes.new("ShaderNodeAmbientOcclusion"); ao.inputs["Distance"].default_value = .12; ao.samples = 8; mx = nt.nodes.new("ShaderNodeVectorMath"); mx.operation = "MULTIPLY"; l = bs.inputs["Base Color"].links
        if l: nt.links.new(l[0].from_socket, mx.inputs[0])
        else: mx.inputs[0].default_value = bs.inputs["Base Color"].default_value[:3]
        nt.links.new(ao.outputs["AO"], mx.inputs[1]); nt.links.new(mx.outputs[0], e.inputs[0]); ot = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL").inputs[0]; nt.links.new(e.outputs[0], ot)
        if l:   # itim ang labas ng dahon sa JPG: gawing alpha
            ln = nt.nodes.new("ShaderNodeVectorMath"); ln.operation = "LENGTH"; nt.links.new(l[0].from_socket, ln.inputs[0]); gt = nt.nodes.new("ShaderNodeMath"); gt.operation = "GREATER_THAN"; gt.inputs[1].default_value = .035; nt.links.new(ln.outputs["Value"], gt.inputs[0]); tr = nt.nodes.new("ShaderNodeBsdfTransparent"); ms = nt.nodes.new("ShaderNodeMixShader"); nt.links.new(gt.outputs[0], ms.inputs[0]); nt.links.new(tr.outputs[0], ms.inputs[1]); nt.links.new(e.outputs[0], ms.inputs[2]); nt.links.new(ms.outputs[0], ot)
    c = bpy.data.cameras.new("c"); c.type = "ORTHO"; c.ortho_scale = w; co = bpy.data.objects.new("c", c); co.location = (0, -20, cz); co.rotation_euler = (math.pi / 2, 0, 0); S.collection.objects.link(co); S.camera = co; S.render.filepath = f"/tmp/fol_{name}.png"; bpy.ops.render.render(write_still=True)
    a = cv2.imread(S.render.filepath, cv2.IMREAD_UNCHANGED).astype(np.float32) / 255; al = a[..., 3:]; rgb = a[..., :3]
    for _ in range(40):   # palawakin ang kulay sa labas ng gilid para walang itim na halo
        k = cv2.blur(np.dstack([rgb * al, al]), (5, 5)); rgb = np.where(al > .02, rgb, k[..., :3] / np.maximum(k[..., 3:], 1e-4)); al = np.maximum(al, (k[..., 3:] > 1e-3) * .03)
    r = np.dstack([rgb, a[..., 3]]); r = cv2.resize(r, (512, 512), interpolation=cv2.INTER_AREA); print(name, "takip", float((r[..., 3] > .4).mean()), r[r[..., 3] > .5][:, :3].mean(0)); return r
def tufts(S, model, n, w, lo, hi, pick=None, spread=.42):
    P = [o for k, o in imp(model).items() if not pick or pick(k)]
    for i in range(n): inst(R.choice(P), Matrix.Translation((R.gauss(0, 1) * w * spread * .5, R.uniform(-.3, .3), -.005)) @ Matrix.Rotation(R.random() * 6.28, 4, "Z") @ Matrix.Scale(R.uniform(lo, hi), 4))
cells = []
S = scene(); tufts(S, "grass_medium_02", 20, .75, 1.1, 1.75, lambda k: k[-1] in "cde"); cells.append(shoot(S, "damo", .75, .375))
S = scene(); tufts(S, "grass_medium_01", 26, .5, .9, 1.5, lambda k: "tall" in k or "mid" in k); tufts(S, "weed_plant_02", 10, .5, 1.6, 2.6); cells.append(shoot(S, "ligaw", .5, .25))
S = scene(); T = list(imp("tree_small_02").values())[0]; keep = [i for i, m in enumerate(T.data.materials) if "leaves" in m.name]; bm = bmesh.new(); bm.from_mesh(T.data)
bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index not in keep], context="FACES"); zs = [v.co for v in bm.verts]; c = sum(zs[::97], Vector()) / len(zs[::97]); print("gitna", c, len(bm.faces))
bmesh.ops.delete(bm, geom=[f for f in bm.faces if (lambda d: math.hypot(d.x, d.z) > .47 + .22 * NZ(Vector((d.x * 5, 0, d.z * 5))) + .16 * NZ(Vector((d.x * 17, 3, d.z * 17))) or abs(d.y) > .8)(f.calc_center_median() - c)], context="FACES"); bm.to_mesh(T.data); bm.free(); inst(T, Matrix.Translation((-c.x, -c.y, -c.z))); cells.append(shoot(S, "dahon", 1.3, 0))
S = scene(); P = list(imp("shrub_04").values()) + list(imp("weed_plant_02").values())
for i in range(190):
    x = R.uniform(-.92, .92); L = .55 + .45 * math.sin(x * 9) * math.sin(x * 4 + 1); z = 1 - R.random() ** 1.25 * 2 * L; inst(R.choice(P), Matrix.Translation((x, R.uniform(-.1, .1), z)) @ Matrix.Rotation(R.uniform(-.5, .5), 4, "Y") @ Matrix.Rotation(math.pi + R.uniform(-.4, .4), 4, "X") @ Matrix.Rotation(R.uniform(-.8, .8), 4, "Z") @ Matrix.Scale(R.uniform(1.0, 1.9), 4))
cells.append(shoot(S, "baging", 2., 0))
im = cv2.imread(OUT, cv2.IMREAD_UNCHANGED)
for i, c in enumerate(cells): im[:512, i * 512:(i + 1) * 512] = (np.clip(c, 0, 1) * 255).astype(np.uint8)
im0 = cv2.imread(os.path.join(ROOT, "tools/photo/ibaba.png"), cv2.IMREAD_UNCHANGED); q = im0[..., :3].astype(np.float32) / 255; g = q.mean(-1, keepdims=True); nz = cv2.resize(np.random.default_rng(2).random((32, 128), np.float32), (2048, 512), interpolation=cv2.INTER_CUBIC)[..., None]; fine = cv2.GaussianBlur(np.random.default_rng(3).random((512, 2048), np.float32), (0, 0), 1.2)[..., None] - .5
q = (g + (q - g) * .62) * (.62 + .3 * nz) * (1 + fine * .9); q = q + np.clip(nz - .72, 0, 1) * np.array([.02, .09, .11]) ; im[512:, :, :3] = (np.clip(q, 0, 1) * 255).astype(np.uint8); im[512:, :, 3] = im0[..., 3]
cv2.imwrite(OUT, im); b = np.full(im.shape[:2] + (3,), 120, np.float32); a = im[..., 3:] / 255.; cv2.imwrite("/tmp/fol.jpg", (im[..., :3] * a + b * (1 - a)).astype(np.uint8))
