//! Journal officiel en open data (DILA) : une archive par edition, sans
//! identifiant ni quota, memes textes et memes numeros NOR que Legifrance.

use std::time::Duration;

use async_trait::async_trait;

use super::decree_parsing::read_archive;
use crate::application::ports::government_decree_source::{GovernmentDecreeSource, SourceError};
use crate::domain::government_decree::GovernmentDecree;

const ARCHIVES_URL: &str = "https://echanges.dila.gouv.fr/OPENDATA/JORF/";
const ARCHIVE_PREFIX: &str = "JORF_";
const ARCHIVE_SUFFIX: &str = ".tar.gz";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// Delai d'inactivite : une edition pese quelques Mo.
const READ_TIMEOUT: Duration = Duration::from_secs(60);
const USER_AGENT: &str = concat!(
    "QuiVoteQuoi/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/pierrebelin/QuiVoteQuoi)"
);

pub struct DilaGovernmentDecreeSource {
    /// `Err`: client HTTP indisponible, chaque lecture echoue avec ce message.
    http: Result<reqwest::Client, String>,
}

impl Default for DilaGovernmentDecreeSource {
    fn default() -> Self {
        Self::new()
    }
}

impl DilaGovernmentDecreeSource {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::builder()
                .user_agent(USER_AGENT)
                .connect_timeout(CONNECT_TIMEOUT)
                .read_timeout(READ_TIMEOUT)
                .build()
                .map_err(|e| e.to_string()),
        }
    }

    async fn get(&self, url: &str) -> Result<bytes::Bytes, SourceError> {
        let http = self.http.as_ref().map_err(|e| SourceError::Download(e.clone()))?;
        let download = |e: reqwest::Error| SourceError::Download(e.to_string());
        http.get(url)
            .send()
            .await
            .and_then(|response| response.error_for_status())
            .map_err(download)?
            .bytes()
            .await
            .map_err(download)
    }
}

#[async_trait]
impl GovernmentDecreeSource for DilaGovernmentDecreeSource {
    async fn list_archives(&self) -> Result<Vec<String>, SourceError> {
        let page = self.get(ARCHIVES_URL).await?;
        let archives = archive_names(&String::from_utf8_lossy(&page));
        if archives.is_empty() {
            return Err(SourceError::Parse("no JORF archive in the listing".to_string()));
        }
        Ok(archives)
    }

    async fn fetch_decrees(&self, archive: &str) -> Result<Vec<GovernmentDecree>, SourceError> {
        let bytes = self.get(&format!("{ARCHIVES_URL}{archive}")).await?;
        // Decompression et lecture de milliers de fichiers : hors du fil async.
        tokio::task::spawn_blocking(move || read_archive(&bytes))
            .await
            .map_err(|e| SourceError::Parse(e.to_string()))?
            .map_err(|e| SourceError::Parse(format!("{archive}: {e}")))
    }
}

/// Noms `JORF_AAAAMMJJ-HHMMSS.tar.gz` de la page, du plus ancien au plus
/// recent : l'horodatage du nom donne l'ordre.
fn archive_names(page: &str) -> Vec<String> {
    let mut names: Vec<String> = page
        .split("href=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|name| is_archive_name(name))
        .map(str::to_string)
        .collect();
    names.sort();
    names.dedup();
    names
}

fn is_archive_name(name: &str) -> bool {
    name.strip_prefix(ARCHIVE_PREFIX)
        .and_then(|rest| rest.strip_suffix(ARCHIVE_SUFFIX))
        .is_some_and(|stamp| {
            stamp.len() == 15
                && stamp
                    .char_indices()
                    .all(|(i, c)| if i == 8 { c == '-' } else { c.is_ascii_digit() })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_daily_archives_are_listed_from_the_oldest_to_the_newest() {
        let page = r#"<a href="?C=N;O=D">Name</a>
            <a href="Freemium_jorf_global_20261108-140000.tar.gz">global</a>
            <a href="JORF_20261109-212854.tar.gz">b</a>
            <a href="JORF_20261108-210452.tar.gz">a</a>
            <a href="DILA_JORF_Presentation_20170824.pdf">pdf</a>"#;

        assert_eq!(
            archive_names(page),
            vec!["JORF_20261108-210452.tar.gz", "JORF_20261109-212854.tar.gz"]
        );
    }

    #[test]
    fn a_name_that_leaves_the_archive_folder_is_refused() {
        assert!(!is_archive_name("JORF_../../secret-abc.tar.gz"));
    }
}
