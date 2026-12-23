//! Lecture des decrets relatifs au Gouvernement dans une archive JORF.
//!
//! Chaque texte y tient en plusieurs fichiers : sa version (titre, NOR, dates)
//! et un fichier par article, relie par l'identifiant du texte. Tout autre
//! texte de l'edition est ecarte des la lecture de son titre.

use std::collections::BTreeMap;
use std::io::Read;

use chrono::NaiveDate;
use flate2::read::GzDecoder;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use crate::domain::government_decree::{DecreeSubject, GovernmentDecree};

const VERSION_FOLDER: &str = "/texte/version/";
const ARTICLE_FOLDER: &str = "/article/";

/// Titre, NOR et dates d'un texte.
#[derive(Debug, Default, PartialEq, Eq)]
struct TextVersion {
    id: String,
    nor: String,
    title: String,
    signed_on: String,
    published_on: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct TextArticle {
    id: String,
    text_id: String,
    title: String,
    content: String,
}

/// Decrets complets de l'archive, titre et articles. Un texte republie sans ses
/// articles (mise a jour de metadonnees) est ignore : la version deja conservee
/// reste la bonne.
pub fn read_archive(archive: &[u8]) -> Result<Vec<GovernmentDecree>, String> {
    let mut versions: Vec<TextVersion> = Vec::new();
    let mut articles: BTreeMap<String, Vec<TextArticle>> = BTreeMap::new();

    let mut tar = tar::Archive::new(GzDecoder::new(archive));
    for entry in tar.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
        if !path.ends_with(".xml") {
            continue;
        }
        let is_version = path.contains(VERSION_FOLDER);
        if !is_version && !path.contains(ARTICLE_FOLDER) {
            continue;
        }
        let mut xml = String::new();
        entry
            .read_to_string(&mut xml)
            .map_err(|e| format!("{path}: {e}"))?;
        if is_version {
            let version = parse_version(&xml).map_err(|e| format!("{path}: {e}"))?;
            if DecreeSubject::from_title(&version.title).is_some() {
                versions.push(version);
            }
        } else {
            let article = parse_article(&xml).map_err(|e| format!("{path}: {e}"))?;
            if DecreeSubject::from_title(&article.title).is_some_and(DecreeSubject::names_people) {
                articles.entry(article.text_id.clone()).or_default().push(article);
            }
        }
    }

    let mut decrees = Vec::new();
    for version in versions {
        let mut parts = articles.remove(&version.id).unwrap_or_default();
        let named = DecreeSubject::from_title(&version.title).is_some_and(DecreeSubject::names_people);
        if named && parts.is_empty() {
            continue;
        }
        // Les identifiants d'articles croissent dans l'ordre du texte.
        parts.sort_by(|a, b| a.id.cmp(&b.id));
        decrees.push(into_decree(version, parts)?);
    }
    Ok(decrees)
}

fn into_decree(version: TextVersion, articles: Vec<TextArticle>) -> Result<GovernmentDecree, String> {
    let context = version.id.clone();
    GovernmentDecree::new(
        version.id,
        version.nor,
        day(&version.signed_on)?,
        day(&version.published_on)?,
        version.title,
        articles
            .into_iter()
            .map(|article| article.content)
            .filter(|content| !content.is_empty())
            .collect(),
    )
    .map_err(|e| format!("{context}: {e}"))
}

fn day(raw: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|e| format!("date {raw:?}: {e}"))
}

fn parse_version(xml: &str) -> Result<TextVersion, String> {
    let mut version = TextVersion::default();
    walk(xml, |path, event| {
        let Piece::Text(text) = event else { return };
        let field = match path.last().map(String::as_str) {
            Some("ID") => &mut version.id,
            Some("NOR") => &mut version.nor,
            Some("TITREFULL") => &mut version.title,
            Some("DATE_TEXTE") => &mut version.signed_on,
            Some("DATE_PUBLI") => &mut version.published_on,
            _ => return,
        };
        field.push_str(text);
    })?;
    version.title = version.title.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(version)
}

fn parse_article(xml: &str) -> Result<TextArticle, String> {
    let mut article = TextArticle::default();
    let mut titled = false;
    walk(xml, |path, event| {
        let in_content = path.len() >= 3 && path[1] == "BLOC_TEXTUEL" && path[2] == "CONTENU";
        match event {
            Piece::Start(start) => match path.last().map(String::as_str) {
                Some("TEXTE") => {
                    if let Some(cid) = attribute(start, b"cid") {
                        article.text_id = cid;
                    }
                }
                // Le titre du JO vient en premier, celui de la version consolidee ensuite.
                Some("TITRE_TXT") => titled = !article.title.is_empty(),
                _ if in_content => article.content.push('\n'),
                _ => {}
            },
            Piece::Text(text) => match path.last().map(String::as_str) {
                Some("ID") if article.id.is_empty() => article.id.push_str(text),
                Some("TITRE_TXT") if !titled => article.title.push_str(text),
                _ if in_content => article.content.push_str(text),
                _ => {}
            },
        }
    })?;
    article.content = article
        .content
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    Ok(article)
}

enum Piece<'a> {
    Start(&'a BytesStart<'a>),
    Text(&'a str),
}

