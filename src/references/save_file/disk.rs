//! Save-file write pipeline: serialize, validate, back up, atomically replace.

use super::SaveFile;
use std::io;
use std::path::{Path, PathBuf};

/// Extension of the temporary file used while a save is being written.
const TEMP_EXTENSION: &str = "sav.tmp";
/// Extension of the backup copy of the previous save file.
const BACKUP_EXTENSION: &str = "sav.bak";

/// Persist `save` to `path` through the safe write pipeline:
///
/// 1. Serialize the model and validate the serialized bytes
///    ([`SaveFile::validate_serialized`]).
/// 2. Write them to a temp file next to `path`.
/// 3. Re-read the temp file and validate it again.
/// 4. Copy the original file to `<name>.sav.bak`.
/// 5. Atomically rename the temp file over `path`.
///
/// On any error the original file is left untouched and the temp file is
/// removed. Byte length of the output may differ from the original —
/// inventory edits can add or remove item records.
pub fn save_to_disk(path: &Path, save: &SaveFile) -> io::Result<()> {
    let mut bytes = Vec::new();
    save.write_to(&mut bytes)?;
    SaveFile::validate_serialized(&bytes)?;

    let temp = temp_path(path);
    let backup = backup_path(path);

    let result = write_pipeline(path, &temp, &backup, &bytes);
    if result.is_err()
        && temp.exists()
        && let Err(e) = std::fs::remove_file(&temp)
    {
        eprintln!("failed to remove temp save file {}: {e}", temp.display());
    }
    result
}

fn write_pipeline(path: &Path, temp: &Path, backup: &Path, bytes: &[u8]) -> io::Result<()> {
    std::fs::write(temp, bytes)?;
    let written = std::fs::read(temp)?;
    SaveFile::validate_serialized(&written)
        .map_err(|e| io::Error::new(e.kind(), format!("temp file failed validation: {e}")))?;
    std::fs::copy(path, backup)?;
    std::fs::rename(temp, path)?;
    Ok(())
}

fn temp_path(path: &Path) -> PathBuf {
    path.with_extension(TEMP_EXTENSION)
}

fn backup_path(path: &Path) -> PathBuf {
    path.with_extension(BACKUP_EXTENSION)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::references::save_file::tests::synthetic_save;

    fn temp_file(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "dispel_save_disk_test_{}_{}_{name}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn test_save_to_disk_writes_validated_file_and_backup() {
        let mut save = synthetic_save();
        let path = temp_file("0.sav");
        // The "original" file on disk, written by an earlier session.
        let mut original = Vec::new();
        save.write_to(&mut original).unwrap();
        std::fs::write(&path, &original).unwrap();

        save.character.gold = 123_456;
        save_to_disk(&path, &save).unwrap();

        let written = std::fs::read(&path).unwrap();
        let reparsed = SaveFile::validate_serialized(&written).unwrap();
        assert_eq!(reparsed.character.gold, 123_456);

        let backup = backup_path(&path);
        assert_eq!(
            std::fs::read(&backup).unwrap(),
            original,
            "backup keeps the previous bytes"
        );
        assert!(!temp_path(&path).exists(), "temp file is renamed away");

        std::fs::remove_file(&path).unwrap();
        std::fs::remove_file(&backup).unwrap();
    }

    #[test]
    fn test_save_to_disk_rejects_invalid_model_and_keeps_original() {
        let save = synthetic_save();
        let path = temp_file("1.sav");
        let mut original = Vec::new();
        save.write_to(&mut original).unwrap();
        std::fs::write(&path, &original).unwrap();

        // A count the writer preflight rejects (checked against the vec length).
        let mut bad = save.clone();
        bad.party_members_count = 99;
        let err = save_to_disk(&path, &bad).expect_err("an invalid model must be refused");
        assert!(
            err.kind() == io::ErrorKind::InvalidInput || err.kind() == io::ErrorKind::InvalidData
        );

        assert_eq!(
            std::fs::read(&path).unwrap(),
            original,
            "original untouched on failure"
        );
        assert!(!backup_path(&path).exists(), "no backup on failure");
        assert!(!temp_path(&path).exists(), "no temp file left behind");

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn test_save_to_disk_accepts_length_changing_inventory_edit() {
        let mut save = synthetic_save();
        save.inventory
            .heal_items
            .push(crate::references::save_file::InventoryHealItem::default());
        let path = temp_file("2.sav");
        std::fs::write(&path, {
            let mut b = Vec::new();
            synthetic_save().write_to(&mut b).unwrap();
            b
        })
        .unwrap();

        let before = std::fs::metadata(&path).unwrap().len();
        save_to_disk(&path, &save).unwrap();
        let after = std::fs::metadata(&path).unwrap().len();
        assert_ne!(
            before, after,
            "adding an item record changes the file length"
        );

        let written = std::fs::read(&path).unwrap();
        let reparsed = SaveFile::parse(&written).unwrap();
        assert_eq!(
            reparsed.inventory.heal_items.len(),
            save.inventory.heal_items.len()
        );

        std::fs::remove_file(&path).unwrap();
        std::fs::remove_file(backup_path(&path)).unwrap();
    }
}
