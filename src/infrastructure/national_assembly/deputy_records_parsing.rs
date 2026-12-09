//! Lecture des mandats de depute d'un acteur de l'open data de l'Assemblee.
//!
//! `SPEC-referentiel-deputes RM-01..RM-05, RM-08` : mandats de toutes les legislatures,
//! circonscription telle que publiee, prise de fonction, causes verbatim, suppleant, reprise.

use serde::Deserialize;

use super::actor_parsing::{
    parse_date, text, RawOrganeWrapper, RawOrganes, RawText, RawUid, ASSEMBLY_MANDATE_CODE,
};
use super::parsing::SingleOrVec;
use crate::domain::actor::{ActorUid, MembershipPeriod, MembershipQuality};
use crate::domain::deputy::{
    Body, BodyUid, Constituency, DeputyFunction, DeputyMandate, DeputyProfession, MandateUid, NewDeputyMandate,
    Profession, Substitute,
};

#[derive(Default)]
pub struct ParsedDeputyMandates {
    pub mandates: Vec<DeputyMandate>,
    pub skipped: usize,
}

#[derive(Deserialize)]
struct Wrapper {
    acteur: Actor,
}

#[derive(Deserialize)]
struct Actor {
    uid: RawUid,
    mandats: Option<Mandats>,
    profession: Option<RawProfession>,
}

#[derive(Deserialize)]
struct RawProfession {
    #[serde(rename = "libelleCourant")]
    libelle_courant: Option<RawText>,
    #[serde(rename = "socProcINSEE")]
    soc_proc_insee: Option<RawInsee>,
}

#[derive(Deserialize)]
struct RawInsee {
    #[serde(rename = "catSocPro")]
    cat_soc_pro: Option<RawText>,
    #[serde(rename = "famSocPro")]
    fam_soc_pro: Option<RawText>,
}

#[derive(Deserialize)]
struct Mandats {
    mandat: SingleOrVec<Mandat>,
}

#[derive(Deserialize)]
struct Mandat {
    uid: String,
    legislature: Option<String>,
    #[serde(rename = "typeOrgane")]
    type_organe: Option<String>,
    #[serde(rename = "dateDebut")]
    date_debut: Option<RawText>,
    #[serde(rename = "dateFin")]
    date_fin: Option<RawText>,
    #[serde(rename = "infosQualite")]
    infos_qualite: Option<Qualite>,
    organes: Option<RawOrganes>,
    election: Option<Election>,
    mandature: Option<Mandature>,
    suppleants: Option<Suppleants>,
}

#[derive(Deserialize)]
struct Qualite {
    #[serde(rename = "codeQualite")]
    code_qualite: Option<RawText>,
    #[serde(rename = "libQualiteSexe")]
    lib_qualite_sexe: Option<RawText>,
}

#[derive(Deserialize)]
struct Election {
    lieu: Option<Lieu>,
    #[serde(rename = "causeMandat")]
    cause_mandat: Option<RawText>,
}

#[derive(Deserialize)]
struct Lieu {
    departement: Option<RawText>,
    #[serde(rename = "numDepartement")]
    num_departement: Option<RawText>,
    #[serde(rename = "numCirco")]
    num_circo: Option<RawText>,
}

#[derive(Deserialize)]
struct Mandature {
    #[serde(rename = "datePriseFonction")]
    date_prise_fonction: Option<RawText>,
    #[serde(rename = "causeFin")]
    cause_fin: Option<RawText>,
    #[serde(rename = "mandatRemplaceRef")]
    mandat_remplace_ref: Option<RawText>,
}

#[derive(Deserialize)]
struct Suppleants {
    suppleant: SingleOrVec<Suppleant>,
}

#[derive(Deserialize)]
struct Suppleant {
    #[serde(rename = "suppleantRef")]
    suppleant_ref: Option<RawText>,
    #[serde(rename = "dateDebut")]
    date_debut: Option<RawText>,
    #[serde(rename = "dateFin")]
    date_fin: Option<RawText>,
}

