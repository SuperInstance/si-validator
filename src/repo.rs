//! Full repo validator.
//!
//! Checks for README.md, CAPABILITY.toml, tests, committed target/, and .env files.

use crate::{Check, RepoValidationResult};
use std::path::Path;

/// Validate a repo at the given path.
pub fn validate_repo(path: &str) -> RepoValidationResult {
    let mut checks: Vec<Check> = Vec::new();
    let repo_path = Path::new(path);
    let name = repo_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "unknown".into());

    // Check 1: README.md exists and has 50+ lines
    checks.push(check_readme(repo_path));

    // Check 2: CAPABILITY.toml exists
    checks.push(check_capability_toml(repo_path));

    // Check 3: Has tests
    checks.push(check_tests(repo_path));

    // Check 4: No target/ committed
    checks.push(check_no_target(repo_path));

    // Check 5: No .env files
    checks.push(check_no_env(repo_path));

    // Check 6: Has Cargo.toml or package.json (is a real project)
    checks.push(check_project_file(repo_path));

    // Check 7: Has LICENSE
    checks.push(check_license(repo_path));

    let mut result = RepoValidationResult {
        name,
        checks,
        score: 0.0,
    };
    result.compute_score();
    result
}

fn check_readme(repo: &Path) -> Check {
    let readme = repo.join("README.md");
    if !readme.exists() {
        return Check::fail("README.md", "Missing README.md");
    }
    match std::fs::read_to_string(&readme) {
        Ok(content) => {
            let lines = content.lines().count();
            if lines < 50 {
                Check::fail("README.md", &format!("README.md has {} lines, need 50+", lines))
            } else {
                Check::pass("README.md")
            }
        }
        Err(e) => Check::fail("README.md", &format!("Cannot read: {e}")),
    }
}

fn check_capability_toml(repo: &Path) -> Check {
    let cap = repo.join("CAPABILITY.toml");
    if cap.exists() {
        Check::pass("CAPABILITY.toml")
    } else {
        Check::fail("CAPABILITY.toml", "Missing CAPABILITY.toml")
    }
}

fn check_tests(repo: &Path) -> Check {
    let has_tests_dir = repo.join("tests").is_dir();
    let has_rust_test = std::fs::read_to_string(repo.join("src/lib.rs"))
        .map(|c| c.contains("#[test]"))
        .unwrap_or(false);
    let has_go_test = std::fs::read_dir(repo)
        .map(|entries| {
            entries.filter_map(|e| e.ok()).any(|e| {
                e.file_name()
                    .to_string_lossy()
                    .ends_with("_test.go")
            })
        })
        .unwrap_or(false);

    if has_tests_dir || has_rust_test || has_go_test {
        Check::pass("tests")
    } else {
        Check::fail("tests", "No tests directory or test functions found")
    }
}

fn check_no_target(repo: &Path) -> Check {
    let target = repo.join("target");
    if target.exists() {
        // Check if it's tracked by git
        let output = std::process::Command::new("git")
            .args(["ls-files", "target/"])
            .current_dir(repo)
            .output();
        match output {
            Ok(out) if !out.stdout.is_empty() => {
                Check::fail("no-target-committed", "target/ directory is committed to git")
            }
            _ => Check::pass("no-target-committed"),
        }
    } else {
        Check::pass("no-target-committed")
    }
}

fn check_no_env(repo: &Path) -> Check {
    fn has_env(dir: &Path) -> bool {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let name_str = name.to_string_lossy();
                if name_str.starts_with(".env") {
                    return true;
                }
                let path = entry.path();
                if path.is_dir() && !name_str.starts_with('.') && name_str != "target" {
                    if has_env(&path) {
                        return true;
                    }
                }
            }
        }
        false
    }
    if has_env(repo) {
        Check::fail("no-env-files", ".env file(s) detected in repo")
    } else {
        Check::pass("no-env-files")
    }
}

fn check_project_file(repo: &Path) -> Check {
    let has_cargo = repo.join("Cargo.toml").exists();
    let has_package = repo.join("package.json").exists();
    let has_go_mod = repo.join("go.mod").exists();
    if has_cargo || has_package || has_go_mod {
        Check::pass("project-file")
    } else {
        Check::fail("project-file", "No Cargo.toml, package.json, or go.mod found")
    }
}

