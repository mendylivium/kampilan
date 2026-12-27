"""Layout ng 'Bodega' map. Isang source of truth: binabasa ng server, client at Blender.
Ang z<0 na kalahati lang ang idinidisenyo; ang kabila ay 180-degree na kopya para patas ang dalawang team.
Takbo:  python3 tools/map_bodega.py
"""
import json, os
OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "maps", "bodega.json")

SIZES = {  # x, y, z (yaw 0)
    "container": (6.06, 2.59, 2.44), "crate": (1.2, 1.2, 1.2), "crate_big": (1.8, 1.8, 1.8),
    "barrel": (0.6, 0.9, 0.6), "barrier": (2.4, 0.95, 0.6), "sandbags": (2.4, 1.05, 0.7),
    "pallets": (1.2, 0.75, 1.0), "lamp": (0.24, 6.0, 0.24),
}
blocks, props = [], []

def block(x0, y0, z0, x1, y1, z1, mat, mirror=True, shoot=False, decor=False):
    def add(a, b):
        blocks.append(dict(min=[round(v, 3) for v in a], max=[round(v, 3) for v in b], mat=mat,
                           shoot_through=shoot, decor=decor))
    add((x0, y0, z0), (x1, y1, z1))
    if mirror:
        add((-x1, y0, -z1), (-x0, y1, -z0))

def prop(kind, x, z, y=0.0, rot=0, color=0, mirror=True):
    props.append(dict(kind=kind, pos=[x, y, z], rot=rot, color=color))
    if mirror:
        props.append(dict(kind=kind, pos=[-x, y, -z], rot=rot, color=(color + 1) % 4 if kind == "container" else color))

def cut(u0, u1, v0, v1, holes):
    """Hatiin ang parihaba sa mga piraso na umiiwas sa mga butas."""
    us = sorted({u0, u1, *[h[0] for h in holes], *[h[1] for h in holes]})
    out = []
    for a, b in zip(us, us[1:]):
        hs = sorted((h[2], h[3]) for h in holes if h[0] < b and h[1] > a)
        v = v0
        for h0, h1 in hs:
            if h0 > v: out.append((a, b, v, h0))
            v = max(v, h1)
        if v < v1: out.append((a, b, v, v1))
    return out

# --- lupa
block(-33, -.5, -25, 33, 0, -8, "asphalt")
block(-33, -.5, -8, -11, 0, 8, "asphalt")
block(-11, -.5, -8, 11, 0, 8, "floor", mirror=False)
# --- paligid
block(-33, 0, -25, 33, 5, -24, "concrete")
block(-33, 0, -24, -32, 5, 24, "concrete")

# --- bodega: x -11..11, z -8..8
T, H = .4, 6.0
for a, b, v0, v1 in cut(-8, 8, 0, H, [(-2, 2, 0, 3.2), (4.4, 6.2, 1.15, 2.4)]):
    block(-11, v0, a, -11 + T, v1, b, "brick")
for a, b, v0, v1 in cut(-11 + T, 11 - T, 0, H, [(2, 4.4, 0, 2.6), (-8.5, -5.5, 3.9, 5.1), (6.5, 9.5, 3.9, 5.1)]):
    block(a, v0, -8, b, v1, -8 + T, "brick")
for a, b, v0, v1 in cut(-11.4, 11.4, -8.4, 8.4, [(-7.6, -5.6, -5, 5), (-1, 1, -5, 5), (5.6, 7.6, -5, 5)]):
    block(a, H, v0, b, H + .18, v1, "corrugated", mirror=False)
# catwalk + hagdan
block(-5, 2.88, -7.6, 10.6, 3.04, -5.9, "metal")
block(-5, 3.04, -5.96, 10.6, 4.0, -5.9, "rail", shoot=True)
N = 11
for i in range(N):
    x = -5 - (i + 1) * .3
    top = 3.04 - (i + 1) * 3.04 / (N + 1)
    block(x, max(0, top - .3), -7.6, x + .3, top, -5.9, "metal")
for x in (-5.25, 4.75):
    block(x, 0, -3.25, x + .5, H, -2.75, "concrete")
# opisina sa labas (sirang pader)
for a, b, v0, v1 in cut(-9, -2.6, 0, 2.8, [(-7.4, -5.8, 1.1, 2.1), (-4.4, -3.2, 0, 2.2)]):
    block(a, v0, -14.2, b, v1, -13.9, "plaster")
block(-9, 0, -13.9, -8.7, 2.8, -11.2, "plaster")
# takip ng spawn
block(-25.3, 0, -7, -25, 2.8, -2.6, "concrete")
block(25, 0, -7, 25.3, 2.8, -2.6, "concrete")

