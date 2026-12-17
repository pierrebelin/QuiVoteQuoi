use crate::application::ports::actor_repository::{ActorRepository, RepositoryError};
use crate::domain::government::GovernmentHistory;

/// Composition datee des gouvernements de la legislature (#1520).
pub struct GetGovernmentHistory<'a> {
    repository: &'a dyn ActorRepository,
}

impl<'a> GetGovernmentHistory<'a> {
    pub fn new(repository: &'a dyn ActorRepository) -> Self {
        Self { repository }
    }

    pub async fn execute(&self) -> Result<GovernmentHistory, RepositoryError> {
        self.repository.load_government_history().await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;
    use chrono::NaiveDate;

    use super::*;
    use crate::application::ports::actor_repository::RegistrySummary;
    use crate::domain::actor::{ActorDirectory, ActorRegistry, ActorUid, MembershipPeriod, MembershipQuality};
    use crate::domain::government::{Government, GovernmentHistory, GovernmentMember, GovernmentUid, Office, OfficeUid};

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn history() -> GovernmentHistory {
        let office = Office::new(
            OfficeUid::new("PO10".to_string()).unwrap(),
            GovernmentUid::new("PO1".to_string()).unwrap(),
            "Justice".to_string(),
            "Justice".to_string(),
            Some(20),
            MembershipPeriod::new(day(2025, 10, 11), None).unwrap(),
        )
        .unwrap();
        let member = GovernmentMember::new(
            "PM1".to_string(),
            ActorUid::new("PA1".to_string()).unwrap(),
            office,
            MembershipQuality::new("Garde des sceaux".to_string()).unwrap(),
            "Garde des sceaux, ministre de la justice".to_string(),
            Some(20),
            MembershipPeriod::new(day(2025, 10, 13), None).unwrap(),
            Some(day(2025, 10, 13)),
        )
        .unwrap();
        GovernmentHistory::new(
            vec![Government::new(
                GovernmentUid::new("PO1".to_string()).unwrap(),
                "LECORNU II".to_string(),
                MembershipPeriod::new(day(2025, 10, 11), None).unwrap(),
            )
            .unwrap()],
            vec![member],
            Vec::new(),
        )
    }

    struct KnownHistory(Mutex<Option<GovernmentHistory>>);

    #[async_trait]
    impl ActorRepository for KnownHistory {
        async fn save_registry(
            &self,
            _registry: &ActorRegistry,
        ) -> Result<RegistrySummary, RepositoryError> {
            unreachable!()
        }

        async fn load_directory_for(
            &self,
            _actor_uids: &[ActorUid],
        ) -> Result<ActorDirectory, RepositoryError> {
            unreachable!()
        }

        async fn load_government_history(&self) -> Result<GovernmentHistory, RepositoryError> {
            self.0
                .lock()
                .unwrap()
                .clone()
                .ok_or_else(|| RepositoryError::Database("unavailable".to_string()))
        }
    }

    #[tokio::test]
    async fn returns_the_governments_with_their_members() {
        let repository = KnownHistory(Mutex::new(Some(history())));

        let got = GetGovernmentHistory::new(&repository).execute().await.unwrap();

        let governments = got.governments();
        assert_eq!(governments.len(), 1);
        assert_eq!(governments[0].name(), "LECORNU II");
        let members = got.members_of(governments[0].uid());
        assert_eq!(members.len(), 1);
        assert_eq!(members[0].actor_uid().as_str(), "PA1");
        assert_eq!(members[0].office().label(), "Justice");
    }

    #[tokio::test]
    async fn propagates_the_repository_failure() {
        let repository = KnownHistory(Mutex::new(None));

        let result = GetGovernmentHistory::new(&repository).execute().await;

        assert!(matches!(result, Err(RepositoryError::Database(_))));
    }
}
