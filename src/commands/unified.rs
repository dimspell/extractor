use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use crate::cli::{ExtractArgs, PatchArgs};
use crate::commands::Command;
use crate::commands::registry::{self, DetectResult, FileType};
use crate::commands::validate::strict_key_errors;

impl Command for ExtractArgs {
    fn execute(&self) -> Result<(), Box<dyn Error>> {
        let input_path = Path::new(&self.input);

        if !input_path.exists() {
            return Err(format!("File not found: {}", input_path.display()).into());
        }

        let file_type = resolve_type(&self.r#type, input_path, None)?;

        let data = (file_type.extract_fn)(input_path)
            .map_err(|e| format!("Failed to extract {}: {}", input_path.display(), e))?;

        let record_count = count_records(&data);
        let fields = extract_fields(&data);

        let output = serde_json::json!({
            "_meta": {
                "file_type": file_type.key,
                "record_count": record_count,
                "fields": fields,
            },
            "data": data,
        });

        let json_str = if self.pretty {
            serde_json::to_string_pretty(&output)
                .map_err(|e| format!("Failed to serialize JSON: {}", e))?
        } else {
            serde_json::to_string(&output)
                .map_err(|e| format!("Failed to serialize JSON: {}", e))?
        };

        if let Some(output_path) = &self.output {
            fs::write(output_path, &json_str)
                .map_err(|e| format!("Failed to write to {}: {}", output_path, e))?;
            eprintln!("Extracted {} records to {}", record_count, output_path);
        } else {
            println!("{}", json_str);
        }

        Ok(())
    }
}

impl Command for PatchArgs {
    fn execute(&self) -> Result<(), Box<dyn Error>> {
        let input_path = Path::new(&self.input);
        let target_path = Path::new(&self.target);

        if !input_path.exists() {
            return Err(format!("JSON file not found: {}", input_path.display()).into());
        }

        let json_data = fs::read_to_string(input_path)
            .map_err(|e| format!("Failed to read {}: {}", input_path.display(), e))?;

        let data: serde_json::Value = serde_json::from_str(&json_data)
            .map_err(|e| format!("Invalid JSON in {}: {}", input_path.display(), e))?;

        // Unwrap { "_meta": ..., "data": [...] } format if present
        let patch_data = if let Some(inner) = data.get("data") {
            inner.clone()
        } else {
            data.clone()
        };

        let meta_hint = data
            .get("_meta")
            .and_then(|m| m.get("file_type"))
            .and_then(|v| v.as_str());
        let file_type = resolve_type(&self.r#type, target_path, meta_hint)?;

        if self.strict {
            let errors = strict_key_errors(&patch_data, file_type);
            if !errors.is_empty() {
                return Err(format!(
                    "Strict key validation failed ({} error(s)):\n{}",
                    errors.len(),
                    errors.join("\n")
                )
                .into());
            }
        }

        if self.dry_run {
            if let Some(validate_fn) = file_type.validate_fn {
                match validate_fn(&patch_data) {
                    Ok(()) => {
                        eprintln!(
                            "Validation passed: {} is valid for type '{}'",
                            input_path.display(),
                            file_type.key
                        );
                        return Ok(());
                    }
                    Err(errors) => {
                        let error_json = serde_json::json!({
                            "valid": false,
                            "error_count": errors.len(),
                            "errors": errors,
                        });
                        return Err(format!(
                            "Validation failed ({} error(s)):\n{}",
                            errors.len(),
                            serde_json::to_string_pretty(&error_json).unwrap()
                        )
                        .into());
                    }
                }
            } else {
                eprintln!(
                    "No validation available for type '{}', checking JSON parse only",
                    file_type.key
                );
                return Ok(());
            }
        }

        if self.output.is_none() && !self.in_place {
            return Err(
                "A write target is required: pass --output <path> or --in-place \
                        (patching is read-only by default)"
                    .into(),
            );
        }

        let output_path = if let Some(ref output) = self.output {
            PathBuf::from(output)
        } else {
            // The check above guarantees `--in-place` was passed here.
            if !self.no_backup {
                let backup_path = target_path.with_extension(
                    target_path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| format!("{}.bak", e))
                        .as_deref()
                        .unwrap_or("bak"),
                );
                fs::copy(target_path, &backup_path).map_err(|e| {
                    format!(
                        "Failed to create backup at {}: {}. Use --no-backup to skip, or --output to write elsewhere.",
                        backup_path.display(),
                        e
                    )
                })?;
                eprintln!("Backup created: {}", backup_path.display());
            }
            target_path.to_path_buf()
        };

        (file_type.patch_fn)(&patch_data, &output_path)
            .map_err(|e| format!("Failed to patch {}: {}", output_path.display(), e))?;

        eprintln!(
            "Patched {} with {} records",
            output_path.display(),
            count_records(&patch_data)
        );
        Ok(())
    }
}

fn resolve_type(
    type_override: &Option<String>,
    path: &Path,
    meta_hint: Option<&str>,
) -> Result<&'static FileType, Box<dyn Error>> {
    if let Some(key) = type_override {
        registry::get_by_key(key)
            .map(|ft| ft as &'static FileType)
            .ok_or_else(|| {
                let suggestions = registry::suggest_similar_keys(key);
                if suggestions.is_empty() {
                    format!("Unknown file type '{key}'. Use 'list' to see all supported types.")
                } else {
                    format!(
                        "Unknown file type '{key}'. Did you mean: {}?",
                        suggestions.join(", ")
                    )
                }
                .into()
            })
    } else {
        match registry::detect(path) {
            DetectResult::Single(ft) => Ok(ft),
            DetectResult::Ambiguous(candidates) => {
                // Use the file_type embedded in the extracted JSON's _meta block if available
                if let Some(hint) = meta_hint
                    && let Some(ft) = registry::get_by_key(hint)
                {
                    return Ok(ft);
                }
                let keys: Vec<&str> = candidates.iter().map(|ft| ft.key).collect();
                Err(format!(
                    "Cannot auto-detect type for '{}': filename doesn't match any known name.\n\
                     Possible types: {}\n\
                     Use --type <key> to specify (e.g. --type {})",
                    path.display(),
                    keys.join(", "),
                    keys.first().copied().unwrap_or("?")
                )
                .into())
            }
            DetectResult::None => {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("(none)");
                Err(format!(
                    "No supported file type for extension '.{ext}' in '{}'.\n\
                     Use 'list' to see all supported types.",
                    path.display()
                )
                .into())
            }
        }
    }
}

fn count_records(data: &serde_json::Value) -> usize {
    match data {
        serde_json::Value::Array(arr) => arr.len(),
        serde_json::Value::Object(map) => {
            if let Some(serde_json::Value::Array(arr)) = map.get("data") {
                arr.len()
            } else if let Some(serde_json::Value::Array(arr)) = map.get("records") {
                arr.len()
            } else {
                1
            }
        }
        _ => 1,
    }
}

/// Extract field names from the first record in the data.
fn extract_fields(data: &serde_json::Value) -> Vec<String> {
    let first_record = match data {
        serde_json::Value::Array(arr) => arr.first(),
        serde_json::Value::Object(map) => {
            if let Some(serde_json::Value::Array(arr)) = map.get("data") {
                arr.first()
            } else if let Some(serde_json::Value::Array(arr)) = map.get("records") {
                arr.first()
            } else {
                None
            }
        }
        _ => None,
    };

    match first_record {
        Some(serde_json::Value::Object(obj)) => obj.keys().cloned().collect(),
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_patch_requires_output_or_in_place() {
        let dir = std::env::temp_dir().join(format!("dispel-patch-target-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir");
        let input = dir.join("patch.json");
        fs::write(&input, "[]").expect("write input JSON");
        let target = dir.join("WeaponItem.db");

        let args = PatchArgs {
            input: input.to_string_lossy().into_owned(),
            target: target.to_string_lossy().into_owned(),
            output: None,
            r#type: Some("weapons".to_owned()),
            dry_run: false,
            in_place: false,
            no_backup: false,
            strict: false,
        };
        let err = args.execute().unwrap_err().to_string();
        assert!(err.contains("--output"), "{err}");
        assert!(err.contains("--in-place"), "{err}");
        // Default behavior is read-only: the target must not be created.
        assert!(!target.exists());

        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn test_strict_key_errors_reports_stale_keys_with_record_index() {
        let file_type = registry::get_by_key("weapons").expect("weapons type is registered");
        let canonical = file_type.field_names().next().unwrap().to_string();

        let mut valid = serde_json::Map::new();
        valid.insert(canonical, serde_json::json!(1));
        let mut stale = serde_json::Map::new();
        stale.insert("invented_field".to_string(), serde_json::json!(2));
        let data = serde_json::Value::Array(vec![
            serde_json::Value::Object(valid),
            serde_json::Value::Object(stale),
        ]);

        let errors = strict_key_errors(&data, file_type);

        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("record 1"), "{errors:?}");
        assert!(errors[0].contains("invented_field"), "{errors:?}");
        assert!(
            strict_key_errors(
                &serde_json::json!([{ "name": "invented weapon" }]),
                registry::get_by_key("weapons").unwrap()
            )
            .is_empty()
        );
    }
}
