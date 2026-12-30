pub mod actor_repository;
pub mod actor_source;
pub mod deputy_initiative_repository;
pub mod deputy_profile_repository;
pub mod deputy_vote_repository;
pub mod amendment_repository;
pub mod amendment_citation_repository;
pub mod amendment_source;
pub mod assembly_source;
pub mod brief_generator;
pub mod brief_line_repository;
pub mod budget_repository;
pub mod candidate_repository;
pub mod conviction_repository;
pub mod decision_vote_repository;
pub mod dossier_group_actions_repository;
pub mod dossier_repository;
pub mod dossier_summary_generator;
pub mod dossier_summary_repository;
pub mod final_vote_repository;
pub mod government_decree_repository;
pub mod government_decree_source;
pub mod group_repository;
pub mod health_probe;
pub mod ingestion_journal;
pub mod interest_declaration_repository;
pub mod interest_declaration_source;
pub mod legal_text_source;
pub mod scrutin_repository;
pub mod scrutin_source;
pub mod site_news_catalog;
pub mod sitting_record_source;
pub mod text_version_repository;
pub mod text_version_source;
pub mod theme_classifier;
pub mod theme_repository;
pub mod vote_explanation_repository;

#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("download failed: {0}")]
    Download(String),
    #[error("parse failed: {0}")]
    Parse(String),
}

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("database error: {0}")]
    Database(String),
}
