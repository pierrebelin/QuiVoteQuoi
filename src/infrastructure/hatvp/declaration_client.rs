//! Client de l'open data de la HATVP : la liste, puis un fichier par
//! declaration, sans identifiant.

use std::time::Duration;

use async_trait::async_trait;
use tokio::task::JoinSet;

use super::declaration_parsing::parse_declaration;
use super::listing_parsing::parse_listing;
use crate::application::ports::interest_declaration_source::{
    InterestDeclarationSource, SourceError,
};
use crate::domain::declaration_listing::{DocumentName, ListedDeclaration};
use crate::domain::interest_declaration::RawDeclaration;

const LISTING_URL: &str = "https://www.hatvp.fr/livraison/opendata/liste.csv";
const DECLARATIONS_URL: &str = "https://www.hatvp.fr/livraison/dossiers/";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const READ_TIMEOUT: Duration = Duration::from_secs(60);
const USER_AGENT: &str = concat!("QuiVoteQuoi/", env!("CARGO_PKG_VERSION"));
const CONCURRENT_READS: usize = 6;
/// La liste pese quelques Mo, une declaration quelques dizaines de ko : au-dela
/// de ces bornes, la reponse n'est pas celle attendue.
const MAX_LISTING_BYTES: usize = 32 * 1024 * 1024;
const MAX_DECLARATION_BYTES: usize = 8 * 1024 * 1024;

pub struct HatvpDeclarationClient {
    /// `Err`: client HTTP indisponible, chaque lecture echoue avec ce message.
    http: Result<reqwest::Client, String>,
}

impl Default for HatvpDeclarationClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HatvpDeclarationClient {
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
}

#[async_trait]
impl InterestDeclarationSource for HatvpDeclarationClient {
    async fn list_declarations(&self) -> Result<Vec<ListedDeclaration>, SourceError> {
        let http = self.http.clone().map_err(SourceError::Download)?;
        let csv = get_text(&http, LISTING_URL, MAX_LISTING_BYTES).await?;
        parse_listing(&csv)
    }

    async fn fetch_declarations(
        &self,
        documents: &[DocumentName],
    ) -> Vec<(DocumentName, Result<RawDeclaration, SourceError>)> {
        let mut waiting = documents.iter().cloned();
        let mut reads = JoinSet::new();
        let mut fetched = Vec::with_capacity(documents.len());
        loop {
            while reads.len() < CONCURRENT_READS {
                let Some(document) = waiting.next() else {
                    break;
                };
                let http = self.http.clone();
                reads.spawn(async move {
                    let read = fetch_declaration(http, &document).await;
                    (document, read)
                });
            }
            match reads.join_next().await {
                Some(Ok(read)) => fetched.push(read),
                // Aucune tache n'est annulee : seule une panique arrive ici.
                Some(Err(e)) => std::panic::resume_unwind(e.into_panic()),
                None => return fetched,
            }
        }
    }
}

async fn fetch_declaration(
    http: Result<reqwest::Client, String>,
    document: &DocumentName,
) -> Result<RawDeclaration, SourceError> {
    let http = http.map_err(SourceError::Download)?;
    let url = declaration_url(document);
    parse_declaration(&get_text(&http, &url, MAX_DECLARATION_BYTES).await?)
}

/// `reqwest` encode a l'envoi les lettres accentuees du nom.
fn declaration_url(document: &DocumentName) -> String {
    format!("{DECLARATIONS_URL}{}", document.as_str())
}

async fn get_text(
    http: &reqwest::Client,
    url: &str,
    max_bytes: usize,
) -> Result<String, SourceError> {
    let download = |e: reqwest::Error| SourceError::Download(e.to_string());
    let mut response = http
        .get(url)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(download)?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(download)? {
        if body.len() + chunk.len() > max_bytes {
            return Err(SourceError::Download(format!(
                "{url}: response larger than {max_bytes} bytes"
            )));
        }
        body.extend_from_slice(&chunk);
    }
    String::from_utf8(body).map_err(|_| SourceError::Parse(format!("{url}: not UTF-8")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [RM HATVP/RM-05]
    #[test]
    fn should_ask_for_the_encoded_address_of_an_accented_file_name() {
        let encoded = |name: &str| {
            let document = DocumentName::parse(name).expect("nom publie par la HATVP");
            reqwest::Url::parse(&declaration_url(&document))
                .expect("adresse valide")
                .to_string()
        };

        assert_eq!(
            encoded("exemple-iñès-dia1-depute-64.xml"),
            format!("{DECLARATIONS_URL}exemple-i%C3%B1%C3%A8s-dia1-depute-64.xml")
        );
        assert_eq!(
            encoded("exemple-(alpes-maritimes)-jeanne-diam2-depute-06.xml"),
            format!("{DECLARATIONS_URL}exemple-(alpes-maritimes)-jeanne-diam2-depute-06.xml")
        );
    }
}
