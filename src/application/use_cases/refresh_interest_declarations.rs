//! Ingestion des declarations d'interets : aligne l'instantane conserve sur la
//! liste de la HATVP, sans rien changer quand la liste est suspecte.

use std::collections::HashMap;

use chrono::{DateTime, Utc};

use crate::application::ports::deputy_profile_repository::DeputyProfileRepository;
use crate::application::ports::interest_declaration_repository::{
    InterestDeclarationRepository, RepositoryError,
};
use crate::application::ports::interest_declaration_source::{
    InterestDeclarationSource, SourceError,
};
use crate::application::use_cases::journaling::Journaling;
use crate::domain::ingestion::IngestionSource;
use crate::domain::declaration_listing::{
    Declarant, DeclarantCapacity, DeclarationPlan, DocumentName, ListedDeclaration,
    UnattachedDeclaration,
};
use crate::domain::interest_declaration::{
    DeclarantRecord, DeclarationState, InterestDeclaration,
};
use crate::domain::legislature::{CURRENT_LEGISLATURE, CURRENT_LEGISLATURE_FIRST_MANDATES};

#[derive(Debug, thiserror::Error)]
pub enum RefreshInterestDeclarationsError {
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error("listing shrunk from {previous} deputies to {listed}")]
    ListingShrunk { previous: usize, listed: usize },
}

#[derive(Debug, Clone, Copy)]
pub struct RefreshInterestDeclarationsCommand {
    pub now: DateTime<Utc>,
    pub accept_shrink: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InterestDeclarationsSummary {
    /// Documents lus pendant cette passe.
    pub read: usize,
    /// Declarations dont le contenu vient de l'instantane precedent.
    pub kept: usize,
    pub unreadable: Vec<DocumentName>,
    pub unattached: Vec<UnattachedDeclaration>,
}

pub struct RefreshInterestDeclarations<'a> {
    source: &'a dyn InterestDeclarationSource,
    repository: &'a dyn InterestDeclarationRepository,
    deputies: &'a dyn DeputyProfileRepository,
    journaling: Journaling<'a>,
}

impl<'a> RefreshInterestDeclarations<'a> {
    pub fn new(
        source: &'a dyn InterestDeclarationSource,
        repository: &'a dyn InterestDeclarationRepository,
        deputies: &'a dyn DeputyProfileRepository,
        journaling: Journaling<'a>,
    ) -> Self {
        Self {
            source,
            repository,
            deputies,
            journaling,
        }
    }

    pub async fn execute(
        &self,
        command: RefreshInterestDeclarationsCommand,
    ) -> Result<InterestDeclarationsSummary, RefreshInterestDeclarationsError> {
        let result = self.align_snapshot(command).await;
        self.journaling
            .record(IngestionSource::InterestDeclarations, &result, |summary| {
                summary.read as u64
            })
            .await;
        result
    }

    async fn align_snapshot(
        &self,
        command: RefreshInterestDeclarationsCommand,
    ) -> Result<InterestDeclarationsSummary, RefreshInterestDeclarationsError> {
        let listed = self.source.list_declarations().await?;
        let declarants = self.declarants().await?;
        let plan = DeclarationPlan::from_listing(listed, &declarants);
        let records = self.repository.load_all().await?;
        if let Some(previous) = plan.shrunk_from(&records) {
            if !command.accept_shrink {
                return Err(RefreshInterestDeclarationsError::ListingShrunk {
                    previous,
                    listed: plan.declaring_deputies(),
                });
            }
        }

        let mut previous: HashMap<_, _> = records
            .into_iter()
            .map(|record| ((record.actor_uid.clone(), record.capacity), record))
            .collect();
        let to_read: Vec<&ListedDeclaration> = plan
            .declarants()
            .iter()
            .filter_map(|declarant| {
                let key = (declarant.actor_uid().clone(), declarant.capacity());
                declarant.due_for_reading(previous.get(&key), command.now)
            })
            .collect();
        let documents: Vec<DocumentName> = to_read
            .iter()
            .filter_map(|listed| listed.document().cloned())
            .collect();

        let mut summary = InterestDeclarationsSummary {
            unattached: plan.unattached().to_vec(),
            ..Default::default()
        };
        let mut contents = HashMap::new();
        for (document, result) in self.source.fetch_declarations(&documents).await {
            match result {
                Ok(raw) => {
                    contents.insert(document, raw);
                }
                Err(error) => {
                    tracing::warn!(document = document.as_str(), %error, "unreadable declaration");
                    summary.unreadable.push(document);
                }
            }
        }
        summary.read = contents.len();

        let snapshot: Vec<DeclarantRecord> = plan
            .declarants()
            .iter()
            .map(|declarant| {
                let key = (declarant.actor_uid().clone(), declarant.capacity());
                let fetched = declarant.published().first().and_then(|listed| {
                    let raw = contents.remove(listed.document()?)?;
                    Some(InterestDeclaration::from_raw(listed, raw, command.now))
                });
                let is_fresh = fetched.is_some();
                let record = DeclarantRecord::settle(declarant, previous.remove(&key), fetched);
                if !is_fresh && matches!(record.state, DeclarationState::Published { .. }) {
                    summary.kept += 1;
                }
                record
            })
            .collect();
        self.repository.replace_all(&snapshot).await?;

        Ok(summary)
    }

