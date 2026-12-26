//! Decrets du Journal officiel relatifs au Gouvernement.
//!
//! Un decret est conserve tel que publie : numero NOR, dates de signature et de
//! parution, titre et articles mot pour mot. Son rattachement a un mandat est
//! calcule dans `government.rs`, jamais stocke.

use chrono::NaiveDate;

use super::deputy_roster::sort_key;

/// Fiche publique d'un texte du JO sur Legifrance.
const PUBLIC_URL_PREFIX: &str = "https://www.legifrance.gouv.fr/jorf/id/";
const TEXT_ID_PREFIX: &str = "JORFTEXT";
/// « auprès du ministre… » : introduit le ministre de rattachement.
const ATTACHED_TO: &str = "aupres";
/// Mots sans valeur pour reconnaitre une fonction.
const LINKING_WORDS: [&str; 9] = ["de", "du", "des", "la", "le", "les", "l", "d", "et"];
/// Personnes que l'Assemblee et le Journal officiel ne nomment pas pareil,
/// verifiees une a une : nom de l'Assemblee, puis nom du decret.
const JOURNAL_NAMES: [(&str, &str); 1] = [
    // Decret du 8 fevrier 2024 (HRUX2404070D), secretaire d'Etat a la ville.
    ("sabrina roubache", "sabrina agresti roubache"),
];
/// « est nomme », « est nommee », « sont nommes » : formes de comparaison.
const APPOINTMENT_WORDS: [&str; 4] = ["nomme", "nommee", "nommes", "nommees"];

/// Civilites precedant un nom dans les articles.
const CIVILITIES: [&str; 2] = ["M.", "Mme"];

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GovernmentDecreeError {
    #[error("decree id must start with JORFTEXT, got {0:?}")]
    InvalidId(String),
    #[error("decree NOR must not be empty")]
    EmptyNor,
    #[error("decree naming people has no article")]
    NoArticle,
    #[error("title is not one of a government decree: {0:?}")]
    UnrelatedTitle(String),
    #[error("decree published on {published_on} before its signature on {signed_on}")]
    PublishedBeforeSignature {
        signed_on: NaiveDate,
        published_on: NaiveDate,
    },
}

/// Objet d'un decret, lu dans son titre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecreeSubject {
    /// « portant nomination du Premier ministre ».
    PrimeMinister,
    /// « relatif a la composition du Gouvernement » : nominations et fins de
    /// fonctions individuelles.
    Composition,
    /// « relatif a la cessation des fonctions du Gouvernement ».
    Cessation,
    /// « relatif aux attributions du ministre… ».
    Attributions,
}

impl DecreeSubject {
    /// `None` pour tout titre etranger au Gouvernement, y compris celui d'un
    /// decret qui ne fait que modifier ou appliquer l'un de ces textes.
    pub fn from_title(title: &str) -> Option<Self> {
        let (_, object) = split_title(title)?;
        let object = comparable(object);
        if object == "portant nomination du premier ministre" {
            Some(Self::PrimeMinister)
        } else if object == "relatif a la composition du gouvernement" {
            Some(Self::Composition)
        } else if object == "relatif a la cessation des fonctions du gouvernement" {
            Some(Self::Cessation)
        } else if is_attributions(&object) {
            Some(Self::Attributions)
        } else {
            None
        }
    }

    /// Les articles citent des personnes : ce sont eux qui les rattachent.
    pub fn names_people(self) -> bool {
        self != Self::Attributions
    }
}

/// Decret relatif au Gouvernement, tel que publie au Journal officiel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernmentDecree {
    id: String,
    nor: String,
    signed_on: NaiveDate,
    published_on: NaiveDate,
    title: String,
    subject: DecreeSubject,
    articles: Vec<String>,
    /// Articles sous leur forme de comparaison, calculee une fois : chaque
    /// mandat est confronte a chaque decret.
    comparable_articles: Vec<String>,
    /// Fonction visee par un decret d'attributions, calculee une fois.
    attributed_function: Option<Vec<String>>,
}

