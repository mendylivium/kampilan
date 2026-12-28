<h1 align="center">KAMPILAN</h1>

<p align="center">
  A battle royale built with Rust and Bevy, set on a Philippine island.<br>
  <b>Windows and Linux · 40 players · bots · jeepneys and motorcycles · weather · voice chat · host your own server</b>
</p>

<p align="center"><img src="docs/screenshots/banner.jpg" alt="Players fighting on the main street of San Pedro" width="100%"></p>

> This is an early version. "Kampilan" is a working title.

## Screenshots

| | |
|---|---|
| ![Driving a jeepney](docs/screenshots/jeep.jpg) | ![A jeepney blowing black smoke](docs/screenshots/bomba.jpg) |
| ![Two players hanging on the back of a jeepney](docs/screenshots/sabit.jpg) | ![Riding a Rider 150 motorcycle](docs/screenshots/motor.jpg) |
| ![Fog over the rice fields](docs/screenshots/hamog.jpg) | ![A molotov burning on a wet street in the rain](docs/screenshots/ulan.jpg) |
| ![An abandoned sari-sari store](docs/screenshots/sarisari.jpg) | ![Red marks on the map and compass show gunfire](docs/screenshots/marka.jpg) |
| ![A tricycle with two riders](docs/screenshots/trike.jpg) | ![Lying prone](docs/screenshots/dapa.jpg) |
| ![A road still under construction, with its project sign](docs/screenshots/gawaan.jpg) | ![Rice fields](docs/screenshots/bukid.jpg) |
| ![Parachuting onto the island](docs/screenshots/parachute.jpg) | ![Aiming down a sight](docs/screenshots/tutok.jpg) |
| ![The beach](docs/screenshots/dagat.jpg) | ![The island map with the safe zone](docs/screenshots/mapa.jpg) |
| ![Main menu](docs/screenshots/menu.jpg) | |

All screenshots come from the game engine; some are posed scenes. The weapon picture is a render of the game models. The screenshots were captured with a software renderer, so any FPS shown in them does not reflect real performance.

## Features

- **Battle royale**: jump from the plane, find weapons, stay inside the shrinking zone, be the last one standing
- **Solo or squads** of up to 4
- **A 2 × 2 km island** with ten named places: towns, a pier, a school, a military camp, a resort, a mine, rice fields and a radio tower on a mountain
- **Jeepneys, tricycles and motorcycles** you can drive or ride with your squad. There are two jeepney designs and ten liveries, each with its own name. Two people can hang on the back of a jeepney and still shoot
- **Weather** that changes from match to match: sunny, foggy, overcast or rain with thunder
- **See where the shooting is**: gunfire near you shows as red marks on the map and the compass, before you get hit
- **Vault** over railings and fences and through windows, **crouch** or **go prone**
- **Auto pickup** for ammo, healing items and better armor. It never swaps the gun you are holding
- **Proximity voice chat**: players within 45 m hear you, louder the closer they are
- **Most buildings can be entered**, and loot is placed inside and around them
- **Sixteen weapons**, plus vests, helmets, bandages and first aid kits
- **Ten characters**, five women and five men, in everyday clothes or a basketball jersey
- **Bots** that parachute, loot, heal, fight and run from the zone, so you can play alone
- **Server-authoritative** movement, hits and loot, with client prediction and lag compensation
- **Accounts, EXP and a server list** through a master server
- **Four graphics presets**, a render scale and an FPS cap, from old PCs to powerful GPUs

A match lasts about 7 to 8 minutes with 40 players.

### Characters

![The ten characters](docs/screenshots/characters.jpg)

### Weapons

![All weapons](docs/screenshots/mga-armas.jpg)

