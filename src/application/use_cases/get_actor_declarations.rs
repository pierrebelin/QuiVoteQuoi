use crate::application::ports::interest_declaration_repository::{
    InterestDeclarationRepository, RepositoryError,
};
use crate::domain::actor::ActorUid;
use crate::domain::interest_declaration::DeclarantRecord;

pub struct GetActorDeclarations<'a> {
    repository: &'a dyn InterestDeclarationRepository,
}

impl<'a> GetActorDeclarations<'a> {
    pub fn new(repository: &'a dyn InterestDeclarationRepository) -> Self {
        Self { repository }
    }

    /// Identifiant vide ou blanc : rien, sans lecture.
    pub async fn execute(&self, uid: &str) -> Result<Vec<DeclarantRecord>, RepositoryError> {
        let Ok(uid) = ActorUid::new(uid.trim().to_string()) else {
            return Ok(Vec::new());
        };
        self.repository.load_for(&uid).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::use_cases::interest_declaration_fakes::InMemoryInterestDeclarations;
    use crate::domain::declaration_listing::DeclarantCapacity;
    use crate::domain::interest_declaration::DeclarationState;

    fn record(uid: &str, capacity: DeclarantCapacity) -> DeclarantRecord {
        DeclarantRecord {
            actor_uid: ActorUid::new(uid.into()).unwrap(),
            capacity,
            state: DeclarationState::NotCarried,
        }
    }

    fn repository(records: Vec<DeclarantRecord>) -> InMemoryInterestDeclarations {
        InMemoryInterestDeclarations {
            records: records.into(),
        }
    }

    #[tokio::test]
    async fn should_return_the_records_of_the_person() {
        let repository = repository(vec![
            record("PA1", DeclarantCapacity::Deputy),
            record("PA2", DeclarantCapacity::Deputy),
            record("PA1", DeclarantCapacity::GovernmentMember),
        ]);

        let records = GetActorDeclarations::new(&repository)
            .execute("PA1")
            .await
            .unwrap();

        assert_eq!(
            records,
            vec![
                record("PA1", DeclarantCapacity::Deputy),
                record("PA1", DeclarantCapacity::GovernmentMember),
            ]
        );
    }

    #[tokio::test]
    async fn should_return_nothing_for_a_blank_identifier() {
        let repository = repository(vec![record("PA1", DeclarantCapacity::Deputy)]);
        let use_case = GetActorDeclarations::new(&repository);

        let blank = use_case.execute("   ").await.unwrap();
        let named = use_case.execute("PA1").await.unwrap();

        assert_eq!(
            (blank, named),
            (vec![], vec![record("PA1", DeclarantCapacity::Deputy)])
        );
    }
}
