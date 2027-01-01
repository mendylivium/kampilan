# Generating the assets

The finished assets are already in the repo. You only need this if you want to change them.

## Setup

```sh
pip install bpy numpy scipy opencv-python oidn cairocffi zstandard
export KMP_SRC=~/kampilan-src
tools/photo/fetch.sh        # downloads the CC0 sources (needs git and npm)
```

Run everything from the root of the repo.

## Textures and sounds

```sh
python3 tools/photo/textures.py          # photo materials for weapons and metal
python3 tools/photo/isla.py              # ground layers, house materials, signs
python3 tools/photo/foliage.py           # leaves rendered from scans
python3 tools/photo/fx.py                # grass, zone wall, water waves
python3 tools/texgen/misc.py             # muzzle flash, smoke, bullet hole
python3 tools/texgen/usok.py             # thick exhaust and fire smoke
python3 tools/audio/sounds.py            # sounds
```

## Characters

```sh
python3 tools/blender/people.py 4096             # all ten, or only some: people.py tala lakan 4096
python3 tools/blender/palit_buhok.py             # new hair only, without a bake
python3 tools/blender/maskara.py                 # marks the skin, for subsurface scattering
python3 tools/blender/grips.py                   # hands on every weapon, writes assets/grips.json
python3 tools/mocap/gait.py $KMP_SRC/cmu-mocap   # walk and run cycles, writes crates/client/src/gait.rs
```

- `people.py` starts from two shared MakeHuman bodies, one for women and one for men (`KATAWAN`), adds each face, fits the clothes and shoes, then bakes everything into one texture set per character, with three levels of detail. Characters are listed in `WHO` at the top of the file. If you add one, also add it to the list in `crates/shared/src/lib.rs`.
- `mukha/` holds the ten faces: `.npz` is how far each head point moves from the shared body, and `.jpg` is the skin colour.
- `buhok.py` builds the hair from strips and paints its texture: ponytail, half-up, bun and messy cuts. The hair below the helmet rim is its own part (`laylay`), so it stays visible with a helmet on. It also makes the chains of hair bones (`buhok_*`) that `crates/client/src/buhok.rs` swings in the game.
- `gayak.py` holds shorts, tube tops (no character wears one now) and the gear: gloves, knee pads, belts, scarves. Cloth gear is copied from the clothes or skin under it, so it bends with the body.
- Sleeveless tops: `jersey` and `sando` in `people.py` cut the armholes and neck out of a T-shirt.
- `grips.py` closes each finger until the skin touches the weapon model, for each character's own hands. Run it again if you change a weapon or a body. Name a character or a weapon to do only that one.
- After changing a body, also run `gamit.py wear wear=NAME`: vests, helmets, the parachute bag and the bandage are fitted to each character.
- The game poses the 59 bones in code, in `crates/client/src/rig.rs`. There are no animation files.

A 4096 bake needs about 5 GB of free memory. Run one bake at a time.

## Weapons and gear

```sh
python3 tools/blender/guns.py            # or only some: guns.py ar4 rk7
# also: guns.py kal50 drone salamin kontrol (tank machine gun, FPV drone, goggles, controller), c4 trip remote (bombs)
python3 tools/blender/lowguns.py         # light versions for other players and loot
python3 tools/blender/lipad_tela.py      # textures of the C-130 and the parachute, with the game's own emblem
python3 tools/blender/gamit.py           # C-130 and its propeller, parachute, vests, helmets, pickups, supply crates
python3 tools/blender/putok.py           # sixteen muzzle flash shapes
python3 tools/audio/bala.py              # bullets passing by, rocket, mortar, crates
python3 tools/audio/bomba.py             # C4 and trip bomb: beep, sticking, remote, wire
```

## Vehicles

