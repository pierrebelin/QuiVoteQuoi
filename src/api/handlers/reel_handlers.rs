use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::NaiveDate;

use crate::api::error::ApiError;
use crate::api::reel_dto::{ReelQuery, ReelResponse, ReelsMethodResponse};
use crate::api::trial_reel_dto::TrialReelResponse;
use crate::application::use_cases::pick_trial_reel::PickTrialReel;
use crate::domain::reel::ReelSlot;
use crate::domain::trial_reel_pick::TrialReelWindow;
use crate::api::week_dto::requested_date;
use crate::application::use_cases::prepare_reel::{PrepareReel, PresentedSubjects};
use crate::AppState;

/// Jour de l'adresse du Reel. Une date illisible est une adresse qui n'existe pas.
pub fn requested_day(raw: &str) -> Result<NaiveDate, ApiError> {
    requested_date(raw).ok_or_else(|| ApiError::not_found(format!("reel unavailable: {raw}")))
}

/// Sujets deja presentes de l'adresse; un code ou une liste hors borne est une mauvaise requete.
pub fn presented_subjects(query: ReelQuery) -> Result<PresentedSubjects, ApiError> {
    PresentedSubjects::try_from(query).map_err(ApiError::bad_request)
}

/// Lundi de la semaine de reference dont les sept jours decrivent le planning (RM-15).
const REFERENCE_MONDAY: (i32, u32, u32) = (2026, 1, 5);

/// Methode des Reels : planning, criteres et rotation appliques par l'API (RM-15, RM-16).
pub async fn get_method() -> Json<ReelsMethodResponse> {
    let (year, month, day) = REFERENCE_MONDAY;
    let monday = NaiveDate::from_ymd_opt(year, month, day).expect("lundi de reference valide");
    let slots: [ReelSlot; 7] = std::array::from_fn(|offset| {
        ReelSlot::for_day(monday + chrono::Days::new(offset as u64))
    });
    Json(slots.into())
}

/// Reel prepare le jour de l'adresse (CU-01, CU-02).
pub async fn get_reel(
    State(state): State<AppState>,
    Path(date): Path<String>,
    Query(query): Query<ReelQuery>,
) -> Result<Json<ReelResponse>, ApiError> {
    let today = requested_day(&date)?;
    let presented = presented_subjects(query)?;
    let prepared = PrepareReel::new(
        state.scrutin_repository.as_ref(),
        state.final_vote_repository.as_ref(),
        state.ingestion_journal.as_ref(),
        state.candidate_repository.as_ref(),
        state.theme_repository.as_ref(),
        state.site_news_catalog.as_ref(),
    )
    .execute(today, &presented)
    .await
    .map_err(ApiError::internal)?;

    Ok(Json(prepared.into()))
}

/// Scrutin retenu et scores du jour pour le reel d'essai (RM-11).
pub async fn get_trial_reel(
    State(state): State<AppState>,
    Path(date): Path<String>,
) -> Result<Json<TrialReelResponse>, ApiError> {
    let today = requested_date(&date)
        .ok_or_else(|| ApiError::bad_request(format!("invalid date: {date}")))?;
    let pick = PickTrialReel::new(state.scrutin_repository.as_ref())
        .execute(today)
        .await
        .map_err(ApiError::internal)?;

    Ok(Json(TrialReelResponse::new(pick, TrialReelWindow::of(today))))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use axum::response::IntoResponse;

    use super::*;

    #[test]
    fn answers_bad_request_for_an_unknown_theme_code() {
        let query = ReelQuery {
            dernier_theme: Some("astrologie".into()),
            nouveautes_presentees: None,
        };

        let status = match presented_subjects(query) {
            Ok(_) => StatusCode::OK,
            Err(error) => error.into_response().status(),
        };

        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn answers_bad_request_beyond_the_presented_site_news_limit() {
        let query = |count: usize| ReelQuery {
            dernier_theme: None,
            nouveautes_presentees: Some(
                (0..count).map(|n| format!("n{n}")).collect::<Vec<_>>().join(","),
            ),
        };

        let at_limit = presented_subjects(query(500));
        let beyond = match presented_subjects(query(501)) {
            Ok(_) => StatusCode::OK,
            Err(error) => error.into_response().status(),
        };

        assert!(at_limit.is_ok());
        assert_eq!(beyond, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn answers_not_found_for_an_unreadable_date() {
        for raw in ["2026-2-3", "demain", "2026-13-01", ""] {
            let status = match requested_day(raw) {
                Ok(_) => StatusCode::OK,
                Err(error) => error.into_response().status(),
            };

            assert_eq!(status, StatusCode::NOT_FOUND, "{raw}");
        }
    }
}
