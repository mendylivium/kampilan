<h1 align="center">KAMPILAN</h1>

<p align="center">
  A shooter built with Rust and Bevy, set on a Philippine island.<br>
  <b>Windows and Linux · battle royale, invasion, team deathmatch, free for all, capture points and bomb site · bots · jeepneys, motorcycles, a tank and a backhoe · revive your squad · voice chat · private rooms on your own server</b>
</p>

<p align="center"><img src="docs/screenshots/banner.jpg" alt="Players fighting on the main street of San Pedro" width="100%"></p>

> This is an early version. "Kampilan" is a working title.

## Screenshots

| | |
|---|---|
| ![The C-130 over the island](docs/screenshots/c130.jpg) | ![Parachuting with the KAMPILAN canopy](docs/screenshots/parachute.jpg) |
| ![Capture Points: a fight at point B](docs/screenshots/capture.jpg) | ![Bomb Site: the bomb is planted](docs/screenshots/bombsite.jpg) |
| ![The view through the goggles of an FPV drone, closing in on a tank](docs/screenshots/fpv.jpg) | ![A drone pilot with goggles and a controller](docs/screenshots/piloto.jpg) |
| ![The scope of the tank](docs/screenshots/scope.jpg) | ![A downed player holding the wound](docs/screenshots/nakadown.jpg) |
| ![The gunner on top of the tank](docs/screenshots/gunner.jpg) | ![The FPV drone with its warhead](docs/screenshots/drone.jpg) |
| ![Aiming the RPG in third person](docs/screenshots/rpg.jpg) | ![An explosion next to supply crates](docs/screenshots/putok.jpg) |
| ![A supply crate coming down on a parachute](docs/screenshots/crate.jpg) | ![Setting up a mortar](docs/screenshots/mortar.jpg) |
| ![A house with its front wall blown open by C4](docs/screenshots/butas.jpg) | ![A two-storey house coming down](docs/screenshots/guho.jpg) |
| ![An overturned jeepney and pickup](docs/screenshots/taob.jpg) | ![Choosing a character](docs/screenshots/tauhan.jpg) |
| ![A pickup with two squad mates in the bed](docs/screenshots/pickup.jpg) | ![Faces and clothes in golden hour light](docs/screenshots/mukha.jpg) |
| ![C4 in hand](docs/screenshots/c4.jpg) | ![A trip bomb with its wire across the road](docs/screenshots/tripbomb.jpg) |
| ![A truck with an open cargo bed](docs/screenshots/trak.jpg) | ![All twenty weapons](docs/screenshots/mga-armas.jpg) |
| ![Driving a jeepney past puddles](docs/screenshots/jeep.jpg) | ![Two players hanging on the back of a jeepney](docs/screenshots/sabit.jpg) |
| ![Puregreen supermarket](docs/screenshots/puregreen.jpg) | ![MangRonalds](docs/screenshots/mangronalds.jpg) |
| ![Beelijins](docs/screenshots/beelijins.jpg) | ![Betamart](docs/screenshots/betamart.jpg) |
| ![Madali](docs/screenshots/madali.jpg) | ![The aisles inside Madali](docs/screenshots/madali-loob.jpg) |
| ![Driving the backhoe](docs/screenshots/backhoe.jpg) | ![The bulldozer with a squad mate on the side](docs/screenshots/bulldozer.jpg) |
| ![A shockwave leaving a blast](docs/screenshots/shockwave.jpg) | ![A tank losing its turret](docs/screenshots/tore.jpg) |
| ![A mango tree knocked over by a vehicle](docs/screenshots/puno.jpg) | ![A sari-sari store on fire](docs/screenshots/liyab.jpg) |
| ![The tank, with a squad mate riding on its back](docs/screenshots/tanke.jpg) | ![A burnt-out jeepney and motorcycle](docs/screenshots/wasak.jpg) |
| ![The stairwell of the three-storey building](docs/screenshots/hagdan.jpg) | ![The elementary school](docs/screenshots/eskwela.jpg) |
| ![Reviving a teammate](docs/screenshots/revive.jpg) | ![Motorcycles leaning into a turn](docs/screenshots/banking.jpg) |
| ![Two Touch 150 scooters](docs/screenshots/touch.jpg) | ![Four people in a TROPA EV](docs/screenshots/ebike.jpg) |
| ![The Rider 150 in gold and white, black, and maroon](docs/screenshots/motor.jpg) | ![A tricycle with two riders](docs/screenshots/trike.jpg) |
| ![Fog over the rice fields](docs/screenshots/hamog.jpg) | ![A molotov burning on a wet street in the rain](docs/screenshots/ulan.jpg) |
| ![An abandoned sari-sari store](docs/screenshots/sarisari.jpg) | ![A road still under construction, with its project sign](docs/screenshots/gawaan.jpg) |
| ![Lying prone](docs/screenshots/dapa.jpg) | ![Rice fields](docs/screenshots/bukid.jpg) |
| ![Skydiving over the town](docs/screenshots/skydive.jpg) | ![The line and ring that show where a grenade lands](docs/screenshots/granada.jpg) |
| ![Choosing a mode and a map](docs/screenshots/modes.jpg) | ![The beach](docs/screenshots/dagat.jpg) |
| ![Red marks on the map and compass show gunfire](docs/screenshots/marka.jpg) | ![The island map with the safe zone](docs/screenshots/mapa.jpg) |
| ![Rooms on a server](docs/screenshots/rooms.jpg) | ![Effects you can switch on or off](docs/screenshots/epekto.jpg) |

