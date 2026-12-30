use std::sync::Mutex;

use async_trait::async_trait;
use chrono::NaiveDate;

use crate::application::ports::conviction_repository::{
    ConvictionListing, ConvictionRepository, RepositoryError,
};
use crate::domain::candidate::CandidateId;
use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheKind, FicheRef};
use crate::domain::conviction::{Conviction, ConvictionId, PublishedVersion};
use crate::domain::conviction_trace::ConvictionTrace;

/// `people` réunit, par personne connue, toutes ses fiches.
#[derive(Default)]
pub struct InMemoryConvictions {
    pub entries: Mutex<Vec<Conviction>>,
    pub people: Vec<Vec<Fiche>>,
    pub issued: Mutex<i64>,
    pub traces: Mutex<Vec<ConvictionTrace>>,
    /// Registre injoignable à la lecture d'une fiche.
    pub unavailable: bool,
    /// Registre tel qu'une requête concurrente le laisse juste après la prochaine lecture
    /// d'une entrée.
    pub after_load: Mutex<Option<Vec<Conviction>>>,
}

impl InMemoryConvictions {
    pub fn stored(&self) -> Vec<Conviction> {
        self.entries.lock().unwrap().clone()
    }

    pub fn withdrawals(&self) -> Vec<ConvictionTrace> {
        self.traces.lock().unwrap().clone()
    }

    fn known_fiches(&self, person: &ConvictedPerson) -> Vec<Fiche> {
        let designates = |fiche: &Fiche| match fiche.kind {
            FicheKind::Candidate => person.candidate().is_some_and(|id| id.as_str() == fiche.id),
            _ => person.actor().is_some_and(|uid| uid.as_str() == fiche.id),
        };
        self.people
            .iter()
            .filter(|fiches| fiches.iter().any(designates))
            .flatten()
            .cloned()
            .collect()
    }
}

#[async_trait]
impl ConvictionRepository for InMemoryConvictions {
    async fn next_id(&self) -> Result<ConvictionId, RepositoryError> {
        let mut issued = self.issued.lock().unwrap();
        let highest = self.stored().iter().map(|entry| entry.id().0).max();
        *issued = (*issued).max(highest.unwrap_or(0)) + 1;
        Ok(ConvictionId(*issued))
    }

    async fn add(&self, conviction: &Conviction) -> Result<(), RepositoryError> {
        self.entries.lock().unwrap().push(conviction.clone());
        Ok(())
    }

    async fn load(&self, id: ConvictionId) -> Result<Option<Conviction>, RepositoryError> {
        let found = self.stored().into_iter().find(|entry| entry.id() == id);
        if let Some(entries) = self.after_load.lock().unwrap().take() {
            *self.entries.lock().unwrap() = entries;
        }
        Ok(found)
    }

    async fn save(&self, conviction: &Conviction) -> Result<(), RepositoryError> {
        let mut entries = self.entries.lock().unwrap();
        let stored = entries
            .iter_mut()
            .find(|entry| entry.id() == conviction.id())
            .ok_or_else(|| RepositoryError::Database("conviction not found".to_string()))?;
        *stored = conviction.clone();
        Ok(())
    }

    async fn erase_draft(&self, id: ConvictionId) -> Result<bool, RepositoryError> {
        let mut entries = self.entries.lock().unwrap();
        let before = entries.len();
        entries.retain(|entry| entry.id() != id || entry.published().is_some());
        Ok(entries.len() < before)
    }

    async fn erase_correction(&self, conviction: &Conviction) -> Result<(), RepositoryError> {
        let mut entries = self.entries.lock().unwrap();
        let stored = entries
            .iter_mut()
            .find(|entry| {
                entry.id() == conviction.id()
                    && entry.last_revision() == conviction.last_revision()
                    && entry.published().is_some()
                    && entry.draft_version().is_some()
            })
            .ok_or_else(|| {
                RepositoryError::Database("conviction not found or already revised".to_string())
            })?;
        *stored = Conviction::restore(
            stored.id(),
            stored.published().cloned(),
            None,
            stored.reminder_on(),
            stored.last_revision(),
        );
        Ok(())
    }

    async fn publish_correction(
        &self,
        conviction: &Conviction,
        trace: &ConvictionTrace,
    ) -> Result<(), RepositoryError> {
        self.save(conviction).await?;
        self.traces.lock().unwrap().push(*trace);
        Ok(())
    }

