---
paths:
  - "src/application/**/*.rs"
---
# Application layer

## Role

- A use case is a struct that holds its ports, built with `new`, and runs through `async fn execute`; a variant taking extra parameters is `execute_<qualifier>` (`list_scrutins.rs:126` `execute_between`, `refresh_all.rs:165` `execute_with`). It orchestrates only and does no I/O of its own (`refresh_all.rs:96,119,161`, `get_dossier_detail.rs:20,26,39`).
- `ports/` holds one file per port trait, plus the helper traits of its return types (`BatchStream`, `amendment_source.rs:68`). The shared errors `SourceError` and `RepositoryError` are defined in `ports/mod.rs:32-44`; their variants carry the foreign error as a `String` message, which is the boundary.

## Naming

- Use-case structs are CamelCase verb phrases, and their file is the snake_case form: `RefreshAll` in `refresh_all.rs`, `GetDossierDetail` in `get_dossier_detail.rs`.
- The entry point is `execute`, never `handle` (`refresh_all.rs:161`, `get_dossier_detail.rs:39`).
- Ports take no `Port` suffix: `*Repository` for stores, `*Source` for external feeds, and a role noun for other effects: `*Generator` (`brief_generator.rs:46`), `*Classifier` (`theme_classifier.rs:25`), `HealthProbe` (`health_probe.rs:8`), `IngestionJournal`, `SiteNewsCatalog`.
- Results are named after what they hold: `XxxOutcome`, `XxxSummary`, `XxxReport`, `XxxView`, `XxxPage`, `XxxCard` (`refresh_all.rs:31`, `check_health.rs:17`, `list_scrutins.rs:62`). Inputs are `XxxCommand` or `XxxQuery`. Errors end in `Error` (`get_dossier_detail.rs:8`, `refresh_all.rs:161` `RefreshError`).

## Dependencies

- Import ports by full path, `crate::application::ports::<port>::<Trait>`, plus `crate::domain::*`. Sibling use cases come in via `super::` (`refresh_all.rs:3-28`, `get_dossier_detail.rs:1-5`).
- Allowed crates: `chrono`, `thiserror`, `async_trait`, and pure computation crates `sha2` and `serde_json` for content fingerprints (`get_dossier_group_actions.rs:1,102`).
- Never import `crate::api`, `crate::infrastructure`, `sqlx`, `axum` or `anyhow`.

## Patterns

- Inject ports as `&'a dyn Trait` in private fields, never as generics, `Arc` or `Box` (`refresh_all.rs:97-110`, `get_dossier_detail.rs:21-23`). `Box<dyn …>` is fine for a returned stream or iterator (`amendment_source.rs:74`). Bundle many ports in a `XxxConfig<'a>` struct (`refresh_all.rs:60-74`).
- `execute` returns `Result<_, XxxError>` and propagates errors with `?` (`refresh_all.rs:161`, `get_dossier_detail.rs:42`). A best-effort use case that folds its failures into what it returns has no `Result` (`refresh_text_briefs.rs:113`, `check_health.rs:17`).
- Errors are `thiserror` enums that wrap port errors with `#[from]` (`get_dossier_detail.rs:9-12`). A use case that adds no failure of its own returns the port error directly (`list_scrutins.rs:62` → `RepositoryError`).

## Tests

- Use an inline `#[cfg(test)] mod tests` with `use super::*` (`refresh_all.rs:324-326`, `get_dossier_detail.rs:69-71`).
- Use `#[tokio::test] async fn`, named as behaviour sentences (`get_dossier_detail.rs:117,131,154`, `refresh_all.rs:639`).
- Take fakes from `use_cases::fakes` (`InMemory*Repository`, `Fake*Source`, `Stub*`) or from sibling `*_fakes.rs` files (`get_dossier_detail.rs:74-76`, `refresh_all.rs:345-366`).
- Model failure cases with a fake defined in the test that returns `Err(…)` (`refresh_all.rs:392,576`).
