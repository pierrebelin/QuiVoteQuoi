//! Lien entre une candidature et un depute, toujours source.

use crate::domain::actor::ActorUid;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DeputyLinkError {
    #[error("source url must start with https://")]
    InvalidSourceUrl,
    #[error("source label must not be empty")]
    EmptySourceLabel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyLink {
    deputy_uid: ActorUid,
    source_url: String,
    source_label: String,
}

impl DeputyLink {
    pub fn new(
        deputy_uid: ActorUid,
        source_url: String,
        source_label: String,
    ) -> Result<Self, DeputyLinkError> {
        if !source_url.starts_with("https://") {
            return Err(DeputyLinkError::InvalidSourceUrl);
        }
        if source_label.trim().is_empty() {
            return Err(DeputyLinkError::EmptySourceLabel);
        }
        Ok(Self {
            deputy_uid,
            source_url,
            source_label,
        })
    }

    pub fn deputy_uid(&self) -> &ActorUid {
        &self.deputy_uid
    }

    pub fn source_url(&self) -> &str {
        &self.source_url
    }

    pub fn source_label(&self) -> &str {
        &self.source_label
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // [RM CANDIDATS/RM-02]
    // [RM CANDIDATS/RM-06]
    #[test]
    fn accepts_a_https_source_with_a_labelled_deputy() {
        let deputy_uid = ActorUid::new("PA123456".into()).unwrap();
        let link = DeputyLink::new(
            deputy_uid.clone(),
            "https://www.assemblee-nationale.fr/dyn/deputes/PA123456".into(),
            "Assemblee nationale — fiche depute".into(),
        )
        .unwrap();

        assert_eq!(link.deputy_uid(), &deputy_uid);
        assert_eq!(
            link.source_url(),
            "https://www.assemblee-nationale.fr/dyn/deputes/PA123456"
        );
        assert_eq!(link.source_label(), "Assemblee nationale — fiche depute");
    }

    // [RM CANDIDATS/RM-02]
    #[test]
    fn refuses_a_source_that_does_not_start_with_https() {
        let deputy_uid = ActorUid::new("PA123456".into()).unwrap();

        assert_eq!(
            DeputyLink::new(
                deputy_uid,
                "http://www.assemblee-nationale.fr/dyn/deputes/PA123456".into(),
                "Assemblee nationale — fiche depute".into(),
            )
            .unwrap_err(),
            DeputyLinkError::InvalidSourceUrl
        );
    }

    // [RM CANDIDATS/RM-06]
    #[test]
    fn refuses_a_blank_source_label() {
        let deputy_uid = ActorUid::new("PA123456".into()).unwrap();

        assert_eq!(
            DeputyLink::new(
                deputy_uid,
                "https://www.assemblee-nationale.fr/dyn/deputes/PA123456".into(),
                "   ".into(),
            )
            .unwrap_err(),
            DeputyLinkError::EmptySourceLabel
        );
    }
}