All screenshots come from the game engine; some are posed scenes. The weapon picture is a render of the game models. The screenshots were captured with a software renderer, so any FPS shown in them does not reflect real performance.

## Features

- **Battle royale**: jump from the plane, find weapons, stay inside the shrinking zone, be the last one standing
- **Invasion**: two teams fight over the whole island, place by place, with supplies, tanks and a 2-minute window to win back what was lost
- **Four more modes on small maps**: Team Deathmatch, Free for All, Capture Points and Bomb Site, for up to 16 players, with bots filling the empty places
- **Solo or squads** of up to 4 in battle royale
- **A 2 × 2 km island** with ten named places: towns, a pier, a school, a military camp, a resort, a mine, rice fields and a radio tower on a mountain
- **Down and revive**: in a squad, running out of health knocks you down instead of killing you. A teammate can bring you back
- **Stores and fast food**: Madali, Betamart, Puregreen, MangRonalds and Beelijins, 16 branches in seven places. All can be entered, with stocked shelves, kitchens, storerooms and loot. The names and signs are made up for the game
- **A backhoe and a bulldozer** you can drive, parked at the road works in San Pedro
- **FPV drones**: put on the goggles, fly the drone through its own camera with static and all, and blow it up on a target. If the pilot dies, the drone loses its motors and falls, still carrying its speed
- **A tank** for four, with a gunner on top. It is found only at the military camp or dropped by plane
- **C4 and trip bombs**: stick C4 on a wall, a door or somebody's vehicle and set it off with the remote, or stretch a wire across a path and wait
- **Jeepneys, pickups, trucks, tricycles, motorcycles, a scooter and a four-wheel e-bike** you can drive or ride with your squad. There are two jeepney designs and ten liveries, each with its own name. Two people can hang on the back of a jeepney and still shoot
- **Weather** that changes from match to match: golden hour, foggy, overcast or rain with thunder
- **See where the shooting is**: gunfire near you shows as red marks on the map and the compass, before you get hit
- **Big explosions**: a fireball that turns into thick smoke, flying dirt and embers, and a shockwave that bends the view, flattens the grass and reaches you a moment later when you are far away
- **Buildings come down piece by piece** in battle royale: a blast opens a hole where it lands, in a wall, a floor or the roof. Parts that lose their support fall, and when most of a floor's walls are gone, everything above it collapses into rubble you can climb and take cover in. Falling concrete kills
- **Vehicles roll over** in hard turns at speed, after a glancing crash or from a nearby blast, and can be pushed back on their wheels
- **Ten characters to choose from**, five men and five women, each with a picture in the menu
- **Things break**: trees snap when a jeepney hits them, huts collapse, and molotovs and blasts set huts on fire
- **Ragdolls and wrecks**: bodies are thrown by blasts, bullets and cars, and vehicles dent where they are hit. A destroyed vehicle loses its wheels and burns, and a tank's turret is blown off
- **Climb** over railings and fences and through windows, **crouch** or **go prone**
- **Auto pickup** for ammo, healing items and better armor. It never swaps the gun you are holding
- **Proximity voice chat**: players within 45 m hear you, louder the closer they are
- **Most buildings can be entered**, and loot is placed inside and around them
- **Twenty weapons**, plus vests, helmets, bandages and first aid kits
- **Bullets that fly**: every shot has a speed, drops with gravity and slows down in the air. Aim above far targets and ahead of moving ones
- **Muzzle flashes** that differ from gun to gun and from shot to shot
- **Recoil** that climbs and drifts differently on every gun, and that you can pull back down with the mouse
- **RPG and mortar**, with a map to aim the mortar on
- **Supply crates** on the ground and dropped by plane, with the best guns inside
- **First person or third person**, switched with one key. Aiming in third person brings up the sights
- **Rooms**: one server runs many matches at once. Make a public room, or a private one with a code for your friends
- **Ten characters**, five women and five men, each with their own face, hair and outfit. All the women share one body size, and so do all the men
- **Bots** that parachute, loot, heal, fight and run from the zone, so you can play alone
- **Server-authoritative** movement, hits and loot, with client prediction and lag compensation
- **Accounts, EXP and a server list** through a master server
- **Small installer and in-game updates** that download only what changed
- **Golden hour light and eleven effects you can switch on or off**, with four presets, a render scale and an FPS cap, from old PCs to powerful GPUs

