//! Liste des deputes d'une legislature : ordre alphabetique, groupe affiche, dernier mandat.

use chrono::NaiveDate;

use super::actor::{Actor, GroupUid};
use super::deputy::{DeputyGroupMembership, DeputyMandate};

/// Groupe affiche dans la liste : en cours, le dernier, ou non publie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RosterGroup {
    Ongoing {
        group_uid: GroupUid,
        group_label: String,
    },
    Ended {
        group_uid: GroupUid,
        group_label: String,
        ended: NaiveDate,
    },
    Unpublished,
}

impl RosterGroup {
    /// `RM-11` : l'appartenance en cours, sinon celle qui a fini le plus tard.
    /// Deux appartenances en cours a des groupes distincts ne sont pas departagees.
    pub fn from_memberships(memberships: &[DeputyGroupMembership]) -> Self {
        let mut ongoing = memberships.iter().filter(|m| m.is_ongoing());
        if let Some(first) = ongoing.next() {
            if ongoing.any(|m| m.group_uid != first.group_uid) {
                return Self::Unpublished;
            }
            return Self::Ongoing {
                group_uid: first.group_uid.clone(),
                group_label: first.group_label.clone(),
            };
        }
        memberships
            .iter()
            .filter_map(|m| m.period.end().map(|ended| (ended, m)))
            .max_by(|(a, ma), (b, mb)| {
                a.cmp(b)
                    .then_with(|| mb.group_uid.as_str().cmp(ma.group_uid.as_str()))
            })
            .map_or(Self::Unpublished, |(ended, m)| Self::Ended {
                group_uid: m.group_uid.clone(),
                group_label: m.group_label.clone(),
                ended,
            })
    }
}

#[derive(Debug, Clone)]
pub struct RosterEntry {
    actor: Actor,
    last_mandate: DeputyMandate,
    group: RosterGroup,
}

impl RosterEntry {
    /// Dernier mandat de la legislature : prise de fonction la plus recente,
    /// une date absente passe apres les dates connues, l'uid departage.
    pub fn from_records(
        legislature: u16,
        actor: Actor,
        mandates: Vec<DeputyMandate>,
        memberships: Vec<DeputyGroupMembership>,
    ) -> Option<Self> {
        let last_mandate = mandates
            .into_iter()
            .filter(|m| m.legislature() == legislature)
            .max_by(|a, b| {
                a.took_office()
                    .cmp(&b.took_office())
                    .then_with(|| b.uid().as_str().cmp(a.uid().as_str()))
            })?;
        Some(Self {
            actor,
            last_mandate,
            group: RosterGroup::from_memberships(&memberships),
        })
    }

    pub fn actor(&self) -> &Actor {
        &self.actor
    }

    pub fn last_mandate(&self) -> &DeputyMandate {
        &self.last_mandate
    }

    pub fn group(&self) -> &RosterGroup {
        &self.group
    }
}

#[derive(Debug, Clone)]
pub struct DeputyRoster {
    legislature: u16,
    entries: Vec<RosterEntry>,
}

impl DeputyRoster {
    /// `RM-03` : nom, prenom, puis uid, sans casse ni accents.
    pub fn from_entries(legislature: u16, mut entries: Vec<RosterEntry>) -> Self {
        entries.sort_by_cached_key(|e| {
            (
                sort_key(e.actor.last_name()),
                sort_key(e.actor.first_name()),
                e.actor.uid().as_str().to_string(),
            )
        });
        Self {
            legislature,
            entries,
        }
    }

    pub fn entries(&self) -> &[RosterEntry] {
        &self.entries
    }

    pub fn legislature(&self) -> u16 {
        self.legislature
    }
}

