"""python3 palit_buhok.py [pangalan...]: palitan lang ang buhok sa tapos na glb, walang bagong bake"""
import json, struct, sys, numpy as np
from people import WHO, MODELS, buhok_lang, hairtex
def basa(p): b = open(p, "rb").read(); n = struct.unpack("<I", b[12:16])[0]; return json.loads(b[20:20 + n]), b[28 + n:]
def palit(name, tmp="/tmp/_buhok.glb"):
    buhok_lang(name, tmp); hairtex(WHO[name], name); p = f"{MODELS}/{name}.glb"; (J, D), (K, E) = basa(p), basa(tmp); old = lambda n: n.get("name", "").startswith(("hair", "laylay")); sk = next(n["skin"] for n in J["nodes"] if "mesh" in n)
    ns = next(n["skin"] for n in K["nodes"] if "mesh" in n); ulo = lambda G: next(i for i, n in enumerate(G["nodes"]) if n.get("name") == "head")
    # alisin ang lumang buto ng buhok, saka idagdag ang mga bago sa ilalim ng ulo
    lb = [i for i, n in enumerate(J["nodes"]) if n.get("name", "").startswith("buhok_")]; J["nodes"][ulo(J)]["children"] = [c for c in J["nodes"][ulo(J)].get("children", []) if c not in lb]
    if not J["nodes"][ulo(J)]["children"]: del J["nodes"][ulo(J)]["children"]
    S0 = J["skins"][sk]; tira = [k for k, x in enumerate(S0["joints"]) if x not in lb]; mapj = np.zeros(len(S0["joints"]), np.uint8); mapj[tira] = np.arange(len(tira))
    def nasa(G, D_, i): a = G["accessors"][i]; v = G["bufferViews"][a["bufferView"]]; o = v.get("byteOffset", 0) + a.get("byteOffset", 0); return np.frombuffer(D_, np.float32, a["count"] * 16, o).reshape(-1, 16)
    ib = nasa(J, D, S0["inverseBindMatrices"])[tira].copy(); S0["joints"] = [S0["joints"][k] for k in tira]; new = {}; kj = K["skins"][ns]["joints"]; kb = nasa(K, E, K["skins"][ns]["inverseBindMatrices"])
    for i, n in enumerate(K["nodes"]):
        if n.get("name", "").startswith("buhok_"): new[i] = len(J["nodes"]); J["nodes"].append({k: v for k, v in n.items() if k != "children"})
    for i, j in new.items():
        c = [new[x] for x in K["nodes"][i].get("children", []) if x in new]
        if c: J["nodes"][j]["children"] = c
    J["nodes"][ulo(J)].setdefault("children", []).extend(new[c] for c in K["nodes"][ulo(K)].get("children", []) if c in new)
    pos = {J["nodes"][x]["name"]: k for k, x in enumerate(S0["joints"])}; mapa = np.zeros(len(kj), np.uint8)
    for k, x in enumerate(kj):
        if x in new: mapa[k] = len(S0["joints"]); S0["joints"].append(new[x]); ib = np.concatenate([ib, kb[k:k + 1]])
        else: mapa[k] = pos[K["nodes"][x]["name"]]
    buf, V, A = bytearray(), [], []
    def dala(G, raw, i, memo):
        if i not in memo:
            a = dict(G["accessors"][i]); v = dict(G["bufferViews"][a["bufferView"]]); assert "byteStride" not in v or v["byteStride"]; o = v.get("byteOffset", 0); d = raw[o:o + v["byteLength"]]
            if (id(G), i) in buto: assert a["componentType"] == 5121; d = (mapa if G is K else mapj)[np.frombuffer(d, np.uint8)].tobytes()
            while len(buf) % 4: buf.append(0)
            v.update(buffer=0, byteOffset=len(buf)); buf.extend(d); V.append(v); a["bufferView"] = len(V) - 1; A.append(a); memo[i] = len(A) - 1
        return memo[i]
    def lipat(G, raw, m, memo, mt):
        m = json.loads(json.dumps(m))
        for q in m["primitives"]: q["attributes"] = {k: dala(G, raw, i, memo) for k, i in q["attributes"].items()}; q["indices"] = dala(G, raw, q["indices"], memo); q["material"] = mt(q["material"])
        return m
    buto = {(id(G), q["attributes"]["JOINTS_0"]) for G in (J, K) for m in G["meshes"] for q in m["primitives"]}; mj, mk, M = {}, {}, []; hm = next(i for i, m in enumerate(J["materials"]) if m["name"].endswith("_hair")); lib = [n for n in K["nodes"] if "mesh" in n]; olds = [n for n in J["nodes"] if "mesh" in n and old(n)]
    for n in J["nodes"]:
        if "mesh" in n and not old(n): M.append(lipat(J, D, J["meshes"][n["mesh"]], mj, lambda x: x)); n["mesh"] = len(M) - 1
    assert len(olds) == len(lib) == 6, (len(olds), len(lib))
    for n, q in zip(olds, lib): M.append(lipat(K, E, K["meshes"][q["mesh"]], mk, lambda x: hm)); n["name"] = q["name"]; n["mesh"] = len(M) - 1
    assert len(J["skins"]) == 1; buf.extend(b"\0" * (-len(buf) % 4)); V.append(dict(buffer=0, byteOffset=len(buf), byteLength=ib.size * 4)); buf.extend(ib.astype(np.float32).tobytes()); A.append(dict(bufferView=len(V) - 1, componentType=5126, count=len(ib), type="MAT4")); S0["inverseBindMatrices"] = len(A) - 1
    while len(buf) % 4: buf.append(0)
    # alisin ang mga node na wala na sa eksena
    abot, st = set(), [r for q in J["scenes"] for r in q["nodes"]]
    while st: x = st.pop(); abot.add(x); st += J["nodes"][x].get("children", [])
    ayos = {x: k for k, x in enumerate(sorted(abot))}; J["nodes"] = [J["nodes"][x] for x in sorted(abot)]
    for n in J["nodes"]:
        if "children" in n: n["children"] = [ayos[c] for c in n["children"]]
    for q in J["scenes"]: q["nodes"] = [ayos[c] for c in q["nodes"]]
    S0["joints"] = [ayos[c] for c in S0["joints"]]; "skeleton" in S0 and S0.update(skeleton=ayos[S0["skeleton"]])
    J.update(meshes=M, accessors=A, bufferViews=V, buffers=[{"byteLength": len(buf)}]); js = json.dumps(J, separators=(",", ":")).encode(); js += b" " * (-len(js) % 4)
    open(p, "wb").write(struct.pack("<III", 0x46546C67, 2, 28 + len(js) + len(buf)) + struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(buf), 0x004E4942) + bytes(buf)); print("tapos", name, len(buf) // 1024, "KB", flush=True)
for n in sys.argv[1:] or list(WHO): palit(n)