A battle royale match lasts about 7 to 8 minutes with 40 players.

### Modes

| Mode | Goal | Respawn |
|---|---|---|
| Battle Royale | be the last player or squad standing | no, but squad mates can revive you |
| Invasion | attackers take all 10 places on the island; defenders stop them | attackers after 6 seconds, defenders after 14 |
| Team Deathmatch | first team to 40 kills, or the most after 8 minutes | after 4 seconds |
| Free for All | first player to 20 kills, or the most after 8 minutes | after 4 seconds |
| Capture Points | first team to 300. Every point you hold scores 1 per second | after 4 seconds |
| Bomb Site | first team to 5 rounds | next round |

**Invasion** uses the whole battle royale island, with its vehicles and breakable buildings, for up to 60 players. The places are fought over in five sectors of two: Pier and Resort, San Pedro and Tabing-Dagat, Bukid and Kampo, Baryo Itaas and Eskwela, Tore and Minahan.

- Stand inside the ring around the flag, on foot, to take a place. The side with more players there wins it, faster with a bigger lead.
- When the attackers take a place, the defenders have 2 minutes to win it back. After that it is gone for good, and the attackers can spawn there.
- Attackers share a pool of lives. They lose if it runs out, or if a sector takes longer than 12 minutes. Every place they secure adds more lives.
- While dead, pick where to spawn with Q and E. Defenders can spawn in any place they still have.
- Each place has three supply crates that refill your ammo, bandages, grenades and armor. An opened crate fills up again after 45 seconds. A plane drops an extra crate at every secured place, and now and then at the front line.
- Both teams get a tank, jeepneys and pickups in every sector. The teams swap sides after each match.

**Capture Points**: stand inside the ring of A, B or C with no enemy in it. One player needs about 6 seconds, more players are faster. A held point stays yours until the other team takes it.

**Bomb Site**: one attacker carries the bomb. At A or B, hold F for 4 seconds to plant it. It explodes after 40 seconds unless a defender holds F next to it for 6 seconds. Defenders also win when the 1:45 runs out before it is planted. If the carrier dies, another attacker picks the bomb up by walking over it. The teams swap sides after round 4.

Team Deathmatch, Free for All, Capture Points and Bomb Site use small maps: **Talipapa** (a market around a covered court), **Daungan** (a container yard), **Kuta** (a military post) and **Baryo** (huts and houses). They are islets in the corners of the big map, about 120 × 90 m each, and both halves are mirrored so the sides are even. Leaving the blue ring hurts you.

You start with a loadout, picked in the menu, in the pause menu or with the keys 1 to 8 while you are dead:

| Loadout | Weapons | Vest | Helmet |
|---|---|---:|---:|
| Assault | AR-4, P-12 | 2 | 1 |
| Rifleman | RK-7, P-12 | 2 | 1 |
| Vanguard | AU-5, P-12 | 2 | 1 |
| Runner | SM-9, S-38 | 1 | 1 |
| Breacher | VK-12, P-12 | 3 | 2 |
| Marksman | DM-14, P-12 | 1 | 1 |
| Sniper | LR-7, S-38 | 1 | 1 |
| Support | MG-5, P-12 | 2 | 2 |