| Weapon | Type | Ammo | Damage | Rounds per minute | Magazine |
|---|---|---|---:|---:|---:|
| AR-4 | Assault rifle | 5.56 mm | 24 | 750 | 30 |
| AU-5 | Bullpup rifle | 5.56 mm | 23 | 690 | 30 |
| RK-7 | Assault rifle | 7.62 mm | 30 | 600 | 30 |
| SM-9 | Submachine gun | 9 mm | 19 | 880 | 30 |
| VK-12 | Shotgun | 12 gauge | 13 × 9 | 66 | 6 |
| MG-5 | Machine gun | 7.62 mm | 28 | 720 | 100 |
| DM-14 | Marksman rifle, scope | 7.62 mm | 46 | 300 | 10 |
| K-30 | Bolt-action rifle, scope | 7.62 mm | 79 | 48 | 5 |
| LR-7 | Sniper rifle, scope | .338 | 118 | 40 | 5 |
| P-12 | Pistol | 9 mm | 24 | 420 | 15 |
| S-38 | Heavy pistol | 9 mm | 33 | 300 | 8 |
| BOLO | Melee, always carried | – | 55 | 100 | – |
| GRANADA | Frag grenade | – | 130 | – | – |
| BALISONG | Fast melee, double damage from behind | – | 34 | 190 | – |
| MOLOTOV | Fire that burns for 9 seconds | – | 16 per second | – | – |
| SMOKE | Smoke grenade | – | – | – | – |

Damage is for a body hit at close range without armor. Players have 100 HP.

### Vehicles

| | Seats | Top speed | Horn | Extra |
|---|---:|---:|---|---|
| Jeepney | 8 + 2 hanging on the back | about 75 km/h | yes | rev the engine for black smoke; alarm while braking |
| Tricycle | 4 | about 58 km/h | yes | smaller and quicker to turn |
| Rider 150 | 2 | about 108 km/h | yes | the fastest, but a hard crash throws the riders off |

Vehicles take damage from bullets, grenades and crashes. A burning one explodes after a few seconds, so get out.

## Play

1. Download the Windows or Linux archive from this repo's **Releases**.
2. Extract it. Keep the program and the `assets` folder side by side.
3. Open `kampilan.exe` (Windows) or `./kampilan` (Linux).
4. Choose **Practice kasama ang bots** (practice with bots).

The in-game text is in Taglish (Tagalog and English).

| Key | Action | Key | Action |
|---|---|---|---|
| WASD | move, swim, steer in the air | 1 2 | main weapons |
| Shift | sprint | 3 4 | pistol, bolo or balisong |
| Space | jump, vault, leave the plane, open the parachute | 5 or G | grenade, molotov or smoke; press again to switch |
| Ctrl or C | crouch | 6 7 | bandage, first aid kit |
| Z | go prone, stand up | V | hold to talk |
| N | mute or unmute everyone's voice | E | change seats in a vehicle |
| Mouse 1 / 2 | fire / aim | H | heal with what you have |
| R | reload | Q / wheel | last weapon / next weapon |
| F | pick up, get in or out of a vehicle | X | drop the weapon |
| M | map | T | chat |
| Tab | player list | Esc | menu |

Driving: WASD to steer, Space to brake, Mouse 1 for the horn, Mouse 2 to rev the jeepney.

To hang on the back of a jeepney, walk up to its rear step while someone is driving and press F.

On the map, a red dot is gunfire, a yellow dot is an explosion and a red cross is where someone fell.

Voice chat opens the microphone only while you are in a match. In Settings you can switch between push to talk, open mic and off.

If the game crashes, it writes a `crash.txt` next to the program. Please attach it to your issue.

### Graphics

The game picks a preset for your GPU on first launch. You can change it in Settings.

| Preset | For | Includes |
|---|---|---|
| Low | old PCs, integrated GPUs | baked light, shadows close to you, no grass, half-size textures |
| Medium | entry-level GPUs | longer shadows, grass, bloom, ground mist, denser rain, half-size textures |
| High | gaming GPUs | full textures, more grass, SSAO, sharpening |
| Ultra | powerful GPUs | farthest grass, shadows and detail, highest SSAO |

If it is still slow on Low, reduce **Render scale** in Settings. The 3D view renders at a lower resolution while the text stays sharp.

## Build from source

