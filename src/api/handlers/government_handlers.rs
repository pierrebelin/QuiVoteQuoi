use axum::extract::State;
use axum::Json;

use crate::api::error::ApiError;
use crate::api::government_dto::GovernmentResponse;
use crate::application::use_cases::get_government_history::GetGovernmentHistory;
use crate::AppState;

/// Composition datee des gouvernements de la legislature (#1520).
pub async fn get_government(
    State(state): State<AppState>,
) -> Result<Json<GovernmentResponse>, ApiError> {
    let history = GetGovernmentHistory::new(state.actor_repository.as_ref())
        .execute()
        .await
        .map_err(ApiError::internal)?;

    Ok(Json(GovernmentResponse::from(&history)))
}
