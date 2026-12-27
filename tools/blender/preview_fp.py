from preview import *
import sys
def run(gun, left, out):
    reset(); bpy.ops.import_scene.gltf(filepath=f"{MODELS}/{gun}.glb"); mk = {o.name: o.matrix_world.translation.copy() for o in bpy.data.objects if o.type == "EMPTY"}
    bpy.ops.import_scene.gltf(filepath=f"{MODELS}/hands.glb")
    for o in list(bpy.data.objects):
        if o.name.startswith("hand"):
            if o.name == "hand_r": o.location = mk["grip_r"]
            elif o.name == left: o.location = mk["grip_l"]
            else: bpy.data.objects.remove(o)
    for m in bpy.data.materials:
        if m.name == "camo": m.name = "camo_alpha"
    dress(); light_and_shoot(out, (-.09, -.33, .16), (-.03, .5, -.02), (1100, 640), 24)
run("ar4", "hand_l_cup", "/tmp/fp1.png"); run("sm9", "hand_l_grip", "/tmp/fp2.png")
