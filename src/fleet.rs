//! Fleet-wide health report generator.
//!
//! Aggregates repo validation results into a fleet-level report with scores and recommendations.

use crate::RepoValidationResult;
use serde::{Deserialize, Serialize};

/// Fleet-wide health report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetReport {
    pub total_repos: usize,
    pub validated: usize,
    pub avg_score: f64,
    pub failures: Vec<String>,
    pub recommendations: Vec<String>,
}

impl FleetReport {
    /// Overall health grade based on average score.
    pub fn grade(&self) -> char {
        match self.avg_score {
            s if s >= 90.0 => 'A',
            s if s >= 80.0 => 'B',
            s if s >= 70.0 => 'C',
            s if s >= 60.0 => 'D',
            _ => 'F',
        }
    }
}

/// Generate a fleet-wide report from individual repo validation results.
pub fn generate_fleet_report(repos: &[RepoValidationResult]) -> FleetReport {
    let total_repos = repos.len();
    let validated = repos.len();

    let avg_score = if total_repos > 0 {
        repos.iter().map(|r| r.score).sum::<f64>() / total_repos as f64
    } else {
        0.0
    };

    let mut failures: Vec<String> = Vec::new();
    let mut recommendations: Vec<String> = Vec::new();

    for repo in repos {
        let failed_checks: Vec<_> = repo.checks.iter().filter(|c| !c.passed).collect();
        if !failed_checks.is_empty() {
            let details: Vec<String> = failed_checks
                .iter()
                .map(|c| {
                    c.message
                        .as_deref()
                        .unwrap_or(&c.name)
                        .to_string()
                })
                .collect();
            failures.push(format!("{}: {}", repo.name, details.join(", ")));
        }

        // Generate recommendations based on failures
        let has_check = |name: &str| repo.checks.iter().any(|c| c.name == name && !c.passed);

        if has_check("README.md") {
            recommendations.push(format!(
                "[{}] Add a README.md with 50+ lines of documentation",
                repo.name
            ));
        }
        if has_check("CAPABILITY.toml") {
            recommendations.push(format!(
                "[{}] Add a CAPABILITY.toml describing repo capabilities",
                repo.name
            ));
        }
        if has_check("tests") {
            recommendations.push(format!(
                "[{}] Add tests — a tests/ directory or #[test] functions",
                repo.name
            ));
        }
        if has_check("no-env-files") {
            recommendations.push(format!(
                "[{}] Remove .env files and add them to .gitignore",
                repo.name
            ));
        }
        if has_check("LICENSE") {
            recommendations.push(format!(
                "[{}] Add a LICENSE file",
                repo.name
            ));
        }
        if has_check("no-target-committed") {
            recommendations.push(format!(
                "[{}] Remove target/ from git tracking and add to .gitignore",
                repo.name
            ));
        }
    }

    // Global recommendations
    if total_repos > 0 && avg_score < 70.0 {
        recommendations.push(
            "Fleet average is below 70 — consider a documentation and standards sprint".into(),
        );
    }

    let low_score_count = repos.iter().filter(|r| r.score < 50.0).count();
    if low_score_count > 0 {
        recommendations.push(format!(
            "{} repo(s) scored below 50 — prioritize these for cleanup",
            low_score_count
        ));
    }

    FleetReport {
        total_repos,
        validated,
        avg_score,
        failures,
        recommendations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Check, RepoValidationResult};

    fn make_repo(name: &str, score_checks: Vec<(&str, bool)>) -> RepoValidationResult {
        let checks: Vec<Check> = score_checks
            .into_iter()
            .map(|(n, passed)| {
                if passed {
                    Check::pass(n)
                } else {
                    Check::fail(n, &format!("{n} failed"))
                }
            })
            .collect();
        let mut r = RepoValidationResult {
            name: name.into(),
            checks,
            score: 0.0,
        };
        r.compute_score();
        r
    }

    #[test]
    fn empty_fleet() {
        let report = generate_fleet_report(&[]);
        assert_eq!(report.total_repos, 0);
        assert_eq!(report.avg_score, 0.0);
        assert!(report.failures.is_empty());
    }

    #[test]
    fn all_perfect() {
        let repos = vec![
            make_repo("si-core", vec![("A", true), ("B", true), ("C", true)]),
            make_repo("si-adapter", vec![("A", true), ("B", true), ("C", true)]),
        ];
        let report = generate_fleet_report(&repos);
        assert_eq!(report.total_repos, 2);
        assert_eq!(report.avg_score, 100.0);
        assert!(report.failures.is_empty());
        assert_eq!(report.grade(), 'A');
    }

    #[test]
    fn mixed_results() {
        let repos = vec![
            make_repo("good", vec![("A", true), ("B", true)]),
            make_repo("bad", vec![("A", false), ("B", false)]),
        ];
        let report = generate_fleet_report(&repos);
        assert_eq!(report.total_repos, 2);
        assert!((report.avg_score - 50.0).abs() < 0.01);
        assert_eq!(report.failures.len(), 1);
        assert_eq!(report.grade(), 'F');
    }

    #[test]
    fn grade_boundaries() {
        assert_eq!(FleetReport { total_repos: 0, validated: 0, avg_score: 92.0, failures: vec![], recommendations: vec![] }.grade(), 'A');
        assert_eq!(FleetReport { total_repos: 0, validated: 0, avg_score: 85.0, failures: vec![], recommendations: vec![] }.grade(), 'B');
        assert_eq!(FleetReport { total_repos: 0, validated: 0, avg_score: 75.0, failures: vec![], recommendations: vec![] }.grade(), 'C');
        assert_eq!(FleetReport { total_repos: 0, validated: 0, avg_score: 65.0, failures: vec![], recommendations: vec![] }.grade(), 'D');
        assert_eq!(FleetReport { total_repos: 0, validated: 0, avg_score: 40.0, failures: vec![], recommendations: vec![] }.grade(), 'F');
    }

    #[test]
    fn recommendations_generated() {
        let repos = vec![
            make_repo(
                "broken",
                vec![
                    ("README.md", false),
                    ("CAPABILITY.toml", false),
                    ("tests", false),
                ],
            ),
        ];
        let report = generate_fleet_report(&repos);
        assert!(report.recommendations.iter().any(|r| r.contains("README")));
        assert!(report.recommendations.iter().any(|r| r.contains("CAPABILITY")));
        assert!(report.recommendations.iter().any(|r| r.contains("tests")));
    }

    #[test]
    fn low_score_global_recommendation() {
        let repos = vec![
            make_repo("a", vec![("x", false), ("y", false)]),
            make_repo("b", vec![("x", false), ("y", false)]),
        ];
        let report = generate_fleet_report(&repos);
        assert!(report.recommendations.iter().any(|r| r.contains("sprint")));
    }

    #[test]
    fn serialization() {
        let repos = vec![make_repo("test", vec![("A", true)])];
        let report = generate_fleet_report(&repos);
        let json = serde_json::to_string(&report).unwrap();
        assert!(json.contains("total_repos"));
        assert!(json.contains("avg_score"));
    }
}
