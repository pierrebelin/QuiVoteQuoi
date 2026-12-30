use std::sync::Arc;

use quivotequoi::api;
use quivotequoi::api::security::AdminGuard;
use quivotequoi::application::ports::actor_repository::ActorRepository;
use quivotequoi::application::ports::actor_source::ActorSource;
use quivotequoi::application::ports::amendment_repository::AmendmentRepository;
use quivotequoi::application::ports::amendment_source::AmendmentSource;
use quivotequoi::application::ports::assembly_source::AssemblySource;
use quivotequoi::application::ports::brief_generator::BriefGenerator;
use quivotequoi::application::ports::brief_line_repository::BriefLineRepository;
use quivotequoi::application::ports::budget_repository::BudgetRepository;
use quivotequoi::application::ports::candidate_repository::CandidateRepository;
use quivotequoi::application::ports::dossier_group_actions_repository::DossierGroupActionsRepository;
use quivotequoi::application::ports::dossier_summary_repository::DossierSummaryRepository;
use quivotequoi::application::ports::decision_vote_repository::DecisionVoteRepository;
use quivotequoi::application::ports::dossier_repository::DossierRepository;
use quivotequoi::application::ports::dossier_summary_generator::DossierSummaryGenerator;
use quivotequoi::application::ports::final_vote_repository::FinalVoteRepository;
use quivotequoi::application::ports::group_repository::GroupRepository;
use quivotequoi::application::ports::health_probe::HealthProbe;
use quivotequoi::application::ports::legal_text_source::LegalTextSource;
use quivotequoi::application::ports::scrutin_repository::ScrutinRepository;
use quivotequoi::application::ports::scrutin_source::ScrutinSource;
use quivotequoi::application::ports::sitting_record_source::SittingRecordSource;
use quivotequoi::application::ports::government_decree_repository::GovernmentDecreeRepository;
use quivotequoi::application::ports::government_decree_source::GovernmentDecreeSource;
use quivotequoi::infrastructure::journal_officiel::decree_client::DilaGovernmentDecreeSource;
use quivotequoi::infrastructure::persistence::pg_government_decree_repository::PgGovernmentDecreeRepository;
use quivotequoi::application::ports::interest_declaration_repository::InterestDeclarationRepository;
use quivotequoi::application::ports::interest_declaration_source::InterestDeclarationSource;
use quivotequoi::infrastructure::hatvp::declaration_client::HatvpDeclarationClient;
use quivotequoi::infrastructure::persistence::pg_interest_declaration_repository::PgInterestDeclarationRepository;
use quivotequoi::application::ports::vote_explanation_repository::VoteExplanationRepository;
use quivotequoi::infrastructure::national_assembly::sitting_record_client::SittingRecordClient;
use quivotequoi::infrastructure::persistence::pg_vote_explanation_repository::PgVoteExplanationRepository;
use quivotequoi::application::ports::text_version_repository::TextVersionRepository;
use quivotequoi::application::ports::text_version_source::TextVersionSource;
use quivotequoi::application::ports::theme_classifier::ThemeClassifier;
use quivotequoi::application::ports::theme_repository::ThemeRepository;
use quivotequoi::infrastructure::config;
use quivotequoi::infrastructure::legifrance::client::LegifranceClient;
use quivotequoi::infrastructure::legifrance::unavailable::UnavailableLegalTextSource;
use quivotequoi::infrastructure::llm::anthropic_brief_generator::AnthropicBriefGenerator;
use quivotequoi::infrastructure::llm::anthropic_classifier::AnthropicThemeClassifier;
use quivotequoi::infrastructure::llm::anthropic_dossier_summary::AnthropicDossierSummaryGenerator;
use quivotequoi::infrastructure::llm::mistral_brief_generator::MistralBriefGenerator;
use quivotequoi::infrastructure::llm::mistral_classifier::MistralThemeClassifier;
use quivotequoi::infrastructure::llm::mistral_dossier_summary::MistralDossierSummaryGenerator;
use quivotequoi::infrastructure::llm::openai_brief_generator::OpenAiBriefGenerator;
use quivotequoi::infrastructure::llm::openai_classifier::OpenAiThemeClassifier;
use quivotequoi::infrastructure::llm::openai_dossier_summary::OpenAiDossierSummaryGenerator;
use quivotequoi::infrastructure::llm::provider::LlmProvider;
use quivotequoi::infrastructure::llm::unavailable_brief_generator::UnavailableBriefGenerator;
use quivotequoi::infrastructure::llm::unavailable_classifier::UnavailableThemeClassifier;
use quivotequoi::infrastructure::llm::unavailable_dossier_summary::UnavailableDossierSummaryGenerator;
use quivotequoi::infrastructure::national_assembly::actor_client::AmoActorClient;
use quivotequoi::infrastructure::national_assembly::amendment_client::AmendmentClient;
use quivotequoi::infrastructure::national_assembly::client::NationalAssemblyClient;
use quivotequoi::infrastructure::national_assembly::scrutin_client::ScrutinClient;
use quivotequoi::infrastructure::national_assembly::text_version_client::TextVersionClient;
use quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository;
use quivotequoi::infrastructure::persistence::pg_amendment_repository::PgAmendmentRepository;
use quivotequoi::infrastructure::persistence::pg_brief_line_repository::PgBriefLineRepository;
use quivotequoi::infrastructure::persistence::pg_budget_repository::PgBudgetRepository;
use quivotequoi::infrastructure::persistence::pg_candidate_repository::PgCandidateRepository;
use quivotequoi::infrastructure::persistence::pg_dossier_group_actions_repository::PgDossierGroupActionsRepository;
use quivotequoi::infrastructure::persistence::pg_dossier_repository::PgDossierRepository;
use quivotequoi::infrastructure::persistence::pg_dossier_summary_repository::PgDossierSummaryRepository;
use quivotequoi::infrastructure::persistence::pg_final_vote_repository::PgFinalVoteRepository;
use quivotequoi::infrastructure::persistence::pg_group_repository::PgGroupRepository;
use quivotequoi::infrastructure::persistence::pg_health_probe::PgHealthProbe;
use quivotequoi::infrastructure::persistence::pg_scrutin_repository::PgScrutinRepository;
use quivotequoi::infrastructure::persistence::pg_text_version_repository::PgTextVersionRepository;
use quivotequoi::infrastructure::persistence::pg_theme_repository::PgThemeRepository;
use quivotequoi::infrastructure::security::AdminTokenSecret;
use quivotequoi::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();

    let db = config::try_connect_database()
        .await
        .expect("Database connection required");
    tracing::info!("Database connected");

    let assembly_source: Arc<dyn AssemblySource> = Arc::new(NationalAssemblyClient::new());
    let candidate_repository: Arc<dyn CandidateRepository> =
        Arc::new(PgCandidateRepository::new(db.clone()));
    let dossier_repository: Arc<dyn DossierRepository> =
        Arc::new(PgDossierRepository::new(db.clone()));
    let decision_vote_repository: Arc<dyn DecisionVoteRepository> =
        Arc::new(PgDossierRepository::new(db.clone()));
    let dossier_group_actions_repository: Arc<dyn DossierGroupActionsRepository> =
        Arc::new(PgDossierGroupActionsRepository::new(db.clone()));
    let dossier_summary_repository: Arc<dyn DossierSummaryRepository> =
        Arc::new(PgDossierSummaryRepository::new(db.clone()));
    let actor_source: Arc<dyn ActorSource> = Arc::new(AmoActorClient::new());
    let actor_repository: Arc<dyn ActorRepository> = Arc::new(PgActorRepository::new(db.clone()));
    let scrutin_source: Arc<dyn ScrutinSource> = Arc::new(ScrutinClient::new());
    let scrutin_repository: Arc<dyn ScrutinRepository> =
        Arc::new(PgScrutinRepository::new(db.clone()));
    let amendment_source: Arc<dyn AmendmentSource> = Arc::new(AmendmentClient::new());
    let amendment_repository: Arc<dyn AmendmentRepository> =
        Arc::new(PgAmendmentRepository::new(db.clone()));
    let ingestion_journal: Arc<dyn quivotequoi::application::ports::ingestion_journal::IngestionJournal> =
        Arc::new(quivotequoi::infrastructure::persistence::pg_ingestion_journal::PgIngestionJournal::new(db.clone()));
    let amendment_citation_repository: Arc<dyn quivotequoi::application::ports::amendment_citation_repository::AmendmentCitationRepository> =
        Arc::new(quivotequoi::infrastructure::persistence::pg_amendment_citation_repository::PgAmendmentCitationRepository::new(db.clone()));
    let final_vote_repository: Arc<dyn FinalVoteRepository> =
        Arc::new(PgFinalVoteRepository::new(db.clone()));
    let group_repository: Arc<dyn GroupRepository> = Arc::new(PgGroupRepository::new(db.clone()));
    let theme_repository: Arc<dyn ThemeRepository> = Arc::new(PgThemeRepository::new(db.clone()));
    let site_news_catalog: Arc<dyn quivotequoi::application::ports::site_news_catalog::SiteNewsCatalog> =
        Arc::new(
            quivotequoi::infrastructure::content::json_site_news_catalog::JsonSiteNewsCatalog::embedded()
                .expect("content/nouveautes.json is valid"),
        );
    let text_version_source: Arc<dyn TextVersionSource> =Arc::new(TextVersionClient::new());
    let text_version_repository: Arc<dyn TextVersionRepository> =
        Arc::new(PgTextVersionRepository::new(db.clone()));
    let brief_line_repository: Arc<dyn BriefLineRepository> =
        Arc::new(PgBriefLineRepository::new(db.clone()));
    let budget_repository: Arc<dyn BudgetRepository> =
        Arc::new(PgBudgetRepository::new(db.clone()));
    let sitting_record_source: Arc<dyn SittingRecordSource> =
        Arc::new(SittingRecordClient::new());
    let vote_explanation_repository: Arc<dyn VoteExplanationRepository> =
        Arc::new(PgVoteExplanationRepository::new(db.clone()));
    let government_decree_source: Arc<dyn GovernmentDecreeSource> =
        Arc::new(DilaGovernmentDecreeSource::new());
    let government_decree_repository: Arc<dyn GovernmentDecreeRepository> =
        Arc::new(PgGovernmentDecreeRepository::new(db.clone()));
    let interest_declaration_source: Arc<dyn InterestDeclarationSource> =
        Arc::new(HatvpDeclarationClient::new());
    let interest_declaration_repository: Arc<dyn InterestDeclarationRepository> =
        Arc::new(PgInterestDeclarationRepository::new(db.clone()));
    let health_probe: Arc<dyn HealthProbe> = Arc::new(PgHealthProbe::new(db.clone()));

    let llm_provider = match LlmProvider::from_env() {
        Ok(provider) => {
            tracing::info!("LLM provider selected: {}", provider.label());
            Some(provider)
        }
        Err(error) => {
            tracing::error!(%error, "LLM disabled");
            None
        }
    };

    // BYOK: sans la cle du fournisseur selectionne, le site tourne mais les
    // traitements LLM restent explicitement indisponibles. Les donnees brutes
    // et les rattachements deterministes restent accessibles (RM-01).
    let theme_classifier: Arc<dyn ThemeClassifier> = match llm_provider {
        Some(LlmProvider::Anthropic) => match AnthropicThemeClassifier::from_env() {
            Some(classifier) => {
                tracing::info!("Theme classifier ready ({})", classifier.model());
                Arc::new(classifier)
            }
            None => {
                tracing::warn!("ANTHROPIC_API_KEY absent: no theme proposal will be produced");
                Arc::new(UnavailableThemeClassifier)
            }
        },
        Some(LlmProvider::OpenAi) => match OpenAiThemeClassifier::from_env() {
            Some(classifier) => {
                tracing::info!("Theme classifier ready ({})", classifier.model());
                Arc::new(classifier)
            }
            None => {
                tracing::warn!("OPENAI_API_KEY absent: no theme proposal will be produced");
                Arc::new(UnavailableThemeClassifier)
            }
        },
        Some(LlmProvider::Mistral) => match MistralThemeClassifier::from_env() {
            Some(classifier) => {
                tracing::info!("Theme classifier ready ({})", classifier.model());
                Arc::new(classifier)
            }
            None => {
                tracing::warn!("MISTRAL_API_KEY absent: no theme proposal will be produced");
                Arc::new(UnavailableThemeClassifier)
            }
        },
        None => Arc::new(UnavailableThemeClassifier),
    };

    let dossier_summary_generator: Arc<dyn DossierSummaryGenerator> = match llm_provider {
        Some(LlmProvider::Anthropic) => match AnthropicDossierSummaryGenerator::from_env() {
            Some(generator) => {
                tracing::info!("Dossier summary generator ready ({})", generator.model());
                Arc::new(generator)
            }
            None => {
                tracing::warn!("ANTHROPIC_API_KEY absent: dossier summaries will stay pending");
                Arc::new(UnavailableDossierSummaryGenerator)
            }
        },
        Some(LlmProvider::OpenAi) => match OpenAiDossierSummaryGenerator::from_env() {
            Some(generator) => {
                tracing::info!("Dossier summary generator ready ({})", generator.model());
                Arc::new(generator)
            }
            None => {
                tracing::warn!("OPENAI_API_KEY absent: dossier summaries will stay pending");
                Arc::new(UnavailableDossierSummaryGenerator)
            }
        },
        Some(LlmProvider::Mistral) => match MistralDossierSummaryGenerator::from_env() {
            Some(generator) => {
                tracing::info!("Dossier summary generator ready ({})", generator.model());
                Arc::new(generator)
            }
            None => {
                tracing::warn!("MISTRAL_API_KEY absent: dossier summaries will stay pending");
                Arc::new(UnavailableDossierSummaryGenerator)
            }
        },
        None => Arc::new(UnavailableDossierSummaryGenerator),
    };

    // « En bref » : même fournisseur que la synthèse par groupe. Sans clé, la
    // passe lit les textes et reprend les lignes connues, mais n'envoie rien.
    let brief_generator: Arc<dyn BriefGenerator> = match llm_provider {
        Some(LlmProvider::Anthropic) => match AnthropicBriefGenerator::from_env() {
            Some(generator) => {
                tracing::info!("Text brief generator ready ({})", generator.model());
                Arc::new(generator)
            }
            None => {
                tracing::warn!("ANTHROPIC_API_KEY absent: text briefs will stay pending");
                Arc::new(UnavailableBriefGenerator)
            }
        },
        Some(LlmProvider::OpenAi) => match OpenAiBriefGenerator::from_env() {
            Some(generator) => {
                tracing::info!("Text brief generator ready ({})", generator.model());
                Arc::new(generator)
            }
            None => {
                tracing::warn!("OPENAI_API_KEY absent: text briefs will stay pending");
                Arc::new(UnavailableBriefGenerator)
            }
        },
        Some(LlmProvider::Mistral) => match MistralBriefGenerator::from_env() {
            Some(generator) => {
                tracing::info!("Text brief generator ready ({})", generator.model());
                Arc::new(generator)
            }
            None => {
                tracing::warn!("MISTRAL_API_KEY absent: text briefs will stay pending");
                Arc::new(UnavailableBriefGenerator)
            }
        },
        None => Arc::new(UnavailableBriefGenerator),
    };

    let legal_text_source: Arc<dyn LegalTextSource> = match LegifranceClient::from_env() {
        Some(client) => {
            tracing::info!("Legifrance client ready");
            Arc::new(client)
        }
        None => {
            tracing::warn!(
                "LEGIFRANCE_CLIENT_ID or LEGIFRANCE_CLIENT_SECRET absent: briefs citing a code or law article will stay pending"
            );
            Arc::new(UnavailableLegalTextSource)
        }
    };

    // Le jeton d'ecriture n'est pas pose dans l'environnement: il est derive
    // du secret et de la date du jour, cote serveur comme cote client
    // (src/infrastructure/security.rs).
    let admin_guard = match std::env::var("ADMIN_TOKEN_SECRET") {
        Ok(raw) => match AdminTokenSecret::new(raw) {
            Ok(secret) => {
                tracing::info!("Admin write routes protected by daily token");
                AdminGuard::new(Some(secret))
            }
            // Un secret refuse ferme l'ecriture, il ne la laisse pas ouverte.
            Err(error) => {
                tracing::error!("ADMIN_TOKEN_SECRET rejected ({error}): write routes closed");
                AdminGuard::closed()
            }
        },
        Err(_) => {
            tracing::warn!("ADMIN_TOKEN_SECRET absent: write routes closed");
            AdminGuard::closed()
        }
    };

    let state = AppState {
        health_probe,
        assembly_source,
        candidate_repository,
        dossier_repository,
        decision_vote_repository,
        dossier_group_actions_repository,
        dossier_summary_repository,
        dossier_summary_generator,
        actor_source,
        actor_repository,
        scrutin_source,
        amendment_source,
        scrutin_repository,
        amendment_repository,
        amendment_citation_repository,
        ingestion_journal,
        final_vote_repository,
        group_repository,
        theme_repository,
        site_news_catalog,
        theme_classifier,
        text_version_source,
        text_version_repository,
        legal_text_source,
        brief_generator,
        brief_line_repository,
        budget_repository,
        sitting_record_source,
        vote_explanation_repository,
        government_decree_source,
        government_decree_repository,
        interest_declaration_source,
        interest_declaration_repository,
        conviction_repository: Arc::new(
            quivotequoi::infrastructure::persistence::pg_conviction_repository::PgConvictionRepository::new(db.clone()),
        ),
        deputy_votes: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_vote_repository::PgDeputyVoteRepository::new(db.clone()),
        ),
        deputy_initiatives: Arc::new(
            quivotequoi::infrastructure::persistence::pg_deputy_initiative_repository::PgDeputyInitiativeRepository::new(db.clone()),
        ),
        deputy_profiles: Arc::new(
            quivotequoi::infrastructure::persistence::pg_actor_repository::PgActorRepository::new(db.clone()),
        ),
    };

    let app = api::routes::create_router(state, admin_guard);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    // Boucle locale par defaut: en production Nginx est le seul client du
    // backend, et le pare-feu n'a plus a etre la seule chose qui empeche
    // d'atteindre l'API en direct. `BIND_ADDR=0.0.0.0` pour un conteneur.
    let host = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1".to_string());
    let addr = format!("{host}:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

    tracing::info!("Server running on http://{addr}");
    axum::serve(listener, app).await.unwrap();
}
