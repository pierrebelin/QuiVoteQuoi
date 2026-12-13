---
paths:
  - "src/api/**/*.rs"
---
# API layer

## Role

- Driving adapter (axum): handlers extract the request, call a use case and map the result to a DTO (`handlers/dossier_handlers.rs:31-260`). DTOs and their mappings live in `*dto.rs` (`dto.rs:1-13`).

## Naming

- DTO types end in `Dto`, `Query`, `Request` (JSON body, `theme_dto.rs:458,489`) or `Response` (`dto.rs:26,49,124,130`, `dossier_handlers.rs:34,55,86`). The validation error of a `TryFrom<…Query>` ends in `Error` (`reel_dto.rs` `ReelQueryError`).
- Handler functions are `verb_noun`, e.g. `get_dossier_detail` or `refresh_dossiers` (`dossier_handlers.rs:31,52,83,160`).

## Dependencies

- Import `crate::domain::*` and `crate::application::{ports, use_cases}` (`dto.rs:6-13`, `dossier_handlers.rs:13-27`).
- `*dto.rs` files never import `axum`, `sqlx` or `crate::infrastructure`.
- Handlers never import `crate::infrastructure`. Environment settings come from `crate::config` (`dossier_handlers.rs:27`, `amendment_handlers.rs:11`, `routes.rs:6`).
- The only `crate::infrastructure` import is `security::AdminTokenSecret`, wrapped by the admin guard (`security.rs:33`). `AppState` is built in `src/main.rs` and in `tests/`, never in `src/api`.

## Patterns

- Use the extractors `State(state): State<AppState>`, `Query(..)` and `Path(..)`, and return `Json<…Response>` (`dossier_handlers.rs:32-33,53-54,84-85`).
- A handler builds its use case from the `AppState` ports (`state.<port>.as_ref()`) and calls `execute`; it never calls a port method itself.
- Inputs derive `Deserialize` and outputs derive `Serialize` (`dto.rs:15,25`).
- Map with `impl From<X> for XDto`, then `XDto::from` or `.into()` (`dto.rs:62,103,250`, `dossier_handlers.rs:42,77`). Pure parsing and formatting helpers may sit beside them in the DTO file (`budget_dto.rs:12`, `week_dto.rs:201`).
- Fallible handlers return `Result<_, ApiError>`; a handler that cannot fail returns `Json<…>` (`health_handlers.rs:8`). `ApiError` is built with `.map_err(ApiError::internal | bad_request)` and `.ok_or_else(ApiError::not_found)` (`dossier_handlers.rs:34,40,87,99`). `ApiError` is never built in a DTO.

## Tests

- DTO mappings are tested in an inline `#[cfg(test)]` module with sync `#[test]` (`dto.rs:691-776`).
- Routes are tested in `tests/*.rs` with `#[tokio::test]` and `ServiceExt::oneshot` against the router (`tests/write_routes_guard.rs:135,147-241`).
- Name tests as snake_case behaviour sentences (`dto.rs:696,729`, `tests/write_routes_guard.rs:148,160`).