    async fn record_verification(
        &self,
        id: ConvictionId,
        verified_on: NaiveDate,
    ) -> Result<(), RepositoryError> {
        let mut entries = self.entries.lock().unwrap();
        let stored = entries
            .iter_mut()
            .find(|entry| entry.id() == id)
            .ok_or_else(|| RepositoryError::Database("conviction not found".to_string()))?;
        let published = stored.published().cloned().map(|version| PublishedVersion {
            verified_on,
            ..version
        });
        *stored = Conviction::restore(
            id,
            published,
            stored.draft_version().cloned(),
            stored.reminder_on(),
            stored.last_revision(),
        );
        Ok(())
    }

    async fn record_reminder(
        &self,
        id: ConvictionId,
        reminder_on: Option<NaiveDate>,
    ) -> Result<(), RepositoryError> {
        let mut entries = self.entries.lock().unwrap();
        let stored = entries
            .iter_mut()
            .find(|entry| entry.id() == id)
            .ok_or_else(|| RepositoryError::Database("conviction not found".to_string()))?;
        *stored = Conviction::restore(
            id,
            stored.published().cloned(),
            stored.draft_version().cloned(),
            reminder_on,
            stored.last_revision(),
        );
        Ok(())
    }

    async fn withdraw(
        &self,
        id: ConvictionId,
        trace: &ConvictionTrace,
    ) -> Result<bool, RepositoryError> {
        let mut entries = self.entries.lock().unwrap();
        let Some(position) = entries.iter().position(|entry| entry.id() == id) else {
            return Ok(false);
        };
        entries.remove(position);
        self.traces.lock().unwrap().push(*trace);
        Ok(true)
    }

    async fn decided_on(&self, date: NaiveDate) -> Result<Vec<Conviction>, RepositoryError> {
        Ok(self
            .stored()
            .into_iter()
            .filter(|entry| {
                let draft = entry.draft_version().map(|version| &version.record);
                let published = entry.published().map(|version| &version.record);
                draft
                    .into_iter()
                    .chain(published)
                    .any(|record| record.decided_on() == date)
            })
            .collect())
    }

    async fn fiches_of(&self, person: &ConvictedPerson) -> Result<Vec<Fiche>, RepositoryError> {
        let mut fiches = self.known_fiches(person);
        for published in self.stored().iter().filter_map(Conviction::published) {
            if published.person.shares_identity_with(person) {
                fiches.extend(self.known_fiches(&published.person));
            }
        }
        Ok(fiches)
    }

    async fn linked_deputy(
        &self,
        candidate: &CandidateId,
    ) -> Result<Option<Fiche>, RepositoryError> {
        Ok(self
            .people
            .iter()
            .filter(|fiches| {
                fiches.iter().any(|fiche| {
                    fiche.kind == FicheKind::Candidate && fiche.id == candidate.as_str()
                })
            })
            .flatten()
            .find(|fiche| fiche.kind == FicheKind::Deputy)
            .cloned())
    }

    async fn list(&self) -> Result<Vec<ConvictionListing>, RepositoryError> {
        Ok(self
            .stored()
            .into_iter()
            .map(|conviction| {
                let person = conviction
                    .published()
                    .map(|version| &version.person)
                    .or_else(|| conviction.draft_version().map(|version| &version.person));
                let fiches = person.map_or_else(Vec::new, |person| self.known_fiches(person));
                ConvictionListing { conviction, fiches }
            })
            .collect())
    }

    async fn published_for(&self, fiche: &FicheRef) -> Result<Vec<Conviction>, RepositoryError> {
        if self.unavailable {
            return Err(RepositoryError::Database("registry unavailable".to_string()));
        }
        let requested = |known: &Fiche| match fiche {
            FicheRef::Actor(uid) => known.kind != FicheKind::Candidate && known.id == uid.as_str(),
            FicheRef::Candidate(id) => {
                known.kind == FicheKind::Candidate && known.id == id.as_str()
            }
        };
        let linked: Vec<&Fiche> = self
            .people
            .iter()
            .filter(|fiches| fiches.iter().any(requested))
            .flatten()
            .collect();
        let published: Vec<Conviction> = self
            .stored()
            .into_iter()
            .filter(|entry| entry.published().is_some())
            .collect();
        let identities: Vec<_> = published
            .iter()
            .filter_map(Conviction::published)
            .filter(|version| {
                self.known_fiches(&version.person)
                    .iter()
                    .any(|known| linked.contains(&known))
            })
            .map(|version| version.person.wikidata().clone())
            .collect();
        Ok(published
            .into_iter()
            .filter(|entry| {
                entry
                    .published()
                    .is_some_and(|version| identities.contains(version.person.wikidata()))
            })
            .collect())
    }
}
