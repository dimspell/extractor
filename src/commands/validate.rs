use std::error::Error;
use std::fs;
use std::path::Path;

use crate::cli::ValidateArgs;
use crate::commands::Command;
use crate::commands::registry;
use crate::commands::registry::FileType;
use serde_json::Value;
use std::collections::HashSet;

/// Report record keys that the file type does not define.
///
/// The check runs on parsed JSON before typed deserialization, so a stale key
/// is reported with the index of the record that holds it.
pub(crate) fn strict_key_errors(data: &Value, file_type: &FileType) -> Vec<String> {
    let Some(records) = data.as_array() else {
        return vec!["strict mode expects an array of records".to_string()];
    };
    let allowed: HashSet<&str> = file_type.field_names().collect();
    let mut errors = Vec::new();
    for (index, record) in records.iter().enumerate() {
        let Some(object) = record.as_object() else {
            errors.push(format!("record {index}: expected an object"));
            continue;
        };
        for key in object.keys() {
            if !allowed.contains(key.as_str()) {
                errors.push(format!("record {index}: unknown field '{key}'"));
            }
        }
    }
    errors
}

impl Command for ValidateArgs {
    fn execute(&self) -> Result<(), Box<dyn Error>> {
        let input_path = Path::new(&self.input);

        if !input_path.exists() {
            return Err(format!("File not found: {}", input_path.display()).into());
        }

        let file_type = registry::get_by_key(&self.r#type).ok_or_else(|| {
            format!(
                "Unknown file type '{}'. Available types:\n{}",
                self.r#type,
                registry::format_type_list()
            )
        })?;

        let json_data = fs::read_to_string(input_path)
            .map_err(|e| format!("Failed to read {}: {}", input_path.display(), e))?;

        let data: serde_json::Value = serde_json::from_str(&json_data)
            .map_err(|e| format!("Invalid JSON in {}: {}", input_path.display(), e))?;

        // Unwrap { "_meta": ..., "data": [...] } format if present
        let validate_data = if let Some(inner) = data.get("data") {
            inner.clone()
        } else {
            data.clone()
        };

        if self.strict {
            let errors = strict_key_errors(&validate_data, file_type);
            if !errors.is_empty() {
                if self.verbose {
                    let error_json = serde_json::json!({
                        "valid": false,
                        "type": file_type.key,
                        "error_count": errors.len(),
                        "errors": errors,
                    });
                    eprintln!("{}", serde_json::to_string_pretty(&error_json).unwrap());
                } else {
                    for err in &errors {
                        eprintln!("Error: {}", err);
                    }
                }
                return Err(format!(
                    "Strict key validation failed: {} error(s) found",
                    errors.len()
                )
                .into());
            }
        }

        if let Some(validate_fn) = file_type.validate_fn {
            match validate_fn(&validate_data) {
                Ok(()) => {
                    println!(
                        "Valid: {} matches '{}' format",
                        input_path.display(),
                        file_type.key
                    );
                    Ok(())
                }
                Err(errors) => {
                    if self.verbose {
                        let error_json = serde_json::json!({
                            "valid": false,
                            "type": file_type.key,
                            "error_count": errors.len(),
                            "errors": errors,
                        });
                        eprintln!("{}", serde_json::to_string_pretty(&error_json).unwrap());
                    } else {
                        for err in &errors {
                            eprintln!("Error: {}", err);
                        }
                    }
                    Err(format!("Validation failed: {} error(s) found", errors.len()).into())
                }
            }
        } else {
            eprintln!(
                "No validation available for type '{}'. JSON parse succeeded.",
                file_type.key
            );
            Ok(())
        }
    }
}
