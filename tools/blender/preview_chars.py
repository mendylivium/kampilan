from preview import *
reset(); M = MODELS
for i, t in enumerate(("alpha", "bravo")):
    for j, a in enumerate((0, 2.3)):
        b = set(bpy.context.scene.objects); bpy.ops.import_scene.gltf(filepath=f"{M}/soldier_{t}.glb"); r = [o for o in set(bpy.context.scene.objects) - b if o.parent is None]
        for o in r: o.rotation_mode = "XYZ"; o.rotation_euler = (0, 0, math.pi + a + .35); o.location = ((i * 2 + j) * .95 - 1.4, 0, 0)
for o in list(bpy.data.objects):
    if o.name.startswith("Icosphere"): bpy.data.objects.remove(o)
dress(); light_and_shoot("/tmp/soldiers.png", (0, -6, 1.5), (0, 0, .92), (1500, 800), 62)