You need [Rust](https://rustup.rs) 1.97.1 or newer. The first build takes a while because it compiles Bevy.

```sh
cargo run --release -p client                    # game
cargo test --release -p shared -p game_server    # tests, including a full match with 40 bots
```

On Linux (Debian or Ubuntu), install these first:

```sh
sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev pkg-config
```

To build the `.exe` from Linux, run `tools/build_windows.sh` (requires `mingw-w64`).

### Releases

On GitHub, open **Actions > Release > Run workflow** and type the version, such as `0.2.0`. Pushing a tag such as `v0.2.0` does the same. [`release.yml`](.github/workflows/release.yml) builds the Windows and Linux versions and puts them straight on the Releases page. It keeps no Actions artifacts or caches.

## Host a server

### LAN, no accounts

```sh
cargo run --release -p game_server -- --name "My Server" --port 27100
```

Open UDP port 27100 in your firewall. In the game, choose **Direct connect (LAN)** and enter the server's IP address.

| Option | Meaning | Default |
|---|---|---|
| `--squad N` | players per squad, 1 to 4 | 1 |
| `--bots N` | fill the match with bots up to N players, 0 for none | 40 |
| `--skill 0..1` | how good the bots are | 0.5 |
| `--lobby N` | seconds to wait before the plane takes off | 30 |
| `--weather W` | `araw` (sunny), `hamog` (fog), `kulimlim` (overcast) or `ulan` (rain) | changes every match |

### Online, with accounts and a server list

```mermaid
flowchart LR
  C[Game client] -- login, server list --> M[Master server]
  M --> D[(PostgreSQL)]
  C -- match, UDP --> G1[Game server 1]
  C -- match, UDP --> G2[Game server 2]
  G1 -- status, results --> M
  G2 -- status, results --> M
```

You only need one master server. Game servers can run on different machines.

```sh
cd deploy
cp .env.example .env      # fill in the values
docker compose up -d --build
```

> This Docker setup has not been tested yet. The master server, PostgreSQL and game server have been tested running directly.

To add a server on another VPS:

```sh
KAMPILAN_OFFICIAL_KEY=... game_server --name "Cebu #1" --public IP:27100 --master https://master.example.com
```

Without `KAMPILAN_OFFICIAL_KEY`, the server is listed as a community server: anyone can play on it, but it gives no EXP.
Do not commit `deploy/.env` or this key.

## Code

| Folder | Contents |
|---|---|
| `crates/shared` | movement, vehicles, weapons, items, the island's collision and network messages, shared by client and server |
| `crates/game_server` | match rules, zone, loot, lag compensation, bots and their pathfinding |
| `crates/client` | graphics, character rig, input, prediction, vehicles, voice chat, HUD, menu |
| `crates/master` | accounts, server list, join tokens, EXP |
| `assets` | models, textures, sounds, map |
| `tools` | scripts that generate and process the assets ([how to use them](docs/ASSETS.md)) |
| `deploy` | Dockerfile and Docker Compose |

Built with [Bevy](https://bevy.org) 0.20 for the client, renet for networking, and Axum and PostgreSQL for the master server.

Weapon balance is in `crates/shared/src/weapons.rs`. Zone times and sizes are in `STAGES` in `crates/game_server/src/lib.rs`. If you change anything in `shared`, increase `PROTOCOL_ID` and rebuild both the client and the server.

To test the netcode on a simulated bad connection:

```sh
cargo run --release -p client -- --nettest         # walking and shooting
cargo run --release -p client -- --nettest-ride    # a driver and a passenger in one jeepney
```

## Not done yet

- Supply drops, and reviving teammates
- Bots do not drive
- macOS and Android
- FPS measurements on different GPUs
- Voice chat tested with a real microphone

## Credits

Photo textures, scanned props and the sky come from [Poly Haven](https://polyhaven.com) and [ambientCG](https://ambientcg.com) (CC0). Bodies, clothes, shoes and hair come from [MakeHuman](http://www.makehumancommunity.org) and its community (CC0). Walk and run cycles come from the [CMU motion capture database](http://mocap.cs.cmu.edu).

The K-30, S-38 and BOLO are based on Poly Haven scans. The island, buildings, gear, other firearms and sounds were made for this project by the scripts in `tools`. Full list and licenses: [docs/CREDITS.md](docs/CREDITS.md).
