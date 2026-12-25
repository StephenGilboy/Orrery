//! The texts of the Files, and the message of the head.

/// In the shape of the merge template, without two of its headings.
pub(super) const MESSAGE: &str = "\
Charge for a started week (#12)

Intent
A book that is late costs something from the first day on.

What changed
- The fee counts a week as soon as it starts.
- The library says how many books are allowed.

Why
A fee that starts after a week reminds nobody.

Tests
A day, a week and a day more.
";

/// The Files that both Commits have alike.
pub(super) const UNCHANGED: [(&str, &str); 11] = [
    (
        "Cargo.toml",
        r#"[workspace]
members = ["crates/*"]
"#,
    ),
    (
        "crates/catalog/Cargo.toml",
        r#"[package]
name = "catalog"
"#,
    ),
    (
        "crates/catalog/src/lib.rs",
        r#"//! Which books there are.

/// How many there are.
pub fn count(books: &[String]) -> usize {
    books.len()
}
"#,
    ),
    (
        "crates/lending/Cargo.toml",
        r#"[package]
name = "lending"
"#,
    ),
    (
        "crates/lending/src/lib.rs",
        r#"//! Lending books.

mod loans;

pub use loans::{Loans, fee};
"#,
    ),
    (
        "crates/lending-wasm/Cargo.toml",
        r#"[package]
name = "lending-wasm"
"#,
    ),
    (
        "crates/lending-wasm/src/lib.rs",
        r#"//! Lending, for the web page.

/// The fee in cents.
pub fn fee(days_late: u32) -> u32 {
    lending::fee(days_late)
}
"#,
    ),
    (
        "web/package.json",
        r#"{ "name": "web", "private": true }
"#,
    ),
    (
        "web/packages/lending/package.json",
        r#"{ "name": "@library/lending" }
"#,
    ),
    (
        "web/packages/lending/src/index.ts",
        r#"export function fee(daysLate: number): number {
  return wasm.fee(daysLate);
}

export function mayBorrow(books: number): boolean {
  return books < 5;
}
"#,
    ),
    (
        "web/pnpm-workspace.yaml",
        r#"packages:
  - "packages/*"
"#,
    ),
];

/// The Files of the Diff: the path, the text in the base if it is there, and that in the head.
pub(super) const CHANGED: [(&str, Option<&str>, &str); 10] = [
    ("GLOSSARY.md", Some(GLOSSARY_BEFORE), GLOSSARY_AFTER),
    (
        "crates/lending-wasm/tests/entry_points.rs",
        Some(ENTRY_POINTS_BEFORE),
        ENTRY_POINTS_AFTER,
    ),
    (
        "crates/lending/src/loans.rs",
        Some(LOANS_BEFORE),
        LOANS_AFTER,
    ),
    (
        "crates/lending/tests/loans_behaviour.rs",
        Some(LOANS_BEHAVIOUR_BEFORE),
        LOANS_BEHAVIOUR_AFTER,
    ),
    (
        "docs/follow-ups/late-fee.md",
        Some(LATE_FEE_BEFORE),
        LATE_FEE_AFTER,
    ),
    ("docs/notes/started-weeks.md", None, STARTED_WEEKS_AFTER),
    ("docs/risks.md", Some(RISKS_BEFORE), RISKS_AFTER),
    (
        "web/packages/lending/test/acceptance.test.ts",
        Some(ACCEPTANCE_BEFORE),
        ACCEPTANCE_AFTER,
    ),
    (
        "web/packages/lending/test/policy.test.ts",
        Some(POLICY_BEFORE),
        POLICY_AFTER,
    ),
    (
        "web/packages/lending/test/security.test.ts",
        Some(SECURITY_BEFORE),
        SECURITY_AFTER,
    ),
];

const GLOSSARY_BEFORE: &str = r#"# Words

- Loan: a book that is out.
- Fee: what a week costs.
"#;

const GLOSSARY_AFTER: &str = r#"# Words

- Loan: a book that is out.
- Fee: what a started week costs.
"#;

const ENTRY_POINTS_BEFORE: &str = r#"//! What the web page can call.

#[test]
fn the_page_gets_the_fee_in_cents() {
    let answer = lending_wasm::fee(3);
    assert_eq!(answer, 0);
}
"#;

const ENTRY_POINTS_AFTER: &str = r#"//! What the web page can call.

#[test]
fn the_page_gets_the_fee_in_cents() {
    let answer = lending_wasm::fee(3);
    assert_eq!(answer, 50);
    assert_eq!(lending_wasm::fee(0), 0);
}
"#;