    async fn declarants(&self) -> Result<Vec<Declarant>, RepositoryError> {
        let roster = self.deputies.list_deputies(CURRENT_LEGISLATURE).await?;
        Ok(roster
            .entries()
            .iter()
            .map(|entry| Declarant {
                actor_uid: entry.actor().uid().clone(),
                first_name: entry.actor().first_name().to_string(),
                last_name: entry.actor().last_name().to_string(),
                capacity: DeclarantCapacity::Deputy,
                since: CURRENT_LEGISLATURE_FIRST_MANDATES,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use chrono::{Duration, NaiveDate, TimeZone};

    use super::*;
    use crate::application::use_cases::fakes::deputy_profile_repository::InMemoryDeputyProfileRepository;
    use crate::application::use_cases::fakes::fixtures::date;
    use crate::application::use_cases::interest_declaration_fakes::{
        raw_declaration, FakeInterestDeclarationSource, InMemoryInterestDeclarations,
    };
    use crate::domain::actor::{Actor, ActorRole, ActorUid};
    use crate::domain::declaration_listing::{
        DeclarantCapacity, ListedDeclaration, NewListedDeclaration, UnattachedReason,
    };
    use crate::domain::deputy::{DeputyMandate, DeputyProfile, MandateUid, NewDeputyMandate};
    use crate::domain::interest_declaration::{
        DeclarantRecord, DeclarationState, InterestDeclaration,
    };

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2025, 6, 1, 8, 0, 0).unwrap()
    }

    fn hours_ago(hours: i64) -> DateTime<Utc> {
        now() - Duration::hours(hours)
    }

    fn uid(number: u32) -> ActorUid {
        ActorUid::new(format!("PA{number}")).unwrap()
    }

    fn profile(number: u32) -> DeputyProfile {
        let actor = Actor::new(
            uid(number),
            Some("Mme".into()),
            "Jeanne".into(),
            format!("Martin{number}"),
            ActorRole::Deputy,
        )
        .unwrap();
        let mandate = DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new(format!("M{number}")).unwrap(),
            actor_uid: uid(number),
            legislature: 17,
            constituency: None,
            took_office: Some(date(2024, 7, 8)),
            ended: None,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        });
        DeputyProfile::from_records(actor, 17, None, vec![mandate], vec![], vec![], HashMap::new())
            .unwrap()
    }

    fn deputies(numbers: &[u32]) -> InMemoryDeputyProfileRepository {
        numbers
            .iter()
            .fold(InMemoryDeputyProfileRepository::default(), |repository, &n| {
                repository.and_profile(profile(n))
            })
    }

    /// Declaration d'interets initiale du depute `number`, publiee avec son fichier.
    fn row(number: u32, document: &str, deposited_on: NaiveDate) -> NewListedDeclaration {
        NewListedDeclaration {
            mandate_type: "depute".into(),
            document_type: "di".into(),
            first_name: "Jeanne".into(),
            last_name: format!("Martin{number}"),
            assembly_id: Some(number.to_string()),
            deposited_on: Some(deposited_on),
            published_on: Some(deposited_on),
            document: Some(document.into()),
            page_path: format!("/pages_nominatives/martin-{number}"),
        }
    }

    fn current(number: u32) -> NewListedDeclaration {
        row(number, &format!("pa{number}.xml"), date(2024, 9, 1))
    }

    fn source(rows: Vec<NewListedDeclaration>) -> FakeInterestDeclarationSource {
        FakeInterestDeclarationSource {
            rows,
            ..Default::default()
        }
    }

    fn published(
        number: u32,
        row: NewListedDeclaration,
        read_at: DateTime<Utc>,
    ) -> DeclarantRecord {
        let listed = ListedDeclaration::from_listing(row).unwrap();
        record(
            number,
            DeclarationState::Published {
                declaration: InterestDeclaration::from_raw(&listed, raw_declaration(), read_at),
                pending_since: None,
            },
        )
    }