Everyone also gets two grenades, a smoke and two bandages. Health comes back after 5 seconds without a hit, and you cannot be hurt for the first 2 seconds after a respawn unless you shoot. There is no loot and there are no vehicles, and nothing breaks: buildings and trees stay whole.

### Characters

![The ten characters](docs/screenshots/characters.jpg)

### Weapons

![All weapons](docs/screenshots/mga-armas.jpg)

| Weapon | Type | Ammo | Damage | Rounds per minute | Magazine | Bullet speed |
|---|---|---|---:|---:|---:|---:|
| AR-4 | Assault rifle | 5.56 mm | 24 | 750 | 30 | 560 m/s |
| AU-5 | Bullpup rifle | 5.56 mm | 23 | 690 | 30 | 580 m/s |
| RK-7 | Assault rifle | 7.62 mm | 30 | 600 | 30 | 490 m/s |
| SM-9 | Submachine gun | 9 mm | 19 | 880 | 30 | 370 m/s |
| VK-12 | Shotgun | 12 gauge | 13 × 9 | 66 | 6 | 330 m/s |
| MG-5 | Machine gun | 7.62 mm | 28 | 720 | 100 | 510 m/s |
| DM-14 | Marksman rifle, scope | 7.62 mm | 46 | 300 | 10 | 560 m/s |
| K-30 | Bolt-action rifle, scope | 7.62 mm | 79 | 48 | 5 | 520 m/s |
| LR-7 | Sniper rifle, scope | .338 | 118 | 40 | 5 | 600 m/s |
| P-12 | Pistol | 9 mm | 24 | 420 | 15 | 340 m/s |
| S-38 | Heavy pistol | 9 mm | 33 | 300 | 8 | 320 m/s |
| RPG | Rocket launcher | Rocket | 150, blast radius 6.6 m | – | 1 | speeds up in flight |
| MORTAR | Mortar, 45 to 385 m | 81 mm | 145, blast radius 8.2 m | – | 1 | high arc |
| BOLO | Melee, always carried | – | 55 | 100 | – | – |
| BALISONG | Fast melee, double damage from behind | – | 34 | 190 | – | – |
| GRENADE | Frag grenade | – | 130 | – | – | – |
| MOLOTOV | Fire that burns for 9 seconds | – | 16 per second | – | – | – |
| SMOKE | Smoke grenade | – | – | – | – | – |
| C4 | Sticky bomb set off by remote | – | 175, blast radius 8.4 m | – | – | – |
| TRIP BOMB | Bomb with a tripwire | – | 145, blast radius 6.6 m | – | – | – |

Damage is for a body hit at close range without armor. Players have 100 HP.

Sights are set for 100 m (50 m for the SM-9, 25 m for the pistols). At 300 m, an LR-7 bullet takes about half a second and falls 1.3 m. The scope has marks for the drop and shows the distance.

**RPG**: fire it at vehicles, windows and groups. Keep clear of the back of the tube.

**C4**: hold Mouse 1 and let go to toss it. It sticks to the first thing it touches, also to a vehicle, and moves along with it. Mouse 2 sets off everything you have placed, from any distance. When your last C4 is out, the remote is in your hand: either mouse button works. If you die, your C4 goes dead.

**Trip bomb**: aim at a wall or the ground within 3 m. The green line shows where the wire will go; click to place it. On a wall, the wire runs straight out to the opposite wall or to a stake in the ground. It arms after a moment and goes off when an enemy or an enemy's vehicle touches the wire. Your squad can walk through it, and it keeps working after you die.

The light on a placed bomb is green for your squad and red for enemies, and you can hear it beep up close. Shooting a bomb, or another blast next to it, sets it off.

**Breaking buildings**: how much a blast removes depends on the weapon. C4 opens a hole about 6 m wide, a mortar shell or tank cannon about 4.5 m, an RPG or drone about 4 m. Grenades only chip a wall. Wood and roofing break more easily than concrete. Four to ten blasts around the ground floor bring down a house; the three-storey building takes more. "Tipak at alikabok" in the effects menu controls how much debris and dust you see, not the damage itself.