# --- props
prop("container", 0, 0, rot=1, color=0, mirror=False)
prop("container", -20, -12, color=1); prop("container", -20, -12, y=2.59, color=3)
prop("container", -13.5, -18, rot=1, color=2)
prop("container", -4, -20.8, color=0)
prop("container", 4.2, -14.4, color=3)
prop("container", 12, -20, rot=1, color=1)
prop("container", 15.6, -11.4, color=2)
prop("container", 21.5, -17.5, rot=1, color=0); prop("container", 21.5, -17.5, y=2.59, rot=1, color=2)
prop("crate_big", -17.6, -1.6); prop("crate", -17.4, .2); prop("crate", -17.6, -1.7, y=1.8)
prop("crate_big", -7.6, -3.6); prop("crate", -7.7, -2.0); prop("crate", 2.4, -2.6)
prop("crate_big", 8.6, -2.4); prop("crate", 8.8, -.6); prop("crate", 0.6, -10.2); prop("crate", 0.7, -11.5)
prop("crate_big", 9, -15.2); prop("crate", -26.6, -14.6); prop("crate_big", -27, -16.4)
prop("crate", 26.8, -13.2); prop("crate", 26.9, -14.5)
prop("barrel", -10.0, -10.4); prop("barrel", -9.3, -10.7); prop("barrel", 16.2, -5.4); prop("barrel", 16.9, -5.2)
prop("barrel", 16.4, -4.6); prop("barrel", -2.1, 4.2); prop("barrel", 7.4, -21.6); prop("barrel", -23.6, -22)
prop("barrier", -21.5, -4.2, rot=1); prop("barrier", -14.5, -6.6); prop("barrier", 20.8, -7.4)
prop("barrier", 8.2, -10.6, rot=1); prop("barrier", -9.6, -21.6, rot=1); prop("barrier", 17, -21.4)
prop("sandbags", -13.8, 0, rot=1); prop("sandbags", -.2, -17.4); prop("sandbags", 26.6, -9.6); prop("sandbags", -22, -17.2)
prop("pallets", 9.4, -10.2 + .6); prop("pallets", -3.2, -4.6); prop("pallets", -29.8, -20.5); prop("pallets", 25.6, -21.4)
prop("lamp", -25.8, -9.4); prop("lamp", -.8, -23.4); prop("lamp", 25.8, -9.4); prop("lamp", -11.6, -9.2)

# --- tanawin sa labas (walang collision)
for x0, x1, z0, z1, h, m in [(-30, -12, -42, -32, 9, "brick"), (-6, 10, -46, -34, 14, "concrete"), (16, 34, -40, -31, 8, "corrugated"),
                             (-60, -42, -30, -10, 12, "brick"), (-56, -40, -2, 16, 8, "corrugated"), (42, 58, -28, -8, 10, "brick")]:
    block(x0, -.5, z0, x1, h, z1, m, decor=True)
block(-90, -.6, -90, 90, -.5, 90, "dirt", mirror=False, decor=True)

spawns_a = [[x, 0.0, z] for x in (-30.4, -28.4) for z in (-6.5, -4, -1.5, 1.5, 4, 6.5)]
data = dict(name="Bodega", sizes=SIZES, blocks=blocks, props=props,
            spawns=[spawns_a, [[-x, y, -z] for x, y, z in spawns_a]], bounds=[-32, 32, -24, 24])
os.makedirs(os.path.dirname(OUT), exist_ok=True)
json.dump(data, open(OUT, "w"), indent=1)

# preview
g = [[" "] * 66 for _ in range(50)]
def fill(a, b, ch):
    if b[1] < .5 or a[1] > 1.2: return
    for i in range(66):
        for j in range(50):
            X, Z = i - 33 + .5, j - 25 + .5
            if a[0] - .3 < X < b[0] + .3 and a[2] - .3 < Z < b[2] + .3: g[j][i] = ch
for b in blocks:
    if not b["decor"]: fill(b["min"], b["max"], "#")
for p in props:
    s = SIZES[p["kind"]]; sx, sz = (s[2], s[0]) if p["rot"] else (s[0], s[2]); x, y, z = p["pos"]
    fill((x - sx / 2, y, z - sz / 2), (x + sx / 2, y + s[1], z + sz / 2), {"container": "C", "lamp": "l", "barrel": "o"}.get(p["kind"], "x"))
for t, s in zip("AB", data["spawns"]):
    for x, _, z in s: g[int(z + 25)][int(x + 33)] = t
print("\n".join("".join(r) for r in g)); print(len(blocks), "blocks", len(props), "props")
