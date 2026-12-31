"""Magaang bersyon ng bawat baril (<pangalan>_lo.glb) para sa hawak ng iba at sa mga nasa lupa. Takbo: python3 lowguns.py [tris]"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *
A_ = sys.argv[1:]; T = next((int(x) for x in A_ if x.isdigit()), 4200)
for g in [x for x in A_ if not x.isdigit()] or "ar4 rk7 sm9 lr7 p12 vk12 mg5 dm14 au5 k30 s38 bolo frag smoke balisong molotov rpg mortar c4 trip remote".split():
    reset(); bpy.ops.import_scene.gltf(filepath=f"{MODELS}/{g}.glb"); L = [o for o in bpy.data.objects if o.type == "MESH"]; mag = next((o for o in L if o.name.split(".")[0] == "mag"), None); out = []
    for o, share in ((next(o for o in L if o != mag), 1.), (mag, .15)):
        if o is None: continue
        m = o.matrix_world.copy(); o.parent = None; o.matrix_world = m; bpy.context.view_layer.objects.active = o; bpy.ops.object.select_all(action="DESELECT"); o.select_set(True); bpy.ops.object.transform_apply(location=o != mag, rotation=True, scale=True)
        bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT"); bpy.ops.mesh.remove_doubles(threshold=1e-5); bpy.ops.object.mode_set(mode="OBJECT"); n = sum(len(p.vertices) - 2 for p in o.data.polygons)
        if g == "kal50":   # walang poste: nasa tanke ito
            bm = bmesh.new(); bm.from_mesh(o.data); left = set(bm.verts); kill = []
            while left:
                st = [left.pop()]; isl = []
                while st:
                    v = st.pop(); isl.append(v)
                    for e in v.link_edges:
                        w = e.other_vert(v)
                        if w in left: left.discard(w); st.append(w)
                if min(v.co.z for v in isl) < -.17 and abs(sum(v.co.y for v in isl) / len(isl) - .173) < .012 and abs(sum(v.co.x for v in isl) / len(isl)) < .01: kill += isl
            bmesh.ops.delete(bm, geom=kill, context="VERTS"); bm.to_mesh(o.data); bm.free()
        if n > T * share: d = o.modifiers.new("d", "DECIMATE"); d.ratio = T * share / n; apply_mods(o)
        o.name = o.data.name = "mag" if o == mag else "body"; out.append(o)
    [bpy.data.objects.remove(o) for o in list(bpy.data.objects) if o not in out]; export(f"{MODELS}/{g}_lo.glb", out); print("LO", g, [sum(len(p.vertices) - 2 for p in o.data.polygons) for o in out], flush=True)
