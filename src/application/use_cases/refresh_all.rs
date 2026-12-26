use chrono::{NaiveDate, Utc};

use crate::application::ports::actor_repository::{ActorRepository, RegistrySummary};
use crate::application::ports::actor_source::ActorSource;
use crate::application::ports::amendment_citation_repository::AmendmentCitationRepository;
use crate::application::ports::amendment_repository::AmendmentRepository;
use crate::application::ports::amendment_source::AmendmentSource;
use crate::application::ports::assembly_source::AssemblySource;
use crate::application::ports::decision_vote_repository::DecisionVoteRepository;
use crate::application::ports::deputy_profile_repository::DeputyProfileRepository;
use crate::application::ports::dossier_repository::DossierRepository;
use crate::application::ports::interest_declaration_repository::InterestDeclarationRepository;
use crate::application::ports::interest_declaration_source::InterestDeclarationSource;
use crate::application::ports::government_decree_repository::GovernmentDecreeRepository;
use crate::application::ports::government_decree_source::GovernmentDecreeSource;
use crate::application::ports::scrutin_repository::ScrutinRepository;
use crate::application::ports::scrutin_source::ScrutinSource;
use crate::application::ports::sitting_record_source::SittingRecordSource;
use crate::application::ports::theme_classifier::ThemeClassifier;
use crate::application::ports::theme_repository::ThemeRepository;
use crate::application::ports::vote_explanation_repository::VoteExplanationRepository;
use crate::domain::amendment_citation::LinkingReport;
use crate::domain::legislature::CURRENT_LEGISLATURE;

use super::journaling::Journaling;
use super::extract_debated_texts::{ExtractDebatedTexts, ExtractionReport};
use super::link_scrutins_to_amendments::LinkScrutinsToAmendments;
use super::propose_theme_families::{ProposalRun, ProposeThemeFamilies};
use super::refresh_actor_registry::RefreshActorRegistry;
use super::refresh_amendments::{AmendmentsSummary, RefreshAmendments};
use super::refresh_dossiers::{DossiersSummary, RefreshDossiers, RefreshError, RefreshScope};
use super::refresh_government_decrees::{GovernmentDecreesSummary, RefreshGovernmentDecrees};
use super::refresh_interest_declarations::{
    InterestDeclarationsSummary, RefreshInterestDeclarations, RefreshInterestDeclarationsCommand,
};
use super::refresh_scrutins::{RefreshScrutins, ScrutinsSummary};
use super::refresh_vote_explanations::{ExplanationsSummary, RefreshVoteExplanations};

#[derive(Debug, Clone)]
pub struct RefreshOutcome {
    pub registry: Option<RegistrySummary>,
    /// Anomalie signalee plutot que silencieuse: le referentiel n'a pas pu etre
    /// rafraichi, les rattachements reposent sur la version precedente.
    pub registry_anomaly: Option<String>,
    pub interest_declarations: Option<InterestDeclarationsSummary>,
    pub interest_declarations_anomaly: Option<String>,
    pub dossiers: DossiersSummary,
    pub scrutins: Option<ScrutinsSummary>,
    /// Idem cote scrutins: source indisponible, les scrutins deja stockes
    /// restent en place et la lacune est signalee.
    pub scrutins_anomaly: Option<String>,
    /// Extraction des textes debattus, deterministe (RM-02).
    pub extraction: Option<ExtractionReport>,
    pub extraction_anomaly: Option<String>,
    /// Rattachement des objets encore en attente, plafonne a chaque passe.
    pub themes: Option<ProposalRun>,
    pub themes_anomaly: Option<String>,
    /// Amendements. Passe la plus longue, donc la derniere: une troncature ne
    /// coute jamais le reste du rafraichissement.
    pub amendments: Option<AmendmentsSummary>,
    pub amendments_anomaly: Option<String>,
    /// Rapprochement des scrutins et des amendements qu'ils citent.
    pub citations: Option<LinkingReport>,
    pub citations_anomaly: Option<String>,
    /// Explications de vote, derniere etape (RM-08).
    pub vote_explanations: Option<ExplanationsSummary>,
    pub vote_explanations_anomaly: Option<String>,
    pub government_decrees: Option<GovernmentDecreesSummary>,
    pub government_decrees_anomaly: Option<String>,
}

/// Sources, depots et plafonds d'une passe de rafraichissement.
pub struct RefreshAllConfig<'a> {
    pub actor_source: &'a dyn ActorSource,
    pub actor_repository: &'a dyn ActorRepository,
    pub assembly_source: &'a dyn AssemblySource,
    pub dossier_repository: &'a dyn DossierRepository,
    pub decision_votes: &'a dyn DecisionVoteRepository,
    pub scrutin_source: &'a dyn ScrutinSource,
    pub scrutin_repository: &'a dyn ScrutinRepository,
    pub amendment_source: &'a dyn AmendmentSource,
    pub amendment_repository: &'a dyn AmendmentRepository,
    pub citation_repository: &'a dyn AmendmentCitationRepository,
    pub sitting_record_source: &'a dyn SittingRecordSource,
    pub vote_explanation_repository: &'a dyn VoteExplanationRepository,
    pub government_decree_source: &'a dyn GovernmentDecreeSource,
    pub government_decree_repository: &'a dyn GovernmentDecreeRepository,
    pub interest_declaration_source: &'a dyn InterestDeclarationSource,
    pub interest_declaration_repository: &'a dyn InterestDeclarationRepository,
    pub deputy_profiles: &'a dyn DeputyProfileRepository,
    pub theme_repository: &'a dyn ThemeRepository,
    pub theme_classifier: &'a dyn ThemeClassifier,
    /// Objets soumis au rattachement par passe. Plafond, pas objectif: le
    /// reliquat est repris au rafraichissement suivant.
    pub theme_batch: i64,
    /// Amendements ecrits par passe. Meme regle: un plafond, pas un objectif.
    pub amendment_batch: usize,
    pub journaling: Journaling<'a>,
}

