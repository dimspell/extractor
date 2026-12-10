# extractor

This project reads and writes data files for DISPEL. It ships no game content. You choose the files you edit. Personal use only.

## Supported file formats

### Binary DB files (`.db`)

| File            | Description             |
| --------------- | ----------------------- |
| `WeaponItem.db` | Weapons                 |
| `HealItem.db`   | Healing items           |
| `EditItem.db`   | Edit items              |
| `EventItem.db`  | Event items             |
| `MiscItem.db`   | Misc items              |
| `Monster.db`    | Monster combat stats    |
| `Magic.db`      | Magic spells            |
| `Store.db`      | Shop inventories        |
| `ChData.db`     | Character initial attrs |
| `DrawItem.db`   | Items on the ground     |
| `PrtLvl.db`     | Party level NPC data    |

### INI and text files

| File          | Description                |
| ------------- | -------------------------- |
| `AllMap.ini`  | Map list and configuration |
| `Map.ini`     | Per-map configuration      |
| `Monster.ini` | Monster visual data        |
| `Npc.ini`     | NPC visual data            |
| `Event.ini`   | Event definitions          |
| `Extra.ini`   | Extra entity data          |
| `Wave.ini`    | Wave definitions           |

### Reference files (`.ref`)

| File       | Description             |
| ---------- | ----------------------- |
| `Mon*.ref` | Monster placements      |
| `Npc*.ref` | NPC placements          |
| `Ext*.ref` | Extra entity placements |

### Other formats

| Extension       | Description                           |
| --------------- | ------------------------------------- |
| `.map`          | Map geometry (tiles, sprites, events) |
| `.gtl` / `.btl` | Tilesets (ground / roof, 62x32 tiles) |
| `.spr`          | Character sprites and animations      |
| `.snf`          | Sound effects (custom PCM to WAV)     |
| `.dlg` / `.pgp` | Dialogue scripts and text             |
| `.scr`          | Event scripts                         |


## CLI usage

Build the project first:

```bash
cargo build --release
```

### Extract game data to JSON

```bash
# Extract a specific file
cargo run -- extract -i fixtures/Dispel/Monster.ini
cargo run -- extract -i fixtures/Dispel/CharacterInGame/weaponItem.db --pretty
```

### Patch game files from JSON

```bash
cargo run -- patch -i changes.json -t fixtures/Dispel/CharacterInGame/weaponItem.db --in-place
```

### Validate JSON against schema

```bash
cargo run -- validate -i weapons.json --type weapons
```

### List supported file types

```bash
cargo run -- list
cargo run -- list --filter monster
```

### Generate JSON schema or template

```bash
cargo run -- schema --type weapons
cargo run -- template --type weapons --pretty
```

### Extract sprites and animations

```bash
cargo run -- sprite guard.spr --mode sprite
cargo run -- sprite guard.spr --mode animation
```

### Convert sound files

```bash
cargo run -- sound to-wav sample.snf output.wav
cargo run -- sound from-wav output.wav sample.snf
```

### Map operations

```bash
# Render a map to PNG
cargo run -- map render --map cat1.map --btl cat1.btl --gtl cat1.gtl --output map_render.png

# Extract tiles from a tileset
cargo run -- map tiles cat1.gtl --output out/tiles/

# Generate a sprite atlas
cargo run -- map atlas cat1.btl cat1_atlas.png

# Extract sprites used in a map
cargo run -- map sprites cat1.map --output out/cat1_sprites/
```

### SQLite database import

```bash
cargo run -- database import Dispel/ db.sqlite
```

### Mod packaging

The CLI `mod-pack` command reads `Event*.scr` files from the game `Ref/` folder and writes JSON.

```bash
cargo run -- mod-pack --help
```

### Full CLI reference

```bash
cargo run -- --help
```

## GUI

Launch the desktop editor:

```bash
cargo run -p dispel-gui
```

## Development

The canonical build, format, lint and test commands live in `scripts/ci-commands.sh`.

```bash
make build        # same as scripts/ci-commands.sh build
make cargo_test   # same as scripts/ci-commands.sh test (software Iced backend)
make clippy       # same as scripts/ci-commands.sh clippy
make fmt          # same as scripts/ci-commands.sh fmt
```

### Run the GUI

```bash
cargo run -p dispel-gui
```

### Makefile targets

| Target                        | Description                   |
| ----------------------------- | ----------------------------- |
| `make build`                  | Build all crates              |
| `make cargo_test`             | Run all tests                 |
| `make iced_test`              | Run Iced UI simulation tests  |
| `make clippy`                 | Run linter                    |
| `make fmt`                    | Format all code               |
| `make extract-file FILE=path` | Extract a single file to JSON |
| `make map-render map_id=cat1` | Render a map to PNG           |
| `make database-import`        | Import game data to SQLite    |
| `make sound`                  | Convert SNF to WAV            |
| `make sprite-sprite`          | Extract sprite sheet          |
| `make sprite-animation`       | Extract animations            |
| `make mod-pack`               | Package a mod                 |
| `make help`                   | Show all Makefile targets     |
