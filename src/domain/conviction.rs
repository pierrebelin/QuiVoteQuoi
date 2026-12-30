//! Entrée du registre : une version en brouillon, une version publiée, ou les deux.

use chrono::NaiveDate;

use crate::domain::convicted_person::{ConvictedPerson, Fiche};
use crate::domain::conviction_record::{ConvictionError, ConvictionRecord, entered};
use crate::domain::conviction_trace::{ConvictionTrace, WithdrawalReason};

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
    fn checked(entry: DraftEntry, revision: u32) -> Result<Self, ConvictionError> {
        let entered_by = entered(&entry.author).ok_or(ConvictionError::MissingAuthor)?;
        Ok(Self {
            person: entry.person,
            record: entry.record,
            entered_by,
            revision,
        })
    }
}

fn check_reminder(
    reminder_on: Option<NaiveDate>,
    today: NaiveDate,
) -> Result<(), ConvictionError> {
    if reminder_on.is_some_and(|date| date < today) {
        return Err(ConvictionError::PastReminder);
    }
    Ok(())
}

/// Relecture d'un brouillon : ses trois points confirmés un à un et la révision relue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub definitive: bool,
    pub sources_name_person: bool,
    pub right_person: bool,
    pub revision: u32,
    pub reviewer: String,
}

impl Review {
    fn checked_reviewer(&self, revision: u32) -> Result<String, ConvictionError> {
        let points = [
            (self.definitive, "definitive"),
            (self.sources_name_person, "sources_name_person"),
            (self.right_person, "right_person"),
        ];
        if let Some((_, point)) = points.into_iter().find(|(confirmed, _)| !confirmed) {
            return Err(ConvictionError::Unconfirmed(point));
        }
        if self.revision != revision {
            return Err(ConvictionError::StaleReview);
        }
        entered(&self.reviewer).ok_or(ConvictionError::MissingReviewer)
    }
}

/// Délai au-delà duquel le contrôle d'une entrée publiée est à refaire.
const VERIFICATION_PERIOD_DAYS: i64 = 7;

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
        let draft = DraftVersion::checked(entry, revision)?;
        check_reminder(reminder_on, today)?;
        Ok(Self {
            id,
            published: None,
            draft: Some(draft),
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
        let draft = DraftVersion::checked(entry, revision)?;
        check_reminder(reminder_on, today)?;
        self.draft = Some(draft);
        self.reminder_on = reminder_on;
        self.last_revision = revision;
        Ok(())
    }

    /// Prépare ou remplace la correction d'une entrée publiée, qui reste affichée telle quelle.
    pub fn propose_correction(&mut self, entry: DraftEntry) -> Result<(), ConvictionError> {
        let published = self
            .published
            .as_ref()
            .ok_or(ConvictionError::NotPublished)?;
        if !entry.person.extends(&published.person) {
            return Err(ConvictionError::DifferentPerson);
        }
        let revision = self.last_revision + 1;
        self.draft = Some(DraftVersion::checked(entry, revision)?);
        self.last_revision = revision;
        Ok(())
    }

    /// Abandonne la correction en attente ; la révision consommée n'est pas rendue.
    pub fn drop_correction(&mut self) -> Result<(), ConvictionError> {
        if self.published.is_none() || self.draft.is_none() {
            return Err(ConvictionError::AlreadyPublished);
        }
        self.draft = None;
        Ok(())
    }

    /// Publie le brouillon relu ; `fiches` : celles qui existent encore pour sa personne.
    /// Une version remplacée ne laisse que la trace datée de sa correction.
    pub fn publish(
        &mut self,
        review: Review,
        fiches: &[Fiche],
        today: NaiveDate,
    ) -> Result<Option<ConvictionTrace>, ConvictionError> {
        let draft = self.draft.as_ref().ok_or(ConvictionError::NoDraft)?;
        let reviewed_by = review.checked_reviewer(draft.revision)?;
        if fiches.is_empty() {
            return Err(ConvictionError::MissingFiche);
        }
        let replaced = self
            .published
            .as_ref()
            .map(|version| version.first_published_on);
        let first_published_on = replaced.unwrap_or(today);
        self.published = Some(PublishedVersion {
            person: draft.person.clone(),
            record: draft.record.clone(),
            entered_by: draft.entered_by.clone(),
            reviewed_by,
            first_published_on,
            verified_on: today,
        });
        self.draft = None;
        Ok(replaced.map(|_| ConvictionTrace::Corrected { on: today }))
    }

    /// Date du jour le contrôle d'une entrée publiée, correction en attente intacte.
    pub fn verify(&mut self, today: NaiveDate) -> Result<(), ConvictionError> {
        let published = self
            .published
            .as_mut()
            .ok_or(ConvictionError::NotPublished)?;
        published.verified_on = today;
        Ok(())
    }

    /// Pose, change ou retire (`None`) la date de rappel d'une entrée publiée.
    pub fn schedule_reminder(
        &mut self,
        reminder_on: Option<NaiveDate>,
        today: NaiveDate,
    ) -> Result<(), ConvictionError> {
        if self.published.is_none() {
            return Err(ConvictionError::NotPublished);
        }
        check_reminder(reminder_on, today)?;
        self.reminder_on = reminder_on;
        Ok(())
    }

    /// Trace du retrait d'une entrée publiée ; `fiches` : celles qui existent encore pour
    /// sa personne. L'effacement revient au dépôt.
    pub fn withdraw(
        &self,
        reason: WithdrawalReason,
        fiches: &[Fiche],
        today: NaiveDate,
    ) -> Result<ConvictionTrace, ConvictionError> {
        if self.published.is_none() {
            return Err(ConvictionError::NotPublished);
        }
        if reason == WithdrawalReason::OutOfScope && !fiches.is_empty() {
            return Err(ConvictionError::StillHasAFiche);
        }
        Ok(ConvictionTrace::Withdrawn { reason, on: today })
    }

    /// Entrée publiée dont le dernier contrôle dépasse le délai.
    pub fn verification_due(&self, today: NaiveDate) -> bool {
        self.published.as_ref().is_some_and(|version| {
            (today - version.verified_on).num_days() > VERIFICATION_PERIOD_DAYS
        })
    }

    /// Entrée publiée dont la date de rappel est atteinte.
    pub fn reminder_due(&self, today: NaiveDate) -> bool {
        self.published.is_some() && self.reminder_on.is_some_and(|date| date <= today)
    }

    /// Entrée publiée sans fiche ; `fiches` : celles qui existent encore pour sa personne.
    pub fn lacks_a_fiche(&self, fiches: &[Fiche]) -> bool {
        self.published.is_some() && fiches.is_empty()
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
