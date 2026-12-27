"""Mabilis na render ng .glb gamit ang tunay na textures:  python3 preview.py out.png a.glb [b.glb ...]"""
import sys, os; sys.path.insert(0, os.path.dirname(__file__))
from common import *
def dress():
    T = ROOT + "/assets/textures/"
    for m in bpy.data.materials:
        n = m.name.split(".")[0]; m.use_nodes = True; nt = m.node_tree; bs = next(x for x in nt.nodes if x.type == "BSDF_PRINCIPLED")
        if not os.path.exists(T + n + "_c.jpg"):
            [nt.links.remove(l) for l in list(bs.inputs['Base Color'].links)]; c, r, me = dict(blade=((.45,.46,.48,1),.3,1), dark=((.012, .012, .014, 1), .5, .3), brass=((.6, .4, .14, 1), .35, 1), lens=((.02, .05, .12, 1), .05, .5), glass=((.4, .5, .6, 1), .05, 0)).get(n, ((.5, .5, .5, 1), .6, 0))
            bs.inputs["Base Color"].default_value = c; bs.inputs["Roughness"].default_value = r; bs.inputs["Metallic"].default_value = me
            if n == "glass": bs.inputs["Alpha"].default_value = .12
            continue
        def im(s, cs):
            t = nt.nodes.new("ShaderNodeTexImage"); t.image = bpy.data.images.load(T + n + s + ".jpg", check_existing=True); t.image.colorspace_settings.name = cs; return t
        c, nn, o = im("_c", "sRGB"), im("_n", "Non-Color"), im("_orm", "Non-Color"); L = nt.links.new
        va = nt.nodes.new("ShaderNodeVertexColor"); mx = nt.nodes.new("ShaderNodeVectorMath"); mx.operation = "MULTIPLY"; L(c.outputs[0], mx.inputs[0]); L(va.outputs[0], mx.inputs[1]); L(mx.outputs[0], bs.inputs["Base Color"])
        nm = nt.nodes.new("ShaderNodeNormalMap"); L(nn.outputs[0], nm.inputs["Color"]); L(nm.outputs[0], bs.inputs["Normal"])
        sp = nt.nodes.new("ShaderNodeSeparateColor"); L(o.outputs[0], sp.inputs[0]); L(sp.outputs[1], bs.inputs["Roughness"]); L(sp.outputs[2], bs.inputs["Metallic"])
def light_and_shoot(out, cam, target, res=(1200, 700), lens=60, samples=24, ortho=None):
    s = bpy.context.scene; w = bpy.data.worlds.new("w"); s.world = w; w.use_nodes = True; w.node_tree.nodes["Background"].inputs[0].default_value = (.5, .58, .7, 1); w.node_tree.nodes["Background"].inputs[1].default_value = .9
    l = bpy.data.lights.new("s", "SUN"); l.energy = 4; l.angle = .05; lo = bpy.data.objects.new("s", l); lo.rotation_euler = (.7, .35, .6); s.collection.objects.link(lo)
    c = bpy.data.cameras.new("c"); c.lens = lens; c.clip_start = .01; co = bpy.data.objects.new("c", c); s.collection.objects.link(co); co.location = cam; co.rotation_euler = (Vector(target) - Vector(cam)).to_track_quat("-Z", "Y").to_euler(); s.camera = co
    if ortho: c.type = "ORTHO"; c.ortho_scale = ortho
    s.render.engine = "CYCLES"; s.cycles.samples = samples; s.cycles.use_denoising = True; s.render.resolution_x, s.render.resolution_y = res; s.render.filepath = out; s.view_settings.view_transform = "AgX"; bpy.ops.render.render(write_still=True)
if __name__ == "__main__":
    reset(); k = 0
    for g in sys.argv[2:]:
        before = set(bpy.context.scene.objects); bpy.ops.import_scene.gltf(filepath=g)
        for o in set(bpy.context.scene.objects) - before:
            if o.parent is None: o.location += Vector((0, (k % 2) * -.95, -(k // 2) * .34))
        k += 1
    dress(); light_and_shoot(sys.argv[1], (4, -.35, .55), (0, -.4, -.42), ortho=2.1, res=(1500, 1050))