impl GovernmentDecree {
    pub fn new(
        id: String,
        nor: String,
        signed_on: NaiveDate,
        published_on: NaiveDate,
        title: String,
        articles: Vec<String>,
    ) -> Result<Self, GovernmentDecreeError> {
        let digits = id.strip_prefix(TEXT_ID_PREFIX).unwrap_or_default();
        if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
            return Err(GovernmentDecreeError::InvalidId(id));
        }
        if nor.trim().is_empty() {
            return Err(GovernmentDecreeError::EmptyNor);
        }
        if published_on < signed_on {
            return Err(GovernmentDecreeError::PublishedBeforeSignature {
                signed_on,
                published_on,
            });
        }
        let subject = DecreeSubject::from_title(&title)
            .ok_or_else(|| GovernmentDecreeError::UnrelatedTitle(title.clone()))?;
        // Un decret d'attributions se rattache par son titre seul.
        if articles.is_empty() && subject.names_people() {
            return Err(GovernmentDecreeError::NoArticle);
        }
        Ok(Self {
            comparable_articles: articles.iter().map(|article| comparable(article)).collect(),
            attributed_function: attributed_function(subject, &title),
            id,
            nor,
            signed_on,
            published_on,
            title,
            subject,
            articles,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn nor(&self) -> &str {
        &self.nor
    }

    pub fn signed_on(&self) -> NaiveDate {
        self.signed_on
    }

    pub fn published_on(&self) -> NaiveDate {
        self.published_on
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn subject(&self) -> DecreeSubject {
        self.subject
    }

    pub fn articles(&self) -> &[String] {
        &self.articles
    }

    /// Un article de nomination cite la personne, prenom et nom.
    pub fn appoints(&self, first_name: &str, last_name: &str) -> bool {
        matches!(self.subject, DecreeSubject::PrimeMinister | DecreeSubject::Composition)
            && self.comparable_articles.iter().any(|article| {
                is_appointment(article) && names(article, first_name, last_name)
            })
    }

    /// Personnes nommees par ce decret, telles que le Journal officiel les ecrit.
    /// Seul un nom en tete de passage compte : « en remplacement de M. X » cite
    /// une personne sans la nommer.
    pub fn appointees(&self) -> Vec<&str> {
        if !matches!(self.subject, DecreeSubject::PrimeMinister | DecreeSubject::Composition) {
            return Vec::new();
        }
        self.articles
            .iter()
            .zip(&self.comparable_articles)
            .filter(|(_, comparable)| is_appointment(comparable))
            .flat_map(|(article, _)| article.split(['\n', ';', ':']))
            .filter_map(person_opening)
            .collect()
    }

    /// Un article cite la personne, pour la nommer ou mettre fin a ses fonctions.
    pub fn concerns(&self, first_name: &str, last_name: &str) -> bool {
        matches!(self.subject, DecreeSubject::PrimeMinister | DecreeSubject::Composition)
            && self
                .comparable_articles
                .iter()
                .any(|article| names(article, first_name, last_name))
    }

    /// Fonction confiee a la personne par un decret de composition, en mots
    /// comparables a ceux de `attributed_function`. Le decret la compose de
    /// trois morceaux : le rang en tete d'article, le ministre de rattachement
    /// en tete de liste, et ce qui suit le nom.
    pub fn function_of(&self, first_name: &str, last_name: &str) -> Option<Vec<String>> {
        if self.subject != DecreeSubject::Composition {
            return None;
        }
        person_forms(first_name, last_name)
            .iter()
            .map(|person| function_words(person))
            .find_map(|person| {
                self.articles
                    .iter()
                    .find_map(|article| function_in(article, &person))
            })
    }

    /// Fonction visee par un decret d'attributions, lue dans son titre.
    pub fn attributed_function(&self) -> Option<&[String]> {
        self.attributed_function.as_deref()
    }

    /// Page du decret sur Legifrance.
    pub fn url(&self) -> String {
        format!("{PUBLIC_URL_PREFIX}{}", self.id)
    }
}

/// « Decret du 7 novembre 2026 », puis l'objet du decret.
fn split_title(title: &str) -> Option<(&str, &str)> {
    let at = [" portant ", " relatif "]
        .iter()
        .filter_map(|marker| title.find(marker))
        .min()?;
    title
        .starts_with("Décret")
        .then(|| (&title[..at], &title[at + 1..]))
}

/// Forme de comparaison d'un nom ou d'une fonction : ni casse, ni accents, ni
/// ponctuation. Le JO et l'Assemblee n'ecrivent pas les noms de la meme facon
/// (« Laurent NUNEZ », « Édouard » et « Edouard »).
pub(super) fn comparable(text: &str) -> String {
    sort_key(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_appointment(comparable_article: &str) -> bool {
    comparable_article.split(' ').any(|word| APPOINTMENT_WORDS.contains(&word))
}

/// Nom qui suit la civilite en tete d'un passage : « Mme Anne DURAND, chargee
/// de… », « M. Paul MARTIN est nomme… ».
fn person_opening(passage: &str) -> Option<&str> {
    let passage = passage.trim();
    let named = CIVILITIES.iter().find_map(|civility| passage.strip_prefix(civility))?;
    let name = named.split([',', '.']).next()?;
    let name = name.split_once(" est ").map_or(name, |(name, _)| name).trim();
    (!name.is_empty()).then_some(name)
}

/// Le nom ecrit au Journal officiel est celui de la personne que l'Assemblee
/// publie.
pub(super) fn is_same_person(journal_name: &str, first_name: &str, last_name: &str) -> bool {
    names(&comparable(journal_name), first_name, last_name)
}

/// `name` est le nom complet de la personne, ni plus ni moins : un nom contenu
/// dans un texte ne suffit pas.
pub(super) fn is_same_full_name(name: &str, first_name: &str, last_name: &str) -> bool {
    person_forms(first_name, last_name).contains(&comparable(name))
}

/// Prenom et nom complets, sur des mots entiers.
fn names(comparable_article: &str, first_name: &str, last_name: &str) -> bool {
    person_forms(first_name, last_name)
        .iter()
        .any(|person| format!(" {comparable_article} ").contains(&format!(" {person} ")))
}

/// Nom publie par l'Assemblee, et la forme du Journal officiel quand elle est
/// connue pour differer.
fn person_forms(first_name: &str, last_name: &str) -> Vec<String> {
    let person = comparable(&format!("{first_name} {last_name}"));
    let mut forms: Vec<String> = JOURNAL_NAMES
        .iter()
        .filter(|(assembly, _)| *assembly == person)
        .map(|(_, journal)| journal.to_string())
        .collect();
    if !person.is_empty() {
        forms.push(person);
    }
    forms
}

fn function_in(article: &str, person: &[String]) -> Option<Vec<String>> {
    let mut rank: Vec<String> = Vec::new();
    let mut attached_to: Vec<String> = Vec::new();
    let mut function: Vec<String> = Vec::new();
    let mut appoints = false;
    for passage in article.lines().flat_map(|line| line.split(';')) {
        let words = function_words(passage);
        let Some(rest) = words_after(&words, person) else {
            if let Some(at) = words.iter().position(|word| word == "nomme") {
                appoints = true;
                rank = until_council(&words[at + 1..]).to_vec();
                attached_to.clear();
            } else if words.first().is_some_and(|word| word == ATTACHED_TO) {
                attached_to = words;
            }
            continue;
        };
        if let [est, nomme, full @ ..] = rest {
            if est == "est" && nomme == "nomme" {
                return Some(until_council(full).to_vec());
            }
        }
        if !appoints {
            continue;
        }
        let own_rank = rank_len(rest);
        if own_rank > 0 {
            function.extend_from_slice(&rest[..own_rank]);
        } else if function.is_empty() {
            function.extend_from_slice(&rank);
        }
        function.extend_from_slice(&attached_to);
        function.extend_from_slice(&rest[own_rank..]);
    }
    (!function.is_empty()).then_some(function)
}

/// « relatif aux attributions » d'un membre du Gouvernement, et de lui seul :
/// ni d'un secretaire general, ni « des ministres » en general.
fn is_attributions(comparable_object: &str) -> bool {
    ["du ", "de la "]
        .iter()
        .find_map(|article| {
            comparable_object
                .strip_prefix("relatif aux attributions ")?
                .strip_prefix(article)
        })
        .is_some_and(|function| {
            ["ministre", "garde des sceaux", "secretaire d etat"]
                .iter()
                .any(|rank| function.starts_with(rank))
        })
}

fn attributed_function(subject: DecreeSubject, title: &str) -> Option<Vec<String>> {
    if subject != DecreeSubject::Attributions {
        return None;
    }
    let words = function_words(title);
    let at = words.iter().position(|word| word == "attribution")?;
    Some(words[at + 1..].to_vec())
}

/// Mots d'une fonction, comparables entre un decret de composition et le titre
/// d'un decret d'attributions : ni accords, ni articles. Les deux textes
/// ecrivent « des solidarites » et « de la solidarite », « chargée » et
/// « chargé » pour la meme fonction.
fn function_words(text: &str) -> Vec<String> {
    comparable(text)
        .split(' ')
        .filter(|word| !word.is_empty() && !LINKING_WORDS.contains(word))
        .map(|word| {
            let invariable = word.len() <= 3 || word == ATTACHED_TO;
            let singular = if invariable { word } else { word.trim_end_matches('s') };
            singular
                .strip_suffix("ee")
                .map_or_else(|| singular.to_string(), |stem| format!("{stem}e"))
        })
        .collect()
}

/// Mots qui suivent la personne, `None` si le passage ne la cite pas.
fn words_after<'a>(words: &'a [String], person: &[String]) -> Option<&'a [String]> {
    if person.is_empty() {
        return None;
    }
    words
        .windows(person.len())
        .position(|window| window == person)
        .map(|at| &words[at + person.len()..])
}

/// Une fonction s'arrete la ou commence « et participe au conseil des ministres ».
fn until_council(words: &[String]) -> &[String] {
    let end = words
        .iter()
        .position(|word| word.starts_with("participe"))
        .unwrap_or(words.len());
    &words[..end]
}

/// Mots formant le rang en tete d'une fonction : « ministre », « ministre
/// délégué », « secrétaire d'État ».
fn rank_len(function: &[String]) -> usize {
    let second = function.get(1).map(String::as_str);
    match function.first().map(String::as_str) {
        Some("ministre") if second == Some("delegue") => 2,
        Some("secretaire") if second == Some("etat") => 2,
        Some("ministre" | "garde") => 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
    }

    fn decree(title: &str, articles: &[&str]) -> GovernmentDecree {
        GovernmentDecree::new(
            "JORFTEXT000055070176".to_string(),
            "HRUX2629898D".to_string(),
            day(7),
            day(8),
            title.to_string(),
            articles.iter().map(|a| a.to_string()).collect(),
        )
        .unwrap()
    }

    fn composition(articles: &[&str]) -> GovernmentDecree {
        decree("Décret du 7 novembre 2026 relatif à la composition du Gouvernement", articles)
    }

    fn attributions(function: &str) -> Vec<String> {
        decree(
            &format!("Décret n° 2026-1070 du 7 novembre 2026 relatif aux attributions {function}"),
            &[],
        )
        .attributed_function()
        .unwrap()
        .to_vec()
    }

    #[test]
    fn the_subject_is_read_from_the_title() {
        let subject = DecreeSubject::from_title;
        assert_eq!(
            subject("Décret du 10 octobre 2025 portant nomination du Premier ministre"),
            Some(DecreeSubject::PrimeMinister)
        );
        assert_eq!(
            subject("Décret du 6 octobre 2025 relatif à la cessation des fonctions du Gouvernement"),
            Some(DecreeSubject::Cessation)
        );
        assert_eq!(
            subject("Décret n° 2024-36 du 24 janvier 2024 relatif aux attributions du garde des sceaux, ministre de la justice"),
            Some(DecreeSubject::Attributions)
        );
    }

    #[test]
    fn a_text_that_only_resembles_a_government_decree_is_refused() {
        for title in [
            "Décret n° 59-178 du 22 janvier 1959 relatif aux attributions des ministres",
            "Décret n° 2010-444 du 30 avril 2010 relatif aux attributions du secrétaire général du ministère de l'économie",
            "Décret n° 2020-1293 du 23 octobre 2020 pris en application de l'article 2-1 du décret n° 59-178 du 22 janvier 1959 relatif aux attributions des ministres",
            "Arrêté du 7 novembre 2026 relatif à la composition du Gouvernement",
        ] {
            assert_eq!(DecreeSubject::from_title(title), None, "{title}");
        }
    }

    #[test]
    fn a_decree_naming_people_needs_its_articles() {
        let result = GovernmentDecree::new(
            "JORFTEXT1".to_string(),
            "HRUX1D".to_string(),
            day(7),
            day(8),
            "Décret du 7 novembre 2026 relatif à la composition du Gouvernement".to_string(),
            vec![],
        );

        assert_eq!(result, Err(GovernmentDecreeError::NoArticle));
    }

    #[test]
    fn an_id_that_is_not_a_journal_text_is_refused() {
        let result = GovernmentDecree::new(
            "LEGITEXT000053588572".to_string(),
            "HRUX1D".to_string(),
            day(7),
            day(8),
            "Décret du 7 novembre 2026 relatif à la composition du Gouvernement".to_string(),
            vec!["article".to_string()],
        );

        assert!(matches!(result, Err(GovernmentDecreeError::InvalidId(_))));
    }

    #[test]
    fn a_person_is_recognized_without_case_nor_accents() {
        let decree = composition(&["M. Edouard GEFFRAY est nommé ministre de l'éducation nationale."]);

        assert!(decree.appoints("Édouard", "Geffray"));
        assert!(!decree.appoints("Édouard", "Geff"));
        assert!(!decree.appoints("", ""));
    }

    #[test]
    fn a_dismissal_concerns_a_person_without_appointing_them() {
        let decree = composition(&["Il est mis fin aux fonctions de M. Michel FOURNIER, ministre délégué."]);

        assert!(!decree.appoints("Michel", "Fournier"));
        assert!(decree.concerns("Michel", "Fournier"));
    }

    #[test]
    fn a_function_named_after_the_person_matches_its_attributions() {
        let decree = composition(&[
            "Sont nommés ministres :\nM. Gérald DARMANIN, garde des sceaux, ministre de la justice ;\nMme Rachida DATI, ministre de la culture ;",
        ]);

        assert_eq!(
            decree.function_of("Gérald", "Darmanin"),
            Some(attributions("du garde des sceaux, ministre de la justice"))
        );
        assert_eq!(
            decree.function_of("Rachida", "Dati"),
            Some(attributions("du ministre de la culture"))
        );
    }

    #[test]
    fn a_delegate_function_joins_the_rank_the_attachment_and_the_charge() {
        let decree = composition(&[
            "Sont nommés ministres délégués et participent au conseil des ministres :\n- auprès du ministre de l'intérieur :\nM. Jean-Didier BERGER ;\nMme Marie-Pierre VEDRENNE, chargée de la citoyenneté ;",
        ]);

        assert_eq!(
            decree.function_of("Jean-Didier", "Berger"),
            Some(attributions("du ministre délégué auprès du ministre de l'intérieur"))
        );
        assert_eq!(
            decree.function_of("Marie-Pierre", "Vedrenne"),
            Some(attributions("de la ministre déléguée auprès du ministre de l'intérieur, chargée de la citoyenneté"))
        );
    }

    #[test]
    fn a_rank_written_after_the_name_replaces_the_one_of_the_article() {
        let decree = composition(&[
            "Sont nommés et participent au conseil des ministres :\n- Auprès de la ministre du travail, de la santé, de la solidarité et des familles :\nM. Yannick NEUDER, ministre chargé de la santé et de l'accès aux soins ;",
        ]);

        assert_eq!(
            decree.function_of("Yannick", "Neuder"),
            Some(attributions("du ministre auprès de la ministre du travail, de la santé, des solidarités et des familles, chargé de la santé et de l'accès aux soins"))
        );
    }

    #[test]
    fn a_single_appointment_stops_before_the_council_of_ministers() {
        let decree = composition(&[
            "M. Arnaud VIALA est nommé ministre délégué auprès de la ministre des transports, chargé de la ruralité et participe au conseil des ministres.",
        ]);

        assert_eq!(
            decree.function_of("Arnaud", "Viala"),
            Some(attributions("du ministre délégué auprès de la ministre des transports, chargé de la ruralité"))
        );
    }

    #[test]
    fn the_public_url_leads_to_the_decree() {
        assert_eq!(
            composition(&["article"]).url(),
            "https://www.legifrance.gouv.fr/jorf/id/JORFTEXT000055070176"
        );
    }

    #[test]
    fn appointees_are_the_people_opening_a_line_of_an_appointing_article() {
        let decree = composition(&[
            "Il est mis fin aux fonctions de Mme Anne DURAND.",
            "M. Arnaud VIALA est nommé ministre délégué, en remplacement de M. Paul MARTIN.",
            "Sont nommés ministres délégués :\nAuprès de la ministre de la santé :\nMme Zoé LE\u{a0}GALL-D'ARC, chargée de l'autonomie ;\nM. Éric PETIT.",
            "Est nommée secrétaire d'Etat : Mme Léa ROUX, chargée du numérique.",
        ]);

        assert_eq!(
            decree.appointees(),
            ["Arnaud VIALA", "Zoé LE\u{a0}GALL-D'ARC", "Éric PETIT", "Léa ROUX"]
        );
    }

    #[test]
    fn a_resignation_decree_appoints_no_one() {
        let decree = decree(
            "Décret du 7 novembre 2026 relatif à la cessation des fonctions du Gouvernement",
            &["Il est mis fin aux fonctions de M. Paul MARTIN, nommé Premier ministre."],
        );

        assert!(decree.appointees().is_empty());
    }
}
