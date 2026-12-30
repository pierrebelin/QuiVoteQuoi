use axum::extract::{Path, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::Response;
use axum::Json;

use crate::api::clock::paris_today;
use crate::api::conviction_dto::{
    AdminConvictionsResponse, DraftConvictionRequest, DraftOutcomeResponse,
    PublicConvictionsResponse, PublishConvictionRequest, ScheduleReminderRequest,
    WithdrawConvictionRequest,
};
use crate::api::error::ApiError;
use crate::application::use_cases::abandon_conviction_draft::AbandonConvictionDraft;
use crate::application::use_cases::correct_conviction::CorrectConviction;
use crate::application::use_cases::draft_conviction::{
    DraftConviction, DraftConvictionCommand, DraftConvictionError,
};
use crate::application::use_cases::get_person_convictions::GetPersonConvictions;
use crate::application::use_cases::list_convictions::ListConvictions;
use crate::application::use_cases::publish_conviction::{
    ConvictionEntryError, PublishConviction,
};
use crate::application::use_cases::revise_conviction_draft::ReviseConvictionDraft;
use crate::application::use_cases::schedule_conviction_reminder::ScheduleConvictionReminder;
use crate::application::use_cases::verify_conviction::VerifyConviction;
use crate::application::use_cases::withdraw_conviction::{
    WithdrawConviction, WithdrawConvictionError,
};
use crate::domain::actor::ActorUid;
use crate::domain::candidate::CandidateId;
use crate::domain::convicted_person::FicheRef;
use crate::domain::conviction::ConvictionId;
use crate::domain::conviction_trace::WithdrawalReason;
use crate::AppState;

/// CU-05 — Condamnations publiées d'un député ou d'un membre du Gouvernement.
pub async fn get_actor_convictions(
    State(state): State<AppState>,
    Path(uid): Path<String>,
) -> Result<Json<PublicConvictionsResponse>, ApiError> {
    public_convictions(&state, ActorUid::new(uid).ok().map(FicheRef::Actor)).await
}

/// CU-05 — Condamnations publiées d'une candidature.
pub async fn get_candidate_convictions(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PublicConvictionsResponse>, ApiError> {
    public_convictions(&state, CandidateId::new(id).ok().map(FicheRef::Candidate)).await
}

/// Un identifiant qui ne désigne aucune fiche rend une liste vide.
async fn public_convictions(
    state: &AppState,
    fiche: Option<FicheRef>,
) -> Result<Json<PublicConvictionsResponse>, ApiError> {
    let versions = match fiche {
        Some(fiche) => GetPersonConvictions::new(state.conviction_repository.as_ref())
            .execute(fiche)
            .await
            .map_err(ApiError::internal)?,
        None => Vec::new(),
    };
    Ok(Json(PublicConvictionsResponse::from(versions)))
}

/// Ni les brouillons ni les fiches publiques ne sont gardés par un cache, refus compris :
/// un retrait prend effet à la lecture suivante.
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
    let listed = ListConvictions::new(state.conviction_repository.as_ref())
        .execute(paris_today())
        .await
        .map_err(ApiError::internal)?;
    Ok(Json(AdminConvictionsResponse::from(listed)))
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
        .map_err(entry_refusal)?;
    Ok(StatusCode::NO_CONTENT)
}

/// CU-02 — Préparer la correction d'une entrée publiée.
pub async fn correct_conviction(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(request): Json<DraftConvictionRequest>,
) -> Result<Json<DraftOutcomeResponse>, ApiError> {
    let command = DraftConvictionCommand::try_from(request).map_err(ApiError::bad_request)?;
    let outcome = CorrectConviction::new(state.conviction_repository.as_ref())
        .execute(ConvictionId(id), command, paris_today())
        .await
        .map_err(refusal)?;
    Ok(Json(DraftOutcomeResponse::from(outcome)))
}

/// CU-03 — Confirmer qu'une entrée publiée reste exacte.
pub async fn verify_conviction(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    VerifyConviction::new(state.conviction_repository.as_ref())
        .execute(ConvictionId(id), paris_today())
        .await
        .map_err(entry_refusal)?;
    Ok(StatusCode::NO_CONTENT)
}

/// CU-03 — Poser, changer ou retirer la date de rappel.
pub async fn schedule_conviction_reminder(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(request): Json<ScheduleReminderRequest>,
) -> Result<StatusCode, ApiError> {
    let reminder_on = request.reminder_on().map_err(ApiError::bad_request)?;
    ScheduleConvictionReminder::new(state.conviction_repository.as_ref())
        .execute(ConvictionId(id), reminder_on, paris_today())
        .await
        .map_err(entry_refusal)?;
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

fn entry_refusal(error: ConvictionEntryError) -> ApiError {
    match error {
        ConvictionEntryError::NotFound => ApiError::not_found(error),
        ConvictionEntryError::Repository(error) => ApiError::internal(error),
        ConvictionEntryError::Domain(_) => ApiError::bad_request(error),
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