fn all<T>(value: &SingleOrVec<T>) -> &[T] {
    match value {
        SingleOrVec::Vec(v) => v.as_slice(),
        SingleOrVec::Single(s) => std::slice::from_ref(s.as_ref()),
    }
}

fn nonblank(value: &Option<RawText>) -> Option<String> {
    text(value)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
}

fn constituency(election: Option<&Election>) -> Option<Constituency> {
    let lieu = election?.lieu.as_ref()?;
    let code = nonblank(&lieu.num_departement)?;
    let number = text(&lieu.num_circo).and_then(|n| n.trim().parse::<u16>().ok());
    Some(Constituency::new(code, nonblank(&lieu.departement), number))
}

fn substitute(mandat: &Mandat) -> Option<Substitute> {
    let first = all(&mandat.suppleants.as_ref()?.suppleant).first()?;
    let uid = ActorUid::new(nonblank(&first.suppleant_ref)?).ok()?;
    Some(Substitute::new(
        uid,
        parse_date(text(&first.date_debut)),
        parse_date(text(&first.date_fin)),
    ))
}

fn legislature(mandat: &Mandat) -> Option<u16> {
    mandat.legislature.as_deref()?.trim().parse().ok()
}

fn read_mandate(actor_uid: &ActorUid, mandat: &Mandat) -> Option<DeputyMandate> {
    let uid = MandateUid::new(mandat.uid.clone()).ok()?;
    let mandature = mandat.mandature.as_ref();
    Some(DeputyMandate::new(NewDeputyMandate {
        uid,
        actor_uid: actor_uid.clone(),
        legislature: legislature(mandat)?,
        constituency: constituency(mandat.election.as_ref()),
        took_office: mandature.and_then(|m| parse_date(text(&m.date_prise_fonction))),
        ended: parse_date(text(&mandat.date_fin)),
        entry_cause: mandat
            .election
            .as_ref()
            .and_then(|e| nonblank(&e.cause_mandat)),
        end_cause: mandature.and_then(|m| nonblank(&m.cause_fin)),
        resumed_mandate: mandature
            .and_then(|m| nonblank(&m.mandat_remplace_ref))
            .and_then(|r| MandateUid::new(r).ok()),
        substitute: substitute(mandat),
    }))
}

/// `None` : l'acteur n'a aucun mandat de depute de la legislature demandee (`RM-01`).
pub fn parse_deputy_mandates(
    json: &str,
    legislature_number: u16,
) -> Option<ParsedDeputyMandates> {
    let wrapper: Wrapper = serde_json::from_str(json).ok()?;
    let actor_uid = ActorUid::new(wrapper.acteur.uid.as_str().to_string()).ok()?;
    let mandats = all(&wrapper.acteur.mandats.as_ref()?.mandat);
    let assembly: Vec<&Mandat> = mandats
        .iter()
        .filter(|m| m.type_organe.as_deref() == Some(ASSEMBLY_MANDATE_CODE))
        .collect();
    // RM-01 : au moins un mandat de la legislature demandee, y compris terminé.
    let in_scope = assembly
        .iter()
        .any(|m| legislature(m) == Some(legislature_number));
    if !in_scope {
        return None;
    }
    let mut parsed = ParsedDeputyMandates::default();
    for mandat in assembly {
        match read_mandate(&actor_uid, mandat) {
            Some(m) => parsed.mandates.push(m),
            None => {
                tracing::warn!(uid = %mandat.uid, "assembly mandate skipped");
                parsed.skipped += 1;
            }
        }
    }
    Some(parsed)
}

#[derive(Default)]
pub struct ParsedDeputyFunctions {
    pub functions: Vec<DeputyFunction>,
    pub skipped: usize,
}

const BUREAU_CODE: &str = "BUREAU";
const PERMANENT_COMMITTEE_CODE: &str = "COMPER";

/// Organe lu d'un extrait d'organe de l'open data : Bureau, Bureau d'age ou commission permanente.
pub fn parse_body(json: &str) -> Option<Body> {
    let organe = serde_json::from_str::<RawOrganeWrapper>(json).ok()?.organe;
    let kind = organe.code_type?;
    if kind != BUREAU_CODE && kind != PERMANENT_COMMITTEE_CODE {
        return None;
    }
    let label = nonblank(&organe.libelle)?;
    Some(Body::new(BodyUid::new(organe.uid).ok()?, kind, label))
}

