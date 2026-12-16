use chrono::NaiveDate;
use serde::Serialize;

use crate::api::deputy_vote_dto::{shown_label, shown_uid};
use crate::domain::deputy::{DeputyMandate, DeputyProfile};
use crate::domain::deputy_roster::{DeputyRoster, RosterEntry, RosterGroup};

#[derive(Debug, Serialize)]
pub struct ProfessionDto {
    pub label: Option<String>,
    pub category: Option<String>,
    pub family: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SubstituteDto {
    pub uid: String,
    pub name: Option<String>,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
}

#[derive(Debug, Serialize)]
pub struct DeputyMandateDto {
    pub uid: String,
    pub legislature: u16,
    pub department_code: Option<String>,
    pub department_name: Option<String>,
    pub constituency_number: Option<u16>,
    pub took_office: Option<NaiveDate>,
    pub ended: Option<NaiveDate>,
    pub ongoing: bool,
    pub entry_cause: Option<String>,
    pub end_cause: Option<String>,
    pub resumed_mandate_uid: Option<String>,
    pub substitute: Option<SubstituteDto>,
}

#[derive(Debug, Serialize)]
pub struct DeputyFunctionDto {
    pub body_uid: String,
    pub body_kind: String,
    pub body_label: String,
    pub quality: String,
    pub label: String,
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
    pub ongoing: bool,
}

#[derive(Debug, Serialize)]
pub struct GroupPresidencyDto {
    pub group_uid: String,
    pub group_label: String,
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
    pub ongoing: bool,
}

#[derive(Debug, Serialize)]
pub struct GroupMembershipDto {
    pub group_uid: String,
    pub group_label: String,
    pub quality: String,
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
    pub ongoing: bool,
}

#[derive(Debug, Serialize)]
pub struct DeputyProfileResponse {
    pub uid: String,
    pub full_name: String,
    pub official_url: Option<String>,
    pub profession: Option<ProfessionDto>,
    pub mandates: Vec<DeputyMandateDto>,
    pub functions: Vec<DeputyFunctionDto>,
    pub group_presidencies: Vec<GroupPresidencyDto>,
    pub group_memberships: Vec<GroupMembershipDto>,
}

#[derive(Debug, Serialize)]
pub struct ConstituencyDto {
    pub department_code: String,
    pub department_name: Option<String>,
    pub number: Option<u16>,
}

#[derive(Debug, Serialize)]
pub struct ListMandateDto {
    pub ongoing: bool,
    pub took_office: Option<NaiveDate>,
    pub ended: Option<NaiveDate>,
    pub end_cause: Option<String>,
}

/// `status` : `ongoing`, `ended` ou `unpublished` ; les autres champs sont nuls
/// quand ils ne s'appliquent pas.
#[derive(Debug, Serialize)]
pub struct ListGroupDto {
    pub status: &'static str,
    pub uid: Option<String>,
    pub label: Option<String>,
    pub ended: Option<NaiveDate>,
}

#[derive(Debug, Serialize)]
pub struct DeputyListItemDto {
    pub uid: String,
    pub civility: Option<String>,
    pub first_name: String,
    pub last_name: String,
    pub official_url: Option<String>,
    pub constituency: Option<ConstituencyDto>,
    pub mandate: ListMandateDto,
    pub group: ListGroupDto,
}

#[derive(Debug, Serialize)]
pub struct DeputyListResponse {
    pub legislature: u16,
    pub deputies: Vec<DeputyListItemDto>,
}

impl From<&DeputyRoster> for DeputyListResponse {
    fn from(roster: &DeputyRoster) -> Self {
        Self {
            legislature: roster.legislature(),
            deputies: roster.entries().iter().map(list_item).collect(),
        }
    }
}

fn list_item(entry: &RosterEntry) -> DeputyListItemDto {
    let actor = entry.actor();
    let mandate = entry.last_mandate();
    DeputyListItemDto {
        uid: actor.uid().as_str().to_string(),
        civility: actor.civility().map(str::to_string),
        first_name: actor.first_name().to_string(),
        last_name: actor.last_name().to_string(),
        official_url: actor.official_url(),
        constituency: mandate.constituency().map(|c| ConstituencyDto {
            department_code: c.department_code().to_string(),
            department_name: c.department_name().map(str::to_string),
            number: c.number(),
        }),
        mandate: ListMandateDto {
            ongoing: mandate.is_ongoing(),
            took_office: mandate.took_office(),
            ended: mandate.ended(),
            end_cause: mandate.end_cause().map(str::to_string),
        },
        group: match entry.group() {
            RosterGroup::Ongoing {
                group_uid,
                group_label,
            } => ListGroupDto {
                status: "ongoing",
                uid: Some(shown_uid(group_uid.as_str())),
                label: Some(shown_label(group_uid.as_str(), group_label)),
                ended: None,
            },
            RosterGroup::Ended {
                group_uid,
                group_label,
                ended,
            } => ListGroupDto {
                status: "ended",
                uid: Some(shown_uid(group_uid.as_str())),
                label: Some(shown_label(group_uid.as_str(), group_label)),
                ended: Some(*ended),
            },
            RosterGroup::Unpublished => ListGroupDto {
                status: "unpublished",
                uid: None,
                label: None,
                ended: None,
            },
        },
    }
}

impl From<&DeputyProfile> for DeputyProfileResponse {
    fn from(profile: &DeputyProfile) -> Self {
        let actor = profile.actor();
        Self {
            uid: actor.uid().as_str().to_string(),
            full_name: actor.full_name(),
            official_url: actor.official_url(),
            profession: profile.profession().map(|p| ProfessionDto {
                label: p.label().map(str::to_string),
                category: p.category().map(str::to_string),
                family: p.family().map(str::to_string),
            }),
            mandates: profile
                .mandates()
                .iter()
                .map(|mandate| mandate_dto(profile, mandate))
                .collect(),
            functions: profile
                .functions()
                .iter()
                .map(|function| DeputyFunctionDto {
                    body_uid: function.body().uid().as_str().to_string(),
                    body_kind: function.body().kind().to_string(),
                    body_label: function.body().label().to_string(),
                    quality: function.quality().as_str().to_string(),
                    label: function.label().to_string(),
                    start: function.period().start(),
                    end: function.period().end(),
                    ongoing: function.is_ongoing(),
                })
                .collect(),
            group_presidencies: profile
                .group_presidencies()
                .iter()
                .map(|presidency| GroupPresidencyDto {
                    group_uid: shown_uid(presidency.group_uid.as_str()),
                    group_label: shown_label(presidency.group_uid.as_str(), &presidency.group_label),
                    start: presidency.period.start(),
                    end: presidency.period.end(),
                    ongoing: presidency.period.is_open(),
                })
                .collect(),
            group_memberships: profile
                .group_memberships()
                .iter()
                .map(|membership| GroupMembershipDto {
                    group_uid: shown_uid(membership.group_uid.as_str()),
                    group_label: shown_label(membership.group_uid.as_str(), &membership.group_label),
                    quality: membership.quality.as_str().to_string(),
                    start: membership.period.start(),
                    end: membership.period.end(),
                    ongoing: membership.is_ongoing(),
                })
                .collect(),
        }
    }
}

fn mandate_dto(profile: &DeputyProfile, mandate: &DeputyMandate) -> DeputyMandateDto {
    let constituency = mandate.constituency();
    DeputyMandateDto {
        uid: mandate.uid().as_str().to_string(),
        legislature: mandate.legislature(),
        department_code: constituency.map(|c| c.department_code().to_string()),
        department_name: constituency.and_then(|c| c.department_name().map(str::to_string)),
        constituency_number: constituency.and_then(|c| c.number()),
        took_office: mandate.took_office(),
        ended: mandate.ended(),
        ongoing: mandate.is_ongoing(),
        entry_cause: mandate.entry_cause().map(str::to_string),
        end_cause: mandate.end_cause().map(str::to_string),
        resumed_mandate_uid: mandate.resumed_mandate().map(|uid| uid.as_str().to_string()),
        substitute: mandate.substitute().map(|substitute| SubstituteDto {
            uid: substitute.actor_uid().as_str().to_string(),
            name: profile
                .substitute_name(substitute.actor_uid())
                .map(str::to_string),
            start: substitute.start(),
            end: substitute.end(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use serde_json::Value;

    use super::*;
    use crate::domain::actor::{
        Actor, ActorRole, ActorUid, GroupUid, MembershipPeriod, MembershipQuality,
    };
    use crate::domain::deputy::{
        Body, BodyUid, Constituency, DeputyFunction, DeputyMandate, GroupPresidency, MandateUid,
        NewDeputyMandate, Profession, Substitute,
    };

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn actor_uid(raw: &str) -> ActorUid {
        ActorUid::new(raw.to_string()).unwrap()
    }

    fn actor() -> Actor {
        Actor::new(
            actor_uid("PA1"),
            Some("Mme".to_string()),
            "Jeanne".to_string(),
            "Martin".to_string(),
            ActorRole::Deputy,
        )
        .unwrap()
    }

    fn mandate(uid: &str, took_office: NaiveDate) -> NewDeputyMandate {
        NewDeputyMandate {
            uid: MandateUid::new(uid.to_string()).unwrap(),
            actor_uid: actor_uid("PA1"),
            legislature: 17,
            constituency: None,
            took_office: Some(took_office),
            ended: None,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        }
    }

    fn response(
        mandates: Vec<NewDeputyMandate>,
        names: HashMap<ActorUid, String>,
        profession: Option<Profession>,
        functions: Vec<DeputyFunction>,
        presidencies: Vec<GroupPresidency>,
    ) -> Value {
        let profile = DeputyProfile::from_records(
            actor(),
            17,
            profession,
            mandates.into_iter().map(DeputyMandate::new).collect(),
            functions,
            presidencies,
            names,
        )
        .unwrap();
        serde_json::to_value(DeputyProfileResponse::from(&profile)).unwrap()
    }

    #[test]
    fn maps_took_office_and_published_causes_verbatim() {
        let mut input = mandate("PM1", day(2024, 7, 8));
        input.ended = Some(day(2025, 1, 1));
        input.entry_cause = Some("Élections générales".to_string());
        input.end_cause = Some("Démission".to_string());
        let json = response(vec![input], HashMap::new(), None, vec![], vec![]);

        assert_eq!(json["uid"], "PA1");
        assert_eq!(json["full_name"], "Jeanne Martin");
        let m = &json["mandates"][0];
        assert_eq!(m["uid"], "PM1");
        assert_eq!(m["took_office"], "2024-07-08");
        assert_eq!(m["ended"], "2025-01-01");
        assert_eq!(m["entry_cause"], "Élections générales");
        assert_eq!(m["end_cause"], "Démission");
        assert_eq!(m["ongoing"], false);
    }

    #[test]
    fn sends_an_unpublished_end_cause_as_null() {
        let mut input = mandate("PM1", day(2024, 7, 8));
        input.ended = Some(day(2025, 1, 1));
        let json = response(vec![input], HashMap::new(), None, vec![], vec![]);

        let m = json["mandates"][0].as_object().unwrap();
        assert_eq!(m["uid"], "PM1");
        assert_eq!(m["ended"], "2025-01-01");
        assert_eq!(m.get("end_cause"), Some(&Value::Null));
        assert_eq!(m.get("entry_cause"), Some(&Value::Null));
    }

    #[test]
    fn names_a_known_substitute_and_leaves_an_unreferenced_one_without_name() {
        let mut known = mandate("PM1", day(2024, 7, 8));
        known.substitute = Some(Substitute::new(
            actor_uid("PA2"),
            Some(day(2024, 7, 8)),
            None,
        ));
        let mut unknown = mandate("PM2", day(2022, 6, 20));
        unknown.substitute = Some(Substitute::new(actor_uid("PA9"), None, None));
        let names = HashMap::from([(actor_uid("PA2"), "Paul Durand".to_string())]);
        let json = response(vec![known, unknown], names, None, vec![], vec![]);

        assert_eq!(json["mandates"][0]["uid"], "PM1");
        let first = &json["mandates"][0]["substitute"];
        assert_eq!(first["uid"], "PA2");
        assert_eq!(first["name"], "Paul Durand");
        assert_eq!(first["start"], "2024-07-08");
        let second = json["mandates"][1]["substitute"].as_object().unwrap();
        assert_eq!(second["uid"], "PA9");
        assert_eq!(second.get("name"), Some(&Value::Null));
    }

    #[test]
    fn maps_functions_profession_group_presidencies_and_resumed_mandate() {
        let mut input = mandate("PM1", day(2024, 7, 8));
        input.resumed_mandate = Some(MandateUid::new("PM0".to_string()).unwrap());
        input.constituency = Some(Constituency::new(
            "038".to_string(),
            Some("Isère".to_string()),
            Some(3),
        ));
        let function = DeputyFunction::new(
            "PM2".to_string(),
            actor_uid("PA1"),
            Body::new(
                BodyUid::new("PO1".to_string()).unwrap(),
                "BUREAU".to_string(),
                "Bureau".to_string(),
            ),
            MembershipQuality::new("Secrétaire".to_string()).unwrap(),
            "Bureau de l'Assemblée".to_string(),
            MembershipPeriod::new(day(2024, 7, 8), None).unwrap(),
        );
        let presidency = GroupPresidency {
            group_uid: GroupUid::new("PO800".to_string()).unwrap(),
            group_label: "Groupe test".to_string(),
            period: MembershipPeriod::new(day(2024, 7, 18), Some(day(2025, 2, 1))).unwrap(),
        };
        let profession = Profession::new(
            Some("Avocate".to_string()),
            Some("Professions libérales".to_string()),
            None,
        );
        let json = response(
            vec![input],
            HashMap::new(),
            Some(profession),
            vec![function],
            vec![presidency],
        );

        let m = &json["mandates"][0];
        assert_eq!(m["resumed_mandate_uid"], "PM0");
        assert_eq!(m["department_code"], "038");
        assert_eq!(m["department_name"], "Isère");
        assert_eq!(m["constituency_number"], 3);
        assert_eq!(json["profession"]["label"], "Avocate");
        assert_eq!(json["profession"]["category"], "Professions libérales");
        assert_eq!(json["profession"]["family"], Value::Null);
        let f = &json["functions"][0];
        assert_eq!(f["body_uid"], "PO1");
        assert_eq!(f["body_kind"], "BUREAU");
        assert_eq!(f["body_label"], "Bureau");
        assert_eq!(f["quality"], "Secrétaire");
        assert_eq!(f["label"], "Bureau de l'Assemblée");
        assert_eq!(f["start"], "2024-07-08");
        assert_eq!(f["ongoing"], true);
        let p = &json["group_presidencies"][0];
        assert_eq!(p["group_uid"], "PO800");
        assert_eq!(p["group_label"], "Groupe test");
        assert_eq!(p["start"], "2024-07-18");
        assert_eq!(p["end"], "2025-02-01");
        assert_eq!(p["ongoing"], false);
    }

    #[test]
    fn shows_a_renamed_group_under_its_lineage_so_the_rename_is_no_group_change() {
        let presidency = GroupPresidency {
            group_uid: GroupUid::new("PO847173".to_string()).unwrap(),
            group_label: "UDR".to_string(),
            period: MembershipPeriod::new(day(2024, 9, 12), Some(day(2025, 9, 4))).unwrap(),
        };
        let json = response(
            vec![mandate("PM1", day(2024, 7, 8))],
            HashMap::new(),
            None,
            vec![],
            vec![presidency],
        );

        let p = &json["group_presidencies"][0];
        assert_eq!(p["group_uid"], "PO872880");
        assert_eq!(
            p["group_label"],
            "Union des droites pour la République (anciennement UDR)"
        );
    }
}
