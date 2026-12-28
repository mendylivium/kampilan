"""Maliliit na tulong sa pagbuo ng mesh. Blender axes: +Y pasulong, +Z pataas (nagiging -Z pasulong sa Bevy)."""
import bpy, bmesh, math, os
from mathutils import Vector, Matrix
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
MODELS = os.path.join(ROOT, "assets", "models"); os.makedirs(MODELS, exist_ok=True)
# laki (metro) ng isang tile ng texture
TILE = dict(asphalt=3.6, floor=3.2, concrete=3, brick=1.05, plaster=3, corrugated=2, container=3, barrel=1.2, metal=1.5, rail=1.5, dirt=8, wood=1.0,
            gunwood=.3, camo_alpha=.75, camo_bravo=.75, nylon=.35, nylon_dark=.35, burlap=.5, gunmetal=.35, polymer=.3, leather=.2, dark=1, steel=1.2, bark=1.2, mountain=20, brass=.3, glass=1, lens=1)

def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
def mat(name):
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name); return m
def obj_from_bm(bm, name, material, smooth=38, uv=True):
    me = bpy.data.meshes.new(name); bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if uv: box_uv(bm, TILE.get(material.split(".")[0], 1))
    bm.to_mesh(me); bm.free(); me.materials.append(mat(material))
    for p in me.polygons: p.use_smooth = True
    me.set_sharp_from_angle(angle=math.radians(smooth))
    o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o); return o
def box_uv(bm, tile, off=(0, 0)):
    l = bm.loops.layers.uv.get("UVMap") or bm.loops.layers.uv.new("UVMap")
    for f in bm.faces:
        n = f.normal; a = max(range(3), key=lambda i: abs(n[i]))
        for lp in f.loops:
            c = lp.vert.co; u, v = ((c.y, c.z), (c.x, c.z), (c.x, c.y))[a]
            lp[l].uv = (u / tile + off[0], v / tile + off[1])
def plate(pts, w, material, x=0, bevel=.0015, seg=2, name="p"):
    """Side profile [(y,z)] na pinakapal sa X."""
    bm = bmesh.new(); vs = [bm.verts.new((x - w / 2, y, z)) for y, z in pts]; f = bm.faces.new(vs)
    r = bmesh.ops.extrude_face_region(bm, geom=[f]); bmesh.ops.translate(bm, vec=(w, 0, 0), verts=[v for v in r["geom"] if isinstance(v, bmesh.types.BMVert)])
    if bevel: bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel, segments=seg, profile=.6, affect="EDGES", clamp_overlap=True)
    return obj_from_bm(bm, name, material)
def box(a, b, material, bevel=.0015, seg=2, name="b"):
    bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1)
    s = [b[i] - a[i] for i in range(3)]; c = [(a[i] + b[i]) / 2 for i in range(3)]
    for v in bm.verts: v.co = Vector((v.co.x * s[0] + c[0], v.co.y * s[1] + c[1], v.co.z * s[2] + c[2]))
    if bevel: bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel, segments=seg, profile=.6, affect="EDGES", clamp_overlap=True)
    return obj_from_bm(bm, name, material)
def cyl(p0, p1, r, material, r2=None, seg=20, bevel=.001, name="c"):
    p0, p1 = Vector(p0), Vector(p1); d = p1 - p0; bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=seg, radius1=r, radius2=r if r2 is None else r2, depth=d.length)
    if bevel:
        e = [e for e in bm.edges if len(e.link_faces) == 2 and any(len(f.verts) > 4 for f in e.link_faces)]
        bmesh.ops.bevel(bm, geom=e, offset=bevel, segments=2, affect="EDGES", clamp_overlap=True)
    bmesh.ops.transform(bm, matrix=Matrix.Translation((p0 + p1) / 2) @ d.to_track_quat("Z", "Y").to_matrix().to_4x4(), verts=bm.verts)
    return obj_from_bm(bm, name, material)
def lathe(prof, material, seg=24, name="l", axis="Z"):
    """prof = [(r, taas)]"""
    bm = bmesh.new(); rings = []
    for r, h in prof: rings.append([bm.verts.new((r * math.cos(2 * math.pi * k / seg), r * math.sin(2 * math.pi * k / seg), h)) for k in range(seg)])
    for a, b in zip(rings, rings[1:]):
        for k in range(seg): bm.faces.new((a[k], a[(k + 1) % seg], b[(k + 1) % seg], b[k]))
    bm.faces.new(rings[0][::-1]); bm.faces.new(rings[-1])
    if axis == "Y": bmesh.ops.transform(bm, matrix=Matrix.Rotation(-math.pi / 2, 4, "X"), verts=bm.verts)
    return obj_from_bm(bm, name, material)
