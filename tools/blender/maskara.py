"""Maskara ng balat (para sa subsurface scattering) sa asul na channel ng <pangalan>_orm.jpg: 1 = balat, 0 = damit.
Walang metal sa mga tauhan kaya libre ang channel. Hindi binabago ang ibang mapa. Takbo: KMP_SRC=... python3 maskara.py [pangalan ..]"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
def maskara(name, rs=1024):
    reset(); w, h, body, hair = assemble(name); [regroup(o) for o in body + hair]; B = skeleton(h); one = join(body, "body"); bm = bmesh.new(); bm.from_mesh(one.data); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(one.data); bm.free(); shade_(one)
    src = one.data.uv_layers[0]; src.name = "UVMap"; a = one.data.uv_layers.new(name="atlas"); a.active = True; atlas(one, B, h.bones["eye.R"][0][2]); S = bpy.context.scene; S.render.engine = "CYCLES"; S.cycles.device = "CPU"; S.cycles.samples = 1; S.render.bake.margin = 4; img = bpy.data.images.new("b", rs, rs, float_buffer=True)
    for m in one.data.materials:
        m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); o = nt.nodes.new("ShaderNodeOutputMaterial"); e = nt.nodes.new("ShaderNodeEmission"); k = 0. if m.name in ("outfit", "shoes", "eye") else 1.; e.inputs[0].default_value = (k, k, k, 1); nt.links.new(e.outputs[0], o.inputs[0]); t = nt.nodes.new("ShaderNodeTexImage"); t.image = img; nt.nodes.active = t
    print(name, [m.name for m in one.data.materials]); bpy.ops.object.select_all(action="DESELECT"); one.select_set(True); bpy.context.view_layer.objects.active = one; one.data.uv_layers.active = one.data.uv_layers["atlas"]; bpy.ops.object.bake(type="EMIT"); q = np.empty(rs * rs * 4, np.float32); img.pixels.foreach_get(q); q = q.reshape(rs, rs, 4)[::-1, :, 0]
    f = f"{ROOT}/assets/textures/{name}_orm.jpg"; o = cv2.imread(f); o[..., 0] = np.clip(cv2.resize(cv2.GaussianBlur(q, (0, 0), 1.), o.shape[1::-1], interpolation=cv2.INTER_LINEAR) * 255, 0, 255); cv2.imwrite(f, o, [cv2.IMWRITE_JPEG_QUALITY, 90]); print("balat", name, round(float((q > .5).mean()), 3), flush=True)
if __name__ == "__main__": [maskara(n) for n in (sys.argv[1:] or list(WHO))]
