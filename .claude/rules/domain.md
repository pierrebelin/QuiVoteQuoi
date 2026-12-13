---
paths:
  - "src/domain/**/*.rs"
---
# Domain layer

## Role

- Pure business model: types, invariants and pure functions, with no I/O and no `async` (`dossier.rs`, `scrutin.rs`, `theme.rs`).
- `mod.rs` declares one `pub mod <snake_case>;` per file, in alphabetical order, with no re-exports (`src/domain/mod.rs:1-31`).

## Naming

- Files are singular snake_case nouns (`src/domain/mod.rs:11,24,29`).
- Identifiers are PascalCase newtypes: `DossierUid(String)` (`dossier.rs:34`), `ScrutinUid` (`scrutin.rs:112`), `TextKey` (`theme.rs:220`). Quantities may wrap a number (`Euros(i64)` `budget.rs:228`, `BudgetYear(u16)` `budget.rs:263`) and expose a value accessor instead of `as_str`.
- A module whose constructors can fail has its own error enum, named `<Module>Error` (`DossierError` `dossier.rs:14`, `ScrutinError` `scrutin.rs:94`, `ThemeError` `theme.rs:17`) or after a shorter domain noun (`SummaryError` `dossier_summary.rs:13`). A module of pure functions or infallible types has none (`scoring.rs`, `reel.rs`, `final_vote.rs`).
- Constructors are named `new`, `parse` or `from_*`. The string accessor is `as_str`.

## Dependencies

- Allowed: `std::collections`, `chrono`, `serde::Serialize`, sibling modules via `super::` (`dossier.rs:6-9`, `scrutin.rs:13-16`, `theme.rs:11`, `budget.rs:15-19`). Test modules may also import through `crate::domain::…` (`dossier.rs:923`, `scrutin.rs:761`).
- `thiserror` is referenced by its full path, not imported (`dossier.rs:13`, `scrutin.rs:93`, `theme.rs:16`).
- Never import `crate::application`, `crate::infrastructure`, `crate::api`, `sqlx` or `axum`.
- Never derive `Deserialize`. Derive `Serialize` only on types the api returns directly: 22 of the 32 modules have none (`budget.rs`, `ingestion.rs`).

## Patterns

- Smart constructors return `Result<Self, XError>` and reject empty input (`dossier.rs:37`, `scrutin.rs:115`, `theme.rs:248`).
- Closed enums expose `as_str` and a `parse(&str)` lookup (`dossier.rs:153,171`, `scrutin.rs:139,156`, `theme.rs:56`).
- Closed enums derive at least `Debug, Clone, Copy, PartialEq, Eq` (`actor.rs:71`); add `PartialOrd, Ord` when sorted, `Hash` when used as a key (`budget.rs:311`), `Serialize` when returned by the api (`dossier.rs:152`, `scrutin.rs:137`).
- ID newtypes derive `Debug, Clone, PartialEq, Eq, Hash, Serialize` and implement `Display` (`dossier.rs:49`, `theme.rs:234`).
- Errors derive `Debug, thiserror::Error, PartialEq, Eq`, with `#[error("…")]` messages in English (`dossier.rs:13-21`, `scrutin.rs:93`, `theme.rs:16`).

## Tests

- Tests go in a single inline `#[cfg(test)] mod tests` at the bottom of the file (`dossier.rs:920`, `scrutin.rs:758`, `final_vote.rs:434`).
- Use plain `#[test] fn`. Name tests as snake_case behaviour sentences, without a `test_` prefix, typically opening on `should_`, `a_`, `an_` or `the_` (`scrutin.rs:853,893`, `theme.rs:604,621`).