/// Minuscules, lettres francaises accentuees ramenees a leur base.
pub(super) fn sort_key(text: &str) -> String {
    let mut key = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        match c {
            'à' | 'â' | 'ä' => key.push('a'),
            'ç' => key.push('c'),
            'é' | 'è' | 'ê' | 'ë' => key.push('e'),
            'î' | 'ï' => key.push('i'),
            'ô' | 'ö' => key.push('o'),
            'ù' | 'û' | 'ü' => key.push('u'),
            'ÿ' => key.push('y'),
            'œ' => key.push_str("oe"),
            'æ' => key.push_str("ae"),
            other => key.push(other),
        }
    }
    key
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::actor::{ActorRole, ActorUid, MembershipPeriod, MembershipQuality};
    use crate::domain::deputy::{MandateUid, NewDeputyMandate};

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn actor(uid: &str, first: &str, last: &str) -> Actor {
        Actor::new(
            ActorUid::new(uid.to_string()).unwrap(),
            None,
            first.to_string(),
            last.to_string(),
            ActorRole::Deputy,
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

    fn membership(group: &str, start: NaiveDate, end: Option<NaiveDate>) -> DeputyGroupMembership {
        DeputyGroupMembership {
            group_uid: GroupUid::new(group.to_string()).unwrap(),
            group_label: format!("Groupe {group}"),
            quality: MembershipQuality::new("Membre".to_string()).unwrap(),
            period: MembershipPeriod::new(start, end).unwrap(),
        }
    }

    fn entry(uid: &str, first: &str, last: &str) -> RosterEntry {
        RosterEntry::from_records(
            17,
            actor(uid, first, last),
            vec![mandate_of("PM1", 17, Some(day(2024, 7, 8)))],
            Vec::new(),
        )
        .unwrap()
    }

    fn entry_with_groups(memberships: Vec<DeputyGroupMembership>) -> RosterEntry {
        RosterEntry::from_records(
            17,
            actor("PA1", "Jeanne", "Martin"),
            vec![mandate_of("PM1", 17, Some(day(2024, 7, 8)))],
            memberships,
        )
        .unwrap()
    }

    fn names(roster: &DeputyRoster) -> Vec<String> {
        roster
            .entries()
            .iter()
            .map(|e| e.actor().full_name())
            .collect()
    }

    fn uids(roster: &DeputyRoster) -> Vec<String> {
        roster
            .entries()
            .iter()
            .map(|e| e.actor().uid().as_str().to_string())
            .collect()
    }

    #[test]
    fn should_sort_by_last_name_then_first_name_when_names_differ_only_by_case_or_accents() {
        let roster = DeputyRoster::from_entries(
            17,
            vec![
                entry("PA4", "Yves", "Dupont"),
                entry("PA2", "eric", "Abad"),
                entry("PA3", "Charles", "de Courson"),
                entry("PA1", "Élise", "Abad"),
            ],
        );

        assert_eq!(uids(&roster), vec!["PA1", "PA2", "PA3", "PA4"]);
    }

    #[test]
    fn should_sort_a_particle_name_under_its_published_first_letter_when_listing_deputies() {
        let roster = DeputyRoster::from_entries(
            17,
            vec![
                entry("PA1", "Yves", "Dupont"),
                entry("PA2", "Paul", "Zola"),
                entry("PA3", "Charles", "de Courson"),
                entry("PA4", "Anne", "Abad"),
            ],
        );

        assert_eq!(uids(&roster), vec!["PA4", "PA3", "PA1", "PA2"]);
    }

    #[test]
    fn should_break_ties_by_deputy_uid_when_names_are_identical() {
        let roster = DeputyRoster::from_entries(
            17,
            vec![
                entry("PA2", "Jean", "Martin"),
                entry("PA10", "Jean", "Martin"),
            ],
        );

        assert_eq!(uids(&roster), vec!["PA10", "PA2"]);
        assert_eq!(names(&roster).len(), 2);
    }

    #[test]
    fn should_show_the_ongoing_group_when_a_membership_has_no_end() {
        let entry = entry_with_groups(vec![
            membership("PO1", day(2022, 6, 22), Some(day(2024, 6, 9))),
            membership("PO2", day(2024, 7, 18), None),
        ]);

        assert_eq!(
            entry.group(),
            &RosterGroup::Ongoing {
                group_uid: GroupUid::new("PO2".to_string()).unwrap(),
                group_label: "Groupe PO2".to_string(),
            }
        );
    }

    #[test]
    fn should_show_the_last_group_with_its_end_date_when_every_membership_has_ended() {
        let entry = entry_with_groups(vec![
            membership("PO3", day(2024, 7, 18), Some(day(2025, 3, 1))),
            membership("PO1", day(2022, 6, 22), Some(day(2024, 6, 9))),
        ]);

        assert_eq!(
            entry.group(),
            &RosterGroup::Ended {
                group_uid: GroupUid::new("PO3".to_string()).unwrap(),
                group_label: "Groupe PO3".to_string(),
                ended: day(2025, 3, 1),
            }
        );
    }

    #[test]
    fn should_show_group_unpublished_when_the_deputy_has_no_membership() {
        let entry = entry_with_groups(Vec::new());

        assert_eq!(entry.group(), &RosterGroup::Unpublished);
    }

    #[test]
    fn should_show_group_unpublished_when_two_ongoing_memberships_name_distinct_groups() {
        let entry = entry_with_groups(vec![
            membership("PO1", day(2024, 7, 18), None),
            membership("PO2", day(2024, 9, 1), None),
        ]);

        assert_eq!(entry.group(), &RosterGroup::Unpublished);
    }

    #[test]
    fn should_fold_extended_latin_diacritics_when_sorting_names() {
        let roster = DeputyRoster::from_entries(
            17,
            vec![
                entry("PA1", "Paul", "Eymard"),
                entry("PA2", "Anne", "Éloi"),
                entry("PA3", "Yves", "Dupont"),
                entry("PA4", "Zoé", "Ébrard"),
                entry("PA5", "Ali", "Çelik"),
            ],
        );

        assert_eq!(uids(&roster), vec!["PA5", "PA3", "PA4", "PA2", "PA1"]);
    }

    #[test]
    fn should_show_the_mandate_with_the_latest_taking_office_when_the_deputy_has_several() {
        let entry = RosterEntry::from_records(
            17,
            actor("PA1", "Jeanne", "Martin"),
            vec![
                mandate_of("PM0", 17, None),
                mandate_of("PM2", 17, Some(day(2025, 1, 5))),
                mandate_of("PM1", 17, Some(day(2024, 7, 8))),
            ],
            Vec::new(),
        )
        .unwrap();

        assert_eq!(entry.last_mandate().uid().as_str(), "PM2");
    }

    #[test]
    fn should_ignore_mandates_of_other_legislatures_when_choosing_the_last_mandate() {
        let entry = RosterEntry::from_records(
            17,
            actor("PA1", "Jeanne", "Martin"),
            vec![
                mandate_of("PM9", 16, Some(day(2025, 6, 1))),
                mandate_of("PM1", 17, Some(day(2024, 7, 8))),
            ],
            Vec::new(),
        )
        .unwrap();
        let none = RosterEntry::from_records(
            17,
            actor("PA2", "Paul", "Durand"),
            vec![mandate_of("PM8", 16, Some(day(2022, 6, 22)))],
            Vec::new(),
        );

        assert_eq!(entry.last_mandate().uid().as_str(), "PM1");
        assert!(none.is_none());
    }
}