    fn record(number: u32, state: DeclarationState) -> DeclarantRecord {
        DeclarantRecord {
            actor_uid: uid(number),
            capacity: DeclarantCapacity::Deputy,
            state,
        }
    }

    fn nothing_published(number: u32) -> DeclarantRecord {
        record(
            number,
            DeclarationState::NothingPublished {
                pending_since: None,
            },
        )
    }

    fn snapshot_of(records: Vec<DeclarantRecord>) -> InMemoryInterestDeclarations {
        let repository = InMemoryInterestDeclarations::default();
        *repository.records.lock().unwrap() = records;
        repository
    }

    fn sorted_snapshot(repository: &InMemoryInterestDeclarations) -> Vec<DeclarantRecord> {
        let mut records = repository.records.lock().unwrap().clone();
        records.sort_by(|a, b| a.actor_uid.as_str().cmp(b.actor_uid.as_str()));
        records
    }

    fn requested(source: &FakeInterestDeclarationSource) -> Vec<String> {
        let mut documents = source.requested.lock().unwrap().clone();
        documents.sort();
        documents
    }

    fn names(documents: &[DocumentName]) -> Vec<&str> {
        documents.iter().map(DocumentName::as_str).collect()
    }

    async fn run(
        source: &FakeInterestDeclarationSource,
        repository: &InMemoryInterestDeclarations,
        deputies: &InMemoryDeputyProfileRepository,
        accept_shrink: bool,
    ) -> Result<InterestDeclarationsSummary, RefreshInterestDeclarationsError> {
        RefreshInterestDeclarations::new(source, repository, deputies, Journaling::off())
            .execute(RefreshInterestDeclarationsCommand {
                now: now(),
                accept_shrink,
            })
            .await
    }

    // [RM HATVP/RM-05]
    #[tokio::test]
    async fn should_store_the_latest_declaration_of_each_deputy() {
        let latest = row(1, "latest.xml", date(2025, 2, 1));
        let source = source(vec![
            row(1, "older.xml", date(2024, 9, 1)),
            latest.clone(),
            current(2),
        ]);
        let repository = InMemoryInterestDeclarations::default();

        let summary = run(&source, &repository, &deputies(&[1, 2]), false)
            .await
            .unwrap();

        assert_eq!(requested(&source), ["latest.xml", "pa2.xml"]);
        assert_eq!(
            sorted_snapshot(&repository),
            [published(1, latest, now()), published(2, current(2), now())]
        );
        assert_eq!((summary.read, summary.kept), (2, 0));
    }

    // [RM HATVP/RM-01]
    #[tokio::test]
    async fn should_never_ask_for_a_wealth_document() {
        let mut wealth = row(1, "wealth.xml", date(2025, 2, 1));
        wealth.document_type = "dsp".into();
        let source = source(vec![wealth, current(1)]);
        let repository = InMemoryInterestDeclarations::default();

        run(&source, &repository, &deputies(&[1]), false)
            .await
            .unwrap();

        assert_eq!(requested(&source), ["pa1.xml"]);
    }

    // [RM HATVP/RM-06]
    #[tokio::test]
    async fn should_read_again_only_what_is_new_or_was_read_over_twenty_hours_ago() {
        let source = source(vec![
            current(1),
            current(2),
            row(3, "new.xml", date(2025, 2, 1)),
            current(4),
        ]);
        let repository = snapshot_of(vec![
            published(1, current(1), hours_ago(21)),
            published(2, current(2), hours_ago(19)),
            published(3, current(3), hours_ago(1)),
        ]);

        let summary = run(&source, &repository, &deputies(&[1, 2, 3, 4]), false)
            .await
            .unwrap();

        assert_eq!(requested(&source), ["new.xml", "pa1.xml", "pa4.xml"]);
        assert_eq!(
            sorted_snapshot(&repository)[1],
            published(2, current(2), hours_ago(19))
        );
        assert_eq!((summary.read, summary.kept), (3, 1));
    }

    // [RM HATVP/RM-06]
    #[tokio::test]
    async fn should_remove_a_declaration_the_listing_no_longer_publishes() {
        let source = source(vec![current(1)]);
        let repository = snapshot_of(vec![
            published(1, current(1), hours_ago(1)),
            published(2, current(2), hours_ago(1)),
        ]);

        run(&source, &repository, &deputies(&[1, 2]), false)
            .await
            .unwrap();

        assert_eq!(
            sorted_snapshot(&repository),
            [published(1, current(1), hours_ago(1)), nothing_published(2)]
        );
    }

