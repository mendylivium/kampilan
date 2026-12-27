<h1 align="center">KAMPILAN</h1>

<p align="center">
  A multiplayer team FPS built with Rust and Bevy, set in an old warehouse in San Pedro, Laguna, Philippines.<br>
  <b>Windows and Linux · 16 players · bots · host your own server</b>
</p>

<p align="center"><img src="docs/screenshots/bodega.jpg" alt="Front of the Bodega 7 warehouse" width="100%"></p>

> This is an early version. Team Deathmatch is playable. "Kampilan" is a working title.

## Screenshots

| | |
|---|---|
| ![Firing the AR-4](docs/screenshots/putok.jpg) | ![Aiming down the AR-4 sight](docs/screenshots/tutok.jpg) |
| ![God rays inside the warehouse](docs/screenshots/god-rays.jpg) | ![Shipping containers outside](docs/screenshots/lane.jpg) |
| ![Holding the bolo](docs/screenshots/bolo.jpg) | ![Main menu](docs/screenshots/menu.jpg) |

All screenshots were taken in the game. They were captured with a software renderer, so any FPS shown in them does not reflect real performance.

## Features

- **Team Deathmatch**: Alpha against Bravo, first team to 50 kills wins
- **Bots** that fill empty slots, so you can play alone
- **Seven weapons**, each with its own damage and handling
- **Server-authoritative** movement and hits, with client prediction and lag compensation
- **Accounts, EXP and a server list** through a master server
- **Four graphics presets**, from old PCs to powerful GPUs

### Weapons

![All weapons](docs/screenshots/mga-armas.jpg)

| Weapon | Type | Damage | Rounds per minute | Ammo |
|---|---|---:|---:|---:|
| AR-4 | Assault rifle | 27 | 720 | 30 / 90 |
| RK-7 | Assault rifle | 35 | 600 | 30 / 90 |
| SM-9 | Submachine gun | 21 | 860 | 30 / 120 |
| LR-7 | Sniper rifle | 95 | 45 | 5 / 25 |
| P-12 | Pistol | 26 | 420 | 12 / 48 |
| BOLO | Melee | 60 | 110 | – |
| FRAG | Grenade | 130 | – | 2 |

### Characters

![Alpha and Bravo, front and back](docs/screenshots/characters.jpg)

## Play

1. Download the Windows or Linux archive from this repo's **Releases**.
2. Extract it. Keep the program and the `assets` folder side by side.
3. Open `kampilan.exe` (Windows) or `./kampilan` (Linux).
4. Choose **Practice kasama ang bots** (practice with bots).

The in-game text is in Taglish (Tagalog and English).

| Key | Action | Key | Action |
|---|---|---|---|
| WASD | move | 1 2 3 4 / wheel | rifle, pistol, bolo, grenade |
| Mouse 1 / 2 | fire / aim | Q | last weapon |
| Space | jump | R | reload |
| Ctrl or C | crouch | B | choose a primary weapon |
| Shift | walk (silent) | T | chat |
| Tab | scores | Esc | menu |

If the game crashes, it writes a `crash.txt` next to the program. Please attach it to your issue.

### Graphics

The game picks a preset for your GPU on first launch. You can change it in Settings.

| Preset | For | Includes |
|---|---|---|
| Low | old PCs, no GPU | baked light and shadows, 1K textures |
| Medium | integrated GPUs | real-time shadows, bloom, 1K textures |
| High | gaming GPUs | 2K textures, SSAO, contact shadows, sharpening |
| Ultra | powerful GPUs | everything in High, god rays, highest SSAO |

## Build from source

You need [Rust](https://rustup.rs) 1.97.1 or newer. The first build takes a while because it compiles Bevy.

```sh
cargo run --release -p client          # game
cargo test -p shared -p game_server    # tests
```

On Linux (Debian or Ubuntu), install these first:

```sh
sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev pkg-config
```

To build the `.exe` from Linux, run `tools/build_windows.sh` (requires `mingw-w64`).

## Host a server

### LAN, no accounts

```sh
cargo run --release -p game_server -- --name "My Server" --port 27100
```

Open UDP port 27100 in your firewall. In the game, choose **Direct connect (LAN)** and enter the server's IP address.
Run with `--help` to see the other options: number and skill of bots, kills to win, and match length. The help text is in Taglish.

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
| `crates/shared` | movement, weapons, collision and network messages, shared by client and server |
| `crates/game_server` | tick loop, lag compensation, bots, match rules |
| `crates/client` | graphics, input, prediction, HUD, menu |
| `crates/master` | accounts, server list, join tokens, EXP |
| `assets` | models, textures, sounds, map |
| `tools` | scripts that generate the assets ([how to use them](docs/ASSETS.md)) |
| `deploy` | Dockerfile and Docker Compose |

Built with [Bevy](https://bevy.org) 0.20 for the client, renet for networking, and Axum and PostgreSQL for the master server.

Weapon balance is in `crates/shared/src/weapons.rs`. If you change anything in `shared`, increase `PROTOCOL_ID` and rebuild both the client and the server.

To test the netcode on a simulated bad connection:

```sh
cargo run --release -p client -- --nettest
```

## Not done yet

- Bomb mode and shop
- macOS and Android
- More natural character and hand animation
- FPS measurements on different GPUs

## Credits

Fonts: [Anton](assets/fonts/OFL-Anton.txt) and [Fira Sans](assets/fonts/OFL-FiraSans.txt), both under the SIL Open Font License.
All other models, textures and sounds are generated by the scripts in `tools`.
