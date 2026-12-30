"""Maskara ng balat (para sa subsurface scattering) sa asul na channel ng <pangalan>_orm.jpg: 1 = balat, 0 = damit at gamit.
Binabasa ang mismong UV ng natapos na modelo, dahil naiiba ang ayos ng atlas sa bawat gawa. Takbo pagkatapos ng people.py: KMP_SRC=... python3 maskara.py [pangalan ..]"""
import sys, os, struct; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from people import *
from mathutils.bvhtree import BVHTree
def glb(path, starts):
    """Mga (puntos, uv, tatsulok) ng mga mesh na nagsisimula sa `starts`, sa axes ng Blender"""
    b = open(path, "rb").read(); n = struct.unpack("<I", b[12:16])[0]; j = json.loads(b[20:20 + n]); d = b[28 + n:]; out = []
    def acc(i): a = j["accessors"][i]; v = j["bufferViews"][a["bufferView"]]; t = np.dtype({5123: "<u2", 5125: "<u4", 5126: "<f4"}[a["componentType"]]); k = dict(SCALAR=1, VEC2=2, VEC3=3)[a["type"]]; return np.ndarray((a["count"], k), t, d, v.get("byteOffset", 0) + a.get("byteOffset", 0), (v.get("byteStride", 0) or t.itemsize * k, t.itemsize)).copy()
    for q in j["nodes"]:
        if "mesh" in q and q.get("name", "").startswith(starts):
            for p in j["meshes"][q["mesh"]]["primitives"]: P = acc(p["attributes"]["POSITION"]); out.append((np.c_[P[:, 0], -P[:, 2], P[:, 1]], acc(p["attributes"]["TEXCOORD_0"]), acc(p["indices"]).reshape(-1, 3).astype(int)))
    return out
def maskara(name, rs=1024):
    reset(); w, h, body, hair, gear = assemble(name); tree = lambda obs: (lambda v, f: BVHTree.FromPolygons(v, f))(*(lambda L: ([p for v, _ in L for p in v], [[i + k for i in f] for k, (_, fs) in zip(np.r_[0, np.cumsum([len(v) for v, _ in L])], L) for f in fs]))([([v.co[:] for v in o.data.vertices], [list(p.vertices) for p in o.data.polygons]) for o in obs]))
    skin, rest = tree([body[0]]), tree(body[1:] + gear); im = np.zeros((rs, rs), np.uint8); n = 0; R = []
    for P, U, F in glb(f"{MODELS}/{name}.glb", ("lod0", "hat0")):
        for t in F:
            c = Vector(P[t].mean(0).tolist()); a, b = skin.find_nearest(c)[3], rest.find_nearest(c)[3]
            if a is not None and (b is None or a < b): R.append(np.round(U[t] * rs * 16).astype(np.int32)); n += 1
    for t in R: cv2.fillConvexPoly(im, t, 255, cv2.LINE_AA, 4)
    im = cv2.dilate(im, np.ones((3, 3), np.uint8)); f = f"{ROOT}/assets/textures/{name}_orm.jpg"; o = cv2.imread(f); o[..., 0] = cv2.resize(cv2.GaussianBlur(im, (0, 0), .8), o.shape[1::-1], interpolation=cv2.INTER_LINEAR); cv2.imwrite(f, o, [cv2.IMWRITE_JPEG_QUALITY, 90]); print("balat", name, n, round(float((im > 127).mean()), 3), flush=True)
if __name__ == "__main__": [maskara(n) for n in (sys.argv[1:] or list(WHO))]
