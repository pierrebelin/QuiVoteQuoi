//! Contenu d'une condamnation définitive : complet et sourcé, ou refusé.

use chrono::NaiveDate;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConvictionError {
    #[error("person: at least one fiche is required")]
    MissingFiche,
    #[error("person: malformed fiche identifier")]
    InvalidFiche,
    #[error("person: the candidacy is linked to another actor")]
    ConflictingActor,
    #[error("person: a correction cannot change the person")]
    DifferentPerson,
    #[error("wikidata_id: expected Q followed by a positive integer")]
    InvalidWikidataId,
    #[error("court: required")]
    MissingCourt,
    #[error("decided_on: required")]
    MissingDecisionDate,
    #[error("decided_on: must not be in the future")]
    FutureDecisionDate,
    #[error("offences: at least one is required, none blank")]
    MissingOffences,
    #[error("sentence: required")]
    MissingSentence,
    #[error("sources: at least one is required")]
    MissingSources,
    #[error("sources: expected a known official kind and an https link with a host")]
    InvalidSource,
    #[error("author: required")]
    MissingAuthor,
    #[error("reminder_on: must not be in the past")]
    PastReminder,
    #[error("reminder_on: not accepted in a correction")]
    ReminderInCorrection,
    #[error("{0}: not a valid date")]
    InvalidDate(&'static str),
    #[error("entry: already published")]
    AlreadyPublished,
    #[error("{0}: confirmation required")]
    Unconfirmed(&'static str),
    #[error("reviewer: required")]
    MissingReviewer,
    #[error("revision: the draft changed since this review")]
    StaleReview,
    #[error("entry: no draft to publish")]
    NoDraft,
    #[error("entry: never published")]
    NotPublished,
    #[error("reason: the person still has a fiche")]
    StillHasAFiche,
    #[error("reason: not admitted")]
    InadmissibleReason,
}

impl ConvictionError {
    pub fn field(&self) -> Option<&'static str> {
        match self {
            Self::MissingFiche
            | Self::InvalidFiche
            | Self::ConflictingActor
            | Self::DifferentPerson => Some("person"),
            Self::InvalidWikidataId => Some("wikidata_id"),
            Self::MissingCourt => Some("court"),
            Self::MissingDecisionDate | Self::FutureDecisionDate => Some("decided_on"),
            Self::MissingOffences => Some("offences"),
            Self::MissingSentence => Some("sentence"),
            Self::MissingSources | Self::InvalidSource => Some("sources"),
            Self::MissingAuthor => Some("author"),
            Self::PastReminder | Self::ReminderInCorrection => Some("reminder_on"),
            Self::InvalidDate(field) => Some(field),
            Self::Unconfirmed(field) => Some(field),
            Self::MissingReviewer => Some("reviewer"),
            Self::StaleReview => Some("revision"),
            Self::StillHasAFiche | Self::InadmissibleReason => Some("reason"),
            Self::AlreadyPublished | Self::NoDraft | Self::NotPublished => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    ConstitutionalCouncil,
    OfficialGazette,
    CourtStatement,
    ProsecutorStatement,
}

impl SourceKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ConstitutionalCouncil => "constitutional_council",
            Self::OfficialGazette => "official_gazette",
            Self::CourtStatement => "court_statement",
            Self::ProsecutorStatement => "prosecutor_statement",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, ConvictionError> {
        [
            Self::ConstitutionalCouncil,
            Self::OfficialGazette,
            Self::CourtStatement,
            Self::ProsecutorStatement,
        ]
        .into_iter()
        .find(|kind| kind.as_str() == raw)
        .ok_or(ConvictionError::InvalidSource)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficialSource {
    kind: SourceKind,
    url: String,
}

impl OfficialSource {
    pub fn new(kind: SourceKind, url: String) -> Result<Self, ConvictionError> {
        let host = url
            .strip_prefix("https://")
            .and_then(|rest| rest.split(['/', '?', '#']).next());
        if host.is_none_or(|host| host.trim().is_empty()) {
            return Err(ConvictionError::InvalidSource);
        }
        Ok(Self { kind, url })
    }

    pub fn kind(&self) -> SourceKind {
        self.kind
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvictionRecord {
    court: String,
    decided_on: NaiveDate,
    offences: Vec<String>,
    sentence: String,
    sources: Vec<OfficialSource>,
}

impl ConvictionRecord {
    pub fn new(
        court: String,
        decided_on: Option<NaiveDate>,
        offences: Vec<String>,
        sentence: String,
        sources: Vec<OfficialSource>,
        today: NaiveDate,
    ) -> Result<Self, ConvictionError> {
        let court = entered(&court).ok_or(ConvictionError::MissingCourt)?;
        let decided_on = decided_on.ok_or(ConvictionError::MissingDecisionDate)?;
        if decided_on > today {
            return Err(ConvictionError::FutureDecisionDate);
        }
        let offences = offences
            .iter()
            .map(|offence| entered(offence))
            .collect::<Option<Vec<_>>>()
            .filter(|offences| !offences.is_empty())
            .ok_or(ConvictionError::MissingOffences)?;
        let sentence = entered(&sentence).ok_or(ConvictionError::MissingSentence)?;
        if sources.is_empty() {
            return Err(ConvictionError::MissingSources);
        }
        Ok(Self {
            court,
            decided_on,
            offences,
            sentence,
            sources,
        })
    }

    /// Relecture d'une entrée déjà validée à la saisie.
    pub fn restore(
        court: String,
        decided_on: NaiveDate,
        offences: Vec<String>,
        sentence: String,
        sources: Vec<OfficialSource>,
    ) -> Self {
        Self {
            court,
            decided_on,
            offences,
            sentence,
            sources,
        }
    }

    pub fn court(&self) -> &str {
        &self.court
    }

    pub fn decided_on(&self) -> NaiveDate {
        self.decided_on
    }

    pub fn offences(&self) -> &[String] {
        &self.offences
    }

    pub fn sentence(&self) -> &str {
        &self.sentence
    }

    pub fn sources(&self) -> &[OfficialSource] {
        &self.sources
    }
}

/// Texte saisi, mot pour mot hors blancs de bord ; rien s'il est blanc.
pub(super) fn entered(raw: &str) -> Option<String> {
    let text = raw.trim();
    (!text.is_empty()).then(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
    }

    fn source() -> OfficialSource {
        OfficialSource::new(
            SourceKind::CourtStatement,
            "https://tribunal.exemple.invalid/communique".into(),
        )
        .unwrap()
    }

    /// Saisie complète, dont chaque test altère un seul champ.
    struct Entry {
        court: String,
        decided_on: Option<NaiveDate>,
        offences: Vec<String>,
        sentence: String,
        sources: Vec<OfficialSource>,
    }

    impl Entry {
        fn complete() -> Self {
            Self {
                court: "Tribunal fictif de Testville".into(),
                decided_on: NaiveDate::from_ymd_opt(2025, 3, 4),
                offences: vec!["Infraction fictive".into()],
                sentence: "Peine fictive".into(),
                sources: vec![source()],
            }
        }

        fn record(self) -> Result<ConvictionRecord, ConvictionError> {
            ConvictionRecord::new(
                self.court,
                self.decided_on,
                self.offences,
                self.sentence,
                self.sources,
                today(),
            )
        }

        fn refused_field(self) -> Option<&'static str> {
            self.record().unwrap_err().field()
        }
    }

    // [RM CONDAMNATIONS/RM-03]
    #[test]
    fn keeps_offences_and_sentence_word_for_word() {
        let record = Entry {
            court: "  Tribunal fictif de Testville  ".into(),
            offences: vec![
                "  Détournement FICTIF de fonds « publics »  ".into(),
                "Recel fictif".into(),
            ],
            sentence: "\n18 mois avec sursis ; 2 000 € d'amende\n".into(),
            ..Entry::complete()
        }
        .record()
        .unwrap();

        assert_eq!(record.court(), "Tribunal fictif de Testville");
        assert_eq!(
            record.decided_on(),
            NaiveDate::from_ymd_opt(2025, 3, 4).unwrap()
        );
        assert_eq!(
            record.offences(),
            ["Détournement FICTIF de fonds « publics »", "Recel fictif"]
        );
        assert_eq!(record.sentence(), "18 mois avec sursis ; 2 000 € d'amende");
    }

    // [RM CONDAMNATIONS/RM-02]
    #[test]
    fn keeps_every_source_with_its_kind_and_link() {
        let sources = [
            (SourceKind::ConstitutionalCouncil, "https://conseil.exemple.invalid/decision"),
            (SourceKind::OfficialGazette, "https://journal.exemple.invalid/texte?id=1"),
            (SourceKind::CourtStatement, "https://tribunal.exemple.invalid/communique"),
            (SourceKind::ProsecutorStatement, "https://parquet.exemple.invalid/communique"),
        ];

        let record = Entry {
            sources: sources
                .iter()
                .map(|(kind, url)| OfficialSource::new(*kind, (*url).into()).unwrap())
                .collect(),
            ..Entry::complete()
        }
        .record()
        .unwrap();

        let kept: Vec<_> = record
            .sources()
            .iter()
            .map(|source| (source.kind(), source.url()))
            .collect();
        assert_eq!(kept, sources);
    }

    // [RM CONDAMNATIONS/RM-05]
    #[test]
    fn refuses_each_missing_field_by_its_name() {
        let complete = Entry::complete;
        let cases = [
            ("court", Entry { court: "  ".into(), ..complete() }),
            ("decided_on", Entry { decided_on: None, ..complete() }),
            ("offences", Entry { offences: vec![], ..complete() }),
            (
                "offences",
                Entry {
                    offences: vec!["Infraction fictive".into(), "   ".into()],
                    ..complete()
                },
            ),
            ("sentence", Entry { sentence: "".into(), ..complete() }),
            ("sources", Entry { sources: vec![], ..complete() }),
        ];

        for (field, entry) in cases {
            assert_eq!(entry.refused_field(), Some(field));
        }
    }

    // [RM CONDAMNATIONS/RM-05]
    #[test]
    fn refuses_a_decision_dated_after_today() {
        let entry = Entry {
            decided_on: today().succ_opt(),
            ..Entry::complete()
        };

        assert_eq!(entry.refused_field(), Some("decided_on"));
    }

    // [RM CONDAMNATIONS/RM-05]
    #[test]
    fn accepts_a_decision_dated_today() {
        let record = Entry {
            decided_on: Some(today()),
            ..Entry::complete()
        }
        .record()
        .unwrap();

        assert_eq!(record.decided_on(), today());
    }

    // [RM CONDAMNATIONS/RM-02]
    #[test]
    fn reads_back_each_source_kind_and_refuses_any_other() {
        for (kind, stored) in [
            (SourceKind::ConstitutionalCouncil, "constitutional_council"),
            (SourceKind::OfficialGazette, "official_gazette"),
            (SourceKind::CourtStatement, "court_statement"),
            (SourceKind::ProsecutorStatement, "prosecutor_statement"),
        ] {
            assert_eq!(kind.as_str(), stored);
            assert_eq!(SourceKind::parse(stored), Ok(kind));
        }
        for other in ["", "press", "wikipedia"] {
            let refused = SourceKind::parse(other).unwrap_err();

            assert_eq!(refused.field(), Some("sources"), "{other:?}");
        }
    }

    // [RM CONDAMNATIONS/RM-03]
    #[test]
    fn restores_a_stored_record_as_it_was_entered() {
        let entered = Entry::complete().record().unwrap();

        let restored = ConvictionRecord::restore(
            "Tribunal fictif de Testville".into(),
            NaiveDate::from_ymd_opt(2025, 3, 4).unwrap(),
            vec!["Infraction fictive".into()],
            "Peine fictive".into(),
            vec![source()],
        );

        assert_eq!(restored, entered);
    }

    // [RM CONDAMNATIONS/RM-02]
    #[test]
    fn refuses_a_source_that_is_not_https() {
        for url in [
            "",
            "http://tribunal.exemple.invalid/communique",
            "ftp://tribunal.exemple.invalid/communique",
            "tribunal.exemple.invalid",
            "https://",
            "https:///communique",
        ] {
            let refused = OfficialSource::new(SourceKind::CourtStatement, url.into()).unwrap_err();

            assert_eq!(refused.field(), Some("sources"), "{url:?}");
        }
    }

    // [RM CONDAMNATIONS/RM-10]
    #[test]
    fn names_the_field_without_repeating_the_entered_value() {
        let url = OfficialSource::new(
            SourceKind::CourtStatement,
            "http://valeur-saisie.exemple.invalid".into(),
        )
        .unwrap_err()
        .to_string();
        let date = Entry {
            decided_on: NaiveDate::from_ymd_opt(2099, 1, 2),
            ..Entry::complete()
        }
        .record()
        .unwrap_err()
        .to_string();

        assert!(url.starts_with("sources: "), "{url}");
        assert!(!url.contains("valeur-saisie"), "{url}");
        assert!(date.starts_with("decided_on: "), "{date}");
        assert!(!date.contains("2099"), "{date}");
    }
}
