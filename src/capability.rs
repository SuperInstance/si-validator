//! CAPABILITY.toml validator.
//!
//! Ensures required fields exist, categories are valid, and `provides` is non-empty.

use crate::ValidationResult;
use serde::Deserialize;
use std::path::Path;

/// Valid SuperInstance categories.
pub const VALID_CATEGORIES: &[&str] = &[
    "core",
    "adapter",
    "tool",
    "service",
    "library",
    "plugin",
    "extension",
    "runtime",
    "compiler",
    "framework",
    "utility",
    "infra",
    "middleware",
    "protocol",
    "driver",
    "sandbox",
    "emulator",
    "simulator",
    "frontend",
    "backend",
];

#[derive(Debug, Deserialize)]
struct CapabilityToml {
    capability: Option<CapabilitySection>,
}

#[derive(Debug, Deserialize)]
struct CapabilitySection {
    name: Option<String>,
    category: Option<String>,
    provides: Option<Vec<String>>,
    version: Option<String>,
    description: Option<String>,
    dependencies: Option<Vec<String>>,
    conservation_law: Option<bool>,
}

/// Validate a `CAPABILITY.toml` file at the given path.
pub fn validate_capability(path: &str) -> ValidationResult {
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let p = Path::new(path);
    if !p.exists() {
        errors.push("CAPABILITY.toml file not found".into());
        return ValidationResult { valid: false, errors, warnings };
    }

    let content = match std::fs::read_to_string(p) {
        Ok(c) => c,
        Err(e) => {
            errors.push(format!("Failed to read CAPABILITY.toml: {e}"));
            return ValidationResult { valid: false, errors, warnings };
        }
    };

    let parsed: CapabilityToml = match toml::from_str(&content) {
        Ok(v) => v,
        Err(e) => {
            errors.push(format!("Invalid TOML syntax: {e}"));
            return ValidationResult { valid: false, errors, warnings };
        }
    };

    let cap = match parsed.capability {
        Some(c) => c,
        None => {
            errors.push("Missing [capability] section".into());
            return ValidationResult { valid: false, errors, warnings };
        }
    };

    // Required: name
    match &cap.name {
        Some(n) if !n.trim().is_empty() => {}
        _ => errors.push("Missing or empty required field: name".into()),
    }

    // Required: category
    match &cap.category {
        Some(cat) if !cat.trim().is_empty() => {
            if !VALID_CATEGORIES.contains(&cat.trim().to_lowercase().as_str()) {
                errors.push(format!(
                    "Invalid category '{}'. Valid: {}",
                    cat,
                    VALID_CATEGORIES.join(", ")
                ));
            }
        }
        _ => errors.push("Missing or empty required field: category".into()),
    }

    // Required: provides (non-empty)
    match &cap.provides {
        Some(provs) if !provs.is_empty() => {
            for (i, prov) in provs.iter().enumerate() {
                if prov.trim().is_empty() {
                    errors.push(format!("Empty entry in provides at index {i}"));
                }
            }
        }
        _ => errors.push("Missing or empty required field: provides".into()),
    }

    // Warnings
    if cap.version.is_none() {
        warnings.push("No version specified".into());
    }
    if cap.description.is_none() {
        warnings.push("No description provided".into());
    }
    if cap.conservation_law.is_none() {
        warnings.push("conservation_law flag not set".into());
    }

    ValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn write_tmp(content: &str) -> TempDir {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("CAPABILITY.toml"), content).unwrap();
        dir
    }

    #[test]
    fn valid_capability() {
        let dir = write_tmp(r#"
[capability]
name = "si-core"
category = "core"
provides = ["instance-management", "state-tracking"]
version = "1.0.0"
description = "Core SuperInstance runtime"
"#);
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(result.valid, "Expected valid, got errors: {:?}", result.errors);
    }

    #[test]
    fn missing_file() {
        let result = validate_capability("/nonexistent/CAPABILITY.toml");
        assert!(!result.valid);
        assert!(result.errors[0].contains("not found"));
    }

    #[test]
    fn missing_capability_section() {
        let dir = write_tmp(r#"
[other]
foo = "bar"
"#);
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("[capability]")));
    }

    #[test]
    fn missing_name() {
        let dir = write_tmp(r#"
[capability]
category = "core"
provides = ["something"]
"#);
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("name")));
    }

    #[test]
    fn missing_category() {
        let dir = write_tmp(r#"
[capability]
name = "test"
provides = ["something"]
"#);
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("category")));
    }

    #[test]
    fn invalid_category() {
        let dir = write_tmp(r#"
[capability]
name = "test"
category = "nonsense"
provides = ["something"]
"#);
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("Invalid category")));
    }

    #[test]
    fn empty_provides() {
        let dir = write_tmp(r#"
[capability]
name = "test"
category = "tool"
provides = []
"#);
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("provides")));
    }

    #[test]
    fn warns_on_missing_optional_fields() {
        let dir = write_tmp(r#"
[capability]
name = "test"
category = "tool"
provides = ["x"]
"#);
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(result.valid);
        assert!(result.warnings.len() >= 2);
    }

    #[test]
    fn bad_toml_syntax() {
        let dir = write_tmp("this is not [[[[ valid toml");
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("TOML")));
    }

    #[test]
    fn empty_entry_in_provides() {
        let dir = write_tmp(r#"
[capability]
name = "test"
category = "library"
provides = ["valid", ""]
"#);
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("Empty entry")));
    }

    #[test]
    fn case_insensitive_category() {
        let dir = write_tmp(r#"
[capability]
name = "test"
category = "Core"
provides = ["x"]
"#);
        let path = dir.path().join("CAPABILITY.toml").to_str().unwrap().to_string();
        let result = validate_capability(&path);
        assert!(result.valid);
    }
}
