//! Réglages du processus lus dans l'environnement : plafonds des
//! rafraîchissements et origines CORS. Racine de composition, partagée par
//! l'api et les binaires.

/// Objets rattachés par rafraîchissement quand la variable n'est pas posée.
const THEME_BATCH_DEFAULT: i64 = 100;
/// Plafond accepté pour `THEME_BATCH_PER_REFRESH`.
const THEME_BATCH_MAX: i64 = 2_000;
/// Amendements écrits par rafraîchissement quand la variable n'est pas posée.
const AMENDMENT_BATCH_DEFAULT: usize = 40_000;
/// Synthèses générées par rafraîchissement quand la variable n'est pas posée.
const DOSSIER_SUMMARY_BATCH_DEFAULT: usize = 10;
/// Bornes acceptées pour `DOSSIER_SUMMARY_BATCH_PER_REFRESH`.
const DOSSIER_SUMMARY_BATCH_MIN: usize = 1;
const DOSSIER_SUMMARY_BATCH_MAX: usize = 100;
/// Dossiers dont les textes sont lus par rafraîchissement quand la variable
/// n'est pas posée.
const TEXT_BRIEF_DOSSIERS_DEFAULT: usize = 5;
/// Bornes acceptées pour `TEXT_BRIEF_DOSSIERS_PER_REFRESH`.
const TEXT_BRIEF_DOSSIERS_MIN: usize = 1;
const TEXT_BRIEF_DOSSIERS_MAX: usize = 50;

/// Objets soumis au rattachement thematique a chaque rafraichissement.
///
/// Plafond, pas objectif: le reliquat est repris au rafraichissement suivant
/// (RM-14). Les 322 textes de la legislature sont rattrapes en quelques passes,
/// et un rafraichissement de routine n'en trouve qu'une poignee de nouveaux.
/// `THEME_BATCH_PER_REFRESH=0` suspend la categorisation sans toucher au reste.
pub fn theme_batch_per_refresh() -> i64 {
    std::env::var("THEME_BATCH_PER_REFRESH")
        .ok()
        .and_then(|raw| raw.trim().parse::<i64>().ok())
        .unwrap_or(THEME_BATCH_DEFAULT)
        .clamp(0, THEME_BATCH_MAX)
}

/// Amendements ecrits a chaque rafraichissement.
///
/// Plafond, pas objectif: le reliquat est repris a la passe suivante. La
/// legislature en compte plusieurs centaines de milliers, et la fenetre du
/// timer d'ingestion est de deux heures: sans borne, une passe la deborderait.
/// `AMENDMENT_BATCH_PER_REFRESH=0` leve la borne, pour un premier chargement
/// lance a la main hors cadence.
pub fn amendment_batch_per_refresh() -> usize {
    std::env::var("AMENDMENT_BATCH_PER_REFRESH")
        .ok()
        .and_then(|raw| raw.trim().parse::<usize>().ok())
        .unwrap_or(AMENDMENT_BATCH_DEFAULT)
}

pub fn dossier_summary_batch_per_refresh() -> usize {
    std::env::var("DOSSIER_SUMMARY_BATCH_PER_REFRESH")
        .ok()
        .and_then(|raw| raw.parse().ok())
        .unwrap_or(DOSSIER_SUMMARY_BATCH_DEFAULT)
        .clamp(DOSSIER_SUMMARY_BATCH_MIN, DOSSIER_SUMMARY_BATCH_MAX)
}

/// Dossiers votés dont les textes sont lus à chaque rafraîchissement
/// (SPEC-en-bref RM-15).
///
/// Plafond, pas objectif : les dossiers restants sont repris à la passe
/// suivante. Chaque version lue coûte un téléchargement du texte intégral, et
/// le projet de loi de finances pèse plusieurs mégaoctets. Absent ou illisible :
/// 5 ; borné à 1..=50.
pub fn text_brief_dossiers_per_refresh() -> usize {
    parse_text_brief_dossiers(
        std::env::var("TEXT_BRIEF_DOSSIERS_PER_REFRESH")
            .ok()
            .as_deref(),
    )
}

fn parse_text_brief_dossiers(raw: Option<&str>) -> usize {
    raw.and_then(|value| value.trim().parse::<usize>().ok())
        .unwrap_or(TEXT_BRIEF_DOSSIERS_DEFAULT)
        .clamp(TEXT_BRIEF_DOSSIERS_MIN, TEXT_BRIEF_DOSSIERS_MAX)
}

/// Adresse publique de signalement : `CONTACT_EMAIL`. Absente ou mal formee,
/// aucune.
pub fn contact_email() -> Option<String> {
    parse_contact_email(std::env::var("CONTACT_EMAIL").ok().as_deref())
}

fn parse_contact_email(raw: Option<&str>) -> Option<String> {
    let address = raw?.trim();
    let (local, domain) = address.split_once('@')?;
    let readable = !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && !address.contains(char::is_whitespace);
    readable.then(|| address.to_string())
}

/// Origines tierces autorisees par CORS: `ALLOWED_ORIGINS`, liste separee par
/// des virgules. Absente ou vide, aucune.
pub fn allowed_origins() -> Vec<String> {
    parse_origin_list(&std::env::var("ALLOWED_ORIGINS").unwrap_or_default())
}

fn parse_origin_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins_are_trimmed_and_blanks_dropped() {
        let origins = parse_origin_list(" https://a.example , ,https://b.example,");

        assert_eq!(origins, vec!["https://a.example", "https://b.example"]);
    }

    #[test]
    fn an_empty_list_allows_no_origin() {
        assert!(parse_origin_list("").is_empty());
    }

    // [RM CONDAMNATIONS/RM-07]
    #[test]
    fn ignores_a_blank_or_malformed_contact_address() {
        assert_eq!(
            parse_contact_email(Some(" contact@example.org ")),
            Some("contact@example.org".to_string())
        );
        for raw in [
            "",
            "   ",
            "contact",
            "@example.org",
            "contact@",
            "con tact@example.org",
            "contact@@example.org",
        ] {
            assert_eq!(parse_contact_email(Some(raw)), None, "adresse : {raw:?}");
        }
        assert_eq!(parse_contact_email(None), None);
    }

    #[test]
    fn text_brief_cap_defaults_to_five_when_absent_or_unreadable() {
        assert_eq!(parse_text_brief_dossiers(None), 5);
        assert_eq!(parse_text_brief_dossiers(Some("beaucoup")), 5);
        assert_eq!(parse_text_brief_dossiers(Some("")), 5);
    }

    #[test]
    fn text_brief_cap_is_trimmed_and_kept_within_bounds() {
        assert_eq!(parse_text_brief_dossiers(Some(" 8 ")), 8);
        assert_eq!(parse_text_brief_dossiers(Some("0")), 1);
        assert_eq!(parse_text_brief_dossiers(Some("500")), 50);
    }
}