fn check_license(repo: &Path) -> Check {
    let has_license = ["LICENSE", "LICENSE.md", "LICENSE.txt", "LICENSE-MIT"]
        .iter()
        .any(|f| repo.join(f).exists());
    if has_license {
        Check::pass("LICENSE")
    } else {
        Check::fail("LICENSE", "No LICENSE file found")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn make_repo(files: &[(&str, &str)]) -> TempDir {
        let dir = TempDir::new().unwrap();
        let base = dir.path();
        // Init git so git ls-files works
        let _ = std::process::Command::new("git")
            .args(["init"])
            .current_dir(base)
            .output();
        for &(name, content) in files {
            let p = base.join(name);
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent).ok();
            }
            fs::write(p, content).unwrap();
        }
        dir
    }

    #[test]
    fn fully_valid_repo() {
        let readme: String = (0..60).map(|i| format!("Line {i}\n")).collect();
        let dir = make_repo(&[
            ("README.md", &readme),
            ("CAPABILITY.toml", "[capability]\nname = \"test\""),
            ("Cargo.toml", "[package]\nname = \"test\""),
            ("src/lib.rs", "#[test]\nfn test_it() {}"),
            ("LICENSE", "MIT License"),
        ]);
        let path = dir.path().to_str().unwrap();
        let result = validate_repo(path);
        assert!(result.score > 70.0, "Score: {}", result.score);
    }

    #[test]
    fn missing_readme() {
        let dir = make_repo(&[
            ("Cargo.toml", "[package]\nname = \"test\""),
        ]);
        let path = dir.path().to_str().unwrap();
        let result = validate_repo(path);
        assert!(result.checks.iter().any(|c| c.name == "README.md" && !c.passed));
    }

    #[test]
    fn short_readme() {
        let dir = make_repo(&[
            ("README.md", "# Hi\n\nShort"),
            ("Cargo.toml", ""),
        ]);
        let path = dir.path().to_str().unwrap();
        let result = validate_repo(path);
        assert!(result.checks.iter().any(|c| c.name == "README.md" && !c.passed));
    }

    #[test]
    fn missing_capability() {
        let readme: String = (0..60).map(|i| format!("Line {i}\n")).collect();
        let dir = make_repo(&[
            ("README.md", &readme),
            ("Cargo.toml", ""),
        ]);
        let path = dir.path().to_str().unwrap();
        let result = validate_repo(path);
        assert!(result.checks.iter().any(|c| c.name == "CAPABILITY.toml" && !c.passed));
    }

    #[test]
    fn env_file_detected() {
        let dir = make_repo(&[
            (".env", "SECRET=abc"),
            ("Cargo.toml", ""),
        ]);
        let path = dir.path().to_str().unwrap();
        let result = validate_repo(path);
        assert!(result.checks.iter().any(|c| c.name == "no-env-files" && !c.passed));
    }

    #[test]
    fn no_project_file() {
        let dir = make_repo(&[]);
        let path = dir.path().to_str().unwrap();
        let result = validate_repo(path);
        assert!(result.checks.iter().any(|c| c.name == "project-file" && !c.passed));
    }

    #[test]
    fn score_calculation() {
        let dir = make_repo(&[
            ("README.md", &(0..60).map(|i| format!("Line {i}\n")).collect::<String>()),
            ("Cargo.toml", "[package]\nname = \"test\""),
        ]);
        let path = dir.path().to_str().unwrap();
        let result = validate_repo(path);
        // Should have some passes and some fails
        assert!(result.score > 0.0 && result.score < 100.0);
    }

    #[test]
    fn detects_tests_dir() {
        let dir = make_repo(&[
            ("tests/integration.rs", "use super::*;"),
            ("Cargo.toml", ""),
        ]);
        let path = dir.path().to_str().unwrap();
        let result = validate_repo(path);
        assert!(result.checks.iter().any(|c| c.name == "tests" && c.passed));
    }

    #[test]
    fn missing_license() {
        let dir = make_repo(&[
            ("Cargo.toml", ""),
        ]);
        let path = dir.path().to_str().unwrap();
        let result = validate_repo(path);
        assert!(result.checks.iter().any(|c| c.name == "LICENSE" && !c.passed));
    }
}
