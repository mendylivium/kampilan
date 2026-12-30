"""python3 palit_buhok.py [pangalan...]: palitan lang ang buhok sa tapos na glb, walang bagong bake"""
import json, struct, sys, numpy as np
from people import WHO, MODELS, buhok_lang
def basa(p): b = open(p, "rb").read(); n = struct.unpack("<I", b[12:16])[0]; return json.loads(b[20:20 + n]), b[28 + n:]
def palit(name, tmp="/tmp/_buhok.glb"):
    buhok_lang(name, tmp); p = f"{MODELS}/{name}.glb"; (J, D), (K, E) = basa(p), basa(tmp); old = lambda n: n.get("name", "").startswith(("hair", "laylay")); sk = next(n["skin"] for n in J["nodes"] if "mesh" in n)
    jn = lambda G, s: [G["nodes"][i]["name"] for i in G["skins"][s]["joints"]]; ns = next(n["skin"] for n in K["nodes"] if "mesh" in n); assert jn(J, sk) == jn(K, ns), "magkaiba ang mga buto"
    buf, V, A = bytearray(), [], []
    def dala(G, raw, i, memo):
        if i not in memo:
            a = dict(G["accessors"][i]); v = dict(G["bufferViews"][a["bufferView"]]); assert "byteStride" not in v or v["byteStride"]; o = v.get("byteOffset", 0); d = raw[o:o + v["byteLength"]]
            while len(buf) % 4: buf.append(0)
            v.update(buffer=0, byteOffset=len(buf)); buf.extend(d); V.append(v); a["bufferView"] = len(V) - 1; A.append(a); memo[i] = len(A) - 1
        return memo[i]
    def lipat(G, raw, m, memo, mt):
        m = json.loads(json.dumps(m))
        for q in m["primitives"]: q["attributes"] = {k: dala(G, raw, i, memo) for k, i in q["attributes"].items()}; q["indices"] = dala(G, raw, q["indices"], memo); q["material"] = mt(q["material"])
        return m
    mj, mk, M = {}, {}, []; hm = next(i for i, m in enumerate(J["materials"]) if m["name"].endswith("_hair")); lib = [n for n in K["nodes"] if "mesh" in n]; olds = [n for n in J["nodes"] if "mesh" in n and old(n)]
    for n in J["nodes"]:
        if "mesh" in n and not old(n): M.append(lipat(J, D, J["meshes"][n["mesh"]], mj, lambda x: x)); n["mesh"] = len(M) - 1
    assert len(olds) == len(lib) == 6, (len(olds), len(lib))
    for n, q in zip(olds, lib): M.append(lipat(K, E, K["meshes"][q["mesh"]], mk, lambda x: hm)); n["name"] = q["name"]; n["mesh"] = len(M) - 1
    for s in J["skins"]: s["inverseBindMatrices"] = dala(J, D, s["inverseBindMatrices"], mj)
    while len(buf) % 4: buf.append(0)
    J.update(meshes=M, accessors=A, bufferViews=V, buffers=[{"byteLength": len(buf)}]); js = json.dumps(J, separators=(",", ":")).encode(); js += b" " * (-len(js) % 4)
    open(p, "wb").write(struct.pack("<III", 0x46546C67, 2, 28 + len(js) + len(buf)) + struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(buf), 0x004E4942) + bytes(buf)); print("tapos", name, len(buf) // 1024, "KB", flush=True)
for n in sys.argv[1:] or list(WHO): palit(n)