    // [RM HATVP/RM-05]
    #[tokio::test]
    async fn should_keep_the_previous_content_when_a_document_is_unreadable_but_the_previous_one_is_still_published(
    ) {
        let mut source = source(vec![current(1), row(1, "new.xml", date(2025, 2, 1))]);
        source.unreadable = vec!["new.xml".into()];
        let repository = snapshot_of(vec![published(1, current(1), hours_ago(48))]);

        let summary = run(&source, &repository, &deputies(&[1]), false)
            .await
            .unwrap();

        assert_eq!(requested(&source), ["new.xml"]);
        assert_eq!(
            sorted_snapshot(&repository),
            [published(1, current(1), hours_ago(48))]
        );
        assert_eq!(names(&summary.unreadable), ["new.xml"]);
        assert_eq!((summary.read, summary.kept), (0, 1));
    }

    // [RM HATVP/RM-05]
    #[tokio::test]
    async fn should_not_carry_a_person_whose_only_document_is_unreadable() {
        let mut source = source(vec![current(1)]);
        source.unreadable = vec!["pa1.xml".into()];
        let repository = InMemoryInterestDeclarations::default();

        let summary = run(&source, &repository, &deputies(&[1]), false)
            .await
            .unwrap();

        assert_eq!(
            sorted_snapshot(&repository),
            [record(1, DeclarationState::NotCarried)]
        );
        assert_eq!(names(&summary.unreadable), ["pa1.xml"]);
    }

    // [RM HATVP/RM-06]
    #[tokio::test]
    async fn should_drop_the_previous_content_when_it_is_no_longer_published_and_the_new_one_is_unreadable(
    ) {
        let mut source = source(vec![row(1, "new.xml", date(2025, 2, 1))]);
        source.unreadable = vec!["new.xml".into()];
        let repository = snapshot_of(vec![published(1, current(1), hours_ago(1))]);

        let summary = run(&source, &repository, &deputies(&[1]), false)
            .await
            .unwrap();

        assert_eq!(
            sorted_snapshot(&repository),
            [record(1, DeclarationState::NotCarried)]
        );
        assert_eq!(names(&summary.unreadable), ["new.xml"]);
    }

    // [RM HATVP/RM-06]
    #[tokio::test]
    async fn should_change_nothing_when_the_listing_is_unavailable() {
        let mut source = source(vec![]);
        source.unavailable = true;
        let repository = snapshot_of(vec![published(1, current(1), hours_ago(48))]);

        let result = run(&source, &repository, &deputies(&[1]), false).await;

        assert!(matches!(
            result,
            Err(RefreshInterestDeclarationsError::Source(_))
        ));
        assert_eq!(
            sorted_snapshot(&repository),
            [published(1, current(1), hours_ago(48))]
        );
    }

    fn three_published() -> Vec<DeclarantRecord> {
        [1, 2, 3]
            .map(|n| published(n, current(n), hours_ago(1)))
            .to_vec()
    }

    // [RM HATVP/RM-06]
    #[tokio::test]
    async fn should_change_nothing_when_the_listing_loses_more_than_half_of_the_deputies() {
        let source = source(vec![current(1)]);
        let repository = snapshot_of(three_published());

        let result = run(&source, &repository, &deputies(&[1, 2, 3]), false).await;

        assert!(matches!(
            result,
            Err(RefreshInterestDeclarationsError::ListingShrunk {
                previous: 3,
                listed: 1
            })
        ));
        assert_eq!(sorted_snapshot(&repository), three_published());
    }

    // [RM HATVP/RM-06]
    #[tokio::test]
    async fn should_accept_a_shrunken_listing_when_the_maintainer_confirms_it() {
        let source = source(vec![current(1)]);
        let repository = snapshot_of(three_published());

        run(&source, &repository, &deputies(&[1, 2, 3]), true)
            .await
            .unwrap();

        assert_eq!(
            sorted_snapshot(&repository),
            [
                published(1, current(1), hours_ago(1)),
                nothing_published(2),
                nothing_published(3)
            ]
        );
    }

    // [RM HATVP/RM-04]
    #[tokio::test]
    async fn should_report_unattached_declarations_with_their_reason() {
        let mut anonymous = row(7, "anonymous.xml", date(2024, 9, 1));
        anonymous.assembly_id = None;
        let source = source(vec![anonymous, current(999)]);
        let repository = InMemoryInterestDeclarations::default();

        let summary = run(&source, &repository, &deputies(&[1]), false)
            .await
            .unwrap();

        let reported: Vec<_> = summary
            .unattached
            .iter()
            .map(|u| (u.declaration.last_name(), u.reason))
            .collect();
        assert_eq!(
            reported,
            [
                ("Martin7", UnattachedReason::NoIdentifier),
                ("Martin999", UnattachedReason::UnknownPerson)
            ]
        );
    }
}
