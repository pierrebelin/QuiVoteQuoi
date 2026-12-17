//! Lecture de la composition des gouvernements dans l'open data de l'Assemblee.
//!
//! Le jeu publie un organe par gouvernement (`GOUVERNEMENT`), un organe par
//! poste (`MINISTERE`, rattache a son gouvernement) et un mandat par membre.
//! Les libelles, les rangs et les dates sont lus tels quels : rien n'est
//! deduit d'un autre champ, et le jeu ne porte aucun decret.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde::Deserialize;

use super::actor_parsing::{
    parse_date, text, RawOrganeWrapper, RawText, RawUid, MINISTRY_MANDATE_CODE,
};
use super::parsing::SingleOrVec;
use crate::domain::actor::{ActorUid, MembershipPeriod, MembershipQuality};
use crate::domain::government::{Government, GovernmentMember, GovernmentUid, Office, OfficeUid};

pub const GOVERNMENT_ORGANE_CODE: &str = "GOUVERNEMENT";
/// Organe d'un poste occupé par un membre du Gouvernement.
pub const OFFICE_ORGANE_CODE: &str = "MINISTERE";

/// Qualite des mandats de mission confies a un parlementaire par un membre du
/// Gouvernement. Ils portent le meme type de mandat qu'un membre, sans en etre
/// un : un mandat de mission n'est jamais retenu.
pub const MISSION_QUALITY_CODE: &str = "en mission";

#[derive(Deserialize)]
struct ActorWrapper {
    acteur: Actor,
}

#[derive(Deserialize)]
struct Actor {
    uid: RawUid,
    mandats: Option<Mandats>,
}

#[derive(Deserialize)]
struct Mandats {
    mandat: SingleOrVec<Mandat>,
}

#[derive(Deserialize)]
struct Mandat {
    uid: String,
    #[serde(rename = "typeOrgane")]
    type_organe: Option<String>,
    #[serde(rename = "dateDebut")]
    date_debut: Option<RawText>,
    #[serde(rename = "datePublication")]
    date_publication: Option<RawText>,
    #[serde(rename = "dateFin")]
    date_fin: Option<RawText>,
    preseance: Option<RawText>,
    #[serde(rename = "infosQualite")]
    infos_qualite: Option<Qualite>,
    organes: Option<Organes>,
}

#[derive(Deserialize)]
struct Qualite {
    #[serde(rename = "codeQualite")]
    code_qualite: Option<RawText>,
    /// Libelle accordé selon la personne ; la source écrit aussi `libQualiteSexe`.
    #[serde(rename = "libQualiteSex", alias = "libQualiteSexe")]
    lib_qualite_sex: Option<RawText>,
}

#[derive(Deserialize)]
struct Organes {
    #[serde(rename = "organeRef")]
    organe_ref: Option<SingleOrVec<String>>,
}

impl Organes {
    fn refs(&self) -> &[String] {
        match self.organe_ref.as_ref() {
            Some(SingleOrVec::Vec(v)) => v.as_slice(),
            Some(SingleOrVec::Single(s)) => std::slice::from_ref(&**s),
            None => &[],
        }
    }
}

fn nonblank(value: &Option<RawText>) -> Option<String> {
    text(value)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
}

fn precedence(value: &Option<RawText>) -> Option<u16> {
    text(value).and_then(|s| s.trim().parse().ok())
}

fn all<T>(value: &SingleOrVec<T>) -> &[T] {
    match value {
        SingleOrVec::Vec(v) => v.as_slice(),
        SingleOrVec::Single(s) => std::slice::from_ref(s.as_ref()),
    }
}

