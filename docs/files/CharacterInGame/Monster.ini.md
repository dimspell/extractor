# Monster.ini

## File Information

### Overview

The tool reads `Monster.ini` as a CSV file with comments. Each row holds a visual type ID, a name, a sprite filename and five Wave.ini sound IDs.

### File Structure

**Location**: `Monster.ini`
**Encoding**: WINDOWS-1250 (Central European character encoding)
**Format**: CSV (Comma-Separated Values) with comments

### Format Specification

```ini
; Comment line explaining field structure
id,name,sprite_filename,attack_seq,hit_seq,death_seq,walk_seq,cast_seq
0,null,null,0,0,0,0,0
1,MonsterName,monster.spr,101,102,103,104,105
2,MonsterName,monster.spr,106,107,108,109,110
...
```

### Field Definitions

| Field           | Type   | Description                             |
|-----------------|--------|-----------------------------------------|
| id              | i32    | Unique monster visual type identifier   |
| name            | string | Monster display name or "null"          |
| sprite_filename | string | SPR filename or "null" for no sprite    |
| attack_seq      | i32    | Wave.ini sound ID for the approach cry  |
| hit_seq         | i32    | Wave.ini sound ID for a successful hit  |
| death_seq       | i32    | Wave.ini sound ID for death             |
| walk_seq        | i32    | Wave.ini sound ID for the post-strike cry |
| cast_seq        | i32    | Wave.ini sound ID for spellcasting      |

### Sound Fields

The five numeric columns are Wave.ini sound IDs, not sprite animation sequences:

**Sound IDs:**

- **0**: No sound
- **1-N**: Wave.ini sound index
- **-1**: No sound selected

### Monster Categories

The file organizes monsters into logical groups based on the comment header:

```ini
; (number, name, file, attack, hit, death, approach, magic)
```

**Example Monsters:**

- ID 0: Default/null entry (no monster)
- IDs 1+: Various monster types with sprites and sound IDs

### Sound Field Details

**Combat sounds:**

- `attack_seq`: approach cry
- `hit_seq`: successful strike
- `death_seq`: death

**Other sounds:**

- `walk_seq`: post-strike cry
- `cast_seq`: spellcasting

### Special Values

- **"null"**: Literal string indicating no name or sprite
- **0**: No sound
- **-1**: No sound selected
- **`;`**: Lines starting with this mark are comments.
- **Empty lines**: Ignored during processing

### Example Format

```ini
; Default entry (no monster)
0,null,null,0,0,0,0,0

; Basic monster template
1,MonsterType,monster.spr,201,202,203,204,205
2,MonsterType,monster.spr,206,207,208,209,210

; Monster with a distinct spellcasting sound
30,EliteMonster,elite.spr,251,252,253,254,-1
```

### Technical Details

**Encoding**: WINDOWS-1250 (Central European)

- Supports Polish characters in comments and names
- Requires proper encoding handling for reading/writing

**File Processing**:

- The parser ignores comments that start with `;`.
- The parser skips empty lines.
- CSV format with comma delimiter
- "null" literal used for missing name/sprite fields

**Database Integration**:

- Processed by `MonsterIni` struct in the codebase
- Stored in database with all field mappings
- Monster placement files (`mondun*.ref`, `monmap*.ref`) use these IDs.
- Other file formats reference these IDs.

### Sound Field Structure

The sound columns are stored as Wave.ini indices:

```rust
pub struct MonsterIni {
    id: i32,                    // Monster ID
    name: Option<String>,       // Display name
    sprite_filename: Option<String>, // SPR file
    attack: i32,               // Approach cry sound index
    hit: i32,                   // Strike sound index
    death: i32,                // Death sound index
    walking: i32,              // Post-strike cry sound index
    casting_magic: i32,        // Spellcasting sound index
}
```

### File use

1. The tool reads visual definitions from `Monster.ini`.
2. It links monster IDs to Wave.ini sound IDs.
3. It stores the approach, strike and death sound IDs.
4. It stores the post-strike cry sound ID.
5. It stores the spellcasting sound ID.

### Notes

- File uses Windows-style line endings (\r\n)
- Comments are in Polish (WINDOWS-1250 encoding)
- Sound columns hold Wave.ini indices, not sprite frame ranges
- Other file formats link to these IDs.

## Extractor

An extractor is available in `src/references/monster_ini.rs` to parse this file format.

### How to Run

```bash
# Extract Monster.ini to JSON
cargo run -- extract -i "fixtures/Dispel/CharacterInGame/Monster.ini"

# Import to SQLite database
cargo run -- database import "fixtures/Dispel/" "database.sqlite"
```
