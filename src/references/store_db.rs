use std::io::{Cursor, Read, Seek, Write};
use std::path::Path;

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use encoding_rs::WINDOWS_1250;
use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};

use crate::references::enums::ProductType;
use crate::references::extractor::{Extractor, read_mapper, read_null_terminated_windows_1250};
use dispel_macros::Localizable;

/// Store.db - Shop & Inn Database
///
/// Defines all shops and inns with inventories, prices, dialogue,
/// and restocking behavior. Used for economy system, shopping
/// interface, and NPC merchant interactions.
///
/// Reads file: `CharacterInGame/STORE.DB`
///
/// # Binary Format
///
/// - **Encoding**: Little-endian for all numeric values
/// - **Text Encoding**: WINDOWS-1250 for `store_name` (32 bytes), `invitation` (512 bytes),
///   `haggle_success` (128 bytes), `haggle_fail` (128 bytes)
/// - **Record Size**: 948 bytes
/// - **Header**: 4-byte i32 record count, followed by records
///
/// ```text
/// +--------------------------------------+
/// | STORE.DB - Shop & Inn Database       |
/// +--------------------------------------+
/// | Encoding: Binary (Little-Endian)     |
/// | Text Encoding: WINDOWS-1250          |
/// | Record Size: 948 bytes               |
/// +--------------------------------------+
/// | [Header]                             |
/// | - record_count: i32                  |
/// +--------------------------------------+
/// | [Record 1] - 948 bytes               |
/// | - store_name: 32 bytes (WINDOWS-1250)|
/// | - inn_night_cost: i32                |
/// | - price_modifier: i16                |
/// | - products: 15 × (type, id)          |
/// | - padding: 82 bytes                  |
/// | - invitation: 512 bytes (WINDOWS-1250)|
/// | - haggle_success: 128 bytes           |
/// | - haggle_fail: 128 bytes              |
/// +--------------------------------------+
/// | [Record 2]                           |
/// | ... (same structure) ...             |
/// +--------------------------------------+
/// ```
///
/// # Store Types
///
/// - `inn_night_cost > 0`: lodging is offered; the price modifier and the 15
///   product slots still follow and carry the same data as any other record
/// - `inn_night_cost = 0`: shop
///
/// # Product Types
///
/// - `1`: Weapon
/// - `2`: Healing
/// - `3`: EditItem
/// - `4`: MiscItem
///
/// # Product Structure
///
/// - Format: `(type: i16, item_id: i16)` per slot, 4 bytes each
/// - Terminated by `type == 0`
/// - Max 15 products per shop (the game walks the slots in a loop)
///
/// # Field Categories
///
/// - **Identification**: `index`, `store_name` (32 bytes, WINDOWS-1250)
/// - **Economy**: `inn_night_cost` (0 = shop, >0 = lodging), `price_modifier` (i16)
/// - **Inventory**: `products` (up to 15 items as `(type, id)`)
/// - **Dialogue**: `invitation` (512 bytes), `haggle_success` (128 bytes), `haggle_fail` (128 bytes)
///
/// # Special Values
///
/// - `inn_night_cost > 0`: lodging offered; product list still present
/// - `inn_night_cost = 0`: shop
/// - Product list terminated by `type == 0`
///
/// # File Purpose
///
/// Defines all shops and inns with inventories, prices, dialogue,
/// and restocking behavior. Used for economy system, shopping
/// interface, and NPC merchant interactions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, Localizable)]
pub struct Store {
    /// Logical ordering of the store script.
    pub index: i32,
    /// 32-byte shopkeeper title.
    #[translatable(encoding = "WINDOWS-1250", max_bytes = 32)]
    pub store_name: String,
    /// Price to rest. Independent of the product list.
    pub inn_night_cost: i32,
    /// Price modifier (percentage) applied to item prices.
    ///
    /// Used by the game as a signed percentage markup on an item's base price:
    /// `buy_price = base + (modifier * base) / 100` and
    /// `sell_price = base/2 + (modifier * (base/2)) / 100`
    pub price_modifier: i16,
    /// Ordered list of distinct item parameters available for purchase.
    pub products: Vec<StoreProduct>,
    /// 512-byte text shown on interacting with the merchant.
    #[translatable(encoding = "WINDOWS-1250", max_bytes = 512)]
    pub invitation: String,
    /// 128-byte text shown on successful barter.
    #[translatable(encoding = "WINDOWS-1250", max_bytes = 128)]
    pub haggle_success: String,
    /// 128-byte text shown on rejected transaction.
    #[translatable(encoding = "WINDOWS-1250", max_bytes = 128)]
    pub haggle_fail: String,
}

pub type StoreProduct = (i16, ProductType, i16); // order, product_type, product_id

