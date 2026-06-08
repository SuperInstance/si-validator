//! Conservation budget validator.
//!
//! Validates gamma + eta == total, positivity, reasonable ranges, and fleet-wide budgets.

use crate::FleetValidationResult;

/// Maximum allowed value for any budget component.
pub const MAX_BUDGET: u64 = 1_000_000_000_000;

/// Result of a single budget validation.
#[derive(Debug, Clone)]
pub struct BudgetValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl From<BudgetValidationResult> for crate::ValidationResult {
    fn from(b: BudgetValidationResult) -> Self {
        crate::ValidationResult {
            valid: b.valid,
            errors: b.errors,
            warnings: b.warnings,
        }
    }
}

/// Validate a single conservation budget entry.
///
/// Checks: gamma + eta == total, all positive, within reasonable ranges.
pub fn validate_budget(gamma: u64, eta: u64, total: u64) -> crate::ValidationResult {
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    // Positivity (u64 can't be negative, but zero check)
    if gamma == 0 {
        errors.push("gamma must be positive (> 0)".into());
    }
    if eta == 0 {
        errors.push("eta must be positive (> 0)".into());
    }
    if total == 0 {
        errors.push("total must be positive (> 0)".into());
    }

    // Conservation law: gamma + eta == total
    if gamma > 0 && eta > 0 {
        match gamma.checked_add(eta) {
            Some(sum) if sum == total => {}
            Some(sum) => errors.push(format!(
                "Conservation law violated: gamma ({}) + eta ({}) = {} != total ({})",
                gamma, eta, sum, total
            )),
            None => errors.push("gamma + eta overflowed u64".into()),
        }
    }

    // Reasonable range checks
    if gamma > MAX_BUDGET {
        warnings.push(format!("gamma ({}) exceeds recommended maximum ({})", gamma, MAX_BUDGET));
    }
    if eta > MAX_BUDGET {
        warnings.push(format!("eta ({}) exceeds recommended maximum ({})", eta, MAX_BUDGET));
    }
    if total > MAX_BUDGET {
        warnings.push(format!("total ({}) exceeds recommended maximum ({})", total, MAX_BUDGET));
    }

    // Imbalance warning: if one side is < 10% of total
    if total > 0 && gamma > 0 && eta > 0 {
        let ratio = (gamma.min(eta) as f64) / (total as f64);
        if ratio < 0.1 {
            warnings.push(format!(
                "Highly imbalanced budget: smaller component is {:.1}% of total",
                ratio * 100.0
            ));
        }
    }

    crate::ValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

/// Validate a fleet of budget entries.
pub fn validate_fleet_budgets(budgets: &[(u64, u64, u64)]) -> FleetValidationResult {
    let mut errors: Vec<(usize, String)> = Vec::new();
    let mut warnings: Vec<(usize, String)> = Vec::new();

    for (i, &(gamma, eta, total)) in budgets.iter().enumerate() {
        let result = validate_budget(gamma, eta, total);
        for e in result.errors {
            errors.push((i, e));
        }
        for w in result.warnings {
            warnings.push((i, w));
        }
    }

    FleetValidationResult {
        valid: errors.is_empty(),
        total_entries: budgets.len(),
        errors,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_budget() {
        let result = validate_budget(60, 40, 100);
        assert!(result.valid);
    }

    #[test]
    fn conservation_violation() {
        let result = validate_budget(60, 40, 90);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("Conservation law")));
    }

    #[test]
    fn zero_gamma() {
        let result = validate_budget(0, 100, 100);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("gamma")));
    }

    #[test]
    fn zero_eta() {
        let result = validate_budget(100, 0, 100);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("eta")));
    }

    #[test]
    fn zero_total() {
        let result = validate_budget(50, 50, 0);
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.contains("total")));
    }

    #[test]
    fn large_budget_warning() {
        let result = validate_budget(MAX_BUDGET + 1, 1, MAX_BUDGET + 2);
        assert!(result.warnings.iter().any(|w| w.contains("gamma")));
    }

    #[test]
    fn imbalance_warning() {
        let result = validate_budget(5, 95, 100);
        assert!(result.warnings.iter().any(|w| w.contains("imbalanced")));
    }

    #[test]
    fn balanced_no_imbalance_warning() {
        let result = validate_budget(45, 55, 100);
        assert!(!result.warnings.iter().any(|w| w.contains("imbalanced")));
    }

    #[test]
    fn fleet_all_valid() {
        let result = validate_fleet_budgets(&[(60, 40, 100), (30, 70, 100)]);
        assert!(result.valid);
        assert_eq!(result.total_entries, 2);
    }

    #[test]
    fn fleet_with_failure() {
        let result = validate_fleet_budgets(&[(60, 40, 100), (10, 20, 25)]);
        assert!(!result.valid);
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0].0, 1);
    }

    #[test]
    fn fleet_empty() {
        let result = validate_fleet_budgets(&[]);
        assert!(result.valid);
        assert_eq!(result.total_entries, 0);
    }

    #[test]
    fn overflow_check() {
        let result = validate_budget(u64::MAX, 1, 0);
        assert!(result.errors.iter().any(|e| e.contains("overflow")));
    }
}
