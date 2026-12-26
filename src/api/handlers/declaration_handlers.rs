use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::Utc;
use serde::Deserialize;

use crate::api::declaration_dto::DeclarationsResponse;
use crate::api::dto::InterestDeclarationsRefreshResponse;
use crate::api::error::ApiError;
use crate::application::use_cases::get_actor_declarations::GetActorDeclarations;
use crate::application::use_cases::journaling::Journaling;
use crate::application::use_cases::refresh_interest_declarations::{
    RefreshInterestDeclarations, RefreshInterestDeclarationsCommand,
};
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct RefreshInterestDeclarationsQuery {
    /// Confirme une chute réelle de la liste publiée par la HATVP.
    #[serde(default)]
    accepter_chute: bool,
}

pub async fn get_actor_declarations(
    State(state): State<AppState>,
    Path(uid): Path<String>,
) -> Result<Json<DeclarationsResponse>, ApiError> {
    let records = GetActorDeclarations::new(state.interest_declaration_repository.as_ref())
        .execute(&uid)
        .await
        .map_err(ApiError::internal)?;

    Ok(Json(DeclarationsResponse::from(records)))
}

pub async fn refresh_interest_declarations(
    State(state): State<AppState>,
    Query(query): Query<RefreshInterestDeclarationsQuery>,
) -> Result<Json<InterestDeclarationsRefreshResponse>, ApiError> {
    let now = Utc::now();
    let uc = RefreshInterestDeclarations::new(
        state.interest_declaration_source.as_ref(),
        state.interest_declaration_repository.as_ref(),
        state.deputy_profiles.as_ref(),
        state.actor_repository.as_ref(),
        Journaling::to(state.ingestion_journal.as_ref(), now),
    );

    let summary = uc
        .execute(RefreshInterestDeclarationsCommand {
            now,
            accept_shrink: query.accepter_chute,
        })
        .await
        .map_err(ApiError::internal)?;

    Ok(Json(InterestDeclarationsRefreshResponse::from(summary)))
}
