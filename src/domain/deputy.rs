//! Parcours d'un depute : mandats, fonctions en organe, profession.
//!
//! `SPEC-referentiel-deputes RM-03` : un identifiant de mandat ou d'organe vide est refuse.
//! `SPEC-referentiel-deputes RM-06` : un mandat ou une fonction sans date de fin est en cours.

use std::collections::HashMap;

use chrono::NaiveDate;

use super::actor::{Actor, ActorUid, GroupUid, MembershipPeriod, MembershipQuality};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DeputyError {
    #[error("mandate uid must not be empty")]
    EmptyMandateUid,
    #[error("body uid must not be empty")]
    EmptyBodyUid,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MandateUid(String);

impl MandateUid {
    pub fn new(raw: String) -> Result<Self, DeputyError> {
        if raw.trim().is_empty() {
            return Err(DeputyError::EmptyMandateUid);
        }
        Ok(Self(raw))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for MandateUid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BodyUid(String);

impl BodyUid {
    pub fn new(raw: String) -> Result<Self, DeputyError> {
        if raw.trim().is_empty() {
            return Err(DeputyError::EmptyBodyUid);
        }
        Ok(Self(raw))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for BodyUid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Circonscription telle que publiee par la source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Constituency {
    department_code: String,
    department_name: Option<String>,
    number: Option<u16>,
}

impl Constituency {
    pub fn new(
        department_code: String,
        department_name: Option<String>,
        number: Option<u16>,
    ) -> Self {
        Self {
            department_code,
            department_name,
            number,
        }
    }

    pub fn department_code(&self) -> &str {
        &self.department_code
    }

    pub fn department_name(&self) -> Option<&str> {
        self.department_name.as_deref()
    }

    pub fn number(&self) -> Option<u16> {
        self.number
    }
}

/// Suppleant d'un mandat, lie par l'identifiant de son acteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Substitute {
    actor_uid: ActorUid,
    start: Option<NaiveDate>,
    end: Option<NaiveDate>,
}

impl Substitute {
    pub fn new(actor_uid: ActorUid, start: Option<NaiveDate>, end: Option<NaiveDate>) -> Self {
        Self {
            actor_uid,
            start,
            end,
        }
    }

    pub fn actor_uid(&self) -> &ActorUid {
        &self.actor_uid
    }

    pub fn start(&self) -> Option<NaiveDate> {
        self.start
    }

    pub fn end(&self) -> Option<NaiveDate> {
        self.end
    }
}

pub struct NewDeputyMandate {
    pub uid: MandateUid,
    pub actor_uid: ActorUid,
    pub legislature: u16,
    pub constituency: Option<Constituency>,
    pub took_office: Option<NaiveDate>,
    pub ended: Option<NaiveDate>,
    pub entry_cause: Option<String>,
    pub end_cause: Option<String>,
    pub resumed_mandate: Option<MandateUid>,
    pub substitute: Option<Substitute>,
}

#[derive(Debug, Clone)]
pub struct DeputyMandate {
    uid: MandateUid,
    actor_uid: ActorUid,
    legislature: u16,
    constituency: Option<Constituency>,
    took_office: Option<NaiveDate>,
    ended: Option<NaiveDate>,
    entry_cause: Option<String>,
    end_cause: Option<String>,
    resumed_mandate: Option<MandateUid>,
    substitute: Option<Substitute>,
}

impl DeputyMandate {
    pub fn new(input: NewDeputyMandate) -> Self {
        Self {
            uid: input.uid,
            actor_uid: input.actor_uid,
            legislature: input.legislature,
            constituency: input.constituency,
            took_office: input.took_office,
            ended: input.ended,
            entry_cause: input.entry_cause,
            end_cause: input.end_cause,
            resumed_mandate: input.resumed_mandate,
            substitute: input.substitute,
        }
    }

    pub fn uid(&self) -> &MandateUid {
        &self.uid
    }

    pub fn actor_uid(&self) -> &ActorUid {
        &self.actor_uid
    }

    pub fn legislature(&self) -> u16 {
        self.legislature
    }

    pub fn constituency(&self) -> Option<&Constituency> {
        self.constituency.as_ref()
    }

    pub fn took_office(&self) -> Option<NaiveDate> {
        self.took_office
    }

    pub fn ended(&self) -> Option<NaiveDate> {
        self.ended
    }

    pub fn entry_cause(&self) -> Option<&str> {
        self.entry_cause.as_deref()
    }

    pub fn end_cause(&self) -> Option<&str> {
        self.end_cause.as_deref()
    }

    pub fn resumed_mandate(&self) -> Option<&MandateUid> {
        self.resumed_mandate.as_ref()
    }

    pub fn substitute(&self) -> Option<&Substitute> {
        self.substitute.as_ref()
    }

    /// `RM-06` : pas de date de fin, le mandat court.
    pub fn is_ongoing(&self) -> bool {
        self.ended.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
    uid: BodyUid,
    kind: String,
    label: String,
}

impl Body {
    pub fn new(uid: BodyUid, kind: String, label: String) -> Self {
        Self { uid, kind, label }
    }

    pub fn uid(&self) -> &BodyUid {
        &self.uid
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

#[derive(Debug, Clone)]
pub struct DeputyFunction {
    source_uid: String,
    actor_uid: ActorUid,
    body: Body,
    quality: MembershipQuality,
    label: String,
    period: MembershipPeriod,
}

impl DeputyFunction {
    pub fn new(
        source_uid: String,
        actor_uid: ActorUid,
        body: Body,
        quality: MembershipQuality,
        label: String,
        period: MembershipPeriod,
    ) -> Self {
        Self {
            source_uid,
            actor_uid,
            body,
            quality,
            label,
            period,
        }
    }

    pub fn source_uid(&self) -> &str {
        &self.source_uid
    }

    pub fn actor_uid(&self) -> &ActorUid {
        &self.actor_uid
    }

    pub fn body(&self) -> &Body {
        &self.body
    }

    pub fn quality(&self) -> &MembershipQuality {
        &self.quality
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn period(&self) -> &MembershipPeriod {
        &self.period
    }

    /// `RM-06` : pas de date de fin, la fonction court.
    pub fn is_ongoing(&self) -> bool {
        self.period.is_open()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profession {
    label: Option<String>,
    category: Option<String>,
    family: Option<String>,
}

impl Profession {
    pub fn new(label: Option<String>, category: Option<String>, family: Option<String>) -> Self {
        Self {
            label,
            category,
            family,
        }
    }

    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub fn category(&self) -> Option<&str> {
        self.category.as_deref()
    }

    pub fn family(&self) -> Option<&str> {
        self.family.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeputyProfession {
    pub actor_uid: ActorUid,
    pub profession: Profession,
}

/// Presidence d'un groupe, lue avec le parcours.
#[derive(Debug, Clone)]
pub struct GroupPresidency {
    pub group_uid: GroupUid,
    pub group_label: String,
    pub period: MembershipPeriod,
}

/// Appartenance a un groupe, en cours ou terminee, avec sa qualite.
#[derive(Debug, Clone)]
pub struct DeputyGroupMembership {
    pub group_uid: GroupUid,
    pub group_label: String,
    pub quality: MembershipQuality,
    pub period: MembershipPeriod,
}

impl DeputyGroupMembership {
    pub fn is_ongoing(&self) -> bool {
        self.period.end().is_none()
    }
}

/// Parcours d'un depute : vue de lecture.
#[derive(Debug, Clone)]
pub struct DeputyProfile {
    actor: Actor,
    legislature: u16,
    profession: Option<Profession>,
    mandates: Vec<DeputyMandate>,
    functions: Vec<DeputyFunction>,
    group_presidencies: Vec<GroupPresidency>,
    substitute_names: HashMap<ActorUid, String>,
    group_memberships: Vec<DeputyGroupMembership>,
}

impl DeputyProfile {
    pub fn from_records(
        actor: Actor,
        legislature: u16,
        profession: Option<Profession>,
        mandates: Vec<DeputyMandate>,
        functions: Vec<DeputyFunction>,
        group_presidencies: Vec<GroupPresidency>,
        substitute_names: HashMap<ActorUid, String>,
    ) -> Option<Self> {
        if !mandates.iter().any(|m| m.legislature() == legislature) {
            return None;
        }
        let mut mandates = mandates;
        mandates.sort_by(|a, b| {
            b.legislature()
                .cmp(&a.legislature())
                .then_with(|| match (a.took_office(), b.took_office()) {
                    (Some(x), Some(y)) => y.cmp(&x),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                })
                .then_with(|| a.uid().as_str().cmp(b.uid().as_str()))
        });
        Some(Self {
            actor,
            legislature,
            profession,
            mandates,
            functions,
            group_presidencies,
            substitute_names,
            group_memberships: Vec::new(),
        })
    }

    /// `RM-11` : de la plus recente a la plus ancienne, aucune appartenance n'est ecartee.
    pub fn with_group_memberships(mut self, mut memberships: Vec<DeputyGroupMembership>) -> Self {
        memberships.sort_by(|a, b| {
            b.period
                .start()
                .cmp(&a.period.start())
                .then_with(|| a.group_uid.as_str().cmp(b.group_uid.as_str()))
        });
        self.group_memberships = memberships;
        self
    }

    pub fn group_memberships(&self) -> &[DeputyGroupMembership] {
        &self.group_memberships
    }

    pub fn actor(&self) -> &Actor {
        &self.actor
    }

    pub fn legislature(&self) -> u16 {
        self.legislature
    }

    pub fn profession(&self) -> Option<&Profession> {
        self.profession.as_ref()
    }

    pub fn mandates(&self) -> &[DeputyMandate] {
        &self.mandates
    }

    pub fn functions(&self) -> &[DeputyFunction] {
        &self.functions
    }

    pub fn group_presidencies(&self) -> &[GroupPresidency] {
        &self.group_presidencies
    }

    /// `SPEC-referentiel-deputes RM-05` : absent = suppleant non reference.
    pub fn substitute_name(&self, uid: &ActorUid) -> Option<&str> {
        self.substitute_names.get(uid).map(String::as_str)
    }
}

/// Groupe sous lequel la source range un votant dans un scrutin.
/// `Known` sans libelle : groupe publie absent du referentiel des groupes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishedGroup {
    Known {
        uid: GroupUid,
        label: Option<String>,
    },
    Unpublished,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn mandate(ended: Option<NaiveDate>) -> DeputyMandate {
        DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new("PM1".to_string()).unwrap(),
            actor_uid: ActorUid::new("PA1".to_string()).unwrap(),
            legislature: 17,
            constituency: None,
            took_office: Some(day(2024, 7, 8)),
            ended,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        })
    }

    fn function(end: Option<NaiveDate>) -> DeputyFunction {
        let body = Body::new(
            BodyUid::new("PO1".to_string()).unwrap(),
            "BUREAU".to_string(),
            "Bureau".to_string(),
        );
        DeputyFunction::new(
            "PM2".to_string(),
            ActorUid::new("PA1".to_string()).unwrap(),
            body,
            MembershipQuality::new("Secretaire".to_string()).unwrap(),
            "Bureau".to_string(),
            MembershipPeriod::new(day(2024, 7, 8), end).unwrap(),
        )
    }

    #[test]
    fn mandate_uid_rejects_a_blank_value() {
        assert_eq!(
            MandateUid::new("  ".to_string()).unwrap_err(),
            DeputyError::EmptyMandateUid
        );
    }

    #[test]
    fn body_uid_rejects_a_blank_value() {
        assert_eq!(
            BodyUid::new("".to_string()).unwrap_err(),
            DeputyError::EmptyBodyUid
        );
    }

    #[test]
    fn mandate_without_end_is_ongoing() {
        assert!(mandate(None).is_ongoing());
        assert!(!mandate(Some(day(2025, 1, 1))).is_ongoing());
    }

    #[test]
    fn function_without_end_is_ongoing() {
        assert!(function(None).is_ongoing());
        assert!(!function(Some(day(2025, 1, 1))).is_ongoing());
    }

    fn actor() -> Actor {
        Actor::new(
            ActorUid::new("PA1".to_string()).unwrap(),
            None,
            "Jeanne".to_string(),
            "Martin".to_string(),
            super::super::actor::ActorRole::Deputy,
        )
        .unwrap()
    }

    fn mandate_of(uid: &str, legislature: u16, took_office: Option<NaiveDate>) -> DeputyMandate {
        DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new(uid.to_string()).unwrap(),
            actor_uid: ActorUid::new("PA1".to_string()).unwrap(),
            legislature,
            constituency: None,
            took_office,
            ended: None,
            entry_cause: None,
            end_cause: None,
            resumed_mandate: None,
            substitute: None,
        })
    }

    fn uids(profile: &DeputyProfile) -> Vec<&str> {
        profile.mandates().iter().map(|m| m.uid().as_str()).collect()
    }

    fn profile_of(legislature: u16, mandates: Vec<DeputyMandate>) -> Option<DeputyProfile> {
        DeputyProfile::from_records(
            actor(),
            legislature,
            None,
            mandates,
            Vec::new(),
            Vec::new(),
            HashMap::new(),
        )
    }

    #[test]
    fn profile_orders_mandates_by_legislature_then_taking_office() {
        let profile = profile_of(
            17,
            vec![
                mandate_of("PM1", 16, Some(day(2022, 6, 22))),
                mandate_of("PM2", 17, Some(day(2024, 7, 8))),
                mandate_of("PM3", 17, Some(day(2025, 1, 5))),
                mandate_of("PM4", 15, Some(day(2017, 6, 21))),
            ],
        )
        .unwrap();

        assert_eq!(uids(&profile), vec!["PM3", "PM2", "PM1", "PM4"]);
    }

    #[test]
    fn profile_puts_a_mandate_without_taking_office_last_in_its_legislature() {
        let profile = profile_of(
            17,
            vec![
                mandate_of("PM1", 17, None),
                mandate_of("PM2", 17, Some(day(2024, 7, 8))),
                mandate_of("PM0", 17, None),
                mandate_of("PM3", 16, None),
            ],
        )
        .unwrap();

        assert_eq!(uids(&profile), vec!["PM2", "PM0", "PM1", "PM3"]);
    }

    #[test]
    fn profile_is_absent_for_an_actor_without_a_current_mandate() {
        let profile = profile_of(17, vec![mandate_of("PM1", 16, Some(day(2022, 6, 22)))]);

        assert!(profile.is_none());
    }

    fn group_membership(group: &str, start: NaiveDate) -> DeputyGroupMembership {
        DeputyGroupMembership {
            group_uid: GroupUid::new(group.to_string()).unwrap(),
            group_label: format!("Groupe {group}"),
            quality: MembershipQuality::new("Membre".to_string()).unwrap(),
            period: MembershipPeriod::new(start, None).unwrap(),
        }
    }

    #[test]
    fn should_order_group_memberships_from_the_most_recent_when_added_to_a_profile() {
        let profile = profile_of(17, vec![mandate_of("PM1", 17, Some(day(2024, 7, 8)))])
            .unwrap()
            .with_group_memberships(vec![
                group_membership("PO3", day(2022, 6, 22)),
                group_membership("PO2", day(2024, 7, 18)),
                group_membership("PO1", day(2024, 7, 18)),
                group_membership("PO4", day(2023, 1, 5)),
            ]);

        let groups: Vec<&str> = profile
            .group_memberships()
            .iter()
            .map(|m| m.group_uid.as_str())
            .collect();

        assert_eq!(groups, vec!["PO1", "PO2", "PO4", "PO3"]);
    }

    #[test]
    fn profile_names_no_substitute_unknown_to_the_registry() {
        let known = ActorUid::new("PA2".to_string()).unwrap();
        let unknown = ActorUid::new("PA9".to_string()).unwrap();
        let mut names = HashMap::new();
        names.insert(known.clone(), "Paul Durand".to_string());
        let profile = DeputyProfile::from_records(
            actor(),
            17,
            None,
            vec![mandate_of("PM1", 17, Some(day(2024, 7, 8)))],
            Vec::new(),
            Vec::new(),
            names,
        )
        .unwrap();

        assert_eq!(profile.substitute_name(&known), Some("Paul Durand"));
        assert_eq!(profile.substitute_name(&unknown), None);
    }
}
