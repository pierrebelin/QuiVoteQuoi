pub mod api;
pub mod application;
pub mod budget_import;
pub mod config;
pub mod domain;
pub mod infrastructure;

use std::sync::Arc;

use application::ports::actor_repository::ActorRepository;
use application::ports::actor_source::ActorSource;
use application::ports::amendment_citation_repository::AmendmentCitationRepository;
use application::ports::amendment_repository::AmendmentRepository;
use application::ports::amendment_source::AmendmentSource;
use application::ports::assembly_source::AssemblySource;
use application::ports::brief_generator::BriefGenerator;
use application::ports::brief_line_repository::BriefLineRepository;
use application::ports::budget_repository::BudgetRepository;
use application::ports::candidate_repository::CandidateRepository;
use application::ports::dossier_group_actions_repository::DossierGroupActionsRepository;
use application::ports::dossier_summary_repository::DossierSummaryRepository;
use application::ports::dossier_repository::DossierRepository;
use application::ports::dossier_summary_generator::DossierSummaryGenerator;
use application::ports::final_vote_repository::FinalVoteRepository;
use application::ports::group_repository::GroupRepository;
use application::ports::health_probe::HealthProbe;
use application::ports::legal_text_source::LegalTextSource;
use application::ports::scrutin_repository::ScrutinRepository;
use application::ports::scrutin_source::ScrutinSource;
use application::ports::text_version_repository::TextVersionRepository;
use application::ports::text_version_source::TextVersionSource;
use application::ports::theme_classifier::ThemeClassifier;
use application::ports::site_news_catalog::SiteNewsCatalog;
use application::ports::theme_repository::ThemeRepository;

#[derive(Clone)]
pub struct AppState {
    pub health_probe: Arc<dyn HealthProbe>,
    pub assembly_source: Arc<dyn AssemblySource>,
    pub candidate_repository: Arc<dyn CandidateRepository>,
    pub dossier_repository: Arc<dyn DossierRepository>,
    pub decision_vote_repository:
        Arc<dyn application::ports::decision_vote_repository::DecisionVoteRepository>,
    pub dossier_group_actions_repository: Arc<dyn DossierGroupActionsRepository>,
    pub dossier_summary_repository: Arc<dyn DossierSummaryRepository>,
    pub dossier_summary_generator: Arc<dyn DossierSummaryGenerator>,
    pub actor_source: Arc<dyn ActorSource>,
    pub actor_repository: Arc<dyn ActorRepository>,
    pub deputy_profiles: Arc<dyn application::ports::deputy_profile_repository::DeputyProfileRepository>,
    pub deputy_votes: Arc<dyn application::ports::deputy_vote_repository::DeputyVoteRepository>,
    pub deputy_initiatives: Arc<dyn application::ports::deputy_initiative_repository::DeputyInitiativeRepository>,
    pub scrutin_source: Arc<dyn ScrutinSource>,
    pub amendment_source: Arc<dyn AmendmentSource>,
    pub scrutin_repository: Arc<dyn ScrutinRepository>,
    pub amendment_repository: Arc<dyn AmendmentRepository>,
    pub amendment_citation_repository: Arc<dyn AmendmentCitationRepository>,
    pub ingestion_journal: Arc<dyn application::ports::ingestion_journal::IngestionJournal>,
    pub final_vote_repository: Arc<dyn FinalVoteRepository>,
    pub group_repository: Arc<dyn GroupRepository>,
    pub theme_repository: Arc<dyn ThemeRepository>,
    pub site_news_catalog: Arc<dyn SiteNewsCatalog>,
    pub theme_classifier: Arc<dyn ThemeClassifier>,
    pub text_version_source: Arc<dyn TextVersionSource>,
    pub text_version_repository: Arc<dyn TextVersionRepository>,
    pub legal_text_source: Arc<dyn LegalTextSource>,
    pub brief_generator: Arc<dyn BriefGenerator>,
    pub brief_line_repository: Arc<dyn BriefLineRepository>,
    pub budget_repository: Arc<dyn BudgetRepository>,
    pub sitting_record_source: Arc<dyn application::ports::sitting_record_source::SittingRecordSource>,
    pub vote_explanation_repository:
        Arc<dyn application::ports::vote_explanation_repository::VoteExplanationRepository>,
    pub government_decree_source:
        Arc<dyn application::ports::government_decree_source::GovernmentDecreeSource>,
    pub government_decree_repository:
        Arc<dyn application::ports::government_decree_repository::GovernmentDecreeRepository>,
    pub interest_declaration_source:
        Arc<dyn application::ports::interest_declaration_source::InterestDeclarationSource>,
    pub interest_declaration_repository:
        Arc<dyn application::ports::interest_declaration_repository::InterestDeclarationRepository>,
    pub conviction_repository:
        Arc<dyn application::ports::conviction_repository::ConvictionRepository>,
}
