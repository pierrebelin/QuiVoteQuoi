use axum::extract::{Path, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::Response;
use axum::Json;

use crate::api::clock::paris_today;
use crate::api::conviction_dto::{
    AdminConvictionsResponse, DraftConvictionRequest, DraftOutcomeResponse,
    PublishConvictionRequest, WithdrawConvictionRequest,
};
use crate::api::error::ApiError;
use crate::application::use_cases::abandon_conviction_draft::AbandonConvictionDraft;
use crate::application::use_cases::draft_conviction::{
    DraftConviction, DraftConvictionCommand, DraftConvictionError,
};
use crate::application::use_cases::list_convictions::ListConvictions;
use crate::application::use_cases::publish_conviction::{
    PublishConviction, PublishConvictionError,
};
use crate::application::use_cases::revise_conviction_draft::ReviseConvictionDraft;
use crate::application::use_cases::withdraw_conviction::{
    WithdrawConviction, WithdrawConvictionError,
};
use crate::domain::conviction::ConvictionId;
use crate::domain::conviction_trace::WithdrawalReason;
use crate::AppState;

/// Les brouillons ne sont gardés par aucun cache, refus compris.
pub async fn forbid_caching(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Liste d'administration, brouillons compris.
pub async fn list_convictions(
    State(state): State<AppState>,
) -> Result<Json<AdminConvictionsResponse>, ApiError> {
    let listings = ListConvictions::new(state.conviction_repository.as_ref())
        .execute()
        .await
        .map_err(ApiError::internal)?;
    Ok(Json(AdminConvictionsResponse::from(listings)))
}

/// CU-01 — Saisir un brouillon.
pub async fn draft_conviction(
    State(state): State<AppState>,
    Json(request): Json<DraftConvictionRequest>,
) -> Result<Json<DraftOutcomeResponse>, ApiError> {
    let command = DraftConvictionCommand::try_from(request).map_err(ApiError::bad_request)?;
    let outcome = DraftConviction::new(state.conviction_repository.as_ref())
        .execute(command, paris_today())
        .await
        .map_err(refusal)?;
    Ok(Json(DraftOutcomeResponse::from(outcome)))
}

/// CU-01 — Modifier un brouillon.
pub async fn revise_conviction_draft(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(request): Json<DraftConvictionRequest>,
) -> Result<Json<DraftOutcomeResponse>, ApiError> {
    let command = DraftConvictionCommand::try_from(request).map_err(ApiError::bad_request)?;
    let outcome = ReviseConvictionDraft::new(state.conviction_repository.as_ref())
        .execute(ConvictionId(id), command, paris_today())
        .await
        .map_err(refusal)?;
    Ok(Json(DraftOutcomeResponse::from(outcome)))
}

/// CU-01 — Abandonner un brouillon.
pub async fn abandon_conviction_draft(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    AbandonConvictionDraft::new(state.conviction_repository.as_ref())
        .execute(ConvictionId(id))
        .await
        .map_err(refusal)?;
    Ok(StatusCode::NO_CONTENT)
}

/// CU-02 — Relire et publier un brouillon.
pub async fn publish_conviction(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(request): Json<PublishConvictionRequest>,
) -> Result<StatusCode, ApiError> {
    PublishConviction::new(state.conviction_repository.as_ref())
        .execute(ConvictionId(id), request.into(), paris_today())
        .await
        .map_err(publication_refusal)?;
    Ok(StatusCode::NO_CONTENT)
}

/// CU-04 — Retirer une entrée publiée.
pub async fn withdraw_conviction(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(request): Json<WithdrawConvictionRequest>,
) -> Result<StatusCode, ApiError> {
    let reason = WithdrawalReason::try_from(request).map_err(ApiError::bad_request)?;
    WithdrawConviction::new(state.conviction_repository.as_ref())
        .execute(ConvictionId(id), reason, paris_today())
        .await
        .map_err(withdrawal_refusal)?;
    Ok(StatusCode::NO_CONTENT)
}

fn publication_refusal(error: PublishConvictionError) -> ApiError {
    match error {
        PublishConvictionError::NotFound => ApiError::not_found(error),
        PublishConvictionError::Repository(error) => ApiError::internal(error),
        PublishConvictionError::Domain(_) => ApiError::bad_request(error),
    }
}

fn withdrawal_refusal(error: WithdrawConvictionError) -> ApiError {
    match error {
        WithdrawConvictionError::NotFound => ApiError::not_found(error),
        WithdrawConvictionError::Repository(error) => ApiError::internal(error),
        WithdrawConvictionError::Domain(_) => ApiError::bad_request(error),
    }
}

fn refusal(error: DraftConvictionError) -> ApiError {
    match error {
        DraftConvictionError::NotFound => ApiError::not_found(error),
        DraftConvictionError::Repository(error) => ApiError::internal(error),
        DraftConvictionError::Domain(_) | DraftConvictionError::UnknownPerson => {
            ApiError::bad_request(error)
        }
    }
}