const LOANS_BEFORE: &str = r#"//! Who may borrow what.

/// The loans of one reader.
pub struct Loans {
    books: Vec<String>,
}

impl Loans {
    /// How long a book may stay out.
    pub fn days(&self) -> u32 {
        28
    }

    /// Whether the reader may take one more book.
    /// Nobody may have more than a few.
    pub fn may_borrow(&self) -> bool {
        self.books.len() < 5
    }
}

/// What a book costs that comes back late, in cents.
pub fn fee(days_late: u32) -> u32 {
    if days_late < 7 {
        return 0;
    }
    let weeks = days_late / 7;
    weeks * 50
}
"#;

const LOANS_AFTER: &str = r#"//! Who may borrow what.

/// The loans of one reader.
pub struct Loans {
    books: Vec<String>,
}

impl Loans {
    /// How long a book may stay out.
    pub fn days(&self) -> u32 {
        28
    }

    /// Whether the reader may take one more book.
    /// Nobody may have more than five,
    /// whatever their age.
    pub fn may_borrow(&self) -> bool {
        self.books.len() < 5
    }
}

/// What a book costs that comes back late, in cents.
pub fn fee(days_late: u32) -> u32 {
    days_late.div_ceil(7) * 50
}
"#;

const LOANS_BEHAVIOUR_BEFORE: &str = r#"//! Loans, as a reader meets them.

use lending::{Loans, fee};

#[test]
fn a_new_reader_may_borrow() {
    assert!(Loans::default().may_borrow());
}

#[test]
fn a_book_that_is_a_day_late_costs_nothing() {
    assert_eq!(fee(0), 0);
}

#[test]
fn a_book_that_is_a_week_late_has_a_fee() {
    assert_eq!(fee(7), 50);
    assert_eq!(fee(14), 100);
}
"#;

const LOANS_BEHAVIOUR_AFTER: &str = r#"//! Loans, as a reader meets them.

use lending::{Loans, fee};

#[test]
fn a_new_reader_may_borrow() {
    assert!(Loans::default().may_borrow());
}

#[test]
fn a_book_that_is_on_time_costs_nothing() {
    assert_eq!(fee(0), 0);
}

#[test]
fn a_book_that_is_late_costs_by_the_week() {
    assert_eq!(fee(7), 50);
    assert_eq!(fee(14), 100);
}

#[test]
fn a_week_that_has_started_counts_in_full() {
    assert_eq!(fee(1), 50);
    assert_eq!(fee(8), 100);
}
"#;

const LATE_FEE_BEFORE: &str = r#"# The fee starts too late

Status: open
"#;

const LATE_FEE_AFTER: &str = r#"# The fee starts too late

Status: done
"#;

const STARTED_WEEKS_AFTER: &str = r#"# Fees by the started week

What was built: a book that is late costs from the first day on.

How it is tested: a day, a week and a day more.
"#;

const RISKS_BEFORE: &str = r#"# What can go wrong

- A reader never pays.
- A fee is wrong.
"#;

const RISKS_AFTER: &str = r#"# What can go wrong

- A reader never pays.
- A fee is wrong: the page and the library use one rule.
- A reader has too many books.
"#;

const ACCEPTANCE_BEFORE: &str = r#"import { fee } from "../src/index";

it("asks for nothing on time", () => {
  expect(fee(0)).toBe(0);
});

it("asks for a fee after a week", () => {
  expect(fee(7)).toBe(50);
});
"#;

const ACCEPTANCE_AFTER: &str = r#"import { fee } from "../src/index";

it("asks for nothing on time", () => {
  expect(fee(0)).toBe(0);
});

it("asks for a fee after a day", () => {
  expect(fee(1)).toBe(50);
});
"#;

const POLICY_BEFORE: &str = r#"import { mayBorrow } from "../src/index";

it("stops at five", () => {
  expect(mayBorrow(6)).toBe(false);
});
"#;

const POLICY_AFTER: &str = r#"import { mayBorrow } from "../src/index";

it("stops at five", () => {
  expect(mayBorrow(5)).toBe(false);
});
"#;

const SECURITY_BEFORE: &str = r#"import { fee } from "../src/index";

it("takes no negative number", () => {
  expect(() => fee(-1)).toThrow();
});
"#;

const SECURITY_AFTER: &str = r#"import { fee } from "../src/index";

it("takes no negative number", () => {
  expect(() => fee(-1)).toThrow();
});

it("takes no fraction", () => {
  expect(() => fee(0.5)).toThrow();
});
"#;
