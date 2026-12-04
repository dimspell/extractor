# Pgpcat1.pgp: dialogue text

## File Information

- **Location**: `NpcInGame/*.pgp`
- **Format**: Commented pipe-delimited
- **Encoding**: WINDOWS-1250
- **Record Size**: Variable (text)

## Structure

### File Format

- Lines starting with `;` are comments
- Pipe-delimited format
- The parser ignores empty lines.

### Record Structure

Each row has four pipe-separated fields:

- `id`: i32 - Unique dialogue text identifier
- `text`: String - Display text content
- `param1`: i32 - next page id in the PGP chain
- `wave_ini_entry_id`: i32 - ID of sound from `Wave.ini`, played at start of dialogue

The `comment` value is not a row column. The parser accumulates preceding `;` comment lines and joins them with `|`.

## Field Definitions

- `id`: Unique dialogue text identifier
- `text`: Display text content
- `comment`: Developer notes (accumulated from preceding `;` comment lines)
- `param1`: next page id in the PGP chain
- `wave_ini_entry_id`: Sound effect ID from `Wave.ini`

## Parameter Usage

- `param1`: next page id; zero ends the chain
- `wave_ini_entry_id`: sound effect at dialogue start. Zero means none.

## Text Formatting

- "null" literal for empty text
- "$" literal interpreted as a line-break in game
- Pipe (|) delimiter between fields
- Semicolon (`;`) for comment lines
- Multi-line comments supported

## Special Values

- `param1 = 0`: no next page
- `wave_ini_entry_id = 0`: No sound trigger
- Empty text: `"null"` literal (mapped to empty string on parse)
- Comment lines preserved with `;` prefix

## File Purpose

The tool stores dialogue text with developer comments and parameters. Each row holds an ID, text and a sound reference.
