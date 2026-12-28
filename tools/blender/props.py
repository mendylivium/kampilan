"""Mga na-scan na props ng Poly Haven (CC0). Isinasama sa mapa; ang textures ay napupunta sa assets/textures/p_*.jpg."""
import sys, os, json, glob, re; sys.path.insert(0, os.path.dirname(__file__))
from common import *
SRC = os.environ.get("KMP_SRC", os.path.expanduser("~/kampilan-src")); TEXD = ROOT + "/assets/textures/"
_scene, _cache, USED = {}, {}, set()
TWEAK = dict(p_factory_brick=(.72, .46, (1, .96, .93)), p_urban_apartments_plaster=(.40, .80, (1, .98, .92)), p_urban_apartments_trim_01=(.4, .8, (1, 1, 1)), p_factory_trim_01=(.5, .8, (1, 1, 1)))   # saturation, liwanag, tint
def key(n): return "p_" + re.sub(r"[^a-z0-9]+", "_", n.split(".")[0].lower().replace("modular_", "").replace("_facade", ""))
def textures(gltf):
    import cv2, numpy as np
    g = json.load(open(gltf)); d = os.path.dirname(gltf)
    for m in g["materials"]:
        k = key(m["name"]); p = m.get("pbrMetallicRoughness", {}); T = lambda t: cv2.imread(os.path.join(d, g["images"][g["textures"][t["index"]]["source"]]["uri"])) if t else None
        c, n, a = T(p.get("baseColorTexture")), T(m.get("normalTexture")), T(p.get("metallicRoughnessTexture"))
        if c is None or n is None: continue
        if os.path.exists(TEXD + k + "_c.jpg"): continue
        if k in TWEAK:
            sa, ga, tint = TWEAK[k]; l = (c.astype(np.float32) / 255) ** 2.2; y = l.mean(-1, keepdims=True); c = (np.clip((y + (l - y) * sa) * ga * np.array(tint[::-1]), 0, 1) ** (1 / 2.2) * 255).astype(np.uint8)
        if a is None: a = np.dstack([c[..., 0] * 0, c[..., 0] * 0 + 160, c[..., 0] * 0 + 255]).astype(np.uint8)
        res = 512 if min(c.shape[0], 1024) < 1024 else 1024
        for s, i, q in (("c", c, 88), ("n", n, 88), ("orm", a, 84)): cv2.imwrite(f"{TEXD}{k}_{s}.jpg", cv2.resize(i, (res, res), interpolation=cv2.INTER_AREA), [cv2.IMWRITE_JPEG_QUALITY, q, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, 0x111111 if s == "n" else 0x221111])
def _import(model):
    if model in _scene: return _scene[model]
    f = sorted(glob.glob(f"{SRC}/polyhaven-models-*/{model}/*k/{model}_*k.gltf")); assert f, model; before = set(bpy.data.objects); textures(f[0])
    bpy.ops.import_scene.gltf(filepath=f[0]); new = [o for o in bpy.data.objects if o not in before]; r = {}
    for o in new:
        if o.type != "MESH": continue
        me = o.data.copy(); me.transform(o.matrix_world)
        for i, m in enumerate(me.materials):
            n = m.name; k = "pane" if "glass" in n or "bulb" in n else key(n); USED.add(k); me.materials[i] = mat(k)
        while len(me.uv_layers) > 1: me.uv_layers.remove(me.uv_layers[-1])
        if me.uv_layers: me.uv_layers[0].name = "UVMap"
        for c in list(me.color_attributes): me.color_attributes.remove(c)
        r[o.name.split(".")[0]] = (me, o.matrix_world.translation.copy())
    for o in new: bpy.data.objects.remove(o)
    _scene[model] = r; return r
def lib(model, pick=None, tris=None, center=True, planar=False, name=None):
    """Isang mesh: mga bahaging pumapasa sa pick, nakasentro sa xy, nakatuntong sa z=0."""
    k = (model, name or getattr(pick, "__name__", str(pick)) + str(id(pick)) * (pick is not None and name is None), tris)
    if k in _cache: return _cache[k]
    bm = bmesh.new(); mats = []
    for n, (me, t) in _import(model).items():
        if pick and not pick(n): continue
        m2 = me.copy(); 
        if not center: m2.transform(Matrix.Translation(-t))
        off = {}
        for i, m in enumerate(m2.materials):
            if m not in mats: mats.append(m)
            off[i] = mats.index(m)
        for p in m2.polygons: p.material_index = off[p.material_index]
        bm.from_mesh(m2)
    assert mats, (model, name)
    if planar: bmesh.ops.dissolve_limit(bm, angle_limit=.02, verts=bm.verts, edges=bm.edges, delimit={"UV", "MATERIAL"}); bmesh.ops.triangulate(bm, faces=bm.faces)
    me = bpy.data.meshes.new(model); bm.to_mesh(me); bm.free(); [me.materials.append(m) for m in mats]
    if center: xs = [v.co for v in me.vertices]; me.transform(Matrix.Translation((-(min(v.x for v in xs) + max(v.x for v in xs)) / 2, -(min(v.y for v in xs) + max(v.y for v in xs)) / 2, -min(v.z for v in xs))))
    n = sum(len(p.vertices) - 2 for p in me.polygons)
    if tris and n > tris:
        o = bpy.data.objects.new("t", me); bpy.context.scene.collection.objects.link(o); d = o.modifiers.new("d", "DECIMATE"); d.ratio = tris / n; apply_mods(o); me = o.data; bpy.data.objects.remove(o)
    for p in me.polygons: p.use_smooth = True
    _cache[k] = me; return me
def put(me, pos, rot=0., scale=1., tilt=None):
    o = bpy.data.objects.new("prop", me.copy()); bpy.context.scene.collection.objects.link(o); s = scale if hasattr(scale, "__len__") else (scale,) * 3; o.data.transform(Matrix.Translation(pos) @ Matrix.Rotation(rot, 4, "Z") @ (Matrix.Rotation(tilt[0], 4, tilt[1]) if tilt else Matrix.Identity(4)) @ Matrix.Diagonal((*s, 1))); return o
def size(me): c = [v.co for v in me.vertices]; return Vector([max(q[i] for q in c) - min(q[i] for q in c) for i in range(3)])
def fit(me, want): d = size(me); return tuple(want[i] / d[i] for i in range(3))
def write_list():
    names = sorted(k for k in USED if k != "pane" and os.path.exists(TEXD + k + "_c.jpg")); open(TEXD + "props.txt", "w").write("\n".join(names) + "\n"); print("props materials", len(names), flush=True)
