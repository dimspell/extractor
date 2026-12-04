# PartyRef.ref

Defines all party characters with their names, classes, origin locations,
dialog references, and visual representations. Used for party management,
recruitment, and character interaction systems.

## File Information

- **Location**: `Ref/PartyRef.ref`
- **Format**: CSV with comments
- **Encoding**: WINDOWS-1250
- **Record Size**: Variable (text)

## File Structure

### File Format

- Lines starting with `;` are comments
- CSV format with comma delimiter
- The parser ignores empty lines.

### Record Structure

| Field                   | Type   | Description                                                         |
| ----------------------- | ------ | ------------------------------------------------------------------- |
| `id`                    | i32    | Unique character identifier.                                        |
| `full_name`             | String | Character display name or "null".                                   |
| `job_name`              | String | Character class/job or "null".                                      |
| `root_map_id`           | i32    | Origin map ID where character is found.                             |
| `npc_id`                | i32    | Linked NPC record ID.                                               |
| `dlg_when_not_in_party` | i32    | Dialog ID when not in party.                                        |
| `dlg_when_in_party`     | i32    | Dialog ID when in party.                                            |
| `is_in_party`           | i32    | Boolean flag (0/1) marking the character as currently in the party. |

## Special Values

- `"null"` literal for missing name/job fields
- Lines starting with `;` are comments
- CSV format with comma delimiter
- Empty lines ignored