/// Parcourt le document en donnant a chaque balise ouvrante et a chaque texte
/// le chemin des balises ouvertes.
fn walk(xml: &str, mut visit: impl FnMut(&[String], Piece)) -> Result<(), String> {
    let mut reader = Reader::from_str(xml);
    let mut path: Vec<String> = Vec::new();
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(start) => {
                path.push(name(&start));
                visit(&path, Piece::Start(&start));
            }
            Event::Empty(start) => {
                path.push(name(&start));
                visit(&path, Piece::Start(&start));
                path.pop();
            }
            Event::End(_) => {
                path.pop();
            }
            Event::Text(text) => {
                visit(&path, Piece::Text(&text.unescape().map_err(|e| e.to_string())?));
            }
            Event::CData(data) => {
                visit(&path, Piece::Text(&String::from_utf8_lossy(&data)));
            }
            Event::Eof => return Ok(()),
            _ => {}
        }
    }
}

fn name(start: &BytesStart) -> String {
    String::from_utf8_lossy(start.name().as_ref()).into_owned()
}

fn attribute(start: &BytesStart, key: &[u8]) -> Option<String> {
    start
        .attributes()
        .flatten()
        .find(|attribute| attribute.key.as_ref() == key)
        .and_then(|attribute| attribute.unescape_value().ok())
        .map(|value| value.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{write::GzEncoder, Compression};

    const TITLE: &str = "Décret du 7 novembre 2026 relatif à la composition du Gouvernement";

    fn version(id: &str, title: &str) -> (String, String) {
        (
            format!("20261108/jorf/global/texte/version/JORF/TEXT/{id}.xml"),
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><TEXTE_VERSION><META><META_COMMUN><ID>{id}</ID></META_COMMUN>
                <META_SPEC><META_TEXTE_CHRONICLE><CID>{id}</CID><NOR>HRUX2629898D</NOR><DATE_PUBLI>2026-11-08</DATE_PUBLI><DATE_TEXTE>2026-11-07</DATE_TEXTE></META_TEXTE_CHRONICLE>
                <META_TEXTE_VERSION><TITRE>Décret</TITRE><TITREFULL>{title}</TITREFULL></META_TEXTE_VERSION></META_SPEC></META>
                <VISAS><CONTENU>Vu l&apos;article 8</CONTENU></VISAS></TEXTE_VERSION>"#
            ),
        )
    }

    fn article(id: &str, text_id: &str, title: &str, content: &str) -> (String, String) {
        (
            format!("20261108/jorf/global/article/JORF/ARTI/{id}.xml"),
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><ARTICLE><META><META_COMMUN><ID>{id}</ID></META_COMMUN></META>
                <CONTEXTE><TEXTE cid="{text_id}" nor="HRUX2629898D"><TITRE_TXT id_txt="{text_id}">{title}</TITRE_TXT><TITRE_TXT id_txt="LEGITEXT1">{title}</TITRE_TXT></TEXTE></CONTEXTE>
                <SM><CONTENU/></SM><BLOC_TEXTUEL><CONTENU>{content}</CONTENU></BLOC_TEXTUEL></ARTICLE>"#
            ),
        )
    }

    fn archive(files: &[(String, String)]) -> Vec<u8> {
        let mut builder = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
        for (path, xml) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(xml.len() as u64);
            header.set_mode(0o644);
            builder.append_data(&mut header, path, xml.as_bytes()).unwrap();
        }
        builder.into_inner().unwrap().finish().unwrap()
    }

    #[test]
    fn a_decree_is_read_with_its_articles_in_order_and_word_for_word() {
        let id = "JORFTEXT000055070176";
        let files = [
            article("JORFARTI2", id, TITLE, "<p><br/>Le présent décret sera publié.</p>"),
            version(id, TITLE),
            article("JORFARTI1", id, TITLE, "<p><br/>Sont nommés :</p><p><br/>M. A &amp; B ;<br/>Mme C.</p>"),
        ];

        let decrees = read_archive(&archive(&files)).unwrap();

        assert_eq!(decrees.len(), 1);
        assert_eq!(decrees[0].nor(), "HRUX2629898D");
        assert_eq!(decrees[0].title(), TITLE);
        assert_eq!(decrees[0].published_on().to_string(), "2026-11-08");
        assert_eq!(
            decrees[0].articles(),
            ["Sont nommés :\nM. A & B ;\nMme C.", "Le présent décret sera publié."]
        );
    }

    #[test]
    fn a_text_foreign_to_the_government_is_ignored() {
        let title = "Arrêté du 7 novembre 2026 portant ouverture d'un concours";
        let files = [
            version("JORFTEXT1", title),
            article("JORFARTI1", "JORFTEXT1", title, "<p>Texte</p>"),
        ];

        assert_eq!(read_archive(&archive(&files)).unwrap(), vec![]);
    }

    #[test]
    fn a_republished_header_without_its_articles_does_not_replace_the_decree() {
        assert_eq!(read_archive(&archive(&[version("JORFTEXT1", TITLE)])).unwrap(), vec![]);
    }

    #[test]
    fn an_attributions_decree_is_kept_on_its_title_alone() {
        let title = "Décret n° 2026-1 du 7 novembre 2026 relatif aux attributions du ministre de la culture";
        let files = [
            version("JORFTEXT1", title),
            article("JORFARTI1", "JORFTEXT1", title, "<p>Le ministre prépare…</p>"),
        ];

        let decrees = read_archive(&archive(&files)).unwrap();

        assert_eq!(decrees.len(), 1);
        assert!(decrees[0].articles().is_empty());
    }

    #[test]
    fn an_unreadable_archive_is_an_error_not_an_empty_edition() {
        assert!(read_archive(b"<html>indisponible</html>").is_err());
    }
}
