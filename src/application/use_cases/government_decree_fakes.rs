use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::government_decree_repository::{
    GovernmentDecreeRepository, RepositoryError,
};
use crate::application::ports::government_decree_source::{GovernmentDecreeSource, SourceError};
use crate::domain::government_decree::GovernmentDecree;

/// Archives proposees, avec leurs decrets ; `unreadable` echoue a la lecture.
#[derive(Default)]
pub struct FakeGovernmentDecreeSource {
    pub archives: Vec<(String, Vec<GovernmentDecree>)>,
    pub unreadable: Option<String>,
}

#[async_trait]
impl GovernmentDecreeSource for FakeGovernmentDecreeSource {
    async fn list_archives(&self) -> Result<Vec<String>, SourceError> {
        Ok(self.archives.iter().map(|(name, _)| name.clone()).collect())
    }

    async fn fetch_decrees(&self, archive: &str) -> Result<Vec<GovernmentDecree>, SourceError> {
        if self.unreadable.as_deref() == Some(archive) {
            return Err(SourceError::Download("archive unreadable".to_string()));
        }
        Ok(self
            .archives
            .iter()
            .find(|(name, _)| name == archive)
            .map(|(_, decrees)| decrees.clone())
            .unwrap_or_default())
    }
}

#[derive(Default)]
pub struct InMemoryGovernmentDecrees {
    pub archives: Mutex<Vec<String>>,
    pub decrees: Mutex<Vec<GovernmentDecree>>,
}

#[async_trait]
impl GovernmentDecreeRepository for InMemoryGovernmentDecrees {
    async fn last_archive(&self) -> Result<Option<String>, RepositoryError> {
        Ok(self.archives.lock().unwrap().iter().max().cloned())
    }

    async fn save_archive(
        &self,
        archive: &str,
        decrees: &[GovernmentDecree],
    ) -> Result<(), RepositoryError> {
        self.archives.lock().unwrap().push(archive.to_string());
        self.decrees.lock().unwrap().extend_from_slice(decrees);
        Ok(())
    }
}
