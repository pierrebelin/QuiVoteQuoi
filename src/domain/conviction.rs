//! Entrée du registre : une version en brouillon, une version publiée, ou les deux.

use chrono::NaiveDate;

use crate::domain::convicted_person::ConvictedPerson;
use crate::domain::conviction_record::{ConvictionError, ConvictionRecord, entered};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConvictionId(pub i64);

/// Saisie du mainteneur, avant contrôle de son auteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftEntry {
    pub person: ConvictedPerson,
    pub record: ConvictionRecord,
    pub author: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftVersion {
    pub person: ConvictedPerson,
    pub record: ConvictionRecord,
    pub entered_by: String,
    pub revision: u32,
}

impl DraftVersion {
    fn checked(
        entry: DraftEntry,
        reminder_on: Option<NaiveDate>,
        today: NaiveDate,
        revision: u32,
    ) -> Result<Self, ConvictionError> {
        let entered_by = entered(&entry.author).ok_or(ConvictionError::MissingAuthor)?;
        if reminder_on.is_some_and(|date| date < today) {
            return Err(ConvictionError::PastReminder);
        }
        Ok(Self {
            person: entry.person,
            record: entry.record,
            entered_by,
            revision,
        })
    }
}

/// Juridiction sans casse ni espaces superflus.
fn comparable_court(court: &str) -> String {
    court
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedVersion {
    pub person: ConvictedPerson,
    pub record: ConvictionRecord,
    pub entered_by: String,
    pub reviewed_by: String,
    pub first_published_on: NaiveDate,
    pub verified_on: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conviction {
    id: ConvictionId,
    published: Option<PublishedVersion>,
    draft: Option<DraftVersion>,
    reminder_on: Option<NaiveDate>,
    last_revision: u32,
}

impl Conviction {
    pub fn draft(
        id: ConvictionId,
        entry: DraftEntry,
        reminder_on: Option<NaiveDate>,
        today: NaiveDate,
    ) -> Result<Self, ConvictionError> {
        let revision = 1;
        Ok(Self {
            id,
            published: None,
            draft: Some(DraftVersion::checked(entry, reminder_on, today, revision)?),
            reminder_on,
            last_revision: revision,
        })
    }

    /// Remplace le brouillon d'une entrée jamais publiée.
    pub fn revise_draft(
        &mut self,
        entry: DraftEntry,
        reminder_on: Option<NaiveDate>,
        today: NaiveDate,
    ) -> Result<(), ConvictionError> {
        if self.published.is_some() {
            return Err(ConvictionError::AlreadyPublished);
        }
        let revision = self.last_revision + 1;
        self.draft = Some(DraftVersion::checked(entry, reminder_on, today, revision)?);
        self.reminder_on = reminder_on;
        self.last_revision = revision;
        Ok(())
    }

    /// Même personne, même juridiction, même date de décision, en brouillon ou publiée.
    pub fn is_same_ruling_as(&self, person: &ConvictedPerson, record: &ConvictionRecord) -> bool {
        let draft = self.draft.as_ref().map(|v| (&v.person, &v.record));
        let published = self.published.as_ref().map(|v| (&v.person, &v.record));
        draft
            .into_iter()
            .chain(published)
            .any(|(known_person, known_record)| {
                known_person.shares_identity_with(person)
                    && comparable_court(known_record.court()) == comparable_court(record.court())
                    && known_record.decided_on() == record.decided_on()
            })
    }

    /// Relecture d'une entrée enregistrée.
    pub fn restore(
        id: ConvictionId,
        published: Option<PublishedVersion>,
        draft: Option<DraftVersion>,
        reminder_on: Option<NaiveDate>,
        last_revision: u32,
    ) -> Self {
        Self {
            id,
            published,
            draft,
            reminder_on,
            last_revision,
        }
    }

    pub fn id(&self) -> ConvictionId {
        self.id
    }

    pub fn published(&self) -> Option<&PublishedVersion> {
        self.published.as_ref()
    }

    pub fn draft_version(&self) -> Option<&DraftVersion> {
        self.draft.as_ref()
    }

    pub fn reminder_on(&self) -> Option<NaiveDate> {
        self.reminder_on
    }

    pub fn last_revision(&self) -> u32 {
        self.last_revision
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::actor::ActorUid;
    use crate::domain::convicted_person::WikidataId;

    fn record(court: &str) -> ConvictionRecord {
        ConvictionRecord::restore(
            court.into(),
            NaiveDate::from_ymd_opt(2025, 3, 4).unwrap(),
            vec!["Infraction fictive".into()],
            "Peine fictive".into(),
            vec![],
        )
    }

    // [RM CONDAMNATIONS/RM-06]
    #[test]
    fn recognises_the_same_court_written_with_other_case_and_spaces() {
        let person = ConvictedPerson::new(
            Some(ActorUid::new("PA000001".into()).unwrap()),
            None,
            WikidataId::parse("Q42").unwrap(),
        )
        .unwrap();
        let draft = DraftVersion {
            person: person.clone(),
            record: record("Tribunal fictif d'Évry"),
            entered_by: "mainteneur".into(),
            revision: 1,
        };
        let known = Conviction::restore(ConvictionId(1), None, Some(draft), None, 1);

        assert!(known.is_same_ruling_as(&person, &record("tribunal  FICTIF\u{a0}d'évry")));
        assert!(!known.is_same_ruling_as(&person, &record("Tribunal fictif d'Évreux")));
    }
}