/// Gouvernement dont la periode atteint `opening` : en fonction ce jour-la ou
/// plus tard. `None` pour un autre type d'organe, un gouvernement anterieur
/// ou un gouvernement sans date de debut publiee.
pub fn parse_government(json: &str, opening: NaiveDate) -> Option<Government> {
    let organe = serde_json::from_str::<RawOrganeWrapper>(json).ok()?.organe;
    if organe.code_type.as_deref() != Some(GOVERNMENT_ORGANE_CODE) {
        return None;
    }
    let start = parse_date(organe.vie_mode.as_ref().and_then(|v| v.date_debut.as_deref()))?;
    let end = parse_date(organe.vie_mode.as_ref().and_then(|v| v.date_fin.as_deref()));
    if end.is_some_and(|end| end < opening) {
        return None;
    }
    Government::new(
        GovernmentUid::new(organe.uid).ok()?,
        nonblank(&organe.libelle_abrege).unwrap_or_default(),
        MembershipPeriod::new(start, end).ok()?,
    )
    .ok()
}

/// Poste rattache a l'un des gouvernements `governments`.
pub fn parse_office(json: &str, governments: &HashMap<String, Government>) -> Option<Office> {
    let organe = serde_json::from_str::<RawOrganeWrapper>(json).ok()?.organe;
    if organe.code_type.as_deref() != Some(OFFICE_ORGANE_CODE) {
        return None;
    }
    let parent = nonblank(&organe.organe_parent)?;
    governments.get(&parent)?;
    let start = parse_date(organe.vie_mode.as_ref().and_then(|v| v.date_debut.as_deref()))?;
    let end = parse_date(organe.vie_mode.as_ref().and_then(|v| v.date_fin.as_deref()));
    Office::new(
        OfficeUid::new(organe.uid).ok()?,
        GovernmentUid::new(parent).ok()?,
        nonblank(&organe.libelle)?,
        nonblank(&organe.libelle_abrege).unwrap_or_default(),
        precedence(&organe.preseance),
        MembershipPeriod::new(start, end).ok()?,
    )
    .ok()
}

#[derive(Default)]
pub struct ParsedGovernmentMembers {
    pub members: Vec<GovernmentMember>,
    /// Mandats de membre inutilisables a la source (poste inconnu, periode
    /// invalide, plusieurs postes publies sur un meme mandat).
    pub skipped: usize,
    /// Mandats de mission : lus, comptes, jamais retenus.
    pub missions: usize,
}

/// Mandats de membre du Gouvernement d'un acteur, sur les postes `offices`.
pub fn parse_government_members(
    json: &str,
    offices: &HashMap<String, Office>,
) -> ParsedGovernmentMembers {
    let mut parsed = ParsedGovernmentMembers::default();
    let Ok(wrapper) = serde_json::from_str::<ActorWrapper>(json) else {
        return parsed;
    };
    let Ok(actor_uid) = ActorUid::new(wrapper.acteur.uid.as_str().to_string()) else {
        return parsed;
    };
    let Some(mandats) = wrapper.acteur.mandats.as_ref() else {
        return parsed;
    };
    for mandat in all(&mandats.mandat) {
        if mandat.type_organe.as_deref() != Some(MINISTRY_MANDATE_CODE) {
            continue;
        }
        if is_mission(mandat) {
            parsed.missions += 1;
            continue;
        }
        match read_member(&actor_uid, mandat, offices) {
            Some(member) => parsed.members.push(member),
            None => {
                tracing::warn!(uid = %mandat.uid, "government membership skipped");
                parsed.skipped += 1;
            }
        }
    }
    parsed
}

fn is_mission(mandat: &Mandat) -> bool {
    mandat
        .infos_qualite
        .as_ref()
        .and_then(|q| text(&q.code_qualite))
        .is_some_and(|code| code.trim().eq_ignore_ascii_case(MISSION_QUALITY_CODE))
}