impl Extractor for Store {
    fn parse<R: Read + Seek>(reader: &mut R, len: u64) -> std::io::Result<Vec<Self>> {
        const COUNTER_SIZE: u8 = 4;
        const PROPERTY_ITEM_SIZE: i32 = 237 * 4;
        let elements = read_mapper(reader, len, COUNTER_SIZE, PROPERTY_ITEM_SIZE)?;

        let mut store: Vec<Store> = vec![];
        for i in 0..elements as usize {
            // name
            let mut buffer = [0u8; 32];
            reader.read_exact(&mut buffer)?;
            let name = read_null_terminated_windows_1250(&buffer).unwrap();

            let inn_night_cost = reader.read_i32::<LittleEndian>()?;
            let price_modifier = reader.read_i16::<LittleEndian>()?;
            let mut products: Vec<StoreProduct> = vec![];

            // 15 product slots (4 bytes each) + 82 bytes padding. The lodge
            // price does not replace this area: inns keep their products too.
            let mut buffer = [0u8; 142];
            reader.read_exact(&mut buffer)?;
            let mut cursor = Cursor::new(&buffer);

            for i in 0..15 {
                let item_type_raw = cursor.read_i16::<LittleEndian>().unwrap();
                if item_type_raw == 0 {
                    break;
                }

                let product_type =
                    ProductType::from_i32(item_type_raw as i32).unwrap_or(ProductType::MiscItem);

                let item_id = cursor.read_i16::<LittleEndian>().unwrap();
                products.push((i as i16, product_type, item_id));
            }

            // text
            let mut buffer = [0u8; 512];
            reader.read_exact(&mut buffer)?;
            let invitation = read_null_terminated_windows_1250(&buffer).unwrap();

            // haggle_success
            let mut buffer = [0u8; 128];
            reader.read_exact(&mut buffer)?;
            let haggle_success = read_null_terminated_windows_1250(&buffer).unwrap();

            // haggle_fail
            let mut buffer = [0u8; 128];
            reader.read_exact(&mut buffer)?;
            let haggle_fail = read_null_terminated_windows_1250(&buffer).unwrap();

            let item = Store {
                index: i as i32,
                store_name: name.to_string(),
                inn_night_cost,
                price_modifier,
                products,
                invitation: invitation.to_string(),
                haggle_success: haggle_success.to_string(),
                haggle_fail: haggle_fail.to_string(),
            };

            store.push(item);
        }

        Ok(store)
    }

    fn to_writer<W: Write>(records: &[Self], writer: &mut W) -> std::io::Result<()> {
        let elements = records.len() as i32;
        writer.write_i32::<LittleEndian>(elements)?;

        for record in records {
            let mut name_buf = [0u8; 32];
            let (cow, _, _) = WINDOWS_1250.encode(&record.store_name);
            let len = std::cmp::min(cow.len(), 32);
            name_buf[..len].copy_from_slice(&cow[..len]);
            writer.write_all(&name_buf)?;

            writer.write_i32::<LittleEndian>(record.inn_night_cost)?;
            writer.write_i16::<LittleEndian>(record.price_modifier)?;
            let mut prod_buf = [0u8; 142];
            {
                let mut cursor = Cursor::new(&mut prod_buf[..]);
                for prod in &record.products {
                    cursor.write_i16::<LittleEndian>(i32::from(prod.1) as i16)?; // type
                    cursor.write_i16::<LittleEndian>(prod.2)?; // id
                }
            }
            writer.write_all(&prod_buf)?;

            let write_str =
                |w: &mut dyn Write, text: &str, max_len: usize| -> std::io::Result<()> {
                    let mut buf = vec![0u8; max_len];
                    let (cow, _, _) = WINDOWS_1250.encode(text);
                    let len = std::cmp::min(cow.len(), max_len);
                    buf[..len].copy_from_slice(&cow[..len]);
                    w.write_all(&buf)
                };

            write_str(writer, &record.invitation, 512)?;
            write_str(writer, &record.haggle_success, 128)?;
            write_str(writer, &record.haggle_fail, 128)?;
        }

        Ok(())
    }
}

pub fn read_store_db(source_path: &Path) -> std::io::Result<Vec<Store>> {
    Store::read_file(source_path)
}

pub fn save_stores(conn: &mut Connection, stores: &[Store]) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt_store = tx.prepare(crate::database::insert_sql("stores"))?;
        let mut stmt_product = tx.prepare(crate::database::insert_sql("store_products"))?;

        for store in stores {
            stmt_store.execute(params![
                store.index,
                store.store_name,
                store.inn_night_cost,
                store.price_modifier,
                store.invitation,
                store.haggle_success,
                store.haggle_fail,
            ])?;

            for product in &store.products {
                stmt_product.execute(params![
                    store.index,
                    product.0,
                    i32::from(product.1) as i16,
                    product.2,
                ])?;
            }
        }
    }
    tx.commit()?;
    Ok(())
}

