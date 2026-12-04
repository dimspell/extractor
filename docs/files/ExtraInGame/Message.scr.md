# Message.scr

Stores multi-line text messages for UI elements such as:

- Signposts and plaques
- System notifications
- Environmental storytelling
- Player guidance and hints
- Object descriptions

## File Information

- **Location**: `ExtraInGame/Message.scr`
- **Format**: Pipe-delimited text
- **Encoding**: WINDOWS-1250
- **Record Size**: Variable (text)

## File Structure

### File Format

- Lines starting with `;` are comments
- Pipe-delimited format: `field1|field2|field3|field4`
- The parser ignores empty lines.

### Record Structure

- `id`: i32 - Unique message identifier
- `line1`: String - First text line (top)
- `line2`: String - Second text line (middle)
- `line3`: String - Third text line (bottom)

## Field Definitions

### id

- Unique message identifier
- References from game objects and events
- Used for displaying specific messages

### line1, line2, line3

- Three lines of text for UI display
- The three lines appear in vertical order.
- Empty lines use the "null" literal

## Special Values

- `"null"` literal for empty text lines
- Lines starting with `;` are comments
- Pipe (`|`) delimiter between fields
- Maximum 3 lines per message
