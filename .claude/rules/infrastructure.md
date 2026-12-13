---
paths:
  - "src/infrastructure/**/*.rs"
---
# Infrastructure layer

## Role

- The layer holds three kinds of file:
  - **adapter**: one struct implementing one or more `application::ports` traits (`pg_dossier_repository.rs:24,533,559`, `national_assembly/client.rs:331`, `llm/anthropic_classifier.rs:84`); a private helper struct for its return type may sit beside it (`amendment_client.rs:367`);
  - **support**: private helpers of the adapters (`national_assembly/*_parsing.rs`, `llm/*_prompt.rs`, `http_retry.rs`, `budget/*_workbook.rs`), which may return `Result<_, String>` that the adapter maps at the port boundary;
  - **wiring**: process setup read by `src/main.rs`, `src/bin/*` and `tests/` (`config.rs` `try_connect_database`, `official_text_versions_registry.rs`), and the admin secret type that `api/security.rs:33` wraps (`security.rs`). Environment settings with no technical dependency live at the crate root in `src/config.rs`, not here.

## Naming

- Adapters are named `<Technology or Provider><Port>`: `Pg*Repository`, `AnthropicThemeClassifier`, `OpenAiThemeClassifier` (`openai_classifier.rs:19`), `AmoActorClient` (`actor_client.rs:47`), `NationalAssemblyClient`. A null-object adapter for a missing provider is `Unavailable<Port>` (`llm/unavailable_classifier.rs:11`, `legifrance/unavailable.rs:10`). The file is the snake_case form of the struct.
- Constructors are `new` or `from_*` (`pg_dossier_repository.rs:29`, `client.rs:50`); `from_env` may return `Option<Self>` when the provider is optional (`anthropic_classifier.rs:31`). Builders are not used.

## Dependencies

- Import `async_trait`, `crate::application::ports::*` and `crate::domain::*`. Sibling helpers come in via `super::` (`pg_dossier_repository.rs:3-22`, `client.rs:4-22`, `anthropic_classifier.rs:6-13`).
- Never import `crate::api` or `crate::application::use_cases`: a type an adapter produces for a use case lives in the domain (`domain/budget.rs:784` `BudgetLine`, read by `budget/lfi_workbook.rs:20`). Never use `anyhow`.

## Patterns

- Write `#[async_trait] impl Port for Adapter` (`pg_dossier_repository.rs:533,559`, `client.rs:331`, `anthropic_classifier.rs:84`).
- Map technical errors to the port's error at the boundary with `.map_err(|e| PortError::Variant(e.to_string()))?` or the `db`/`invalid_row` helpers (`persistence/mod.rs:22,38`, `client.rs:235,349`, `anthropic_classifier.rs:134`).

## Tests

- Pure logic (parsing, prompt building) is tested in an inline `#[cfg(test)]` module with sync `#[test]` (`client.rs:386,390`, `anthropic_classifier.rs:190,201`).
- Postgres adapters are covered by `#[ignore]` tests under `tests/` (mostly `*_read_back.rs`) that need `DATABASE_URL` and run with `cargo test -- --ignored` (`tests/dossier_families_read_back.rs:1-10`).