/// Rafraichissement complet, dans l'ordre impose: referentiel d'abord, dossiers
/// et scrutins ensuite. L'inverse calculerait les rattachements et les
/// repartitions reconstruites sur des appartenances perimees (RM-11).
///
/// La categorisation ferme la marche, et dans cet ordre-la seulement: elle
/// s'appuie sur les objets des scrutins qui viennent d'etre ecrits. Elle se
/// fait en deux temps — extraction deterministe des textes (RM-02), puis
/// rattachement des seuls objets encore en attente (RM-14). Un objet deja
/// rattache n'est jamais resoumis: le cout d'un rafraichissement suit ce qui
/// est nouveau, pas la taille de la base.
///
/// Ni l'un ni l'autre ne fait echouer le rafraichissement: un modele
/// indisponible laisse des objets non rattaches, tous consultables (RM-01).
pub struct RefreshAll<'a> {
    actor_source: &'a dyn ActorSource,
    actor_repository: &'a dyn ActorRepository,
    assembly_source: &'a dyn AssemblySource,
    dossier_repository: &'a dyn DossierRepository,
    decision_votes: &'a dyn DecisionVoteRepository,
    scrutin_source: &'a dyn ScrutinSource,
    scrutin_repository: &'a dyn ScrutinRepository,
    amendment_source: &'a dyn AmendmentSource,
    amendment_repository: &'a dyn AmendmentRepository,
    citation_repository: &'a dyn AmendmentCitationRepository,
    sitting_record_source: &'a dyn SittingRecordSource,
    vote_explanation_repository: &'a dyn VoteExplanationRepository,
    government_decree_source: &'a dyn GovernmentDecreeSource,
    government_decree_repository: &'a dyn GovernmentDecreeRepository,
    interest_declaration_source: &'a dyn InterestDeclarationSource,
    interest_declaration_repository: &'a dyn InterestDeclarationRepository,
    deputy_profiles: &'a dyn DeputyProfileRepository,
    theme_repository: &'a dyn ThemeRepository,
    theme_classifier: &'a dyn ThemeClassifier,
    /// Objets soumis au rattachement par passe. Plafond, pas objectif: le
    /// reliquat est repris au rafraichissement suivant.
    theme_batch: i64,
    /// Amendements ecrits par passe. Meme regle: un plafond, pas un objectif.
    amendment_batch: usize,
    journaling: Journaling<'a>,
}

impl<'a> RefreshAll<'a> {
    pub fn new(config: RefreshAllConfig<'a>) -> Self {
        let RefreshAllConfig {
            actor_source,
            actor_repository,
            assembly_source,
            dossier_repository,
            decision_votes,
            scrutin_source,
            scrutin_repository,
            amendment_source,
            amendment_repository,
            citation_repository,
            sitting_record_source,
            vote_explanation_repository,
            government_decree_source,
            government_decree_repository,
            interest_declaration_source,
            interest_declaration_repository,
            deputy_profiles,
            theme_repository,
            theme_classifier,
            theme_batch,
            amendment_batch,
            journaling,
        } = config;
        Self {
            actor_source,
            actor_repository,
            assembly_source,
            dossier_repository,
            decision_votes,
            scrutin_source,
            scrutin_repository,
            amendment_source,
            amendment_repository,
            citation_repository,
            sitting_record_source,
            vote_explanation_repository,
            government_decree_source,
            government_decree_repository,
            interest_declaration_source,
            interest_declaration_repository,
            deputy_profiles,
            theme_repository,
            theme_classifier,
            theme_batch,
            amendment_batch,
            journaling,
        }
    }

    pub async fn execute(&self, today: NaiveDate) -> Result<RefreshOutcome, RefreshError> {
        self.execute_with(RefreshScope::Incremental, today).await
    }

