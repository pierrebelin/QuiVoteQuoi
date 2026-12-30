use async_trait::async_trait;
use chrono::NaiveDate;

pub use super::RepositoryError;
use crate::domain::candidate::CandidateId;
use crate::domain::convicted_person::{ConvictedPerson, Fiche, FicheRef};
use crate::domain::conviction::{Conviction, ConvictionId};
use crate::domain::conviction_trace::ConvictionTrace;

/// Entrée et fiches de sa version publiée, à défaut de son brouillon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvictionListing {
    pub conviction: Conviction,
    pub fiches: Vec<Fiche>,
}

#[async_trait]
pub trait ConvictionRepository: Send + Sync {
    async fn next_id(&self) -> Result<ConvictionId, RepositoryError>;

    async fn add(&self, conviction: &Conviction) -> Result<(), RepositoryError>;

    async fn load(&self, id: ConvictionId) -> Result<Option<Conviction>, RepositoryError>;

    /// Met à jour une entrée existante : erreur si elle n'existe plus, jamais de recréation.
    /// Erreur aussi si la révision est déjà enregistrée, hors première publication. Sur une
    /// entrée déjà publiée, seuls la correction et sa révision sont écrits.
    async fn save(&self, conviction: &Conviction) -> Result<(), RepositoryError>;

    /// Efface une entrée jamais publiée ; `false` si elle n'existe plus ou a été publiée entre-temps.
    async fn erase_draft(&self, id: ConvictionId) -> Result<bool, RepositoryError>;

    /// Efface la seule correction en attente d'une entrée publiée : erreur si une autre
    /// révision a été enregistrée depuis la lecture.
    async fn erase_correction(&self, conviction: &Conviction) -> Result<(), RepositoryError>;

    /// Remplace la version publiée, efface la correction et écrit la trace dans la même
    /// transaction : erreur si l'entrée n'existe plus, sans écrire de trace.
    async fn publish_correction(
        &self,
        conviction: &Conviction,
        trace: &ConvictionTrace,
    ) -> Result<(), RepositoryError>;

    /// Écrit la seule date du contrôle : erreur si l'entrée n'existe plus.
    async fn record_verification(
        &self,
        id: ConvictionId,
        verified_on: NaiveDate,
    ) -> Result<(), RepositoryError>;

    /// Écrit la seule date de rappel, `None` la retire : erreur si l'entrée n'existe plus.
    async fn record_reminder(
        &self,
        id: ConvictionId,
        reminder_on: Option<NaiveDate>,
    ) -> Result<(), RepositoryError>;

    /// Efface l'entrée, correction en attente comprise, et écrit la trace dans la même
    /// transaction ; `false` si l'entrée n'existe plus, sans écrire de trace.
    async fn withdraw(
        &self,
        id: ConvictionId,
        trace: &ConvictionTrace,
    ) -> Result<bool, RepositoryError>;

    async fn decided_on(&self, date: NaiveDate) -> Result<Vec<Conviction>, RepositoryError>;

    /// Fiches existantes de la personne, député lié à sa candidature compris.
    async fn fiches_of(&self, person: &ConvictedPerson) -> Result<Vec<Fiche>, RepositoryError>;

    /// Fiche du député qu'une source lie à la candidature.
    async fn linked_deputy(
        &self,
        candidate: &CandidateId,
    ) -> Result<Option<Fiche>, RepositoryError>;

    async fn list(&self) -> Result<Vec<ConvictionListing>, RepositoryError>;

    /// Entrées publiées désignant la fiche ou une fiche liée, et celles de la même identité
    /// Wikidata ; rien si la fiche demandée n'existe pas.
    async fn published_for(&self, fiche: &FicheRef) -> Result<Vec<Conviction>, RepositoryError>;
}