def join(objs, name, parent=None):
    objs = [o for o in objs if o]; bpy.ops.object.select_all(action="DESELECT")
    for o in objs: o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1: bpy.ops.object.join()
    o = bpy.context.view_layer.objects.active; o.name = o.data.name = name
    if parent: o.parent = parent
    return o
def empty(name, loc, parent=None):
    o = bpy.data.objects.new(name, None); o.location = loc; bpy.context.scene.collection.objects.link(o); o.parent = parent; return o
def apply_mods(o):
    dg = bpy.context.evaluated_depsgraph_get(); me = bpy.data.meshes.new_from_object(o.evaluated_get(dg)); o.modifiers.clear(); o.data = me
def bake_vertex_ao(objs, dist=.12, samples=24, floor=.45):
    """AO sa vertex colors: raycast lang sa BVH ng lahat ng object."""
    import random
    from mathutils.bvhtree import BVHTree
    vs, fs = [], []
    for o in objs:
        k = len(vs); vs += [o.matrix_world @ v.co for v in o.data.vertices]; fs += [[k + i for i in p.vertices] for p in o.data.polygons]
    t = BVHTree.FromPolygons(vs, fs); rnd = random.Random(1); dirs = []
    for _ in range(samples):
        while True:
            d = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1)))
            if .1 < d.length < 1: dirs.append(d.normalized()); break
    for o in objs:
        me = o.data; ca = me.color_attributes.new("Color", "FLOAT_COLOR", "POINT"); me.color_attributes.active_color = ca
        me.color_attributes.render_color_index = me.color_attributes.active_color_index
        for i, v in enumerate(me.vertices):
            p, n = o.matrix_world @ v.co, v.normal; h = 0
            for d in dirs:
                if d.dot(n) < 0: d = -d
                hit = t.ray_cast(p + n * dist * .02, d, dist)
                if hit[0] is not None: h += 1 - hit[3] / dist
            a = max(floor, 1 - 1.25 * h / samples); ca.data[i].color = (a, a, a, 1)
def colors(path):
    """Inilalagay ng exporter ang tunay na kulay sa COLOR_1; ilipat sa COLOR_0 na binabasa ng laro."""
    import json, struct
    b = open(path, "rb").read(); n = struct.unpack("<I", b[12:16])[0]; j = json.loads(b[20:20 + n]); hit = False
    for m in j.get("meshes", []):
        for p in m["primitives"]:
            if "COLOR_1" in p["attributes"]: p["attributes"]["COLOR_0"] = p["attributes"].pop("COLOR_1"); hit = True
    if hit: q = json.dumps(j, separators=(",", ":")).encode(); q += b" " * (-len(q) % 4); r = struct.pack("<I4s", len(q), b"JSON") + q + b[20 + n:]; open(path, "wb").write(b[:8] + struct.pack("<I", 12 + len(r)) + r)
def export(path, objs=None, **kw):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs or bpy.context.scene.objects: o.select_set(True)
    a = dict(filepath=path, export_format="GLB", use_selection=True, export_yup=True, export_tangents=True, export_animations=False, export_apply=True)
    a.update(kw); bpy.ops.export_scene.gltf(**a); colors(path); print("->", path, os.path.getsize(path) // 1024, "KB")

def grid_box(lo, hi, material, step=.8, name="g"):
    """Kahon na hinati sa maliliit na parisukat para may lugar ang vertex colors."""
    bm = bmesh.new(); s = [hi[i] - lo[i] for i in range(3)]
    for ax in range(3):
        u, v = [i for i in range(3) if i != ax]; nu, nv = max(1, round(s[u] / step)), max(1, round(s[v] / step))
        for side in (0, 1):
            g = []
            for i in range(nu + 1):
                r = []
                for j in range(nv + 1): c = [0, 0, 0]; c[ax] = (lo, hi)[side][ax]; c[u] = lo[u] + s[u] * i / nu; c[v] = lo[v] + s[v] * j / nv; r.append(bm.verts.new(c))
                g.append(r)
            flip = (side == 1) ^ (ax == 1)
            for i in range(nu):
                for j in range(nv): f = (g[i][j], g[i + 1][j], g[i + 1][j + 1], g[i][j + 1]); bm.faces.new(f if flip else f[::-1])
    me = bpy.data.meshes.new(name); bm.normal_update(); box_uv(bm, TILE.get(material, 1)); bm.to_mesh(me); bm.free(); me.materials.append(mat(material)); o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o); return o