/// `RM-06` : un president ou vice-president de commission permanente ; le membre simple est ecarte.
fn is_committee_leader(quality: &str) -> bool {
    let quality = quality.trim().to_lowercase();
    quality == "président" || quality == "vice-président"
}

fn read_function(
    actor_uid: &ActorUid,
    mandat: &Mandat,
    bodies: &[Body],
) -> Option<DeputyFunction> {
    let body_uid = mandat.organes.as_ref()?.first_ref()?;
    let body = bodies.iter().find(|b| b.uid().as_str() == body_uid)?.clone();
    let qualite = mandat.infos_qualite.as_ref()?;
    let quality = nonblank(&qualite.code_qualite)?;
    let label = nonblank(&qualite.lib_qualite_sexe).unwrap_or_else(|| quality.clone());
    let start = parse_date(text(&mandat.date_debut))?;
    let end = parse_date(text(&mandat.date_fin));
    Some(DeputyFunction::new(
        mandat.uid.clone(),
        actor_uid.clone(),
        body,
        MembershipQuality::new(quality).ok()?,
        label,
        MembershipPeriod::new(start, end).ok()?,
    ))
}

/// Fonctions datees du Bureau, du Bureau d'age et des presidences de commission permanente de la legislature demandee.
pub fn parse_deputy_functions(
    json: &str,
    bodies: &[Body],
    legislature_number: u16,
) -> ParsedDeputyFunctions {
    let mut parsed = ParsedDeputyFunctions::default();
    let Ok(wrapper) = serde_json::from_str::<Wrapper>(json) else {
        return parsed;
    };
    let Ok(actor_uid) = ActorUid::new(wrapper.acteur.uid.as_str().to_string()) else {
        return parsed;
    };
    let Some(mandats) = wrapper.acteur.mandats.as_ref() else {
        return parsed;
    };
    for mandat in all(&mandats.mandat) {
        if legislature(mandat) != Some(legislature_number) {
            continue;
        }
        let kind = mandat.type_organe.as_deref();
        let leader = || {
            mandat
                .infos_qualite
                .as_ref()
                .and_then(|q| nonblank(&q.code_qualite))
                .is_some_and(|q| is_committee_leader(&q))
        };
        let wanted = kind == Some(BUREAU_CODE) || (kind == Some(PERMANENT_COMMITTEE_CODE) && leader());
        if !wanted {
            continue;
        }
        match read_function(&actor_uid, mandat, bodies) {
            Some(f) => parsed.functions.push(f),
            None => {
                tracing::warn!(uid = %mandat.uid, "body function skipped");
                parsed.skipped += 1;
            }
        }
    }
    parsed
}

