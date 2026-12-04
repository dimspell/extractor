# Store.db

## File Information

### Overview

The tool reads `Store.db` as shop and inn records. Each record holds a name, a cost, product slots and text fields.

### File Structure

- **Location**: `CharacterInGame/STORE.DB`
- **Encoding**: Binary (Little-Endian)
- **Text Encoding**: WINDOWS-1250
- **Header**: 4-byte record count
- **Record Size**: 948 bytes
- **Total Records**: Variable (determined by header)

### Binary Format

```
[Header: 4 bytes]
- record_count: i32 (number of shop/inn entries)

[Records: 948 bytes each]
- name: 32 bytes (WINDOWS-1250, null-padded)
- inn_night_cost: i32 (>0 means lodging is offered)
- price_modifier: i16 (percentage applied to item prices)
- products: 15 × (i16, i16) slots (type, item_id), terminated by type = 0
- 82 bytes padding
- invitation: 512 bytes (WINDOWS-1250, null-padded)
- haggle_success: 128 bytes (WINDOWS-1250, null-padded)
- haggle_fail: 128 bytes (WINDOWS-1250, null-padded)
```

### Field Definitions

| Field          | Size | Type   | Description                          |
| -------------- | ---- | ------ | ------------------------------------ |
| store_name     | 32   | string | Shop/Inn name (WINDOWS-1250 encoded) |
| inn_night_cost | 4    | i32    | Night cost (>0 = lodging offered)    |
| price_modifier | 2    | i16    | Percentage applied to item prices    |
| products       | 60   | array  | Product list (up to 15 slots)        |
| padding        | 82   | bytes  | Always zero                          |
| invitation     | 512  | string | Merchant greeting (WINDOWS-1250)     |
| haggle_success | 128  | string | Successful haggle response           |
| haggle_fail    | 128  | string | Failed haggle response               |

### Price Modifier & Pricing Formulas

```
buy_price = base_price + (price_modifier * base_price) / 100
sell_price = base_price/2 + (price_modifier * (base_price/2)) / 100
```

Where:

- `base_price` = the item's base price from its database (WeaponItem.db, HealItem.db, EditItem.db, or MiscItem.db)
- `price_modifier` = signed percentage from the store's record (Store.db)
- Items always sell at **half their base price** before the modifier is applied
