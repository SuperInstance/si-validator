//! # si-validator
//!
//! Fleet-wide validation and health checking for SuperInstance repos.
//!
//! Validates `CAPABILITY.toml`, `INTEGRATION.md`, conservation budgets,
//! individual repo health, and generates fleet-wide reports.

pub mod capability;
pub mod conservation;
pub mod fleet;
pub mod integration;
pub mod repo;

use serde::{Deserialize, Serialize};

/// Result of a single validation pass.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ValidationResult {
    pub fn ok() -> Self {
        Self { valid: true, errors: vec![], warnings: vec![] }
    }

    pub fn fail(errors: Vec<String>) -> Self {
        let valid = errors.is_empty();
        Self { valid, errors, warnings: vec![] }
    }

    pub fn with_warnings(mut self, warnings: Vec<String>) -> Self {
        self.warnings = warnings;
        self
    }
}

/// A single check within a repo validation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Check {
    pub name: String,
    pub passed: bool,
    pub message: Option<String>,
}

impl Check {
    pub fn pass(name: &str) -> Self {
        Self { name: name.into(), passed: true, message: None }
    }

    pub fn fail(name: &str, message: &str) -> Self {
        Self { name: name.into(), passed: false, message: Some(message.into()) }
    }
}

/// Result of validating an entire repo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoValidationResult {
    pub name: String,
    pub checks: Vec<Check>,
    pub score: f64,
}

impl RepoValidationResult {
    /// Compute a 0–100 score from the checks.
    pub fn compute_score(&mut self) {
        if self.checks.is_empty() {
            self.score = 0.0;
        } else {
            let passed = self.checks.iter().filter(|c| c.passed).count();
            self.score = (passed as f64 / self.checks.len() as f64) * 100.0;
        }
    }
}

/// Fleet-wide validation result across multiple budget entries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetValidationResult {
    pub valid: bool,
    pub total_entries: usize,
    pub errors: Vec<(usize, String)>,
    pub warnings: Vec<(usize, String)>,
}
