//! Lecture intégrale de la version officielle liée à un vote sur l'ensemble
//! (plan « Entrée par thèmes », étape 4, §3.4).
//!
//! Le texte n'est montré que s'il a été figé sur le serveur et que sa licence
//! permet de le reproduire. Dans tous les autres cas, le lecteur garde le lien
//! vers l'original : le site ne recopie jamais un document dont la
//! réutilisation n'est pas confirmée.

use crate::application::ports::final_vote_repository::{FinalVoteRepository, RepositoryError};
use crate::domain::final_vote::{OfficialTextCapture, OfficialTextVersion};

#[derive(Debug, thiserror::Error)]
pub enum ReadOfficialTextError {
    #[error("aucune version officielle n'est rattachée au scrutin {0}")]
    NotReferenced(String),
    #[error("la version liée au scrutin {0} n'a pas encore été figée")]
    NotCaptured(String),
    #[error("la licence de la version liée au scrutin {0} ne permet pas de la reproduire")]
    NotReproducible(String),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

#[derive(Debug, Clone)]
pub struct OfficialFullText {
    pub version: OfficialTextVersion,
    pub capture: OfficialTextCapture,
}

pub struct ReadOfficialText<'a> {
    repository: &'a dyn FinalVoteRepository,
}

impl<'a> ReadOfficialText<'a> {
    pub fn new(repository: &'a dyn FinalVoteRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, scrutin_uid: &str) -> Result<OfficialFullText, ReadOfficialTextError> {
        let scrutin_uid = scrutin_uid.trim();
        let record = self
            .repository
            .official_text(scrutin_uid)
            .await?
            .ok_or_else(|| ReadOfficialTextError::NotReferenced(scrutin_uid.to_string()))?;

        // La licence est vérifiée avant la copie : même figé, un document dont
        // la réutilisation n'est pas confirmée ne sort pas du serveur.
        if !record.version.allows_verbatim_reproduction() {
            return Err(ReadOfficialTextError::NotReproducible(scrutin_uid.to_string()));
        }
        let capture = record
            .capture
            .ok_or_else(|| ReadOfficialTextError::NotCaptured(scrutin_uid.to_string()))?;

        Ok(OfficialFullText {
            version: record.version,
            capture,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;
    use chrono::{DateTime, Utc};

    use super::*;
    use crate::application::ports::final_vote_repository::{
        FinalVoteFilter, FinalVotePage, FinalVoteTotals, GroupOption, OfficialTextRecord,
    };

    #[derive(Default)]
    struct Repository {
        record: Mutex<Option<OfficialTextRecord>>,
    }

    #[async_trait]
    impl FinalVoteRepository for Repository {
        async fn list_final_votes(
            &self,
            _filter: &FinalVoteFilter,
        ) -> Result<FinalVotePage, RepositoryError> {
            unreachable!("la lecture intégrale ne liste pas les votes")
        }

        async fn groups(&self) -> Result<Vec<GroupOption>, RepositoryError> {
            unreachable!("la lecture intégrale ne liste pas les groupes")
        }

        async fn totals(&self) -> Result<FinalVoteTotals, RepositoryError> {
            unreachable!("la lecture intégrale ne compte pas les votes")
        }

        async fn official_text(
            &self,
            _scrutin_uid: &str,
        ) -> Result<Option<OfficialTextRecord>, RepositoryError> {
            Ok(self.record.lock().unwrap().clone())
        }
    }

    fn at(value: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(value).unwrap().with_timezone(&Utc)
    }

    fn version(license: &str) -> OfficialTextVersion {
        OfficialTextVersion {
            document_uid: "PIONANR5L17BTA0029".to_string(),
            document_title: "Texte adopté n° 29".to_string(),
            version_label: "Texte adopté n° 29".to_string(),
            document_published_on: None,
            official_url: "https://www.assemblee-nationale.fr/dyn/17/textes/l17t0029".to_string(),
            mapping_source_url: "https://www.assemblee-nationale.fr/dyn/17/scrutins/1".to_string(),
            source_producer: "Assemblée nationale".to_string(),
            source_license: license.to_string(),
            source_metadata_fingerprint: None,
            source_retrieved_at: at("2026-08-16T08:00:00Z"),
            full_text_captured: true,
        }
    }

    fn capture() -> OfficialTextCapture {
        OfficialTextCapture {
            content_url: "https://www.assemblee-nationale.fr/dyn/opendata/PIONANR5L17BTA0029.html"
                .to_string(),
            document_html: "<p>Article 1er</p>".to_string(),
            content_fingerprint: "sha256:abc".to_string(),
            captured_at: at("2026-11-01T06:00:00Z"),
        }
    }

    fn repository(record: Option<OfficialTextRecord>) -> Repository {
        Repository {
            record: Mutex::new(record),
        }
    }

    #[tokio::test]
    async fn a_captured_open_licence_version_is_returned_verbatim() {
        let repository = repository(Some(OfficialTextRecord {
            version: version("Licence Ouverte / Open Licence"),
            capture: Some(capture()),
        }));

        let text = ReadOfficialText::new(&repository)
            .execute("VTANR5L17V1")
            .await
            .unwrap();

        assert_eq!(text.capture.document_html, "<p>Article 1er</p>");
        assert_eq!(text.capture.content_fingerprint, "sha256:abc");
        assert_eq!(text.version.version_label, "Texte adopté n° 29");
    }

    #[tokio::test]
    async fn a_vote_without_referenced_version_has_no_full_text() {
        let error = ReadOfficialText::new(&repository(None))
            .execute("VTANR5L17V1")
            .await
            .unwrap_err();

        assert!(matches!(error, ReadOfficialTextError::NotReferenced(_)));
    }

    #[tokio::test]
    async fn a_version_not_yet_captured_has_no_full_text() {
        let repository = repository(Some(OfficialTextRecord {
            version: version("Licence Ouverte / Open Licence"),
            capture: None,
        }));

        let error = ReadOfficialText::new(&repository)
            .execute("VTANR5L17V1")
            .await
            .unwrap_err();

        assert!(matches!(error, ReadOfficialTextError::NotCaptured(_)));
    }

    #[tokio::test]
    async fn a_captured_text_under_an_unverified_licence_is_not_reproduced() {
        let repository = repository(Some(OfficialTextRecord {
            version: version("Conditions à vérifier"),
            capture: Some(capture()),
        }));

        let error = ReadOfficialText::new(&repository)
            .execute("VTANR5L17V1")
            .await
            .unwrap_err();

        assert!(matches!(error, ReadOfficialTextError::NotReproducible(_)));
    }
}