    pub async fn execute_with(
        &self,
        scope: RefreshScope,
        today: NaiveDate,
    ) -> Result<RefreshOutcome, RefreshError> {
        let registry_result = RefreshActorRegistry::new(
            self.actor_source,
            self.actor_repository,
            self.journaling,
        )
        .execute()
        .await;

        // CU-01: source indisponible, le referentiel precedent est conserve et
        // le rafraichissement des dossiers continue.
        let (registry, registry_anomaly) = match registry_result {
            Ok(summary) => (Some(summary), None),
            Err(e) => {
                tracing::warn!("Actor registry refresh failed, keeping the previous one: {e}");
                (None, Some(e.to_string()))
            }
        };

        // Les declarations ne dependent que du referentiel : elles passent avant
        // les dossiers, dont l'echec arrete le rafraichissement.
        let (interest_declarations, interest_declarations_anomaly) =
            match RefreshInterestDeclarations::new(
                self.interest_declaration_source,
                self.interest_declaration_repository,
                self.deputy_profiles,
                self.actor_repository,
                self.journaling,
            )
            .execute(RefreshInterestDeclarationsCommand {
                now: Utc::now(),
                accept_shrink: false,
            })
            .await
            {
                Ok(summary) => (Some(summary), None),
                Err(e) => {
                    tracing::warn!("Interest declarations refresh failed, keeping the stored ones: {e}");
                    (None, Some(e.to_string()))
                }
            };

        let dossiers = RefreshDossiers::new(
            self.assembly_source,
            self.dossier_repository,
            self.actor_repository,
            self.journaling,
        )
        .execute_with(scope)
        .await?;

        // Meme regle que pour le referentiel: une source indisponible ne fait
        // pas echouer le reste, elle se signale (README.md §2).
        let (scrutins, scrutins_anomaly) = match RefreshScrutins::new(
            self.scrutin_source,
            self.scrutin_repository,
            self.actor_repository,
            self.decision_votes,
            self.journaling,
        )
        .execute()
        .await
        {
            Ok(summary) => (Some(summary), None),
            Err(e) => {
                tracing::warn!("Scrutins refresh failed, keeping the stored ones: {e}");
                (None, Some(e.to_string()))
            }
        };

        // L'extraction relit les objets de scrutin deja stockes: elle reste
        // utile meme quand la source des scrutins n'a pas repondu.
        let (extraction, extraction_anomaly) = match ExtractDebatedTexts::new(self.theme_repository)
            .execute()
            .await
        {
            Ok(report) => (Some(report), None),
            Err(e) => {
                tracing::warn!("Debated text extraction failed: {e}");
                (None, Some(e.to_string()))
            }
        };

        // Sans extraction, aucun texte nouveau n'est en attente: soumettre
        // reviendrait a rejouer l'ancien etat.
        let (themes, themes_anomaly) = if extraction.is_none() {
            (
                None,
                Some("extraction indisponible, aucun rattachement tenté".to_string()),
            )
        } else {
            match ProposeThemeFamilies::new(self.theme_repository, self.theme_classifier)
                .execute(self.theme_batch, today)
                .await
            {
                Ok(run) => (Some(run), None),
                Err(e) => {
                    tracing::warn!("Theme assignment pass failed: {e}");
                    (None, Some(e.to_string()))
                }
            }
        };

        // Les amendements ferment la marche. Deux raisons: leur ingestion est la
        // plus longue, et une passe coupee par un delai ne doit rien couter au
        // reste; et le groupe de leurs signataires est date depuis le
        // referentiel, qui vient d'etre rafraichi (RM-11).
        let (amendments, amendments_anomaly) = match RefreshAmendments::new(
            self.amendment_source,
            self.amendment_repository,
            self.actor_repository,
            self.amendment_batch,
            self.journaling,
        )
        .execute()
        .await
        {
            Ok(summary) => (Some(summary), None),
            Err(e) => {
                tracing::warn!("Amendments refresh failed, keeping the stored ones: {e}");
                (None, Some(e.to_string()))
            }
        };

        // Le rapprochement relit les scrutins et amendements deja stockes: il
        // tourne meme quand l'ingestion des amendements a echoue. Chaque passe
        // recalcule tous les liens.
        let (citations, citations_anomaly) =
            match LinkScrutinsToAmendments::new(self.citation_repository)
                .execute()
                .await
            {
                Ok(report) => (Some(report), None),
                Err(e) => {
                    tracing::warn!("Scrutin amendment linking failed, keeping previous links: {e}");
                    (None, Some(e.to_string()))
                }
            };

        // Les explications ferment la marche: elles relisent les scrutins et le
        // referentiel qui viennent d'etre ecrits, et leur echec ne coute rien aux
        // autres sources (RM-08).
        let (vote_explanations, vote_explanations_anomaly) = match RefreshVoteExplanations::new(
            self.sitting_record_source,
            self.vote_explanation_repository,
            self.scrutin_repository,
            self.actor_repository,
        )
        .execute(CURRENT_LEGISLATURE, today)
        .await
        {
            Ok(summary) => (Some(summary), None),
            Err(e) => {
                tracing::warn!("Vote explanations refresh failed, keeping the stored ones: {e}");
                (None, Some(e.to_string()))
            }
        };

        // Le Journal officiel ne depend d'aucune autre source que le referentiel
        // ecrit plus haut ; son echec laisse les decrets deja conserves.
        let (government_decrees, government_decrees_anomaly) = match RefreshGovernmentDecrees::new(
            self.government_decree_source,
            self.government_decree_repository,
            self.actor_repository,
        )
        .execute()
        .await
        {
            Ok(summary) => (Some(summary), None),
            Err(e) => {
                tracing::warn!("Government decrees refresh failed, keeping the stored ones: {e}");
                (None, Some(e.to_string()))
            }
        };

        Ok(RefreshOutcome {
            registry,
            registry_anomaly,
            interest_declarations,
            interest_declarations_anomaly,
            dossiers,
            scrutins,
            scrutins_anomaly,
            extraction,
            extraction_anomaly,
            themes,
            themes_anomaly,
            amendments,
            amendments_anomaly,
            citations,
            citations_anomaly,
            vote_explanations,
            vote_explanations_anomaly,
            government_decrees,
            government_decrees_anomaly,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use chrono::NaiveDate;
    use std::sync::Mutex;

    use super::super::government_decree_fakes::{
        FakeGovernmentDecreeSource, InMemoryGovernmentDecrees,
    };

    use crate::application::ports::actor_source::SourceError as ActorSourceError;
    use crate::application::ports::amendment_repository::{
        AmendmentGroupOption, AmendmentPage, AmendmentPageRequest, DossierAmendmentCoverage,
        RepositoryError as AmendmentRepositoryError, SignatoryRow,
    };
    use crate::application::ports::amendment_source::{
        AmendmentBatch, AmendmentBatches, AmendmentFeed, ArchiveScan,
    };
    use crate::application::ports::scrutin_repository::{
        RepositoryError as ScrutinRepositoryError, ScrutinFilter, ScrutinPage, ScrutinSummary,
    };
    use crate::application::ports::scrutin_source::SourceError as ScrutinSourceError;
    use crate::application::ports::interest_declaration_source::SourceError as DeclarationSourceError;
    use crate::application::use_cases::fakes::deputy_profile_repository::InMemoryDeputyProfileRepository;
    use crate::application::use_cases::interest_declaration_fakes::{
        FakeInterestDeclarationSource, InMemoryInterestDeclarations,
    };
    use crate::domain::declaration_listing::{DocumentName, ListedDeclaration};
    use crate::domain::interest_declaration::RawDeclaration;
    use crate::application::ports::theme_repository::ScrutinSubject;
    use crate::application::ports::amendment_citation_repository::CitingScrutin;
    use crate::application::use_cases::citation_fakes::InMemoryCitationRepository;
    use crate::application::use_cases::decision_vote_fakes::InMemoryDecisionVotes;
    use crate::application::use_cases::explanation_fakes::InMemoryVoteExplanations;
    use crate::application::use_cases::sitting_record_fakes::FakeSittingRecords;
    use crate::application::use_cases::journal_fakes::InMemoryIngestionJournal;
    use crate::application::use_cases::fakes::theme_classifier::StubClassifier;
    use crate::application::use_cases::fakes::theme_repository::InMemoryThemeRepository;
    use crate::domain::actor::{ActorRegistry, ActorUid};
    use crate::domain::amendment::{
        Amendment, AmendmentNumber, AmendmentTarget, AmendmentUid,
    };
    use crate::domain::amendment_citation::{CandidateAmendment, CandidateAuthor};
    use crate::domain::dataset::DatasetShape;
    use crate::domain::ingestion::{CheckOutcome, IngestionSource};
    use chrono::{TimeZone, Utc};
    use crate::domain::dossier::DossierUid;
    use crate::domain::scrutin::{Scrutin, ScrutinUid};
    use crate::domain::theme::{DebatedText, FamilyCode, SubjectRef};

    use super::super::fakes::assembly_source::FakeAssemblySource;
    use super::super::fakes::dossier_repository::InMemoryDossierRepository;
    use super::super::fakes::actor_repository::InMemoryActorRepository;
    use super::super::fakes::fixtures::dossier;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    /// Source des dossiers: D1, dont l'initiateur est PA111111.
    fn one_dossier_source() -> FakeAssemblySource {
        FakeAssemblySource::with_refs(vec![(
            dossier("D1", Some(date(2025, 5, 13)), date(2025, 5, 13)),
            vec!["PA111111".into()],
        )])
    }

    struct FakeScrutinSource {
        available: bool,
    }

    #[async_trait]
    impl ScrutinSource for FakeScrutinSource {
        async fn fetch_scrutins(
            &self,
            _legislature: u16,
        ) -> Result<Vec<Scrutin>, ScrutinSourceError> {
            if !self.available {
                return Err(ScrutinSourceError::Download("source unavailable".into()));
            }
            Ok(vec![])
        }
    }

    struct InMemoryScrutinRepository {
        saved: Mutex<usize>,
    }

    #[async_trait]
    impl ScrutinRepository for InMemoryScrutinRepository {
        async fn save_scrutins(
            &self,
            scrutins: &[Scrutin],
        ) -> Result<usize, ScrutinRepositoryError> {
            *self.saved.lock().unwrap() += scrutins.len();
            Ok(scrutins.len())
        }
        async fn list(
            &self,
            _filter: &ScrutinFilter,
        ) -> Result<ScrutinPage, ScrutinRepositoryError> {
            unreachable!()
        }
        async fn by_uid(
            &self,
            _uid: &ScrutinUid,
        ) -> Result<Option<Scrutin>, ScrutinRepositoryError> {
            unreachable!()
        }
        async fn by_dossier(
            &self,
            _uid: &str,
        ) -> Result<Vec<ScrutinSummary>, ScrutinRepositoryError> {
            unreachable!()
        }

        async fn sitting_keys(
            &self,
        ) -> Result<Vec<crate::domain::sitting_record::ScrutinSittingKey>, ScrutinRepositoryError>
        {
            Ok(vec![])
        }

        async fn dataset_shape(&self) -> Result<DatasetShape, ScrutinRepositoryError> {
            unreachable!()
        }

        async fn between(
            &self,
            _from: NaiveDate,
            _to: NaiveDate,
        ) -> Result<Vec<ScrutinSummary>, ScrutinRepositoryError> {
            unreachable!()
        }

        async fn scrutins_between(
            &self,
            _from: NaiveDate,
            _to: NaiveDate,
        ) -> Result<Vec<crate::domain::scrutin::Scrutin>, ScrutinRepositoryError> {
            unreachable!()
        }

        async fn count_between(
            &self,
            _from: NaiveDate,
            _to: NaiveDate,
        ) -> Result<i64, ScrutinRepositoryError> {
            unreachable!()
        }

        async fn latest_scrutin_date(&self) -> Result<Option<NaiveDate>, ScrutinRepositoryError> {
            unreachable!()
        }

        async fn numbering_span(
            &self,
            _legislature: u16,
        ) -> Result<crate::domain::reel::NumberingSpan, ScrutinRepositoryError> {
            unreachable!()
        }
    }

    /// Source d'amendements muette: le rafraichissement des amendements n'est pas
    /// l'objet de ces tests, seule son innocuite sur le reste l'est.
    // Local: sans etat, que `refresh!` emprunte tel quel (promotion en `'static`)
    // et que plusieurs rafraichissements peuvent interroger.
    struct EmptyAmendmentSource;

    #[async_trait]
    impl AmendmentSource for EmptyAmendmentSource {
        async fn fetch_amendments(
            &self,
            _legislature: u16,
            _batch_size: usize,
        ) -> Result<AmendmentFeed, crate::application::ports::SourceError> {
            Ok(AmendmentFeed {
                archive_id: None,
                batches: AmendmentBatches::from_batches(vec![Ok(AmendmentBatch::Done(
                    ArchiveScan::default(),
                ))]),
            })
        }
    }

    // Local: meme raison que `EmptyAmendmentSource`, en panne a chaque appel.
    struct FailingAmendmentSource;

    #[async_trait]
    impl AmendmentSource for FailingAmendmentSource {
        async fn fetch_amendments(
            &self,
            _legislature: u16,
            _batch_size: usize,
        ) -> Result<AmendmentFeed, crate::application::ports::SourceError> {
            Err(crate::application::ports::SourceError::Download(
                "source unavailable".into(),
            ))
        }
    }

    struct NoopAmendmentRepository;

    #[async_trait]
    impl AmendmentRepository for NoopAmendmentRepository {
        async fn save_amendments(
            &self,
            _amendments: &[Amendment],
        ) -> Result<usize, AmendmentRepositoryError> {
            Ok(0)
        }

        async fn by_dossier(
            &self,
            _dossier_uid: &str,
            _page: &AmendmentPageRequest,
        ) -> Result<AmendmentPage, AmendmentRepositoryError> {
            unreachable!()
        }

        async fn groups_by_dossier(
            &self,
            _dossier_uid: &str,
        ) -> Result<Vec<AmendmentGroupOption>, AmendmentRepositoryError> {
            unreachable!()
        }

        async fn dossier_coverage(
            &self,
            _dossier_uid: &str,
        ) -> Result<DossierAmendmentCoverage, AmendmentRepositoryError> {
            unreachable!()
        }

        async fn signatories_of(
            &self,
            _amendment_uid: &str,
        ) -> Result<Vec<SignatoryRow>, AmendmentRepositoryError> {
            unreachable!()
        }

        async fn last_archive_id(
            &self,
            _label: &str,
        ) -> Result<Option<String>, AmendmentRepositoryError> {
            Ok(None)
        }

        async fn remember_archive(
            &self,
            _label: &str,
            _id: &str,
        ) -> Result<(), AmendmentRepositoryError> {
            Ok(())
        }
    }

    struct RecordingActorSource {
        available: bool,
        order: Mutex<Vec<&'static str>>,
    }

    #[async_trait]
    impl ActorSource for RecordingActorSource {
        async fn fetch_registry(
            &self,
            _legislature: u16,
        ) -> Result<ActorRegistry, ActorSourceError> {
            self.order.lock().unwrap().push("registry");
            if !self.available {
                return Err(ActorSourceError::Download("source unavailable".into()));
            }
            Ok(ActorRegistry {
                actors: vec![],
                groups: vec![],
                memberships: vec![],
                mandates: vec![],
                functions: vec![],
                professions: vec![],
                governments: vec![],
                offices: vec![],
                members: vec![],
            })
        }
    }

    /// Le rafraichissement porte neuf collaborateurs; seuls les deux derniers
    /// varient d'un test a l'autre.
    macro_rules! refresh {
        ($actor_source:expr, $actor_repository:expr, $assembly_source:expr,
         $dossier_repository:expr, $scrutin_source:expr, $scrutin_repository:expr,
         $theme_repository:expr, $theme_classifier:expr) => {
            refresh!(
                $actor_source,
                $actor_repository,
                $assembly_source,
                $dossier_repository,
                $scrutin_source,
                $scrutin_repository,
                $theme_repository,
                $theme_classifier,
                &EmptyAmendmentSource,
                &InMemoryCitationRepository::default(),
                &FakeSittingRecords::default()
            )
        };
        ($actor_source:expr, $actor_repository:expr, $assembly_source:expr,
         $dossier_repository:expr, $scrutin_source:expr, $scrutin_repository:expr,
         $theme_repository:expr, $theme_classifier:expr,
         $amendment_source:expr, $citation_repository:expr,
         $sitting_records:expr) => {
            RefreshAll::new(RefreshAllConfig {
                actor_source: $actor_source,
                actor_repository: $actor_repository,
                assembly_source: $assembly_source,
                dossier_repository: $dossier_repository,
                decision_votes: &InMemoryDecisionVotes::none(),
                scrutin_source: $scrutin_source,
                scrutin_repository: $scrutin_repository,
                amendment_source: $amendment_source,
                amendment_repository: &NoopAmendmentRepository,
                citation_repository: $citation_repository,
                sitting_record_source: $sitting_records,
                vote_explanation_repository: &InMemoryVoteExplanations::default(),
                government_decree_source: &FakeGovernmentDecreeSource::default(),
                government_decree_repository: &InMemoryGovernmentDecrees::default(),
                interest_declaration_source: &FakeInterestDeclarationSource::default(),
                interest_declaration_repository: &InMemoryInterestDeclarations::default(),
                deputy_profiles: &InMemoryDeputyProfileRepository::default(),
                theme_repository: $theme_repository,
                theme_classifier: $theme_classifier,
                theme_batch: 50,
                amendment_batch: 0,
                journaling: Journaling::off(),
            })
            .execute(date(2026, 8, 9))
            .await
            .unwrap()
        };
    }

    #[tokio::test]
    async fn refreshes_the_registry_before_the_dossiers() {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let actor_repository = InMemoryActorRepository::with_deputy_changing_group();
        let assembly_source = one_dossier_source();
        let dossier_repository = InMemoryDossierRepository::new();
        let scrutin_source = FakeScrutinSource { available: true };
        let scrutin_repository = InMemoryScrutinRepository {
            saved: Mutex::new(0),
        };
        let theme_repository = InMemoryThemeRepository::default();
        let theme_classifier = StubClassifier::new();

        let outcome = refresh!(
            &actor_source,
            &actor_repository,
            &assembly_source,
            &dossier_repository,
            &scrutin_source,
            &scrutin_repository,
            &theme_repository,
            &theme_classifier
        );

        assert_eq!(*actor_source.order.lock().unwrap(), vec!["registry"]);
        assert!(outcome.scrutins.is_some());
        assert!(outcome.scrutins_anomaly.is_none());
        assert!(actor_repository
            .requested_uids
            .lock()
            .unwrap()
            .contains(&ActorUid::new("PA111111".into()).unwrap()));
        assert_eq!(outcome.dossiers.written, 1);
        assert!(outcome.registry_anomaly.is_none());
    }

    #[tokio::test]
    async fn keeps_refreshing_dossiers_when_the_registry_source_is_down() {
        let actor_source = RecordingActorSource {
            available: false,
            order: Mutex::new(vec![]),
        };
        let actor_repository = InMemoryActorRepository::with_deputy_changing_group();
        let assembly_source = one_dossier_source();
        let dossier_repository = InMemoryDossierRepository::new();
        let scrutin_source = FakeScrutinSource { available: false };
        let scrutin_repository = InMemoryScrutinRepository {
            saved: Mutex::new(0),
        };
        let theme_repository = InMemoryThemeRepository::default();
        let theme_classifier = StubClassifier::new();

        let outcome = refresh!(
            &actor_source,
            &actor_repository,
            &assembly_source,
            &dossier_repository,
            &scrutin_source,
            &scrutin_repository,
            &theme_repository,
            &theme_classifier
        );

        assert!(outcome.registry.is_none());
        // Source scrutins indisponible: le reste passe, la lacune est signalee.
        assert!(outcome.scrutins.is_none());
        assert!(outcome.scrutins_anomaly.is_some());
        assert_eq!(*scrutin_repository.saved.lock().unwrap(), 0);
        assert!(outcome.registry_anomaly.is_some());
        assert_eq!(outcome.dossiers.written, 1);

        // Le referentiel precedent a bien servi au rattachement.
        let stored = dossier_repository.get("D1").unwrap();
        assert_eq!(stored.initiators()[0].group().unwrap().abbrev, "A");
    }

    #[tokio::test]
    async fn categorises_after_the_scrutins_have_been_written() {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let actor_repository = InMemoryActorRepository::with_deputy_changing_group();
        let assembly_source = one_dossier_source();
        let dossier_repository = InMemoryDossierRepository::new();
        let scrutin_source = FakeScrutinSource { available: true };
        let scrutin_repository = InMemoryScrutinRepository {
            saved: Mutex::new(0),
        };

        let theme_repository = InMemoryThemeRepository::default();
        *theme_repository.subjects.lock().unwrap() = vec![ScrutinSubject {
            uid: "VTANR5L17V1".into(),
            subject: "l'article 12 du projet de loi de finances pour 2026 (première lecture)."
                .into(),
        }];
        let awaiting = DebatedText::new("projet de loi de finances pour 2026".into()).unwrap();
        *theme_repository.awaiting.lock().unwrap() = vec![awaiting.clone()];
        let theme_classifier = StubClassifier::new();

        let outcome = refresh!(
            &actor_source,
            &actor_repository,
            &assembly_source,
            &dossier_repository,
            &scrutin_source,
            &scrutin_repository,
            &theme_repository,
            &theme_classifier
        );

        let extraction = outcome.extraction.expect("extraction produite");
        assert_eq!(extraction.texts_found, 1);
        assert_eq!(extraction.scrutins_linked, 1);

        // La loi de finances releve d'une regle publiee: le rafraichissement la
        // rattache sans depenser un jeton (RM-13).
        let themes = outcome.themes.expect("passe de rattachement produite");
        assert_eq!(themes.ruled, 1);
        assert_eq!(themes.model_calls, 0);
        assert!(theme_classifier.calls.lock().unwrap().is_empty());
        assert_eq!(
            theme_repository.current_families(&SubjectRef::Text(awaiting.key().clone())),
            vec![FamilyCode::EconomieFinancesPubliques]
        );
    }

    #[tokio::test]
    async fn an_unreachable_model_does_not_fail_the_refresh() {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let actor_repository = InMemoryActorRepository::with_deputy_changing_group();
        let assembly_source = one_dossier_source();
        let dossier_repository = InMemoryDossierRepository::new();
        let scrutin_source = FakeScrutinSource { available: true };
        let scrutin_repository = InMemoryScrutinRepository {
            saved: Mutex::new(0),
        };

        let theme_repository = InMemoryThemeRepository::default();
        *theme_repository.awaiting.lock().unwrap() =
            vec![
                DebatedText::new("proposition de loi relative au droit à l'aide à mourir".into())
                    .unwrap(),
            ];
        let theme_classifier = StubClassifier::new().failing_batches();

        let outcome = refresh!(
            &actor_source,
            &actor_repository,
            &assembly_source,
            &dossier_repository,
            &scrutin_source,
            &scrutin_repository,
            &theme_repository,
            &theme_classifier
        );

        // Le rafraichissement rend un resultat: dossiers et scrutins sont a jour,
        // le texte reste non rattache et sera repris (RM-01).
        assert_eq!(outcome.dossiers.written, 1);
        assert!(outcome.themes_anomaly.is_none());
        assert_eq!(outcome.themes.expect("passe produite").failed, 1);
    }

    #[tokio::test]
    async fn reports_the_vote_explanations_summary_after_the_other_steps() {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let actor_repository = InMemoryActorRepository::with_deputy_changing_group();
        let assembly_source = one_dossier_source();
        let dossier_repository = InMemoryDossierRepository::new();
        let scrutin_source = FakeScrutinSource { available: true };
        let scrutin_repository = InMemoryScrutinRepository {
            saved: Mutex::new(0),
        };
        let theme_repository = InMemoryThemeRepository::default();
        let theme_classifier = StubClassifier::new();

        let outcome = refresh!(
            &actor_source,
            &actor_repository,
            &assembly_source,
            &dossier_repository,
            &scrutin_source,
            &scrutin_repository,
            &theme_repository,
            &theme_classifier
        );

        assert_eq!(
            outcome.vote_explanations,
            Some(ExplanationsSummary::default())
        );
        assert!(outcome.vote_explanations_anomaly.is_none());
        assert!(outcome.scrutins.is_some());
        assert!(outcome.amendments.is_some());
    }

    #[tokio::test]
    async fn reports_a_vote_explanations_anomaly_and_keeps_the_other_steps_when_the_source_fails()
    {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let actor_repository = InMemoryActorRepository::with_deputy_changing_group();
        let assembly_source = one_dossier_source();
        let dossier_repository = InMemoryDossierRepository::new();
        let scrutin_source = FakeScrutinSource { available: true };
        let scrutin_repository = InMemoryScrutinRepository {
            saved: Mutex::new(0),
        };
        let theme_repository = InMemoryThemeRepository::default();
        let theme_classifier = StubClassifier::new();
        let sitting_records = FakeSittingRecords {
            open_error: Some("archive unavailable".to_string()),
            ..FakeSittingRecords::default()
        };

        let outcome = refresh!(
            &actor_source,
            &actor_repository,
            &assembly_source,
            &dossier_repository,
            &scrutin_source,
            &scrutin_repository,
            &theme_repository,
            &theme_classifier,
            &EmptyAmendmentSource,
            &InMemoryCitationRepository::default(),
            &sitting_records
        );

        assert!(outcome.vote_explanations.is_none());
        assert!(outcome
            .vote_explanations_anomaly
            .expect("anomalie signalee")
            .contains("archive unavailable"));
        assert_eq!(outcome.dossiers.written, 1);
        assert!(outcome.scrutins.is_some());
        assert!(outcome.amendments.is_some());
        assert!(outcome.citations.is_some());
    }

    fn citing_scrutin() -> CitingScrutin {
        CitingScrutin {
            uid: ScrutinUid::new("VTANR5L17V490".to_string()).unwrap(),
            date: date(2026, 3, 12),
            subject: "l'amendement n° 12 de M. Martin".to_string(),
            published_dossier: Some(DossierUid::new("DLR5L17N1".to_string()).unwrap()),
        }
    }

    #[tokio::test]
    async fn should_link_scrutins_to_amendments_when_amendment_ingestion_failed() {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let actor_repository = InMemoryActorRepository::with_deputy_changing_group();
        let assembly_source = one_dossier_source();
        let dossier_repository = InMemoryDossierRepository::new();
        let scrutin_source = FakeScrutinSource { available: true };
        let scrutin_repository = InMemoryScrutinRepository {
            saved: Mutex::new(0),
        };
        let theme_repository = InMemoryThemeRepository::default();
        let theme_classifier = StubClassifier::new();
        let citation_repository = InMemoryCitationRepository::default();
        *citation_repository.scrutins.lock().unwrap() = vec![citing_scrutin()];
        *citation_repository.amendments.lock().unwrap() = vec![CandidateAmendment::new(
            AmendmentUid::new("AMANR1".to_string()).unwrap(),
            DossierUid::new("DLR5L17N1".to_string()).unwrap(),
            AmendmentNumber::new("12".to_string()).unwrap(),
            &AmendmentTarget::new("ARTICLE 3".to_string(), None).unwrap(),
            None,
            CandidateAuthor::Deputy { name: None },
        )];

        let outcome = refresh!(
            &actor_source,
            &actor_repository,
            &assembly_source,
            &dossier_repository,
            &scrutin_source,
            &scrutin_repository,
            &theme_repository,
            &theme_classifier,
            &FailingAmendmentSource,
            &citation_repository,
            &FakeSittingRecords::default()
        );

        assert!(outcome.amendments.is_none());
        assert!(outcome.amendments_anomaly.is_some());
        assert!(outcome.citations_anomaly.is_none());
        assert_eq!(outcome.citations.expect("rapprochement produit").linked, 1);
        assert_eq!(citation_repository.citations.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn should_report_linking_anomaly_without_failing_refresh_when_linking_fails() {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let actor_repository = InMemoryActorRepository::with_deputy_changing_group();
        let assembly_source = one_dossier_source();
        let dossier_repository = InMemoryDossierRepository::new();
        let scrutin_source = FakeScrutinSource { available: true };
        let scrutin_repository = InMemoryScrutinRepository {
            saved: Mutex::new(0),
        };
        let theme_repository = InMemoryThemeRepository::default();
        let theme_classifier = StubClassifier::new();
        let citation_repository = InMemoryCitationRepository::default();
        *citation_repository.scrutins.lock().unwrap() = vec![citing_scrutin()];
        *citation_repository.candidates_unreadable.lock().unwrap() = true;

        let outcome = refresh!(
            &actor_source,
            &actor_repository,
            &assembly_source,
            &dossier_repository,
            &scrutin_source,
            &scrutin_repository,
            &theme_repository,
            &theme_classifier,
            &EmptyAmendmentSource,
            &citation_repository,
            &FakeSittingRecords::default()
        );

        assert_eq!(outcome.dossiers.written, 1);
        assert!(outcome.citations.is_none());
        assert!(outcome.citations_anomaly.is_some());
    }

    /// Rafraichissement complet journalise; rend le resultat brut, l'abandon
    /// des dossiers en est un.
    async fn journaled_refresh(
        assembly_source: &dyn AssemblySource,
        scrutin_available: bool,
        amendment_source: &dyn AmendmentSource,
        journal: &InMemoryIngestionJournal,
    ) -> Result<RefreshOutcome, RefreshError> {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        journaled_refresh_with(
            &actor_source,
            &FakeInterestDeclarationSource::default(),
            assembly_source,
            scrutin_available,
            amendment_source,
            journal,
        )
        .await
    }

    async fn journaled_refresh_with(
        actor_source: &RecordingActorSource,
        declaration_source: &dyn InterestDeclarationSource,
        assembly_source: &dyn AssemblySource,
        scrutin_available: bool,
        amendment_source: &dyn AmendmentSource,
        journal: &InMemoryIngestionJournal,
    ) -> Result<RefreshOutcome, RefreshError> {
        let actor_repository = InMemoryActorRepository::with_deputy_changing_group();
        let dossier_repository = InMemoryDossierRepository::new();
        let scrutin_source = FakeScrutinSource {
            available: scrutin_available,
        };
        let scrutin_repository = InMemoryScrutinRepository {
            saved: Mutex::new(0),
        };
        let theme_repository = InMemoryThemeRepository::default();
        *theme_repository.awaiting.lock().unwrap() =
            vec![DebatedText::new("projet de loi de finances pour 2026".into()).unwrap()];
        let theme_classifier = StubClassifier::new();
        let citation_repository = InMemoryCitationRepository::default();
        *citation_repository.scrutins.lock().unwrap() = vec![citing_scrutin()];
        let attempted_at = Utc.with_ymd_and_hms(2026, 8, 9, 6, 0, 0).unwrap();

        RefreshAll::new(RefreshAllConfig {
            actor_source,
            actor_repository: &actor_repository,
            assembly_source,
            dossier_repository: &dossier_repository,
            decision_votes: &InMemoryDecisionVotes::none(),
            scrutin_source: &scrutin_source,
            scrutin_repository: &scrutin_repository,
            amendment_source,
            amendment_repository: &NoopAmendmentRepository,
            citation_repository: &citation_repository,
            sitting_record_source: &FakeSittingRecords::default(),
            vote_explanation_repository: &InMemoryVoteExplanations::default(),
            government_decree_source: &FakeGovernmentDecreeSource::default(),
            government_decree_repository: &InMemoryGovernmentDecrees::default(),
            interest_declaration_source: declaration_source,
            interest_declaration_repository: &InMemoryInterestDeclarations::default(),
            deputy_profiles: &InMemoryDeputyProfileRepository::default(),
            theme_repository: &theme_repository,
            theme_classifier: &theme_classifier,
            theme_batch: 50,
            amendment_batch: 0,
            journaling: Journaling::to(journal, attempted_at),
        })
        .execute(date(2026, 8, 9))
        .await
    }

    fn sources_of(journal: &InMemoryIngestionJournal) -> Vec<IngestionSource> {
        journal.recorded().iter().map(|c| c.source()).collect()
    }

    #[tokio::test]
    async fn should_record_one_check_per_source_in_refresh_order_when_full_refresh_succeeds() {
        let journal = InMemoryIngestionJournal::default();

        let outcome =
            journaled_refresh(&one_dossier_source(), true, &EmptyAmendmentSource, &journal)
                .await
                .unwrap();

        let checks = journal.recorded();
        assert_eq!(
            sources_of(&journal),
            vec![
                IngestionSource::ActorRegistry,
                IngestionSource::InterestDeclarations,
                IngestionSource::Dossiers,
                IngestionSource::Scrutins,
                IngestionSource::Amendments,
            ]
        );
        assert!(checks
            .iter()
            .all(|c| matches!(c.outcome(), CheckOutcome::Succeeded { .. })));
        let expected_at = Utc.with_ymd_and_hms(2026, 8, 9, 6, 0, 0).unwrap();
        assert!(checks.iter().all(|c| c.attempted_at() == expected_at));
        assert_eq!(outcome.dossiers.written, 1);
    }

    #[tokio::test]
    async fn should_record_failed_scrutins_check_and_keep_refreshing_when_scrutin_source_fails() {
        let journal = InMemoryIngestionJournal::default();

        let outcome =
            journaled_refresh(&one_dossier_source(), false, &EmptyAmendmentSource, &journal)
                .await
                .unwrap();

        assert_eq!(sources_of(&journal), IngestionSource::ALL.to_vec());
        let scrutins = &journal.recorded()[3];
        assert_eq!(scrutins.source(), IngestionSource::Scrutins);
        assert!(matches!(
            scrutins.outcome(),
            CheckOutcome::Failed { reason } if reason.contains("source unavailable")
        ));
        assert!(outcome.scrutins_anomaly.is_some());
        assert!(outcome.amendments.is_some());
    }

    #[tokio::test]
    async fn should_record_no_scrutins_nor_amendments_check_when_dossier_refresh_aborts() {
        let journal = InMemoryIngestionJournal::default();

        let result = journaled_refresh(
            &FakeAssemblySource::down("assembly unavailable"),
            true,
            &EmptyAmendmentSource,
            &journal,
        )
        .await;

        assert!(result.is_err());
        assert_eq!(
            sources_of(&journal),
            vec![
                IngestionSource::ActorRegistry,
                IngestionSource::InterestDeclarations,
                IngestionSource::Dossiers
            ]
        );
        assert!(matches!(
            journal.recorded()[2].outcome(),
            CheckOutcome::Failed { reason } if reason.contains("assembly unavailable")
        ));
    }

    #[tokio::test]
    async fn should_record_no_check_for_extraction_themes_nor_citations_when_full_refresh_runs() {
        let journal = InMemoryIngestionJournal::default();

        let outcome =
            journaled_refresh(&one_dossier_source(), true, &FailingAmendmentSource, &journal)
                .await
                .unwrap();

        assert!(outcome.extraction.is_some());
        assert!(outcome.themes.is_some());
        assert!(outcome.citations.is_some());
        assert_eq!(journal.recorded().len(), 5);
        assert_eq!(sources_of(&journal), IngestionSource::ALL.to_vec());
    }

    // Local: inscrit son passage dans la meme liste que le referentiel, pour
    // observer leur ordre.
    struct OrderedDeclarationSource<'a> {
        order: &'a Mutex<Vec<&'static str>>,
    }

    #[async_trait]
    impl InterestDeclarationSource for OrderedDeclarationSource<'_> {
        async fn list_declarations(
            &self,
        ) -> Result<Vec<ListedDeclaration>, DeclarationSourceError> {
            self.order.lock().unwrap().push("declarations");
            Ok(vec![])
        }

        async fn fetch_declarations(
            &self,
            _documents: &[DocumentName],
        ) -> Vec<(DocumentName, Result<RawDeclaration, DeclarationSourceError>)> {
            vec![]
        }
    }

    // [RM HATVP/RM-06]
    #[tokio::test]
    async fn should_refresh_interest_declarations_after_the_registry() {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let declaration_source = OrderedDeclarationSource {
            order: &actor_source.order,
        };

        let outcome = journaled_refresh_with(
            &actor_source,
            &declaration_source,
            &one_dossier_source(),
            true,
            &EmptyAmendmentSource,
            &InMemoryIngestionJournal::default(),
        )
        .await
        .unwrap();

        assert_eq!(
            *actor_source.order.lock().unwrap(),
            vec!["registry", "declarations"]
        );
        assert!(outcome.interest_declarations.is_some());
        assert!(outcome.interest_declarations_anomaly.is_none());
    }

    // [RM HATVP/RM-06]
    #[tokio::test]
    async fn should_refresh_interest_declarations_even_when_the_dossier_source_fails() {
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let declaration_source = OrderedDeclarationSource {
            order: &actor_source.order,
        };

        let result = journaled_refresh_with(
            &actor_source,
            &declaration_source,
            &FakeAssemblySource::down("assembly unavailable"),
            true,
            &EmptyAmendmentSource,
            &InMemoryIngestionJournal::default(),
        )
        .await;

        assert!(result.is_err());
        assert_eq!(
            *actor_source.order.lock().unwrap(),
            vec!["registry", "declarations"]
        );
    }

    // [RM HATVP/RM-06]
    #[tokio::test]
    async fn should_keep_the_refresh_going_when_the_declaration_source_is_down() {
        let journal = InMemoryIngestionJournal::default();
        let actor_source = RecordingActorSource {
            available: true,
            order: Mutex::new(vec![]),
        };
        let declaration_source = FakeInterestDeclarationSource {
            unavailable: true,
            ..FakeInterestDeclarationSource::default()
        };

        let outcome = journaled_refresh_with(
            &actor_source,
            &declaration_source,
            &one_dossier_source(),
            true,
            &EmptyAmendmentSource,
            &journal,
        )
        .await
        .unwrap();

        assert!(outcome.interest_declarations.is_none());
        assert!(outcome
            .interest_declarations_anomaly
            .expect("anomalie signalee")
            .contains("listing unavailable"));
        assert_eq!(outcome.dossiers.written, 1);
        assert!(outcome.scrutins.is_some());
        assert!(outcome.amendments.is_some());
        assert!(journal.recorded().iter().any(|check| {
            check.source() == IngestionSource::InterestDeclarations
                && matches!(
                    check.outcome(),
                    CheckOutcome::Failed { reason } if reason.contains("listing unavailable")
                )
        }));
    }
}