/// Un mandat, un poste : la source publie un seul poste par mandat de membre.
/// Plusieurs postes sur un meme mandat ne sont pas tronques en un seul : le
/// mandat est compte comme inutilisable.
fn read_member(
    actor_uid: &ActorUid,
    mandat: &Mandat,
    offices: &HashMap<String, Office>,
) -> Option<GovernmentMember> {
    let refs = mandat.organes.as_ref().map(Organes::refs).unwrap_or(&[]);
    if refs.len() != 1 {
        return None;
    }
    let office = offices.get(refs[0].as_str())?.clone();
    let qualite = mandat.infos_qualite.as_ref()?;
    let quality = MembershipQuality::new(nonblank(&qualite.code_qualite)?).ok()?;
    let label = nonblank(&qualite.lib_qualite_sex).unwrap_or_else(|| quality.as_str().to_string());
    let start = parse_date(text(&mandat.date_debut))?;
    let end = parse_date(text(&mandat.date_fin));
    GovernmentMember::new(
        mandat.uid.clone(),
        actor_uid.clone(),
        office,
        quality,
        label,
        precedence(&mandat.preseance),
        MembershipPeriod::new(start, end).ok()?,
        parse_date(text(&mandat.date_publication)),
    )
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn organe(code: &str, uid: &str, extra: &str) -> String {
        format!(r#"{{"organe":{{"uid":"{uid}","codeType":"{code}"{extra}}}}}"#)
    }

    fn government_json(uid: &str, name: &str, start: &str, end: Option<&str>) -> String {
        let end = end.map_or_else(|| r#""dateFin":null"#.to_string(), |d| format!(r#""dateFin":"{d}""#));
        organe(
            "GOUVERNEMENT",
            uid,
            &format!(r#","libelleAbrege":"{name}","viMoDe":{{"dateDebut":"{start}",{end}}}"#),
        )
    }

    fn office_json(uid: &str, parent: &str, label: &str, short: &str, precedence: &str) -> String {
        organe(
            "MINISTERE",
            uid,
            &format!(
                r#","libelle":"{label}","libelleAbrege":"{short}","organeParent":"{parent}","preseance":"{precedence}","viMoDe":{{"dateDebut":"2025-10-11","dateFin":null}}"#
            ),
        )
    }

    fn actor(mandats: &str) -> String {
        format!(
            r##"{{"acteur":{{"uid":{{"@xsi:type":"IdActeur_type","#text":"PA1"}},"mandats":{{"mandat":{mandats}}}}}}}"##
        )
    }

    fn mandate(uid: &str, extra: &str) -> String {
        dated_mandate(uid, "2025-10-13", "null", "30", extra)
    }

    /// `end` est du JSON brut : `null` ou une date entre guillemets.
    fn dated_mandate(uid: &str, start: &str, end: &str, precedence: &str, extra: &str) -> String {
        format!(
            r#"{{"uid":"{uid}","typeOrgane":"MINISTERE","dateDebut":"{start}","datePublication":"{start}","dateFin":{end},"preseance":"{precedence}"{extra}}}"#
        )
    }

    fn member_mandate(uid: &str, office: &str) -> String {
        mandate(
            uid,
            &format!(
                r#","infosQualite":{{"codeQualite":"Ministre d'État","libQualite":"Ministre d'État","libQualiteSex":"Ministre d'État, ministre"}},"organes":{{"organeRef":"{office}"}}"#
            ),
        )
    }

    fn governments(jsons: &[String]) -> HashMap<String, Government> {
        jsons
            .iter()
            .filter_map(|json| parse_government(json, day(2024, 7, 18)))
            .map(|g| (g.uid().as_str().to_string(), g))
            .collect()
    }

    fn offices(jsons: &[String], governments: &HashMap<String, Government>) -> HashMap<String, Office> {
        jsons
            .iter()
            .filter_map(|json| parse_office(json, governments))
            .map(|o| (o.uid().as_str().to_string(), o))
            .collect()
    }

    #[test]
    fn keeps_a_government_in_office_during_the_legislature_under_its_published_name() {
        let json = government_json("PO873634", "LECORNU II", "2025-10-11", None);
        let got = parse_government(&json, day(2024, 7, 18)).expect("government");

        assert_eq!(got.name(), "LECORNU II");
        assert_eq!(got.period().start(), day(2025, 10, 11));
        assert!(got.is_ongoing());
    }

    #[test]
    fn keeps_a_government_ended_after_the_legislature_opening() {
        let json = government_json("PO833673", "ATTAL", "2024-01-10", Some("2024-09-05"));
        assert!(parse_government(&json, day(2024, 7, 18)).is_some());
    }

    #[test]
    fn ignores_a_government_ended_before_the_legislature_opening() {
        let json = government_json("PO791579", "BORNE", "2022-05-17", Some("2024-01-09"));
        assert!(parse_government(&json, day(2024, 7, 18)).is_none());
    }

    #[test]
    fn ignores_an_organ_that_is_not_a_government_or_has_no_start_date() {
        let ministry = office_json("PO1", "PO873634", "Justice", "Justice", "20");
        assert!(parse_government(&ministry, day(2024, 7, 18)).is_none());

        let no_start = organe("GOUVERNEMENT", "PO2", r#","libelleAbrege":"X","viMoDe":{"dateDebut":null,"dateFin":null}"#);
        assert!(parse_government(&no_start, day(2024, 7, 18)).is_none());
    }

    #[test]
    fn reads_an_office_with_its_published_labels_rank_and_government() {
        let governments = governments(&[government_json("PO873634", "LECORNU II", "2025-10-11", None)]);
        let json = office_json(
            "PO873637",
            "PO873634",
            "Secrétariat d'État auprès du ministre de l'Europe et des affaires étrangères",
            "Europe",
            "50",
        );
        let got = parse_office(&json, &governments).expect("office");

        assert_eq!(got.government_uid().as_str(), "PO873634");
        assert_eq!(got.label(), "Secrétariat d'État auprès du ministre de l'Europe et des affaires étrangères");
        assert_eq!(got.short_label(), "Europe");
        assert_eq!(got.precedence(), Some(50));
        assert!(got.is_ongoing());
    }

    #[test]
    fn ignores_an_office_whose_government_is_out_of_scope() {
        let governments = governments(&[government_json("PO873634", "LECORNU II", "2025-10-11", None)]);
        let json = office_json("PO791770", "PO791579", "Justice", "Justice", "20");
        assert!(parse_office(&json, &governments).is_none());
    }

    #[test]
    fn reads_a_member_with_quality_label_and_publication_date_as_published() {
        let governments = governments(&[government_json("PO873634", "LECORNU II", "2025-10-11", None)]);
        let offices = offices(
            &[office_json("PO873637", "PO873634", "Europe et affaires étrangères", "Europe", "30")],
            &governments,
        );
        let parsed = parse_government_members(&actor(&format!("[{}]", member_mandate("PM873638", "PO873637"))), &offices);

        assert_eq!(parsed.skipped, 0);
        assert_eq!(parsed.members.len(), 1);
        let member = &parsed.members[0];
        assert_eq!(member.source_uid(), "PM873638");
        assert_eq!(member.actor_uid().as_str(), "PA1");
        assert_eq!(member.office().uid().as_str(), "PO873637");
        assert_eq!(member.quality().as_str(), "Ministre d'État");
        assert_eq!(member.label(), "Ministre d'État, ministre");
        assert_eq!(member.precedence(), Some(30));
        assert_eq!(member.period().start(), day(2025, 10, 13));
        assert_eq!(member.publication_date(), Some(day(2025, 10, 13)));
        assert!(member.is_ongoing());
    }

    #[test]
    fn falls_back_to_the_quality_code_when_the_source_publishes_no_accorded_label() {
        let governments = governments(&[government_json("PO873634", "LECORNU II", "2025-10-11", None)]);
        let offices = offices(
            &[office_json("PO873637", "PO873634", "Europe et affaires étrangères", "Europe", "30")],
            &governments,
        );
        let without_label = mandate(
            "PM1",
            r#","infosQualite":{"codeQualite":"Secrétaire d'État","libQualiteSex":{"@xsi:nil":"true"}},"organes":{"organeRef":"PO873637"}"#,
        );
        let parsed = parse_government_members(&actor(&format!("[{without_label}]")), &offices);

        assert_eq!(parsed.members.len(), 1);
        assert_eq!(parsed.members[0].label(), "Secrétaire d'État");
    }

    #[test]
    fn reads_the_accorded_label_written_with_a_final_e() {
        let governments = governments(&[government_json("PO847639", "BARNIER", "2024-09-06", Some("2024-12-13"))]);
        let offices = offices(
            &[office_json("PO847724", "PO847639", "Outre-mer", "Outre-mer", "40")],
            &governments,
        );
        let json = dated_mandate(
            "PM847773",
            "2024-09-22",
            r#""2024-12-13""#,
            "40",
            r#","infosQualite":{"codeQualite":"Ministre délégué","libQualite":"Ministre délégué","libQualiteSexe":"Ministre déléguée"},"organes":{"organeRef":"PO847724"}"#,
        );
        let parsed = parse_government_members(&actor(&format!("[{json}]")), &offices);

        assert_eq!(parsed.members.len(), 1);
        assert_eq!(parsed.members[0].label(), "Ministre déléguée");
        assert_eq!(parsed.members[0].period().end(), Some(day(2024, 12, 13)));
    }

    #[test]
    fn never_keeps_a_mission_mandate_as_a_government_member() {
        let governments = governments(&[government_json("PO873634", "LECORNU II", "2025-10-11", None)]);
        let offices = offices(
            &[office_json("PO873640", "PO873634", "PME, commerce, artisanat", "PME", "30")],
            &governments,
        );
        let mission = mandate(
            "PM880643",
            r#","legislature":"17","libelle":"La croissance des entreprises artisanales","infosQualite":{"codeQualite":"en mission","libQualiteSex":"en mission"},"organes":{"organeRef":"PO873640"}"#,
        );
        let member = member_mandate("PM880644", "PO873640");
        let parsed = parse_government_members(&actor(&format!("[{mission},{member}]")), &offices);

        assert_eq!(parsed.missions, 1);
        assert_eq!(parsed.skipped, 0);
        assert_eq!(parsed.members.len(), 1);
        assert_eq!(parsed.members[0].source_uid(), "PM880644");
    }

    #[test]
    fn skips_and_counts_a_mandate_whose_office_is_unknown() {
        let offices: HashMap<String, Office> = HashMap::new();
        let parsed = parse_government_members(&actor(&format!("[{}]", member_mandate("PM1", "PO999"))), &offices);

        assert!(parsed.members.is_empty());
        assert_eq!(parsed.skipped, 1);
    }

    #[test]
    fn skips_and_counts_a_mandate_published_with_several_offices() {
        let governments = governments(&[government_json("PO873634", "LECORNU II", "2025-10-11", None)]);
        let offices = offices(
            &[
                office_json("PO873637", "PO873634", "Europe et affaires étrangères", "Europe", "30"),
                office_json("PO873647", "PO873634", "Agriculture", "Agriculture", "30"),
            ],
            &governments,
        );
        let several = mandate(
            "PM2",
            r#","infosQualite":{"codeQualite":"Ministre","libQualiteSex":"Ministre"},"organes":{"organeRef":["PO873637","PO873647"]}"#,
        );
        let parsed = parse_government_members(&actor(&format!("[{several}]")), &offices);

        assert!(parsed.members.is_empty());
        assert_eq!(parsed.skipped, 1);
    }

    #[test]
    fn skips_and_counts_a_mandate_with_a_reversed_period() {
        let governments = governments(&[government_json("PO873634", "LECORNU II", "2025-10-11", None)]);
        let offices = offices(
            &[office_json("PO873637", "PO873634", "Europe et affaires étrangères", "Europe", "30")],
            &governments,
        );
        let reversed = dated_mandate(
            "PM3",
            "2025-10-13",
            r#""2025-10-01""#,
            "30",
            r#","infosQualite":{"codeQualite":"Ministre","libQualiteSex":"Ministre"},"organes":{"organeRef":"PO873637"}"#,
        );
        let parsed = parse_government_members(&actor(&format!("[{reversed}]")), &offices);

        assert!(parsed.members.is_empty());
        assert_eq!(parsed.skipped, 1);
    }

    #[test]
    fn reads_an_empty_mandate_list_without_error() {
        let parsed = parse_government_members(&actor("[]"), &HashMap::new());

        assert_eq!(parsed.members.len(), 0);
        assert_eq!(parsed.skipped, 0);
    }
}