**Mortar**: stand in the open with no roof above you, then hold right click to set it up. A map opens: move the mouse to turn and to set the distance, then fire. The shell takes several seconds to land.

### FPV drone

![The feed breaking up as the signal weakens](docs/screenshots/fpv-hina.jpg)

You find drones as loot, most often in supply crates, and can carry two. Press K to kneel down and put on the goggles. After a moment you see what the drone sees.

| Key | Action |
|---|---|
| Mouse | look and steer |
| W S A D | forward, back, left, right. The drone flies where you look |
| Space / Ctrl | up / down |
| Shift | boost |
| Mouse 1 | blow it up |
| F or K | let go of the drone and take off the goggles |

- It also explodes when it hits something hard, and next to an enemy or their vehicle. The blast does up to 155 damage within 6.4 m.
- It flies at about 110 km/h, or 160 km/h with boost. The battery lasts 80 seconds.
- The signal fades with distance and is gone at about 430 m. Buildings and hills between you and the drone cut it in half. The weaker the signal, the more static you see.
- Your body stays where you left it and can be shot. The feed warns you when that happens. If you die, get knocked down, or lose the signal or battery, the motors stop. The drone keeps its speed as it falls, and explodes if it lands hard.
- You can shoot a drone down. Listen for the motors.

### Down and revive

In a squad, a player who runs out of health goes down. They sit propped on one hand, holding the wound. They can slide slowly in any direction but not shoot, and bleed out in 60 seconds. Each time they go down again, that time gets shorter: 40, 25, then 12 seconds.

To help, stand next to them and hold F for 6 seconds. They get up with 30 HP. Moving or letting go cancels it. Enemies can still finish a downed player, and if everyone in the squad is down, the squad is out. When you play solo, you die right away.

### Supply crates

Wooden crates are scattered around the island from the start. From about a minute into the match, a plane also drops a big one with a red parachute and red smoke. It shows on everyone's map, so expect company. Stand next to a crate and press F to open it.

Sometimes the plane drops a tank instead, at most one per match.

### Vehicles

| | Seats | Top speed | Horn | Extra |
|---|---:|---:|---|---|
| Jeepney | 8 + 2 hanging on the back | about 75 km/h | yes | rev the engine for black smoke; alarm while braking |
| Tricycle | 4 | about 58 km/h | yes | smaller and quicker to turn |
| Pickup 4x4 | 4 + 4 in the bed | about 99 km/h | yes | three colors; people in the bed can shoot all around |
| Truck | 2 + 6 in the open cargo bed | about 70 km/h | yes | three liveries; slow to start but tough |
| Rider 150 | 2 | about 108 km/h | yes | the fastest, but a hard crash throws the riders off; eight colors |
| Touch 150 | 2 | about 99 km/h | yes | scooter that gets up to speed quickly; five colors |
| TROPA EV | 4 | about 48 km/h | yes | four-wheel e-bike, almost silent |
| Kalabaw Tank | driver, gunner and 2 on the back | about 45 km/h | – | cannon with a 4-second reload, deadly within 5 m of the hit; .50 caliber machine gun on top |
| Backhoe | 1 | about 23 km/h | Mouse 2 | swings its bucket |
| Bulldozer | 1 + 2 on the sides | about 29 km/h | Mouse 2 | blade that pushes and crushes vehicles |

Vehicles take damage from bullets, grenades and crashes. A burning one explodes after a few seconds, so get out. Hard hits leave dents, and an exploded vehicle stays on the road as a wreck.

Vehicles can drive through trees, huts, wooden fences, crates and barrels. Each one costs speed: a jeepney, pickup or truck needs about 9 km/h for a coconut tree and 18 km/h for a mango tree, tricycles can only take the thin ones, and motorcycles only banana plants. The tank, backhoe and bulldozer barely slow down.

Electric posts and lamp posts fall too, and pull their wires down. A jeepney, pickup or truck needs about 18 km/h; tricycles and motorcycles just crash into them.

The tank, backhoe and bulldozer drive straight through houses and leave a hole behind. A jeepney, pickup or truck at 22 km/h or more breaks through concrete fences. A house wall stops it, but above about 30 km/h the crash still knocks a hole in the wall, damages the vehicle and hurts everyone inside.