impl std::fmt::Display for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Store({} - {})", self.index, self.store_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn encode_str_w1250(s: &str, len: usize) -> Vec<u8> {
        let mut buf = vec![0u8; len];
        let (cow, _, _) = encoding_rs::WINDOWS_1250.encode(s);
        let n = cow.len().min(len);
        buf[..n].copy_from_slice(&cow[..n]);
        buf
    }

    fn inn_record(name: &str, night_cost: i32) -> Vec<u8> {
        let mut rec = Vec::with_capacity(948);
        rec.extend(encode_str_w1250(name, 32));
        rec.extend_from_slice(&night_cost.to_le_bytes());
        rec.extend(vec![0u8; 144]); // inn padding
        rec.extend(encode_str_w1250("Welcome!", 512));
        rec.extend(encode_str_w1250("Sure!", 128));
        rec.extend(encode_str_w1250("No.", 128));
        assert_eq!(rec.len(), 948);
        rec
    }

    #[test]
    fn parse_single_inn() {
        let mut data = 1i32.to_le_bytes().to_vec(); // header: 1 record
        data.extend(inn_record("Tavern", 50));
        assert_eq!(data.len(), 952);

        let mut cursor = Cursor::new(data);
        let stores = Store::parse(&mut cursor, 952).unwrap();

        assert_eq!(stores.len(), 1);
        let s = &stores[0];
        assert_eq!(s.store_name, "Tavern");
        assert_eq!(s.inn_night_cost, 50);
        assert!(s.products.is_empty());
        assert_eq!(s.invitation, "Welcome!");
        assert_eq!(s.haggle_success, "Sure!");
        assert_eq!(s.haggle_fail, "No.");
    }

    #[test]
    fn parse_two_inns() {
        let mut data = 2i32.to_le_bytes().to_vec();
        data.extend(inn_record("Inn A", 20));
        data.extend(inn_record("Inn B", 40));

        let mut cursor = Cursor::new(&data[..]);
        let stores = Store::parse(&mut cursor, data.len() as u64).unwrap();

        assert_eq!(stores.len(), 2);
        assert_eq!(stores[0].store_name, "Inn A");
        assert_eq!(stores[1].inn_night_cost, 40);
    }

    #[test]
    fn serialize_round_trip() {
        let mut data = 1i32.to_le_bytes().to_vec();
        data.extend(inn_record("Tavern", 50));
        let mut c = Cursor::new(&data[..]);
        let records = Store::parse(&mut c, data.len() as u64).unwrap();
        let mut out = Vec::new();
        Store::to_writer(&records, &mut out).unwrap();
        assert_eq!(out, data);
    }

    fn shop_record_with_products(
        name: &str,
        night_cost: i32,
        price_modifier: i16,
        products: &[(i16, i16)],
    ) -> Vec<u8> {
        let mut rec = Vec::with_capacity(948);
        rec.extend(encode_str_w1250(name, 32));
        rec.extend_from_slice(&night_cost.to_le_bytes());
        rec.extend_from_slice(&price_modifier.to_le_bytes());
        let mut slots = [0u8; 142];
        {
            let mut cursor = Cursor::new(&mut slots[..]);
            for (item_type, item_id) in products {
                cursor.write_i16::<LittleEndian>(*item_type).unwrap();
                cursor.write_i16::<LittleEndian>(*item_id).unwrap();
            }
        }
        rec.extend_from_slice(&slots);
        rec.extend(encode_str_w1250("Welcome!", 512));
        rec.extend(encode_str_w1250("Sure!", 128));
        rec.extend(encode_str_w1250("No.", 128));
        assert_eq!(rec.len(), 948);
        rec
    }

    #[test]
    fn test_lodging_store_preserves_products() {
        let products = [(2i16, 11i16), (4, 27), (1, 5)];
        let mut data = 2i32.to_le_bytes().to_vec();
        data.extend(shop_record_with_products(
            "Mistvale Lodge",
            60,
            7,
            &products,
        ));
        data.extend(shop_record_with_products(
            "Duskhaven Shop",
            0,
            -3,
            &products,
        ));

        let mut cursor = Cursor::new(&data[..]);
        let stores = Store::parse(&mut cursor, data.len() as u64).unwrap();
        assert_eq!(stores.len(), 2);

        let expected: Vec<StoreProduct> = vec![
            (0, ProductType::Healing, 11),
            (1, ProductType::MiscItem, 27),
            (2, ProductType::Weapon, 5),
        ];
        assert_eq!(stores[0].inn_night_cost, 60);
        assert_eq!(stores[0].price_modifier, 7);
        assert_eq!(stores[0].products, expected);
        assert_eq!(stores[1].products, expected, "ordinary shop is unchanged");

        let mut out = Vec::new();
        Store::to_writer(&stores, &mut out).unwrap();
        assert_eq!(out, data, "both records round-trip bit-exactly");
    }
}
