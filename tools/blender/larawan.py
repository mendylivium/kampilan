"""Larawan ng bawat tauhan para sa menu. Takbo: python3 tools/blender/larawan.py PANGALAN"""
import bpy, math, sys, os
from mathutils import Vector
R=os.path.join(os.path.dirname(os.path.abspath(__file__)),"../../assets/"); n=sys.argv[-1]; bpy.ops.wm.read_factory_settings(use_empty=True); S=bpy.context.scene
bpy.ops.import_scene.gltf(filepath=R+f"models/{n}.glb")
for o in list(bpy.data.objects):
    if o.type=="MESH" and o.name[-1] in "12": bpy.data.objects.remove(o)
for m in bpy.data.materials:
    m.use_nodes=True; t=m.node_tree; t.nodes.clear(); o=t.nodes.new("ShaderNodeOutputMaterial"); b=t.nodes.new("ShaderNodeBsdfPrincipled"); t.links.new(b.outputs[0],o.inputs[0]); h="hair" in m.name; x=t.nodes.new("ShaderNodeTexImage"); x.image=bpy.data.images.load(R+"textures/"+m.name.split(".")[0]+(".webp" if h else "_c.jpg")); t.links.new(x.outputs[0],b.inputs[0]); b.inputs["Roughness"].default_value=.7
    if h: t.links.new(x.outputs[1],b.inputs["Alpha"])
w=bpy.data.worlds.new("w"); S.world=w; w.use_nodes=True; w.node_tree.nodes["Background"].inputs[0].default_value=(.7,.75,.8,1); w.node_tree.nodes["Background"].inputs[1].default_value=.8
l=bpy.data.lights.new("s","SUN"); l.energy=2.4; o=bpy.data.objects.new("s",l); S.collection.objects.link(o); o.rotation_euler=(.8,.3,2.6)
S.render.engine="CYCLES"; S.cycles.samples=56; S.render.film_transparent=True; S.render.resolution_x,S.render.resolution_y=300,380; S.render.image_settings.file_format="PNG"; S.render.image_settings.color_mode="RGBA"
z=max((o.matrix_world@v.co).z for o in bpy.data.objects if o.type=="MESH" for v in o.data.vertices); T=Vector((0,0,z-.205)); p=Vector((.34,1.75,z-.17)); c=bpy.data.cameras.new("c"); c.lens=94; co=bpy.data.objects.new("c",c); S.collection.objects.link(co); co.location=p; co.rotation_euler=(T-p).to_track_quat("-Z","Y").to_euler(); S.camera=co; S.render.filepath=f"/tmp/w/mk_{n}.png"; bpy.ops.render.render(write_still=True)
from PIL import Image; im=Image.open(f"/tmp/w/mk_{n}.png"); im.save(R+f"ui/mukha_{n}.webp",quality=90,method=6)