Jeepneys, pickups, trucks, tricycles and the e-bike can roll over. Full steering near top speed does it, and so does hitting something at an angle or a blast close by. An overturned vehicle cannot drive: get out and press F next to it to set it upright.

Motorcycles lean into turns, and the faster you go, the wider they turn.

**The tank** has one driver, who also fires the cannon. WASD drives, the mouse turns the turret, and Mouse 1 fires. The turret is heavy: it takes about 4 seconds to turn halfway around, so face the tank toward trouble. It stays on target while the tank turns under it. Hold Mouse 2 for the scope, which zooms in and shows the distance. The cannon aims at whatever is in the center of the screen and allows for the drop of the shell. The circle shows where the shell would land right now, so fire when it reaches the center; it is red while reloading. Firing rocks the whole tank. The driver is safe from bullets, but the squad mates riding on the back are not. Bullets do nothing to the tank. It takes about three direct RPG hits to destroy it; mortars, molotovs and grenades also hurt it. A shell kills anyone within 5 m of where it lands, whatever vest they wear, and hurts people up to 11 m away; walls still give cover. One direct hit destroys a jeepney, pickup or truck, and another tank takes three.

**The gunner** stands in the hatch on top of the tank and fires the CAL .50 in any direction. It turns with the turret, never runs out of ammo, and needs 5 seconds for a new belt after 100 rounds. Mouse 1 fires, Mouse 2 aims and R changes the belt. Only the lower body is covered by the tank, so the gunner can be shot. The other two seats are for passengers, who use their own guns. Press E to change seats.

**Huts** and sari-sari stores burn for about 17 seconds before they fall down, and anyone inside gets hurt. Loot inside drops to the ground. A rocket, mortar or tank shell flattens one right away. Everyone in the match sees the same damage, and everything is whole again in the next match.

**The backhoe and bulldozer** are only at the road works in San Pedro, one of each per match, next to the project sign. In the backhoe, the mouse turns the cab and raises or lowers the arm, and Mouse 1 slams the bucket down on whatever is in front. In the bulldozer, Mouse 1 raises or lowers the blade, which also stops bullets from the front. Both beep while reversing.

## Play

**With the installer (small, about 3 MB)**

1. From this repo's **Releases**, download `Kampilan-Setup.exe` (Windows) or `Kampilan-Setup-Linux`.
2. Run it. It downloads the game, about 200 MB, and picks up where it stopped if the connection drops. On Linux: `chmod +x Kampilan-Setup-Linux && ./Kampilan-Setup-Linux`.
3. Open Kampilan and choose **Practice with bots**.

The installer is not signed, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**. It installs for your user only and never asks for admin rights. To remove the game, use **Settings > Apps** in Windows.

**Without the installer**

1. Download `Kampilan-Windows.zip` or `Kampilan-Linux.tar.gz` from **Releases** and extract it. Keep the program and the `assets` folder side by side.
2. Open `kampilan.exe` (Windows) or `./kampilan` (Linux).

### Updates

![The update card in the menu](docs/screenshots/update.jpg)

When a newer version is out, a card appears in the main menu. Press **Update**: the game downloads only the files that changed, shows the progress, then restarts. Your settings stay. This works with the installer and with the extracted archive, from version 0.3.5 on.

The game is in English. Place names and shop signs stay Filipino.

