"""Damit, buhok, sapatos at mata ng MakeHuman (CC0, ara3d-data) na isinusukat sa kahit anong hugis ng katawan."""
import sys, os; sys.path.insert(0, os.path.dirname(__file__))
from human import *; import gzip, functools
ARA = SRC + "/ara3d-data/assets/"; CAT = json.load(open(ARA + "catalog.json"))
@functools.lru_cache(None)
def pack(path):
    b = gzip.open(ARA + path).read(); n = int.from_bytes(b[4:8], "little"); h = json.loads(b[8:8 + n].decode().rstrip()); o = 8 + n; A = {}
    for a in h["arrays"]: A[a["name"]] = np.frombuffer(b, dtype=dict(Uint32Array="<u4", Float32Array="<f4", Uint16Array="<u2", Int16Array="<i2", Uint8Array="u1")[a["type"]], count=a["length"], offset=o + a["offset"])
    return h["meta"], A
def item(kind, id): return next(x for x in CAT[kind] if x["id"] == id)
def mhco(h): return np.stack([-h.co[:, 0], h.co[:, 2], h.co[:, 1]], 1)   # pabalik sa axes ng MakeHuman (y pataas)
def fit(h, path, name, material, drop=None):
    """Isang proxy mesh na nakasukat sa Human `h`, may UV at weights na galing sa katawan. drop(face_index, gitna) -> bool"""
    m, A = pack(path); co = mhco(h); refs = A["refs"].reshape(-1, 3); w = A["weights"].reshape(-1, 3); of = A["offsets"].reshape(-1, 3)
    sc = np.array([abs(co[q[0], i] - co[q[1], i]) / q[2] if q else h.k for i, q in enumerate(m.get("scale") or [None] * 3)])
    p = (co[refs] * w[..., None]).sum(1) + of * sc; P = np.stack([-p[:, 0], p[:, 2], p[:, 1]], 1); sz = A["faceSizes"].astype(int); st = np.r_[0, np.cumsum(sz)]; fv, fu, uv = A["faceVerts"], A["faceUVs"], A["uvs"].reshape(-1, 2)
    F, U = [], []
    for i in range(len(sz)):
        f = fv[st[i]:st[i + 1]].tolist()
        if len(set(f)) < 3 or (drop and drop(i, P[f].mean(0))): continue
        F.append(f); U += uv[fu[st[i]:st[i + 1]]].tolist()
    me = bpy.data.meshes.new(name); me.from_pydata(P.tolist(), [], F); l = me.uv_layers.new(name="UVMap")
    if len(l.data) != len(U): raise SystemExit(f"uv {name}")
    l.data.foreach_set("uv", [x for u in U for x in u]); me.materials.append(mat(material)); [setattr(q, "use_smooth", True) for q in me.polygons]
    o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o); W = wmatrix(h); vw = [{} for _ in P]
    for i, (r, k) in enumerate(zip(refs, w)):
        for a, b in zip(r, k):
            if b > 0: 
                for n, x in W[a].items(): vw[i][n] = vw[i].get(n, 0) + x * b
    G = {}
    for i, d in enumerate(vw):
        t = sum(d.values()) or 1
        for n, x in d.items():
            if x / t > 1e-3: G.setdefault(n, o.vertex_groups.new(name=n) if n not in o.vertex_groups else o.vertex_groups[n]).add([i], x / t, "REPLACE")
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS"); bm.to_mesh(me); bm.free(); return o, set(A["deleteVerts"].tolist()) if "deleteVerts" in A else set()
def wmatrix(h):
    if not hasattr(h, "_w"):
        h._w = [{} for _ in h.co]
        for b, ws in h.w.items():
            for i, w in ws: h._w[i][b] = w
        # mga helper na walang weight: kunin sa pinakamalapit na balat
    return h._w
def simple(name, img=None, normal=None, color=None, rough=.8, alpha=False, tint=None):
    m = mat(name); m.use_nodes = True; t = m.node_tree; t.nodes.clear(); L = t.links.new; o = t.nodes.new("ShaderNodeOutputMaterial"); b = t.nodes.new("ShaderNodeBsdfPrincipled"); L(b.outputs[0], o.inputs[0]); b.inputs["Roughness"].default_value = rough
    if color: b.inputs[0].default_value = (*color, 1)
    if img:
        q = t.nodes.new("ShaderNodeTexImage"); q.image = bpy.data.images.load(ARA + "textures/" + img, check_existing=True); c = q.outputs[0]
        if tint: x = t.nodes.new("ShaderNodeMixRGB"); x.blend_type = "MULTIPLY"; x.inputs[0].default_value = 1; x.inputs[2].default_value = (*tint, 1); L(c, x.inputs[1]); c = x.outputs[0]
        L(c, b.inputs[0]); alpha and L(q.outputs[1], b.inputs["Alpha"])
    if normal: q = t.nodes.new("ShaderNodeTexImage"); q.image = bpy.data.images.load(ARA + "textures/" + normal, check_existing=True); q.image.colorspace_settings.name = "Non-Color"; n = t.nodes.new("ShaderNodeNormalMap"); L(q.outputs[0], n.inputs["Color"]); L(n.outputs[0], b.inputs["Normal"])
    return m
F_ = "macrodetails/"
MALE = {F_ + "asian-male-young": .7, F_ + "caucasian-male-young": .3, F_ + "universal-male-young-averagemuscle-averageweight": .55, F_ + "universal-male-young-maxmuscle-averageweight": .45, F_ + "proportions/male-young-averagemuscle-averageweight-idealproportions": .45}
FEMALE = {F_ + "asian-female-young": .65, F_ + "caucasian-female-young": .35, F_ + "universal-female-young-averagemuscle-averageweight": .75, F_ + "universal-female-young-maxmuscle-averageweight": .25, F_ + "proportions/female-young-averagemuscle-averageweight-idealproportions": .6}
