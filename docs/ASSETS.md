# Generating the assets

The finished assets are already in the repo. You only need this if you want to change them.

```sh
pip install bpy numpy scipy opencv-python oidn cairocffi zstandard
```

Run everything from the root of the repo:

```sh
python3 tools/map_bodega.py              # map layout (collision)
python3 tools/texgen/texgen.py           # 2K materials
python3 tools/texgen/decals.py           # signs, stains, puddles, plants
python3 tools/texgen/misc.py             # minimap, effects
python3 tools/audio/sounds.py            # sounds
python3 tools/blender/guns.py            # weapons
python3 tools/blender/soldier.py         # characters and hands
```

## Sky

```sh
gcc -O3 -march=native -ffast-math -fopenmp tools/sky/sky.c -o /tmp/sky -lm
/tmp/sky 4096 -.62 .47 .55 > /tmp/sky4k.f32
python3 tools/sky/cubes.py langit /tmp/sky4k.f32
```

## Map and lighting

```sh
python3 tools/blender/map.py export
python3 tools/blender/map.py bake 4096 40    # slow
python3 tools/blender/finish_lightmap.py
python3 tools/blender/map.py probes
python3 tools/sky/cubes.py probe NAME /tmp/probe_NAME.exr    # once per probe
```

- Map decorations are in `tools/blender/dressing.py`.
- If you change the layout or decorations, run export, bake and probes again.
- The sun direction is set in three places: `SUN` in `map.py`, `SUN_DIR` in `assets.rs`, and the sky command above.

## Using your own CAD model for a weapon

Export it as GLB with the same filename in `assets/models`. It needs objects named `body` and `mag`, and the material names listed in `crates/client/src/assets.rs`.
