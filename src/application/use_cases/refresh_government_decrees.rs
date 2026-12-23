//! Veille quotidienne du Journal officiel (#1520) : lit les editions parues
//! depuis la derniere, conserve les decrets relatifs au Gouvernement, puis
//! releve les mandats que ces decrets n'expliquent pas.

use crate::application::ports::actor_repository::ActorRepository;
use crate::application::ports::government_decree_repository::{
    GovernmentDecreeRepository, RepositoryError,
};
use crate::application::ports::government_decree_source::{GovernmentDecreeSource, SourceError};

#[derive(Debug, thiserror::Error)]
pub enum RefreshGovernmentDecreesError {
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernmentDecreesSummary {
    pub archives_read: usize,
    pub decrees_saved: usize,
    /// La derniere archive lue n'est plus proposee : des editions ont pu
    /// paraitre puis disparaitre entre-temps.
    pub gap_suspected: bool,
    /// Identifiants des mandats sans decret de nomination a leur date.
    pub unlinked_memberships: Vec<String>,
}

pub struct RefreshGovernmentDecrees<'a> {
    source: &'a dyn GovernmentDecreeSource,
    repository: &'a dyn GovernmentDecreeRepository,
    actors: &'a dyn ActorRepository,
}

impl<'a> RefreshGovernmentDecrees<'a> {
    pub fn new(
        source: &'a dyn GovernmentDecreeSource,
        repository: &'a dyn GovernmentDecreeRepository,
        actors: &'a dyn ActorRepository,
    ) -> Self {
        Self {
            source,
            repository,
            actors,
        }
    }

    pub async fn execute(&self) -> Result<GovernmentDecreesSummary, RefreshGovernmentDecreesError> {
        let last = self.repository.last_archive().await?;
        let archives = self.source.list_archives().await?;
        let gap_suspected = last.as_ref().is_some_and(|last| !archives.contains(last));
        if gap_suspected {
            tracing::warn!(?last, "last JORF archive read is no longer listed, editions may be missing");
        }

        let mut archives_read = 0;
        let mut decrees_saved = 0;
        for archive in archives.iter().filter(|name| last.as_ref().is_none_or(|last| *name > last)) {
            // Archive par archive : un echec garde ce qui precede, et la passe
            // suivante reprend a l'edition fautive sans en sauter aucune.
            let decrees = self.source.fetch_decrees(archive).await?;
            self.repository.save_archive(archive, &decrees).await?;
            archives_read += 1;
            decrees_saved += decrees.len();
        }

        let history = self.actors.load_government_history().await?;
        let unlinked_memberships: Vec<String> = history
            .members_without_appointment_decree()
            .into_iter()
            .map(|member| member.source_uid().to_string())
            .collect();
        for membership in &unlinked_memberships {
            tracing::warn!(membership, "no appointment decree published on this membership start date");
        }

        Ok(GovernmentDecreesSummary {
            archives_read,
            decrees_saved,
            gap_suspected,
            unlinked_memberships,
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::application::use_cases::fakes::actor_repository::InMemoryActorRepository;
    use crate::application::use_cases::government_decree_fakes::{
        FakeGovernmentDecreeSource, InMemoryGovernmentDecrees,
    };
    use crate::domain::government_decree::GovernmentDecree;

    const FIRST: &str = "JORF_20261108-210452.tar.gz";
    const SECOND: &str = "JORF_20261109-212854.tar.gz";
    const THIRD: &str = "JORF_20261110-002231.tar.gz";

    fn decree() -> GovernmentDecree {
        GovernmentDecree::new(
            "JORFTEXT000055070176".to_string(),
            "HRUX2629898D".to_string(),
            NaiveDate::from_ymd_opt(2026, 11, 7).unwrap(),
            NaiveDate::from_ymd_opt(2026, 11, 8).unwrap(),
            "Décret du 7 novembre 2026 relatif à la composition du Gouvernement".to_string(),
            vec!["M. Arnaud VIALA est nommé ministre délégué.".to_string()],
        )
        .unwrap()
    }

    fn source(archives: &[(&str, Vec<GovernmentDecree>)]) -> FakeGovernmentDecreeSource {
        FakeGovernmentDecreeSource {
            archives: archives.iter().map(|(n, d)| (n.to_string(), d.clone())).collect(),
            unreadable: None,
        }
    }

    fn already_read(archive: &str) -> InMemoryGovernmentDecrees {
        let repository = InMemoryGovernmentDecrees::default();
        repository.archives.lock().unwrap().push(archive.to_string());
        repository
    }

    #[tokio::test]
    async fn only_archives_published_since_the_last_one_are_read() {
        let source = source(&[(FIRST, vec![decree()]), (SECOND, vec![]), (THIRD, vec![decree()])]);
        let repository = already_read(FIRST);
        let actors = InMemoryActorRepository::with_deputy_changing_group();

        let summary = RefreshGovernmentDecrees::new(&source, &repository, &actors)
            .execute()
            .await
            .unwrap();

        assert_eq!((summary.archives_read, summary.decrees_saved), (2, 1));
        assert!(!summary.gap_suspected);
        assert_eq!(*repository.archives.lock().unwrap(), [FIRST, SECOND, THIRD]);
    }

    #[tokio::test]
    async fn an_unreadable_archive_stops_the_watch_without_being_skipped() {
        let mut source = source(&[(FIRST, vec![]), (SECOND, vec![decree()]), (THIRD, vec![])]);
        source.unreadable = Some(THIRD.to_string());
        let repository = already_read(FIRST);
        let actors = InMemoryActorRepository::with_deputy_changing_group();

        let result = RefreshGovernmentDecrees::new(&source, &repository, &actors).execute().await;

        assert!(matches!(result, Err(RefreshGovernmentDecreesError::Source(_))));
        assert_eq!(*repository.archives.lock().unwrap(), [FIRST, SECOND]);
        assert_eq!(repository.decrees.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn a_last_archive_no_longer_listed_is_reported_as_a_possible_gap() {
        let source = source(&[(THIRD, vec![])]);
        let repository = already_read(FIRST);
        let actors = InMemoryActorRepository::with_deputy_changing_group();

        let summary = RefreshGovernmentDecrees::new(&source, &repository, &actors)
            .execute()
            .await
            .unwrap();

        assert!(summary.gap_suspected);
        assert_eq!(summary.archives_read, 1);
    }
}
