# si-validator

> Fleet-wide validation and health checking for [SuperInstance](https://github.com/SuperInstance) repos — `CAPABILITY.toml`, `INTEGRATION.md`, conservation budgets, and repo health.

[![Crates.io](https://img.shields.io/crates/v/si-validator.svg)](https://crates.io/crates/si-validator)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)

---

## Overview

`si-validator` is a validation toolkit for the [SuperInstance](https://github.com/SuperInstance) ecosystem. It provides structured validation for:

- **CAPABILITY.toml** — Ensures every repo declares its capabilities correctly
- **INTEGRATION.md** — Validates integration documentation quality and completeness
- **Conservation Budgets** — Checks gamma + eta == total across the fleet
- **Repo Health** — Full repo structure validation with scoring
- **Fleet Reports** — Aggregated health reports across all repos

Every SuperInstance repo should pass `si-validator` checks before being considered fleet-ready.

---

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
si-validator = "0.1"
```

Or install via Cargo:

```bash
cargo install si-validator
```

---

## Quick Start

### Validate a CAPABILITY.toml

```rust
use si_validator::capability::validate_capability;

fn main() {
    let result = validate_capability("./CAPABILITY.toml");
    if result.valid {
        println!("✅ CAPABILITY.toml is valid");
    } else {
        println!("❌ Errors:");
        for err in &result.errors {
            println!("  - {}", err);
        }
    }
    for warn in &result.warnings {
        println!("⚠️  {}", warn);
    }
}
```

### Validate INTEGRATION.md

```rust
use si_validator::integration::validate_integration;

fn main() {
    let result = validate_integration("./INTEGRATION.md");
    println!("Valid: {}", result.valid);
    println!("Errors: {:?}", result.errors);
    println!("Warnings: {:?}", result.warnings);
}
```

### Validate Conservation Budgets

```rust
use si_validator::conservation::{validate_budget, validate_fleet_budgets};

fn main() {
    // Single budget check
    let result = validate_budget(60, 40, 100);
    assert!(result.valid); // gamma + eta == total ✓

    // Fleet-wide check
    let budgets = vec![
        (60, 40, 100),   // ✓
        (30, 70, 100),   // ✓
        (10, 20, 25),    // ✗ conservation law violated
    ];
    let fleet = validate_fleet_budgets(&budgets);
    println!("Fleet valid: {}", fleet.valid);
    for (idx, err) in &fleet.errors {
        println!("  Budget {}: {}", idx, err);
    }
}
```

### Validate a Full Repo

```rust
use si_validator::repo::validate_repo;

fn main() {
    let result = validate_repo("./my-repo");
    println!("Repo: {}", result.name);
    println!("Score: {:.1}/100", result.score);
    for check in &result.checks {
        let icon = if check.passed { "✅" } else { "❌" };
        println!("{} {}", icon, check.name);
        if let Some(msg) = &check.message {
            println!("   → {}", msg);
        }
    }
}
```

### Generate a Fleet Report

```rust
use si_validator::repo::validate_repo;
use si_validator::fleet::generate_fleet_report;

fn main() {
    let repos = vec![
        validate_repo("./si-core"),
        validate_repo("./si-adapter"),
        validate_repo("./si-tools"),
    ];
    let report = generate_fleet_report(&repos);

    println!("Fleet Report");
    println!("════════════════════════════════");
    println!("Total repos:  {}", report.total_repos);
    println!("Validated:    {}", report.validated);
    println!("Avg score:    {:.1}/100", report.avg_score);
    println!("Grade:        {}", report.grade());
    println!();

    if !report.failures.is_empty() {
        println!("Failures:");
        for f in &report.failures {
            println!("  ❌ {}", f);
        }
    }

    if !report.recommendations.is_empty() {
        println!("Recommendations:");
        for r in &report.recommendations {
            println!("  💡 {}", r);
        }
    }
}
```

---

## Modules

### `capability` — CAPABILITY.toml Validator

Validates that a `CAPABILITY.toml` file:

| Check | Level | Description |
|-------|-------|-------------|
| `[capability]` section exists | Error | Required top-level section |
| `name` present and non-empty | Error | Identifies the repo |
| `category` present and valid | Error | Must be one of 20 valid categories |
| `provides` present and non-empty | Error | Lists what the repo provides |
| `version` specified | Warning | Recommended but optional |
| `description` provided | Warning | Helps fleet documentation |
| `conservation_law` flag set | Warning | Acknowledges conservation law |

**Valid categories:** `core`, `adapter`, `tool`, `service`, `library`, `plugin`, `extension`, `runtime`, `compiler`, `framework`, `utility`, `infra`, `middleware`, `protocol`, `driver`, `sandbox`, `emulator`, `simulator`, `frontend`, `backend`

**Example valid CAPABILITY.toml:**

```toml
[capability]
name = "si-validator"
category = "tool"
provides = ["validation", "health-checks", "fleet-reports"]
version = "0.1.0"
description = "Fleet-wide validation and health checking"
conservation_law = true
```

### `integration` — INTEGRATION.md Validator

Validates that an `INTEGRATION.md` file meets quality standards:

| Check | Level | Description |
|-------|-------|-------------|
| File exists | Error | Required for fleet repos |
| Minimum 100 lines | Error | Ensures sufficient documentation |
| Has code examples (``` blocks) | Error | At least one required |
| Mentions conservation-law | Error | Conservation law awareness |
| Cross-repo references | Warning | Links to other SuperInstance repos |
| 3+ code examples | Warning | Encourages thorough examples |

### `conservation` — Budget Validator

Validates conservation budget entries where `gamma + eta == total`:

| Check | Level | Description |
|-------|-------|-------------|
| All components positive | Error | No zeros allowed |
| gamma + eta == total | Error | Conservation law must hold |
| Overflow check | Error | Sums must fit in u64 |
| Range check (< 1T) | Warning | Unusually large values |
| Balance check (> 10%) | Warning | Highly imbalanced split |

Fleet-wide validation aggregates all budget entries and reports per-entry failures.

### `repo` — Full Repo Validator

Runs 7 checks on a repository:

| Check | Description |
|-------|-------------|
| README.md | Exists and has 50+ lines |
| CAPABILITY.toml | Exists |
| tests | Has test directory or test functions |
| no-target-committed | target/ not in git |
| no-env-files | No .env files present |
| project-file | Has Cargo.toml, package.json, or go.mod |
| LICENSE | Has a license file |

Each check contributes equally to a 0–100 score.

### `fleet` — Fleet Report Generator

Aggregates repo results into:

- **Total/validated counts**
- **Average score** across repos
- **Letter grade** (A/B/C/D/F)
- **Failure list** with per-repo details
- **Recommendations** for specific fixes
- **Global recommendations** for fleet-wide issues

---

## Core Types

### `ValidationResult`

```rust
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}
```

### `RepoValidationResult`

```rust
pub struct RepoValidationResult {
    pub name: String,
    pub checks: Vec<Check>,
    pub score: f64,
}
```

### `FleetReport`

```rust
pub struct FleetReport {
    pub total_repos: usize,
    pub validated: usize,
    pub avg_score: f64,
    pub failures: Vec<String>,
    pub recommendations: Vec<String>,
}
```

---

## Conservation Law

The SuperInstance ecosystem operates under a **conservation law** where every resource budget must satisfy:

```
gamma + eta = total
```

Where:
- **gamma** represents one dimension of resource allocation (e.g., compute)
- **eta** represents the complementary dimension (e.g., memory)
- **total** is the budget sum that must be conserved

This is enforced at the validation layer — any budget entry violating this law will fail validation.

---

## Project Structure

```
si-validator/
├── Cargo.toml
├── LICENSE
├── README.md
├── CAPABILITY.toml
├── src/
│   ├── lib.rs           # Core types (ValidationResult, Check, etc.)
│   ├── capability.rs    # CAPABILITY.toml validation
│   ├── integration.rs   # INTEGRATION.md validation
│   ├── conservation.rs  # Budget validation (gamma + eta == total)
│   ├── repo.rs          # Full repo health checks
│   └── fleet.rs         # Fleet report generation
└── tests/               # Integration tests (future)
```

---

## API Stability

This crate follows [Semantic Versioning](https://semver.org/):

- **0.x.x** — Breaking changes may occur in minor versions
- **1.x.x** — Stable API with backward-compatible changes only

The current API (0.1.x) is suitable for use but may evolve based on fleet feedback.

---

## Contributing

1. Fork the repo
2. Create a feature branch (`git checkout -b feature/my-feature`)
3. Ensure all tests pass (`cargo test`)
4. Add tests for new functionality
5. Commit with a clear message
6. Open a pull request

All PRs must pass `si-validator` checks on themselves (we eat our own dog food).

---

## Related SuperInstance Projects

- [si-core](https://github.com/SuperInstance/si-core) — Core runtime
- [si-adapter](https://github.com/SuperInstance/si-adapter) — Adapter framework
- [si-tools](https://github.com/SuperInstance/si-tools) — Utility collection

---

## License

Licensed under the [MIT License](LICENSE).

---

## Changelog

### 0.1.0 (2026-06-07)

- Initial release
- `CAPABILITY.toml` validation with 20 valid categories
- `INTEGRATION.md` validation with line count, code blocks, and cross-repo checks
- Conservation budget validation (gamma + eta == total)
- Full repo validation with 7 health checks
- Fleet report generation with letter grades and recommendations
- 25+ unit tests across all modules

---

Built for the [SuperInstance](https://github.com/SuperInstance) fleet. Conservation law respected.
