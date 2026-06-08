//! INTEGRATION.md validator.
//!
//! Checks for existence, code examples, conservation-law mentions, line count, and cross-repo references.

use crate::ValidationResult;
use std::path::Path;

/// Minimum required lines for a valid INTEGRATION.md.
pub const MIN_LINES: usize = 100;

/// Validate an `INTEGRATION.md` file at the given path.
pub fn validate_integration(path: &str) -> ValidationResult {
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let p = Path::new(path);
    if !p.exists() {
        errors.push("INTEGRATION.md file not found".into());
        return ValidationResult { valid: false, errors, warnings };
    }

    let content = match std::fs::read_to_string(p) {
        Ok(c) => c,
        Err(e) => {
            errors.push(format!("Failed to read INTEGRATION.md: {e}"));
            return ValidationResult { valid: false, errors, warnings };
        }
    };

    let line_count = content.lines().count();

    // Check line count
    if line_count < MIN_LINES {
        errors.push(format!(
            "INTEGRATION.md has {} lines, minimum required is {}",
            line_count, MIN_LINES
        ));
    }

    // Check for code examples (``` blocks)
    let code_block_count = content.matches("```").count() / 2;
    if code_block_count == 0 {
        errors.push("No code examples (``` blocks) found in INTEGRATION.md".into());
    } else if code_block_count < 3 {
        warnings.push(format!(
            "Only {} code example(s) found; consider adding more",
            code_block_count
        ));
    }

    // Check for conservation-law mention
    let lower = content.to_lowercase();
    if !lower.contains("conservation-law") && !lower.contains("conservation law") {
        errors.push("INTEGRATION.md does not mention conservation-law".into());
    }

    // Warn if no cross-repo references
    let cross_repo_patterns = [
        "superinstance/",
        "si-",
        "github.com/superinstance",
        "../",
    ];
    let has_cross_repo = cross_repo_patterns.iter().any(|pat| lower.contains(pat));
    if !has_cross_repo {
        warnings.push(
            "No cross-repo references found; consider linking to related SuperInstance repos"
                .into(),
        );
    }

    ValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

/// Count code blocks in markdown content (helper).
pub fn count_code_blocks(content: &str) -> usize {
    content.matches("```").count() / 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn write_tmp(content: &str) -> TempDir {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("INTEGRATION.md"), content).unwrap();
        dir
    }

    fn long_content(extra: &str) -> String {
        let mut lines: Vec<String> = (0..120).map(|i| format!("Line {i} of documentation")).collect();
        lines.push(extra.into());
        lines.join("\n")
    }

    #[test]
    fn missing_file() {
        let result = validate_integration("/nonexistent/INTEGRATION.md");
        assert!(!result.valid);
        assert!(result.errors[0].contains("not found"));
    }

    #[test]
    fn valid_integration() {
        let content = format!(
            "{}\n\n## Conservation-Law Compliance\n\n```rust\nfn main() {{}}\n```\n\n```toml\n[deps]\n```\n\n```python\nprint('hi')\n```\n\nSee superinstance/si-core for details.",
            long_content("")
        );
        let dir = write_tmp(&content);
        let path = dir.path().join("INTEGRATION.md").to_str().unwrap().to_string();
        let result = validate_integration(&path);
        assert!(result.valid, "Errors: {:?}, Warnings: {:?}", result.errors, result.warnings);
    }

    #[test]
    fn too_few_lines() {
        let content = "# Integration\n\nconservation-law: yes\n\n```rust\nfn x() {}\n```\n\nSee superinstance/si-core.";
        let dir = write_tmp(content);
        let path = dir.path().join("INTEGRATION.md").to_str().unwrap().to_string();
        let result = validate_integration(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("lines")));
    }

    #[test]
    fn no_code_blocks() {
        let content = long_content("conservation-law compliance note. See superinstance/si-core.");
        let dir = write_tmp(&content);
        let path = dir.path().join("INTEGRATION.md").to_str().unwrap().to_string();
        let result = validate_integration(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("code examples")));
    }

    #[test]
    fn no_conservation_law() {
        let content = format!(
            "{}\n\n```rust\nfn main() {{}}\n```\n\nSee superinstance/si-core.",
            long_content("")
        );
        let dir = write_tmp(&content);
        let path = dir.path().join("INTEGRATION.md").to_str().unwrap().to_string();
        let result = validate_integration(&path);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("conservation-law")));
    }

    #[test]
    fn warns_no_cross_repo() {
        let content = format!(
            "{}\n\nconservation-law applies.\n\n```rust\nfn main() {{}}\n```\nNo external refs here.",
            long_content("")
        );
        let dir = write_tmp(&content);
        let path = dir.path().join("INTEGRATION.md").to_str().unwrap().to_string();
        let result = validate_integration(&path);
        assert!(result.valid);
        assert!(result.warnings.iter().any(|w| w.contains("cross-repo")));
    }

    #[test]
    fn count_code_blocks_helper() {
        assert_eq!(count_code_blocks("```rust\n```\n```toml\n```"), 2);
        assert_eq!(count_code_blocks("no code"), 0);
        assert_eq!(count_code_blocks("```\n```"), 1);
    }

    #[test]
    fn few_code_blocks_warning() {
        let content = format!(
            "{}\n\nconservation-law note.\n\n```rust\nfn x() {{}}\n```\n\nSee superinstance/si-core.",
            long_content("")
        );
        let dir = write_tmp(&content);
        let path = dir.path().join("INTEGRATION.md").to_str().unwrap().to_string();
        let result = validate_integration(&path);
        assert!(result.valid);
        assert!(result.warnings.iter().any(|w| w.contains("code example")));
    }
}