/// `RM-07` : profession et categorie socioprofessionnelle telles que publiees.
pub fn parse_deputy_profession(json: &str) -> Option<DeputyProfession> {
    let wrapper: Wrapper = serde_json::from_str(json).ok()?;
    let actor_uid = ActorUid::new(wrapper.acteur.uid.as_str().to_string()).ok()?;
    let raw = wrapper.acteur.profession?;
    let insee = raw.soc_proc_insee.as_ref();
    let profession = Profession::new(
        nonblank(&raw.libelle_courant),
        insee.and_then(|i| nonblank(&i.cat_soc_pro)),
        insee.and_then(|i| nonblank(&i.fam_soc_pro)),
    );
    Some(DeputyProfession {
        actor_uid,
        profession,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::deputy::BodyUid;
    use chrono::NaiveDate;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn actor(mandats: &str) -> String {
        format!(
            r##"{{"acteur":{{"uid":{{"@xsi:type":"IdActeur_type","#text":"PA1"}},"mandats":{{"mandat":{mandats}}}}}}}"##
        )
    }

    fn current(extra: &str) -> String {
        format!(
            r##"{{"uid":"PM100","legislature":"17","typeOrgane":"ASSEMBLEE","dateDebut":"2024-07-07"{extra}}}"##
        )
    }

    fn mandates_of(mandats: &str) -> Vec<DeputyMandate> {
        parse_deputy_mandates(&actor(mandats), 17)
            .map(|p| p.mandates)
            .unwrap_or_default()
    }

    #[test]
    fn keeps_every_assembly_mandate_of_a_current_deputy_across_legislatures() {
        let old = r#"{"uid":"PM50","legislature":"16","typeOrgane":"ASSEMBLEE","dateDebut":"2022-06-22","dateFin":"2024-06-09"}"#;
        let ministry =
            r#"{"uid":"PM60","legislature":"17","typeOrgane":"MINISTERE","dateDebut":"2024-09-21"}"#;
        let json = format!("[{old},{},{ministry}]", current(""));
        let got = mandates_of(&json);
        assert_eq!(got.len(), 2);
        let legislatures: Vec<u16> = got.iter().map(|m| m.legislature()).collect();
        assert_eq!(legislatures, vec![16, 17]);
        assert_eq!(got[0].actor_uid().as_str(), "PA1");
    }

    #[test]
    fn reads_the_constituency_as_published_even_when_partial() {
        let full = current(
            r#","election":{"lieu":{"departement":"Isère","numDepartement":"38","numCirco":"3"}}"#,
        );
        let got = mandates_of(&format!("[{full}]"));
        assert_eq!(got.len(), 1);
        let c = got[0].constituency().expect("constituency");
        assert_eq!(c.department_code(), "38");
        assert_eq!(c.department_name(), Some("Isère"));
        assert_eq!(c.number(), Some(3));

        let partial = current(r#","election":{"lieu":{"numDepartement":"99"}}"#);
        let got = mandates_of(&format!("[{partial}]"));
        assert_eq!(got.len(), 1);
        let c = got[0].constituency().expect("constituency");
        assert_eq!(c.department_code(), "99");
        assert_eq!(c.department_name(), None);
        assert_eq!(c.number(), None);
    }

    #[test]
    fn starts_the_mandate_at_the_taking_of_office_not_the_election_date() {
        let m = current(r#","mandature":{"datePriseFonction":"2025-01-24"}"#);
        let got = mandates_of(&format!("[{m}]"));
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].took_office(), Some(day(2025, 1, 24)));
    }

    #[test]
    fn keeps_the_published_entry_and_end_causes_verbatim() {
        let m = r#"{"uid":"PM101","legislature":"17","typeOrgane":"ASSEMBLEE","dateDebut":"2024-07-07","dateFin":"2024-09-20","election":{"causeMandat":"élu"},"mandature":{"causeFin":"Nomination comme membre du Gouvernement"}}"#;
        let json = format!("[{m},{}]", current(""));
        let got = mandates_of(&json);
        let first = got.iter().find(|x| x.uid().as_str() == "PM101").unwrap();
        assert_eq!(first.entry_cause(), Some("élu"));
        assert_eq!(
            first.end_cause(),
            Some("Nomination comme membre du Gouvernement")
        );
        assert_eq!(first.ended(), Some(day(2024, 9, 20)));
    }

    #[test]
    fn leaves_the_end_cause_unknown_when_the_source_omits_it() {
        let nil = current(r#","mandature":{"causeFin":{"@xsi:nil":"true"}}"#);
        let got = mandates_of(&format!("[{nil}]"));
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].end_cause(), None);
        assert!(got[0].is_ongoing());
    }

    #[test]
    fn keeps_the_substitute_by_uid_with_its_dates() {
        let as_object = current(
            r#","suppleants":{"suppleant":{"dateDebut":"2024-07-08","dateFin":{"@xsi:nil":"true"},"suppleantRef":"PA777"}}"#,
        );
        let got = mandates_of(&format!("[{as_object}]"));
        assert_eq!(got.len(), 1);
        let s = got[0].substitute().expect("substitute");
        assert_eq!(s.actor_uid().as_str(), "PA777");
        assert_eq!(s.start(), Some(day(2024, 7, 8)));
        assert_eq!(s.end(), None);

        let as_list = current(
            r#","suppleants":{"suppleant":[{"dateDebut":"2024-07-08","dateFin":"2025-02-01","suppleantRef":"PA778"}]}"#,
        );
        let got = mandates_of(&format!("[{as_list}]"));
        let s = got[0].substitute().expect("substitute");
        assert_eq!(s.actor_uid().as_str(), "PA778");
        assert_eq!(s.end(), Some(day(2025, 2, 1)));
    }

    #[test]
    fn links_a_resumed_mandate_only_through_the_published_reference() {
        let with_ref = current(r#","mandature":{"mandatRemplaceRef":"PM42"}"#);
        let got = mandates_of(&format!("[{with_ref}]"));
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].resumed_mandate().map(|u| u.as_str()), Some("PM42"));

        let nil_ref = current(r#","mandature":{"mandatRemplaceRef":{"@xsi:nil":"true"}}"#);
        let got = mandates_of(&format!("[{nil_ref}]"));
        assert_eq!(got.len(), 1);
        assert!(got[0].resumed_mandate().is_none());
    }

    #[test]
    fn ignores_a_former_deputy_without_a_current_mandate() {
        let old = r#"{"uid":"PM50","legislature":"16","typeOrgane":"ASSEMBLEE","dateDebut":"2022-06-22","dateFin":"2024-06-09"}"#;
        assert!(parse_deputy_mandates(&actor(&format!("[{old}]")), 17).is_none());
    }

    #[test]
    fn scopes_deputies_on_the_requested_legislature() {
        let old = r#"{"uid":"PM50","legislature":"16","typeOrgane":"ASSEMBLEE","dateDebut":"2022-06-22","dateFin":"2024-06-09"}"#;
        let parsed =
            parse_deputy_mandates(&actor(&format!("[{old}]")), 16).expect("deputy of the 16th");
        assert_eq!(parsed.mandates.len(), 1);
        assert!(parse_deputy_mandates(&actor(&format!("[{}]", current(""))), 18).is_none());
    }

    #[test]
    fn skips_and_counts_a_mandate_with_a_blank_uid() {
        let blank =
            r#"{"uid":"  ","legislature":"17","typeOrgane":"ASSEMBLEE","dateDebut":"2024-07-07"}"#;
        let json = format!("[{blank},{}]", current(""));
        let parsed = parse_deputy_mandates(&actor(&json), 17).expect("current deputy");
        assert_eq!(parsed.mandates.len(), 1);
        assert_eq!(parsed.skipped, 1);
    }

    fn body(uid: &str, kind: &str, label: &str) -> Body {
        Body::new(
            BodyUid::new(uid.to_string()).unwrap(),
            kind.to_string(),
            label.to_string(),
        )
    }

    fn bodies() -> Vec<Body> {
        vec![
            body("PO1", "BUREAU", "Bureau de l'Assemblée nationale"),
            body("PO2", "BUREAU", "Bureau d'âge"),
            body("PO3", "COMPER", "Commission des finances"),
        ]
    }

    fn function_mandate(
        uid: &str,
        legislature: &str,
        kind: &str,
        quality: &str,
        label: &str,
        organe: &str,
        dates: &str,
    ) -> String {
        format!(
            r#"{{"uid":"{uid}","legislature":"{legislature}","typeOrgane":"{kind}","infosQualite":{{"codeQualite":"{quality}","libQualite":"{quality}","libQualiteSexe":"{label}"}},"organes":{{"organeRef":"{organe}"}},{dates}}}"#
        )
    }

    fn functions_of(mandats: &str) -> ParsedDeputyFunctions {
        parse_deputy_functions(&actor(&format!("[{mandats}]")), &bodies(), 17)
    }

    #[test]
    fn reads_bureau_and_committee_bodies_with_kind_and_label() {
        let bureau = parse_body(
            r#"{"organe":{"uid":"PO1","codeType":"BUREAU","libelle":"Bureau de l'Assemblée nationale","legislature":null}}"#,
        )
        .map(|b| (b.uid().as_str().to_string(), b.kind().to_string(), b.label().to_string()));
        assert_eq!(
            bureau,
            Some((
                "PO1".to_string(),
                "BUREAU".to_string(),
                "Bureau de l'Assemblée nationale".to_string()
            ))
        );

        let committee = parse_body(
            r#"{"organe":{"uid":"PO3","codeType":"COMPER","libelle":"Commission des finances"}}"#,
        )
        .map(|b| (b.kind().to_string(), b.label().to_string()));
        assert_eq!(
            committee,
            Some(("COMPER".to_string(), "Commission des finances".to_string()))
        );
    }

    #[test]
    fn keeps_dated_bureau_and_permanent_committee_functions_of_the_current_legislature() {
        let bureau = function_mandate(
            "PM10",
            "17",
            "BUREAU",
            "Secrétaire",
            "Secrétaire",
            "PO1",
            r#""dateDebut":"2024-07-18","dateFin":"2025-10-01""#,
        );
        let committee = function_mandate(
            "PM11",
            "17",
            "COMPER",
            "Président",
            "Présidente",
            "PO3",
            r#""dateDebut":"2024-07-10","dateFin":"2025-02-01""#,
        );
        let parsed = functions_of(&format!("{bureau},{committee}"));
        assert_eq!(parsed.skipped, 0);
        assert_eq!(parsed.functions.len(), 2);
        let f = &parsed.functions[1];
        assert_eq!(f.source_uid(), "PM11");
        assert_eq!(f.actor_uid().as_str(), "PA1");
        assert_eq!(f.body().uid().as_str(), "PO3");
        assert_eq!(f.quality().as_str(), "Président");
        assert_eq!(f.label(), "Présidente");
        assert_eq!(f.period().start(), day(2024, 7, 10));
        assert_eq!(f.period().end(), Some(day(2025, 2, 1)));
        assert_eq!(parsed.functions[0].body().kind(), "BUREAU");
    }

    #[test]
    fn names_the_age_bureau_after_its_own_body() {
        let age = function_mandate(
            "PM12",
            "17",
            "BUREAU",
            "Président",
            "Président",
            "PO2",
            r#""dateDebut":"2024-07-18","dateFin":"2024-07-18""#,
        );
        let parsed = functions_of(&age);
        assert_eq!(parsed.functions.len(), 1);
        assert_eq!(parsed.functions[0].body().label(), "Bureau d'âge");
        assert_eq!(parsed.functions[0].body().uid().as_str(), "PO2");
    }

    #[test]
    fn keeps_a_function_without_end_as_ongoing() {
        let open = function_mandate(
            "PM13",
            "17",
            "COMPER",
            "Vice-président",
            "Vice-présidente",
            "PO3",
            r#""dateDebut":"2025-10-08""#,
        );
        let parsed = functions_of(&open);
        assert_eq!(parsed.functions.len(), 1);
        assert!(parsed.functions[0].is_ongoing());
    }

    #[test]
    fn ignores_functions_of_previous_legislatures() {
        let old = function_mandate(
            "PM14",
            "16",
            "BUREAU",
            "Secrétaire",
            "Secrétaire",
            "PO1",
            r#""dateDebut":"2022-06-28","dateFin":"2024-06-09""#,
        );
        let current_one = function_mandate(
            "PM20",
            "17",
            "BUREAU",
            "Questeur",
            "Questeur",
            "PO1",
            r#""dateDebut":"2024-07-18""#,
        );
        let parsed = functions_of(&format!("{old},{current_one}"));
        assert_eq!(parsed.functions.len(), 1);
        assert_eq!(parsed.functions[0].source_uid(), "PM20");
        assert_eq!(parsed.skipped, 0);
    }

    #[test]
    fn keeps_functions_of_the_requested_legislature() {
        let old = function_mandate(
            "PM14",
            "16",
            "BUREAU",
            "Secrétaire",
            "Secrétaire",
            "PO1",
            r#""dateDebut":"2022-06-28","dateFin":"2024-06-09""#,
        );
        let parsed = parse_deputy_functions(&actor(&format!("[{old}]")), &bodies(), 16);
        assert_eq!(parsed.functions.len(), 1);
        assert_eq!(parsed.functions[0].source_uid(), "PM14");
    }

    #[test]
    fn leaves_group_presidency_to_group_memberships() {
        let group = function_mandate(
            "PM15",
            "17",
            "GP",
            "Président",
            "Présidente",
            "PO3",
            r#""dateDebut":"2024-07-19""#,
        );
        let simple_member = function_mandate(
            "PM16",
            "17",
            "COMPER",
            "Membre",
            "Membre",
            "PO3",
            r#""dateDebut":"2024-07-19""#,
        );
        let kept = function_mandate(
            "PM21",
            "17",
            "COMPER",
            "Président",
            "Président",
            "PO3",
            r#""dateDebut":"2024-07-19""#,
        );
        let parsed = functions_of(&format!("{group},{simple_member},{kept}"));
        assert_eq!(parsed.functions.len(), 1);
        assert_eq!(parsed.functions[0].source_uid(), "PM21");
        assert_eq!(parsed.skipped, 0);
    }

    #[test]
    fn skips_and_counts_a_function_with_a_reversed_period() {
        let reversed = function_mandate(
            "PM17",
            "17",
            "BUREAU",
            "Secrétaire",
            "Secrétaire",
            "PO1",
            r#""dateDebut":"2025-03-01","dateFin":"2025-01-01""#,
        );
        let good = function_mandate(
            "PM18",
            "17",
            "BUREAU",
            "Questeur",
            "Questeur",
            "PO1",
            r#""dateDebut":"2024-07-18""#,
        );
        let parsed = functions_of(&format!("{reversed},{good}"));
        assert_eq!(parsed.functions.len(), 1);
        assert_eq!(parsed.functions[0].source_uid(), "PM18");
        assert_eq!(parsed.skipped, 1);
    }

    #[test]
    fn skips_and_counts_a_function_of_an_unknown_body() {
        let unknown = function_mandate(
            "PM19",
            "17",
            "COMPER",
            "Président",
            "Président",
            "PO999",
            r#""dateDebut":"2024-07-18""#,
        );
        let parsed = functions_of(&unknown);
        assert!(parsed.functions.is_empty());
        assert_eq!(parsed.skipped, 1);
    }

    fn actor_with_profession(profession: &str) -> String {
        format!(
            r##"{{"acteur":{{"uid":{{"@xsi:type":"IdActeur_type","#text":"PA1"}},"profession":{profession}}}}}"##
        )
    }

    #[test]
    fn keeps_the_published_profession_verbatim() {
        let json = actor_with_profession(
            r#"{"libelleCourant":"(33) - Cadre de la fonction publique","socProcINSEE":{"catSocPro":"Cadres de la fonction publique","famSocPro":"Cadres et professions intellectuelles supérieures"}}"#,
        );
        let got = parse_deputy_profession(&json).map(|p| {
            (
                p.actor_uid.as_str().to_string(),
                p.profession.label().map(str::to_string),
                p.profession.category().map(str::to_string),
                p.profession.family().map(str::to_string),
            )
        });
        assert_eq!(
            got,
            Some((
                "PA1".to_string(),
                Some("(33) - Cadre de la fonction publique".to_string()),
                Some("Cadres de la fonction publique".to_string()),
                Some("Cadres et professions intellectuelles supérieures".to_string()),
            ))
        );
    }

    #[test]
    fn leaves_the_profession_unpublished_when_the_source_omits_it() {
        let json = actor_with_profession(
            r#"{"libelleCourant":{"@xsi:nil":"true"},"socProcINSEE":{"catSocPro":{"@xsi:nil":"true"},"famSocPro":{"@xsi:nil":"true"}}}"#,
        );
        let got = parse_deputy_profession(&json).map(|p| {
            (
                p.actor_uid.as_str().to_string(),
                p.profession.label().map(str::to_string),
                p.profession.category().map(str::to_string),
            )
        });
        assert_eq!(got, Some(("PA1".to_string(), None, None)));
    }
}