| Key | Action | Key | Action |
|---|---|---|---|
| WASD | move, swim, steer in the air | 1 2 | main weapons |
| Shift | sprint | 3 4 | pistol, bolo or balisong |
| Space | jump, vault, leave the plane, open the parachute | 5 or G | grenade, C4, trip bomb, molotov or smoke; press again to switch. Hold Mouse 1 to get ready: a line shows the path and a ring shows where it lands. Let go to throw |
| Ctrl or C | crouch | 6 7 | bandage, first aid kit |
| Z | go prone, stand up | V | hold to talk |
| N | mute or unmute everyone's voice | E | change seats in a vehicle |
| Mouse 1 / 2 | fire / aim | H | heal with what you have |
| R | reload | Q / wheel | last weapon / next weapon |
| F | pick up, open a crate, get in or out of a vehicle; hold to revive a teammate, plant or defuse | X | drop the weapon |
| M | map | T | chat |
| Tab | scoreboard | Esc | menu |
| B | first person or third person; vehicles switch to third person by themselves | P | start the match now (the room's host) |
| K | put on the FPV drone's goggles, or take them off | Mouse 2 with C4 or the remote | set off your C4 |

Driving: WASD to steer, Space to brake, Mouse 1 for the horn (the cannon in the tank, the bucket in the backhoe, the blade in the bulldozer), Mouse 2 to rev the jeepney.

To hang on the back of a jeepney, walk up to its rear step while someone is driving and press F.

On the map, a red dot is gunfire, a yellow dot is an explosion and a red cross is where someone fell.

Voice chat opens the microphone only while you are in a match. In Settings you can switch between push to talk, open mic and off.

If the game crashes, it writes a `crash.txt` next to the program. Please attach it to your issue.

### Graphics

The game picks a preset for your GPU on first launch. You can change it in Settings.

| Preset | For | Includes |
|---|---|---|
| Low | old PCs, integrated GPUs | every effect off, baked light, shadows close to you, no grass, half-size textures |
| Medium | entry-level GPUs | longer shadows, grass, ground mist, denser rain, half-size textures |
| High | gaming GPUs | full textures, more grass, sharpening |
| Ultra | powerful GPUs | farthest grass, shadows and detail |

Under **Settings > Effects** you can switch each of these on or off, whatever the preset:

| Effect | What it does | On from |
|---|---|---|
| Soft shadows * | shadow edges get softer with distance, plus small contact shadows | High |
| Ambient occlusion * | darker corners and creases | High |
| Subsurface scattering | light glows through skin and ears | Medium |
| Planar reflection * | puddles and the sea mirror the world around them | Ultra |
| GPU particles | thicker sparks, debris, smoke and fire, moved by the GPU | Medium |
| Volumetric light * | sun shafts through trees and buildings | High |
| Motion blur | blur when you turn or things move fast | High |
| Color grade | warm light, cool shadows, slight film grain | Medium |
| Bloom | glow around bright light | Medium |
| Shockwave | explosions bend the view and flatten nearby grass | Medium |
| Moving hair | hair swings with running, jumps and wind, with a strand-like shine | Low |

The ones marked * are the heaviest. Turn those off first if the game is slow.

If the picture flickers, switch the effects off one at a time to find the cause, and please open an issue with your GPU model and the name of the effect.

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

On GitHub, open **Actions > Release > Run workflow** and press the green button. It uses the version in `Cargo.toml`, and stops if you type a different one, because the updater compares the two. Pushing a tag such as `v0.3.2` does the same. [`release.yml`](.github/workflows/release.yml) builds the Windows and Linux versions, plus a small Linux server archive, and puts them straight on the Releases page. It keeps no Actions artifacts or caches. Tick **Check only** to build and test without making a release.

Each release also gets a `.pak` and a `.json` file. The `.pak` holds every file of the game, compressed one by one, and the `.json` lists them with their SHA-256. The installer and the in-game updater read these two, so keep them on the release. The notes shown on the update card come from [`packaging/BAGO.txt`](packaging/BAGO.txt).

To try an update without a release:

```sh
cargo build --release -p patch --features pack
target/release/pack FOLDER out/Kampilan-Linux 0.3.6 packaging/BAGO.txt   # FOLDER holds the program and assets
KMP_UPDATE=http://127.0.0.1:8000 ./kampilan                              # any web server that supports Range
```

## Host a server

### On a VPS, with rooms

This is the simplest way to play with friends anywhere. One server holds many rooms, and each room is its own match. You need a 64-bit Linux VPS with glibc 2.35 or newer (Ubuntu 22.04, Debian 12).

1. Copy `Kampilan-Server-Linux.tar.gz` from **Releases** to the VPS and extract it.
2. Install it as a service. The numbers are the most rooms and the most players:

   ```sh
   cd Kampilan-Server
   sudo ./install.sh "My Server" 30 300
   ```

3. Open UDP port 27100 in the firewall of your VPS provider.
4. In the game, choose **Play online (rooms)** and enter the server's IP address. Join a room from the list, or make one: name, mode, map, players, squad size, bots, weather and whether it is private.

A private room is not in the list. It has a five-letter code that your friends type in. The one who made the room is the host and can press P to start right away.

To save your friends from typing the address, put it in a file called `server.txt` next to the game, for example `203.0.113.10:27100`.

Settings are in `/etc/kampilan-server.conf`. To read the log, run `journalctl -u kampilan-server -f`. To update, extract the new version and run `install.sh` again. The server and the game must be the same version.

Measured on a 2-core cloud machine, with simulated players moving and shooting on the same machine:

| Players | Rooms | Server CPU | Memory | Bandwidth | Packets lost |
|---:|---:|---:|---:|---:|---:|
| 150 | 6 | 22% of one core | 43 MB | – | 0% |
| 400 | 20 | 62% of one core | 111 MB | 43 Mbit/s | 0% |

The rooms run in parallel, so more cores hold more rooms. To measure your own machine, start a server and run `cargo run --release -p game_server --bin stress -- 127.0.0.1:27100 --clients 200 --per-room 25 --bots 40 --secs 60`.

### LAN, one match

```sh
cargo run --release -p game_server -- --name "My Server" --port 27100
```

Open UDP port 27100 in your firewall. In the game, choose **Play online (rooms)** and enter the server's IP address.

| Option | Meaning | Default |
|---|---|---|
| `--mode M` | `royale`, `invasion`, `tdm`, `ffa`, `capture` or `bomb` | `royale` |
| `--map M` | `talipapa`, `daungan`, `kuta` or `baryo`, for every mode except `royale` and `invasion` | changes every match |
| `--squad N` | players per squad in battle royale, 1 to 4 | 1 |
| `--bots N` | fill the match with bots up to N players, 0 for none | 40 |
| `--skill 0..1` | how good the bots are | 0.5 |
| `--lobby N` | seconds to wait before a match | 30 |
| `--weather W` | `sunny`, `foggy`, `cloudy` or `rainy` | changes every match |
| `--rooms N` | run up to N rooms, made by the players, instead of one match | 0 |
| `--max-players N` | most players on the whole server, with `--rooms`, up to 1024 | 500 |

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

## Landing page

The website is in `site/`: plain HTML, CSS and JavaScript with no build step. On Cloudflare Pages, connect this repo, leave the build command empty and set the build output directory to `site`. Its download buttons always point to the latest release.

## Code

| Folder | Contents |
|---|---|
| `crates/shared` | movement, vehicles, weapons, items, the island's collision and network messages, shared by client and server |
| `crates/game_server` | match rules, rooms, zone, loot, projectiles, lag compensation, bots and their pathfinding |
| `crates/client` | graphics, character rig, input, prediction, vehicles, voice chat, HUD, menu |
| `crates/master` | accounts, server list, join tokens, EXP |
| `crates/patch` | in-game updates: file list, download, checks and swapping files; also packs a release |
| `crates/setup` | the installer for Windows and Linux |
| `assets` | models, textures, sounds, map |
| `tools` | scripts that generate and process the assets ([how to use them](docs/ASSETS.md)) |
| `deploy` | Dockerfile and Docker Compose |

Built with [Bevy](https://bevy.org) 0.20 for the client, renet for networking, and Axum and PostgreSQL for the master server.

Weapon balance is in `crates/shared/src/weapons.rs`. Zone times and sizes are in `STAGES` in `crates/game_server/src/lib.rs`. The other modes are in `crates/shared/src/laro.rs` and `crates/game_server/src/laro.rs`, and their maps are made by `tools/isla/arena.py`. If you change anything in `shared`, increase `PROTOCOL_ID` and rebuild both the client and the server.

To test the netcode on a simulated bad connection:

```sh
cargo run --release -p client -- --nettest         # walking and shooting
cargo run --release -p client -- --nettest-ride    # a driver and a passenger in one jeepney
```

## Not done yet

- Bots do not drive, and do not use or shoot at drones
- macOS and Android
- FPS measurements on different GPUs. The effects have only been checked with a software renderer
- Voice chat tested with a real microphone

## Credits

Photo textures, scanned props and the sky come from [Poly Haven](https://polyhaven.com) and [ambientCG](https://ambientcg.com) (CC0). Bodies, clothes, shoes and hair come from [MakeHuman](http://www.makehumancommunity.org) and its community (CC0). Walk and run cycles come from the [CMU motion capture database](http://mocap.cs.cmu.edu).

The K-30, S-38 and BOLO are based on Poly Haven scans. The island, buildings, gear, other firearms and sounds were made for this project by the scripts in `tools`. Full list and licenses: [docs/CREDITS.md](docs/CREDITS.md).
