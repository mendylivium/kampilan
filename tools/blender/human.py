"""Totoong katawan ng tao mula sa MakeHuman (CC0): hugis, buto at weights. Blender axes: +Y pasulong, +Z pataas, metro."""
import sys, os, json, math; sys.path.insert(0, os.path.dirname(__file__))
from common import *
import numpy as np
SRC = os.environ.get("KMP_SRC", os.path.expanduser("~/kampilan-src")); MH = SRC + "/makehuman/makehuman/data/"
def _obj():
    V, VT, F, g = [], [], {}, "body"
    for l in open(MH + "3dobjs/base.obj"):
        p = l.split()
        if not p: continue
        if p[0] == "v": V.append([float(x) for x in p[1:4]])
        elif p[0] == "vt": VT.append([float(x) for x in p[1:3]])
        elif p[0] == "g": g = p[1]
        elif p[0] == "f": F.setdefault(g, []).append([tuple(int(x) if x else 0 for x in q.split("/")[:2]) for q in p[1:]])
    return np.array(V), np.array(VT), F
def _target(v, name, k):
    if not k: return
    for l in open(MH + "targets/" + name + ".target"):
        if l[0] == "#" or not l.strip(): continue
        i, x, y, z = l.split(); v[int(i)] += k * np.array([float(x), float(y), float(z)])
class Human:
    def __init__(s, targets, height=1.80):
        v, s.vt, s.F = _obj()
        for n, k in targets.items(): _target(v, n, k)
        body = sorted({i[0] - 1 for f in s.F["body"] for i in f}); lo, hi = v[body, 1].min(), v[body, 1].max(); v[:, 1] -= lo; k = height / (hi - lo); s.k = k
        s.co = np.stack([-v[:, 0], v[:, 2], v[:, 1]], 1) * k; s.co[:, 1] -= s.co[body, 1].mean() * 0
        sk = json.load(open(MH + "rigs/default.mhskel")); j = {n: s.co[i].mean(0) for n, i in sk["joints"].items()}; s.bones = {n: (j[b["head"]], j[b["tail"]], b["parent"]) for n, b in sk["bones"].items()}
        s.w = json.load(open(MH + "rigs/default_weights.mhw"))["weights"]; s.sk = sk
    def side(s, n): return "R" if n.endswith(".L") else "L"
    def mesh(s, group, name, material, keep=None):
        fs = [f for f in s.F[group] if keep is None or all(keep(s.co[i[0] - 1]) for i in f)]; used = sorted({i[0] - 1 for f in fs for i in f}); m = {u: k for k, u in enumerate(used)}
        me = bpy.data.meshes.new(name); me.from_pydata([tuple(s.co[u]) for u in used], [], [[m[i[0] - 1] for i in f] for f in fs]); uv = me.uv_layers.new(name="UVMap"); uv.data.foreach_set("uv", [x for f in fs for i in f for x in (s.vt[i[1] - 1] if i[1] else (0, 0))])
        me.materials.append(mat(material)); [setattr(p, "use_smooth", True) for p in me.polygons]; o = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(o); inv = dict(m)
        for b, ws in s.w.items():
            g = None
            for i, w in ws:
                if i in inv and w > 1e-4: g = g or o.vertex_groups.new(name=b); g.add([inv[i]], w, "REPLACE")
        me["src"] = used; return o
    def rig(s, name="mh"):
        arm = bpy.data.armatures.new(name); r = bpy.data.objects.new(name, arm); bpy.context.scene.collection.objects.link(r); bpy.context.view_layer.objects.active = r; bpy.ops.object.mode_set(mode="EDIT")
        for n, (a, b, p) in s.bones.items():
            e = arm.edit_bones.new(n); e.head, e.tail = a, b
            if (e.tail - e.head).length < 1e-4: e.tail = e.head + Vector((0, 0, .01))
        for n, (a, b, p) in s.bones.items():
            if p: arm.edit_bones[n].parent = arm.edit_bones[p]
        # iisang "flexion axis" sa mga daliri: ang plane mula sa MakeHuman
        for n, b in s.sk["bones"].items():
            q = s.sk["planes"].get(b["rotation_plane"]) if isinstance(b["rotation_plane"], str) else None
            if q: 
                a, c, d = (Vector(s.co[s.sk["joints"][x]].mean(0)) for x in q); nn = (c - a).cross(d - c)
                if nn.length > 1e-9: arm.edit_bones[n].align_roll(nn)
        bpy.ops.object.mode_set(mode="OBJECT"); return r
def pose(rig, rots):
    """rots = {buto: (axis sa armature space, degrees)} o listahan ng ganoon; umiikot sa ulo ng buto kasama ang mga anak."""
    for n, q in rots.items():
        for ax, d in (q if isinstance(q, list) else [q]):
            pb = rig.pose.bones[n]; h = pb.head.copy(); pb.matrix = Matrix.Translation(h) @ Matrix.Rotation(math.radians(d), 4, Vector(ax)) @ Matrix.Translation(-h) @ pb.matrix; bpy.context.view_layer.update()
def bind(o, rig): m = o.modifiers.new("arm", "ARMATURE"); m.object = rig; return o
SOLDIER = {"macrodetails/asian-male-young": .55, "macrodetails/caucasian-male-young": .45, "macrodetails/universal-male-young-maxmuscle-averageweight": .55, "macrodetails/universal-male-young-averagemuscle-averageweight": .45}
