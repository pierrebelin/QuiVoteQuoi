use axum::extract::{Path, State};
use axum::Json;

use crate::api::deputy_dto::{DeputyListResponse, DeputyProfileResponse};
use crate::api::error::ApiError;
use crate::application::use_cases::get_deputy_profile::GetDeputyProfile;
use crate::application::use_cases::list_deputies::ListDeputies;
use crate::AppState;

/// Message unique de l'absence de fiche: un identifiant blanc, invalide ou
/// inconnu ne se distinguent pas (ACTEURS RM-04).
const DEPUTY_NOT_FOUND: &str = "Deputy not found";

/// Liste des deputes de la legislature courante.
pub async fn list_deputies(
    State(state): State<AppState>,
) -> Result<Json<DeputyListResponse>, ApiError> {
    let roster = ListDeputies::new(state.deputy_profiles.as_ref())
        .execute()
        .await
        .map_err(ApiError::internal)?;

    Ok(Json(DeputyListResponse::from(&roster)))
}

/// Fiche d'un depute, par identifiant d'acteur.
pub async fn get_deputy(
    State(state): State<AppState>,
    Path(uid): Path<String>,
) -> Result<Json<DeputyProfileResponse>, ApiError> {
    let profile = GetDeputyProfile::new(state.deputy_profiles.as_ref())
        .execute(&uid)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found(DEPUTY_NOT_FOUND))?;

    Ok(Json(DeputyProfileResponse::from(&profile)))
}