```sh
python3 tools/sasakyan/pinta.py          # paint and lettering of every vehicle (needs the fonts in docs/CREDITS.md)
python3 tools/sasakyan/hugis.py          # every vehicle
python3 tools/sasakyan/kargada.py        # pickup and truck: paint, lettering and models
python3 tools/blender/larawan.py NAME    # picture of a character for the menu
python3 tools/isla/karga.py              # puts them on the finished map (once, after lote.py)
python3 tools/isla/arena.py              # the four small maps in the corners of the sea; run it again after any change to the map
python3 tools/sasakyan/sunog.py          # burnt metal for wrecks
python3 tools/isla/trapal.py             # road project sign and gravel
python3 tools/isla/tinda.py              # signs of the abandoned sari-sari stores
python3 tools/isla/tatak.py              # signs, menus, posters and shelves of the stores and fast food places
python3 tools/audio/gawaan.py            # reversing beep and bucket slam
python3 tools/isla/korte.py              # emblem in the middle of the basketball court
python3 tools/audio/sasakyan.py          # tricycle engine and horns
python3 tools/audio/drone.py             # drone motors, static, goggles and the tank's machine gun
python3 tools/audio/panahon.py           # rain, thunder, fire, breaking bottle, balisong, motorcycle
python3 tools/audio/muffler.py           # jeepney engine and brake alarm, from recordings
```

- The names, colors and art of every vehicle are in `JEEPS`, `JEEPBS`, `TRIKES`, `MOTORS`, `SCOOTS`, `EBIKES`, `TANKS` and `MAKINA` at the top of `pinta.py`. If you add one, raise `paints` in `crates/shared/src/ride.rs` and the counts in `assets.rs`.
- The stores are in `tools/isla/grocery.py`. `tools/isla/lote.py` puts them on the finished map; run it as `lote.py tools/isla/bago`, the folder with the map files from before they were placed.
- The name and number on the jerseys are `APELYIDO` and `NUMERO` in `tools/blender/people.py`.
- `muffler.py` cuts, cleans and loops two recordings. They are not in the repo. Put your own at `tools/audio/tala/muffler.mp3` and `tools/audio/tala/preno.mp3`, then adjust the times in the script.
- Seats, wheels, speed and collision are in `crates/shared/src/ride.rs`. Keep them in step with `hugis.py`.

## Explosions

```sh
mkdir -p /tmp/sabog
rustc -O -C target-cpu=native tools/fx/sabog.rs -o /tmp/sabog/sim
/tmp/sabog/sim 116 21 /tmp/sabog/a.raw   # grid size, seed, output (about 5 minutes)
/tmp/sabog/sim 116 33 /tmp/sabog/b.raw
python3 tools/fx/sabog.py /tmp/sabog/a.raw /tmp/sabog/b.raw
python3 tools/audio/sabog.py             # explosion, turret and breaking sounds
```

- `sabog.rs` is a small 3D fluid simulation of burning fuel and soot. `sabog.py` packs its 64 frames into `sabog_a.png` and `sabog_b.png`: red is sunlight, green is sky light, blue is heat and alpha is thickness. `assets/shaders/butil.wesl` colors them.
- `sabog_l.png` is the same explosion with its colors baked in, for the Low preset.
- The shockwave is `assets/shaders/shockwave.wesl`. It runs only while a blast is active.
- What can break, and how fast each vehicle has to go, is in `Tibay` in `crates/shared/src/world.rs`.

## Sky

```sh
python3 tools/sky/ginto.py               # golden hour, prints SUN_DIR
python3 tools/sky/panahon.py             # overcast and foggy skies
```

The fog color, sun and sky brightness of each weather are in `look()` in `crates/client/src/panahon.rs`.

If the sun of a sky moves, copy its direction into `dir` there. The baked light in the buildings comes only from the sky, so it does not need to be redone.

## Island

```sh
python3 tools/isla/terrain.py            # 1. hills, rivers, roads
python3 tools/isla/plants.py             # 2. trees, bushes and rocks
python3 tools/isla/prefabs.py            # 3. buildings, with baked light (slow)
python3 tools/isla/layout.py             # 4. places everything, writes the map and the minimap
```

- Steps 1 and 3 leave files in `/tmp/isla` that step 4 needs.
- To redo one building, run `prefabs.py bahay1`. Add `--dry` to update only its collision and loot spots.
- Every box in a building is both what you see and what you collide with, so the two always match.
- After any change here, run `cargo test --release -p shared -p game_server`. It checks that players can land everywhere and that bots can finish a match. Then rebuild the client and the server, because the map is compiled into both.

## Using your own CAD model for a weapon

Export it as GLB with the same filename in `assets/models`. It needs objects named `body` and `mag`, and one material named after the weapon (for example `ar4`), with matching `ar4_c.jpg`, `ar4_n.jpg` and `ar4_orm.jpg` in `assets/textures`.
