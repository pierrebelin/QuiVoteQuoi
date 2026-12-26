//! Composition datee des gouvernements, telle que l'Assemblee la publie.
//!
//! Trois notions, chacune issue d'un objet distinct du jeu officiel : le
//! gouvernement (organe `GOUVERNEMENT`), le poste (organe `MINISTERE` :
//! ministere, secretariat d'Etat) et le mandat d'un membre (mandat rattache a
//! un poste). Chaque mandat porte sa propre periode : un interim, une
//! nomination en affaires courantes ou un changement d'intitule sont des
//! mandats distincts, jamais l'ecrasement du precedent.
//!
//! Le jeu de donnees ne porte aucun decret. Ceux du Journal officiel
//! (`government_decree.rs`) sont rattaches ici, par date de parution et nom
//! complet ; un rattachement incertain reste absent.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde::Serialize;

use super::actor::{Actor, ActorUid, MembershipPeriod, MembershipQuality};
use super::government_decree::{is_same_person, DecreeSubject, GovernmentDecree};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GovernmentError {
    #[error("government uid must not be empty")]
    EmptyGovernmentUid,
    #[error("government name must not be empty")]
    EmptyGovernmentName,
    #[error("office uid must not be empty")]
    EmptyOfficeUid,
    #[error("office label must not be empty")]
    EmptyOfficeLabel,
    #[error("government membership uid must not be empty")]
    EmptyMembershipUid,
    #[error("government membership label must not be empty")]
    EmptyMembershipLabel,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct GovernmentUid(String);

impl GovernmentUid {
    pub fn new(raw: String) -> Result<Self, GovernmentError> {
        if raw.trim().is_empty() {
            return Err(GovernmentError::EmptyGovernmentUid);
        }
        Ok(Self(raw))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for GovernmentUid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct OfficeUid(String);

impl OfficeUid {
    pub fn new(raw: String) -> Result<Self, GovernmentError> {
        if raw.trim().is_empty() {
            return Err(GovernmentError::EmptyOfficeUid);
        }
        Ok(Self(raw))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for OfficeUid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Gouvernement forme a une date, sous le nom court que l'Assemblee lui donne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Government {
    uid: GovernmentUid,
    name: String,
    period: MembershipPeriod,
}

impl Government {
    pub fn new(
        uid: GovernmentUid,
        name: String,
        period: MembershipPeriod,
    ) -> Result<Self, GovernmentError> {
        if name.trim().is_empty() {
            return Err(GovernmentError::EmptyGovernmentName);
        }
        Ok(Self {
            uid,
            name,
            period,
        })
    }

    pub fn uid(&self) -> &GovernmentUid {
        &self.uid
    }

    /// Nom court publie (« LECORNU II »), jamais un nom reconstruit.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn period(&self) -> &MembershipPeriod {
        &self.period
    }

    pub fn is_ongoing(&self) -> bool {
        self.period.is_open()
    }
}

/// Poste occu par un membre : ministere, secretariat d'Etat, Premiere
/// ministere. Un intitule change crée un nouveau poste, l'ancien garde le sien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Office {
    uid: OfficeUid,
    government_uid: GovernmentUid,
    label: String,
    short_label: String,
    /// Rang publie du poste dans l'ordre protocolaire ; absent a la source.
    precedence: Option<u16>,
    period: MembershipPeriod,
}

impl Office {
    pub fn new(
        uid: OfficeUid,
        government_uid: GovernmentUid,
        label: String,
        short_label: String,
        precedence: Option<u16>,
        period: MembershipPeriod,
    ) -> Result<Self, GovernmentError> {
        if label.trim().is_empty() {
            return Err(GovernmentError::EmptyOfficeLabel);
        }
        Ok(Self {
            uid,
            government_uid,
            label,
            short_label,
            precedence,
            period,
        })
    }

    pub fn uid(&self) -> &OfficeUid {
        &self.uid
    }

    pub fn government_uid(&self) -> &GovernmentUid {
        &self.government_uid
    }

    /// Intitule complet tel que publie.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Intitule court tel que publie ; vide quand la source ne le donne pas.
    pub fn short_label(&self) -> &str {
        &self.short_label
    }

    pub fn precedence(&self) -> Option<u16> {
        self.precedence
    }

    pub fn period(&self) -> &MembershipPeriod {
        &self.period
    }

    pub fn is_ongoing(&self) -> bool {
        self.period.is_open()
    }
}

/// Mandat d'un membre du Gouvernement sur un poste, pour une periode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernmentMember {
    source_uid: String,
    actor_uid: ActorUid,
    office: Office,
    quality: MembershipQuality,
    label: String,
    precedence: Option<u16>,
    period: MembershipPeriod,
    publication_date: Option<NaiveDate>,
}

impl GovernmentMember {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source_uid: String,
        actor_uid: ActorUid,
        office: Office,
        quality: MembershipQuality,
        label: String,
        precedence: Option<u16>,
        period: MembershipPeriod,
        publication_date: Option<NaiveDate>,
    ) -> Result<Self, GovernmentError> {
        if source_uid.trim().is_empty() {
            return Err(GovernmentError::EmptyMembershipUid);
        }
        if label.trim().is_empty() {
            return Err(GovernmentError::EmptyMembershipLabel);
        }
        Ok(Self {
            source_uid,
            actor_uid,
            office,
            quality,
            label,
            precedence,
            period,
            publication_date,
        })
    }

    pub fn source_uid(&self) -> &str {
        &self.source_uid
    }

    pub fn actor_uid(&self) -> &ActorUid {
        &self.actor_uid
    }

    pub fn office(&self) -> &Office {
        &self.office
    }

    /// Rang publie du membre (« Ministre », « Ministre delegue », « Secretaire
    /// d'Etat »), tel que l'Assemblee l'ecrit.
    pub fn quality(&self) -> &MembershipQuality {
        &self.quality
    }

    /// Libelle publie accorde selon la personne (« Ministre deleguee »).
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Rang publie du membre dans l'ordre protocolaire du Gouvernement.
    pub fn precedence(&self) -> Option<u16> {
        self.precedence
    }

    pub fn period(&self) -> &MembershipPeriod {
        &self.period
    }

    /// Date de publication publiee par l'Assemblee ; ce n'est pas celle d'un
    /// decret, que le jeu de donnees ne porte pas.
    pub fn publication_date(&self) -> Option<NaiveDate> {
        self.publication_date
    }

    /// Pas de date de fin : le membre est en fonction.
    pub fn is_ongoing(&self) -> bool {
        self.period.is_open()
    }
}

/// Composition des gouvernements d'une legislature, vue de lecture : les
/// gouvernements du plus recent au plus ancien, leurs membres, et les acteurs
/// du referentiel qui les incarnent.
#[derive(Debug, Clone)]
pub struct GovernmentHistory {
    governments: Vec<Government>,
    members: Vec<GovernmentMember>,
    actors: HashMap<ActorUid, Actor>,
    decrees: Vec<GovernmentDecree>,
}

impl GovernmentHistory {
    pub fn new(
        mut governments: Vec<Government>,
        members: Vec<GovernmentMember>,
        actors: Vec<Actor>,
    ) -> Self {
        governments.sort_by(|a, b| {
            b.period
                .start()
                .cmp(&a.period.start())
                .then_with(|| a.uid.cmp(&b.uid))
        });
        let actors = actors
            .into_iter()
            .map(|actor| (actor.uid().clone(), actor))
            .collect();
        Self {
            governments,
            members,
            actors,
            decrees: Vec::new(),
        }
    }

    pub fn with_decrees(mut self, decrees: Vec<GovernmentDecree>) -> Self {
        self.decrees = decrees;
        self
    }

    /// Decret qui nomme le membre : paru le jour ou son mandat commence, il cite
    /// son nom dans un article de nomination. `None` si aucun ne remplit ces
    /// conditions, ou si plusieurs les remplissent.
    pub fn appointment_decree_of(&self, member: &GovernmentMember) -> Option<&GovernmentDecree> {
        let actor = self.actor(&member.actor_uid)?;
        only(self.decrees.iter().filter(|decree| {
            decree.published_on() == member.period.start()
                && decree.appoints(actor.first_name(), actor.last_name())
        }))
    }

    /// Decret qui clot le mandat : paru le lendemain de son dernier jour, il
    /// cite la personne, dont les fonctions prennent fin ou changent.
    pub fn end_decree_of(&self, member: &GovernmentMember) -> Option<&GovernmentDecree> {
        let actor = self.actor(&member.actor_uid)?;
        let day_after = member.period.end()?.succ_opt()?;
        only(self.decrees.iter().filter(|decree| {
            decree.published_on() == day_after
                && decree.concerns(actor.first_name(), actor.last_name())
        }))
    }

    /// Decret mettant fin aux fonctions d'un gouvernement, signe pendant sa
    /// periode. L'Assemblee laisse courir le mandat jusqu'au gouvernement
    /// suivant : les deux dates different, le decret fait foi pour la fin.
    pub fn cessation_decree_of(&self, government: &Government) -> Option<&GovernmentDecree> {
        only(self.decrees.iter().filter(|decree| {
            decree.subject() == DecreeSubject::Cessation
                && decree.signed_on() >= government.period.start()
                && government.period.end().is_none_or(|end| decree.signed_on() <= end)
        }))
    }

    /// Decrets d'attributions de la fonction confiee au membre par son decret de
    /// nomination : ceux parus pendant son mandat, a defaut le dernier paru
    /// avant lui sous le meme gouvernement, qui vise la fonction et non la
    /// personne. Vide si aucun titre ne porte exactement cette fonction.
    pub fn attribution_decrees_of(&self, member: &GovernmentMember) -> Vec<&GovernmentDecree> {
        let function = self.actor(&member.actor_uid).and_then(|actor| {
            self.appointment_decree_of(member)?
                .function_of(actor.first_name(), actor.last_name())
        });
        let government = self
            .governments
            .iter()
            .find(|government| government.uid == member.office.government_uid);
        let (Some(function), Some(government)) = (function, government) else {
            return Vec::new();
        };
        let last_day = member.period.end();
        let mut decrees: Vec<&GovernmentDecree> = self
            .decrees
            .iter()
            .filter(|decree| decree.published_on() >= government.period.start())
            .filter(|decree| last_day.is_none_or(|end| decree.signed_on() <= end))
            .filter(|decree| decree.attributed_function() == Some(function.as_slice()))
            .collect();
        decrees.sort_by_key(|decree| decree.published_on());
        let first_own = decrees.partition_point(|d| d.published_on() < member.period.start());
        if first_own < decrees.len() {
            decrees.split_off(first_own)
        } else {
            decrees.pop().into_iter().collect()
        }
    }

    /// Mandats que le Journal officiel n'explique pas : absents de tout decret
    /// de nomination paru le jour ou ils commencent.
    pub fn members_without_appointment_decree(&self) -> Vec<&GovernmentMember> {
        self.members
            .iter()
            .filter(|member| self.appointment_decree_of(member).is_none())
            .collect()
    }

    /// Mandats clos que le Journal officiel n'explique pas : ni decret propre a
    /// la personne, ni demission du gouvernement quand ils finissent avec lui.
    pub fn members_without_end_decree(&self) -> Vec<&GovernmentMember> {
        self.members
            .iter()
            .filter(|member| member.period.end().is_some())
            .filter(|member| self.end_decree_of(member).is_none())
            .filter(|member| !self.left_with_resigned_government(member))
            .collect()
    }

    fn left_with_resigned_government(&self, member: &GovernmentMember) -> bool {
        self.governments
            .iter()
            .find(|government| government.uid == member.office.government_uid)
            .is_some_and(|government| {
                government.period.end() == member.period.end()
                    && self.cessation_decree_of(government).is_some()
            })
    }

    /// Personnes nommees au Journal officiel sans mandat a l'Assemblee
    /// commencant le jour de la parution. Les decrets anterieurs au plus ancien
    /// gouvernement connu sont hors de l'historique.
    pub fn appointees_without_membership(&self) -> Vec<(&GovernmentDecree, &str)> {
        let Some(oldest) = self.governments.last() else {
            return Vec::new();
        };
        self.decrees
            .iter()
            .filter(|decree| decree.published_on() >= oldest.period.start())
            .flat_map(|decree| decree.appointees().into_iter().map(move |name| (decree, name)))
            .filter(|(decree, name)| !self.has_member_starting(decree.published_on(), name))
            .collect()
    }

    fn has_member_starting(&self, start: NaiveDate, journal_name: &str) -> bool {
        self.members
            .iter()
            .filter(|member| member.period.start() == start)
            .filter_map(|member| self.actor(&member.actor_uid))
            .any(|actor| is_same_person(journal_name, actor.first_name(), actor.last_name()))
    }

    /// Du plus recent au plus ancien.
    pub fn governments(&self) -> &[Government] {
        &self.governments
    }

    /// Membres d'un gouvernement, dans l'ordre protocolaire publie, puis par
    /// intitule du poste et identifiant de mandat pour rester deterministe
    /// entre membres de meme rang. Un membre nomme deux fois (interim, affaires
    /// courantes) apparait une fois par mandat.
    pub fn members_of(&self, government: &GovernmentUid) -> Vec<&GovernmentMember> {
        let mut members: Vec<&GovernmentMember> = self
            .members
            .iter()
            .filter(|m| m.office.government_uid == *government)
            .collect();
        members.sort_by(|a, b| {
            rank(a)
                .cmp(&rank(b))
                .then_with(|| a.office.label().cmp(b.office.label()))
                .then_with(|| a.source_uid.cmp(&b.source_uid))
        });
        members
    }

    /// Debut du plus ancien mandat de chaque membre des gouvernements de la
    /// legislature ; un acteur que la source cite sans le publier est absent.
    pub fn first_appointments(&self) -> Vec<(&Actor, NaiveDate)> {
        let mut since: HashMap<&ActorUid, NaiveDate> = HashMap::new();
        for member in self.members.iter().filter(|member| {
            self.governments
                .iter()
                .any(|government| government.uid == member.office.government_uid)
        }) {
            let start = member.period.start();
            since
                .entry(&member.actor_uid)
                .and_modify(|first| *first = start.min(*first))
                .or_insert(start);
        }
        since
            .into_iter()
            .filter_map(|(uid, since)| Some((self.actor(uid)?, since)))
            .collect()
    }

    /// Acteur du referentiel : `None` si la source le cite sans le publier.
    pub fn actor(&self, uid: &ActorUid) -> Option<&Actor> {
        self.actors.get(uid)
    }

    /// Titulaire precedent d'un mandat : le mandat d'une autre personne, sur
    /// un poste de meme intitule court, termine avant le debut de celui-ci, le
    /// plus recent. Les postes ne sont rapproches que sur un intitule
    /// identique : l'Assemblee cree un poste par titulaire, y compris dans un
    /// meme gouvernement, et ne relie jamais un intitule a celui qu'il
    /// remplace. `None` quand aucun mandat ne remplit ces conditions.
    pub fn predecessor_of(&self, member: &GovernmentMember) -> Option<&GovernmentMember> {
        let label = comparable_label(member.office.short_label());
        let start = member.period.start();
        self.members
            .iter()
            .filter(|other| other.actor_uid != member.actor_uid)
            .filter(|other| other.period.end().is_some_and(|end| end < start))
            .filter(|other| comparable_label(other.office.short_label()) == label)
            .max_by(|a, b| {
                a.period
                    .end()
                    .cmp(&b.period.end())
                    .then_with(|| b.source_uid.cmp(&a.source_uid))
            })
    }

    /// Titulaire suivant d'un mandat : le mandat d'une autre personne dont il
    /// est le predecesseur (`predecessor_of`), le plus ancien. Une meme regle
    /// dans les deux sens : un mandat suivi d'un autre mandat de la meme
    /// personne sur le meme intitule n'a pas de successeur, c'est le dernier
    /// qui en a un.
    pub fn successor_of(&self, member: &GovernmentMember) -> Option<&GovernmentMember> {
        self.members
            .iter()
            .filter(|other| other.actor_uid != member.actor_uid)
            .filter(|other| {
                self.predecessor_of(other)
                    .is_some_and(|predecessor| predecessor.source_uid == member.source_uid)
            })
            .min_by(|a, b| {
                a.period
                    .start()
                    .cmp(&b.period.start())
                    .then_with(|| a.source_uid.cmp(&b.source_uid))
            })
    }
}

/// L'unique element, `None` s'il y en a plusieurs : un rattachement ambigu
/// n'est pas devine.
fn only<'a, T>(mut candidates: impl Iterator<Item = &'a T>) -> Option<&'a T> {
    let first = candidates.next()?;
    candidates.next().is_none().then_some(first)
}

/// Intitule court rendu comparable entre gouvernements : la source alterne
/// espaces insecables et ordinaires, apostrophes typographiques et droites.
fn comparable_label(label: &str) -> String {
    label
        .replace('\u{2019}', "'")
        .split(|c: char| c.is_whitespace())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Cle de tri protocolaire : le rang publie, un membre sans rang venant apres
/// tous les autres.
fn rank(member: &GovernmentMember) -> (bool, u16) {
    match member.precedence {
        Some(value) => (false, value),
        None => (true, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::actor::ActorRole;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn government(uid: &str, name: &str, start: NaiveDate, end: Option<NaiveDate>) -> Government {
        Government::new(
            GovernmentUid::new(uid.to_string()).unwrap(),
            name.to_string(),
            MembershipPeriod::new(start, end).unwrap(),
        )
        .unwrap()
    }

    fn office(uid: &str, government: &str, label: &str) -> Office {
        Office::new(
            OfficeUid::new(uid.to_string()).unwrap(),
            GovernmentUid::new(government.to_string()).unwrap(),
            label.to_string(),
            label.to_string(),
            None,
            MembershipPeriod::new(day(2024, 9, 22), None).unwrap(),
        )
        .unwrap()
    }

    fn member(
        source: &str,
        actor: &str,
        office: Office,
        precedence: Option<u16>,
        start: NaiveDate,
        end: Option<NaiveDate>,
    ) -> GovernmentMember {
        GovernmentMember::new(
            source.to_string(),
            ActorUid::new(actor.to_string()).unwrap(),
            office,
            MembershipQuality::new("Ministre".to_string()).unwrap(),
            "Ministre".to_string(),
            precedence,
            MembershipPeriod::new(start, end).unwrap(),
            None,
        )
        .unwrap()
    }

    #[test]
    fn government_uid_rejects_a_blank_value() {
        assert_eq!(
            GovernmentUid::new("  ".to_string()).unwrap_err(),
            GovernmentError::EmptyGovernmentUid
        );
    }

    #[test]
    fn office_uid_rejects_a_blank_value() {
        assert_eq!(
            OfficeUid::new(String::new()).unwrap_err(),
            GovernmentError::EmptyOfficeUid
        );
    }

    #[test]
    fn government_rejects_a_blank_name() {
        let error = Government::new(
            GovernmentUid::new("PO1".to_string()).unwrap(),
            " ".to_string(),
            MembershipPeriod::new(day(2024, 9, 6), None).unwrap(),
        )
        .unwrap_err();
        assert_eq!(error, GovernmentError::EmptyGovernmentName);
    }

    #[test]
    fn office_rejects_a_blank_label() {
        let error = Office::new(
            OfficeUid::new("PO2".to_string()).unwrap(),
            GovernmentUid::new("PO1".to_string()).unwrap(),
            String::new(),
            "Court".to_string(),
            None,
            MembershipPeriod::new(day(2024, 9, 22), None).unwrap(),
        )
        .unwrap_err();
        assert_eq!(error, GovernmentError::EmptyOfficeLabel);
    }

    #[test]
    fn member_rejects_a_blank_source_uid_or_label() {
        let office = office("PO2", "PO1", "Justice");
        let blank_uid = GovernmentMember::new(
            String::new(),
            ActorUid::new("PA1".to_string()).unwrap(),
            office.clone(),
            MembershipQuality::new("Ministre".to_string()).unwrap(),
            "Ministre".to_string(),
            None,
            MembershipPeriod::new(day(2024, 9, 22), None).unwrap(),
            None,
        )
        .unwrap_err();
        assert_eq!(blank_uid, GovernmentError::EmptyMembershipUid);

        let blank_label = GovernmentMember::new(
            "PM1".to_string(),
            ActorUid::new("PA1".to_string()).unwrap(),
            office,
            MembershipQuality::new("Ministre".to_string()).unwrap(),
            " ".to_string(),
            None,
            MembershipPeriod::new(day(2024, 9, 22), None).unwrap(),
            None,
        )
        .unwrap_err();
        assert_eq!(blank_label, GovernmentError::EmptyMembershipLabel);
    }

    #[test]
    fn a_member_without_end_date_is_ongoing() {
        let ongoing = member(
            "PM1",
            "PA1",
            office("PO2", "PO1", "Justice"),
            None,
            day(2025, 10, 13),
            None,
        );
        let ended = member(
            "PM2",
            "PA1",
            office("PO2", "PO1", "Justice"),
            None,
            day(2025, 10, 5),
            Some(day(2025, 10, 10)),
        );
        assert!(ongoing.is_ongoing());
        assert!(!ended.is_ongoing());
    }

    #[test]
    fn a_government_without_end_date_is_ongoing() {
        assert!(government("PO1", "LECORNU II", day(2025, 10, 11), None).is_ongoing());
        assert!(!government("PO2", "BARNIER", day(2024, 9, 6), Some(day(2024, 12, 13))).is_ongoing());
    }

    #[test]
    fn history_orders_governments_from_the_most_recent() {
        let history = GovernmentHistory::new(
            vec![
                government("PO3", "BARNIER", day(2024, 9, 6), Some(day(2024, 12, 13))),
                government("PO1", "LECORNU II", day(2025, 10, 11), None),
                government("PO2", "BAYROU", day(2024, 12, 14), Some(day(2025, 9, 9))),
            ],
            Vec::new(),
            Vec::new(),
        );

        let names: Vec<&str> = history.governments().iter().map(Government::name).collect();
        assert_eq!(names, vec!["LECORNU II", "BAYROU", "BARNIER"]);
    }

    #[test]
    fn history_orders_members_by_published_rank_then_office() {
        let justice = office("PO10", "PO1", "Justice");
        let culture = office("PO11", "PO1", "Culture");
        let interieur = office("PO12", "PO1", "Intérieur");
        let history = GovernmentHistory::new(
            vec![government("PO1", "LECORNU II", day(2025, 10, 11), None)],
            vec![
                member("PM3", "PA3", justice, Some(30), day(2025, 10, 13), None),
                member("PM4", "PA4", culture, Some(30), day(2025, 10, 13), None),
                member("PM5", "PA5", interieur.clone(), None, day(2025, 10, 13), None),
                member("PM1", "PA1", interieur, Some(1), day(2025, 10, 11), None),
                // Membre du gouvernement precedent : absent de celui-ci.
                member(
                    "PM9",
                    "PA9",
                    office("PO20", "PO2", "Justice"),
                    Some(30),
                    day(2024, 12, 24),
                    Some(day(2025, 9, 9)),
                ),
            ],
            Vec::new(),
        );

        let members = history.members_of(&GovernmentUid::new("PO1".to_string()).unwrap());
        let uids: Vec<&str> = members
            .iter()
            .map(|m| m.source_uid())
            .collect();
        assert_eq!(uids, vec!["PM1", "PM4", "PM3", "PM5"]);
    }

    #[test]
    fn history_keeps_one_entry_per_mandate_of_the_same_person_on_the_same_office() {
        let justice = office("PO10", "PO1", "Justice");
        let history = GovernmentHistory::new(
            vec![government("PO1", "LECORNU II", day(2025, 10, 11), None)],
            vec![
                member(
                    "PM1",
                    "PA1",
                    justice.clone(),
                    Some(20),
                    day(2025, 10, 5),
                    Some(day(2025, 10, 10)),
                ),
                member("PM2", "PA1", justice, Some(20), day(2025, 10, 13), None),
            ],
            Vec::new(),
        );

        let members = history.members_of(&GovernmentUid::new("PO1".to_string()).unwrap());
        assert_eq!(members.len(), 2);
        assert_eq!(members[0].source_uid(), "PM1");
        assert_eq!(members[0].period().end(), Some(day(2025, 10, 10)));
        assert_eq!(members[1].source_uid(), "PM2");
        assert!(members[1].is_ongoing());
    }

    #[test]
    fn history_names_an_actor_known_to_the_registry_only() {
        let actor = Actor::new(
            ActorUid::new("PA1".to_string()).unwrap(),
            None,
            "Gerald".to_string(),
            "Darmanin".to_string(),
            ActorRole::Deputy,
        )
        .unwrap();
        let history = GovernmentHistory::new(Vec::new(), Vec::new(), vec![actor]);

        assert_eq!(
            history
                .actor(&ActorUid::new("PA1".to_string()).unwrap())
                .map(Actor::last_name),
            Some("Darmanin")
        );
        assert!(history
            .actor(&ActorUid::new("PA2".to_string()).unwrap())
            .is_none());
    }

    fn history_of(members: Vec<GovernmentMember>) -> GovernmentHistory {
        GovernmentHistory::new(Vec::new(), members, Vec::new())
    }

    /// RM-02
    #[test]
    fn the_first_appointment_is_the_earliest_start_of_each_published_actor() {
        let actor = Actor::new(
            ActorUid::new("PA1".to_string()).unwrap(),
            None,
            "Jeanne".to_string(),
            "Martin".to_string(),
            ActorRole::Deputy,
        )
        .unwrap();
        let history = GovernmentHistory::new(
            vec![
                government("PO1", "Barnier", day(2024, 9, 21), Some(day(2024, 12, 23))),
                government("PO2", "Bayrou", day(2024, 12, 23), None),
            ],
            vec![
                member("PM1", "PA1", office("PO20", "PO2", "Culture"), None, day(2024, 12, 23), None),
                member("PM2", "PA1", office("PO10", "PO1", "Justice"), None, day(2024, 9, 21), Some(day(2024, 12, 23))),
                member("PM3", "PA2", office("PO11", "PO1", "Culture"), None, day(2024, 9, 21), Some(day(2024, 12, 23))),
            ],
            vec![actor],
        );

        let appointments: Vec<(&str, NaiveDate)> = history
            .first_appointments()
            .into_iter()
            .map(|(actor, since)| (actor.uid().as_str(), since))
            .collect();

        assert_eq!(appointments, vec![("PA1", day(2024, 9, 21))]);
    }

    #[test]
    fn the_predecessor_is_the_latest_other_holder_of_the_same_label() {
        let barnier = member("PM1", "PA1", office("PO10", "PO1", "Culture"), None, day(2024, 9, 21), Some(day(2024, 12, 23)));
        let bayrou = member("PM2", "PA2", office("PO20", "PO2", "Culture"), None, day(2024, 12, 23), Some(day(2026, 2, 26)));
        let current = member("PM3", "PA3", office("PO30", "PO2", "Culture"), None, day(2026, 2, 27), None);
        let history = history_of(vec![barnier, bayrou, current.clone()]);

        let predecessor = history.predecessor_of(&current).unwrap();

        assert_eq!(predecessor.source_uid(), "PM2");
    }

    #[test]
    fn the_predecessor_skips_an_earlier_term_of_the_same_person() {
        let other = member("PM1", "PA1", office("PO10", "PO1", "Justice"), None, day(2024, 9, 21), Some(day(2024, 12, 23)));
        let same_person = member("PM2", "PA2", office("PO20", "PO2", "Justice"), None, day(2024, 12, 23), Some(day(2025, 10, 10)));
        let current = member("PM3", "PA2", office("PO30", "PO3", "Justice"), None, day(2025, 10, 13), None);
        let history = history_of(vec![other, same_person, current.clone()]);

        assert_eq!(history.predecessor_of(&current).unwrap().source_uid(), "PM1");
    }

    #[test]
    fn labels_match_across_non_breaking_spaces_and_typographic_apostrophes() {
        let earlier = member("PM1", "PA1", office("PO10", "PO1", "Europe\u{a0}et affaires \u{e9}trang\u{e8}res d\u{2019}abord"), None, day(2024, 1, 11), Some(day(2024, 9, 5)));
        let current = member("PM2", "PA2", office("PO20", "PO2", "Europe et  affaires \u{e9}trang\u{e8}res d'abord"), None, day(2024, 9, 21), None);
        let history = history_of(vec![earlier, current.clone()]);

        assert_eq!(history.predecessor_of(&current).unwrap().source_uid(), "PM1");
    }

    #[test]
    fn a_renamed_office_has_no_predecessor() {
        let earlier = member("PM1", "PA1", office("PO10", "PO1", "Arm\u{e9}es"), None, day(2024, 9, 21), Some(day(2025, 10, 10)));
        let current = member("PM2", "PA2", office("PO20", "PO2", "Arm\u{e9}es et anciens combattants"), None, day(2025, 10, 13), None);
        let history = history_of(vec![earlier, current.clone()]);

        assert!(history.predecessor_of(&current).is_none());
    }

    #[test]
    fn a_term_still_running_or_ending_after_the_start_is_not_a_predecessor() {
        let overlapping = member("PM1", "PA1", office("PO10", "PO1", "Culture"), None, day(2024, 9, 21), Some(day(2026, 3, 1)));
        let ongoing = member("PM2", "PA2", office("PO20", "PO1", "Culture"), None, day(2024, 9, 21), None);
        let current = member("PM3", "PA3", office("PO30", "PO2", "Culture"), None, day(2026, 2, 27), None);
        let history = history_of(vec![overlapping, ongoing, current.clone()]);

        assert!(history.predecessor_of(&current).is_none());
    }

    #[test]
    fn the_successor_is_the_term_that_names_this_one_as_its_predecessor() {
        let dati = member("PM1", "PA1", office("PO10", "PO1", "Culture"), None, day(2025, 10, 13), Some(day(2026, 2, 26)));
        let pegard = member("PM2", "PA2", office("PO20", "PO1", "Culture"), None, day(2026, 2, 27), None);
        let history = history_of(vec![dati.clone(), pegard]);

        assert_eq!(history.successor_of(&dati).unwrap().source_uid(), "PM2");
    }

    #[test]
    fn an_earlier_term_followed_by_the_same_person_has_no_successor() {
        let attal = member("PM1", "PA1", office("PO10", "PO1", "Culture"), None, day(2024, 1, 12), Some(day(2024, 9, 5)));
        let barnier = member("PM2", "PA1", office("PO20", "PO2", "Culture"), None, day(2024, 9, 22), Some(day(2026, 2, 26)));
        let pegard = member("PM3", "PA2", office("PO30", "PO2", "Culture"), None, day(2026, 2, 27), None);
        let history = history_of(vec![attal.clone(), barnier.clone(), pegard]);

        assert!(history.successor_of(&attal).is_none());
        assert_eq!(history.successor_of(&barnier).unwrap().source_uid(), "PM3");
    }

    #[test]
    fn a_running_term_has_no_successor() {
        let current = member("PM1", "PA1", office("PO10", "PO1", "Justice"), None, day(2025, 10, 13), None);
        let history = history_of(vec![current.clone()]);

        assert!(history.successor_of(&current).is_none());
    }

    fn decree(title: &str, signed_on: NaiveDate, articles: &[&str]) -> GovernmentDecree {
        GovernmentDecree::new(
            "JORFTEXT000055070176".to_string(),
            "HRUX2629898D".to_string(),
            signed_on,
            signed_on.succ_opt().unwrap(),
            title.to_string(),
            articles.iter().map(|article| article.to_string()).collect(),
        )
        .unwrap()
    }

    fn person(uid: &str, first_name: &str, last_name: &str) -> Actor {
        Actor::new(
            ActorUid::new(uid.to_string()).unwrap(),
            None,
            first_name.to_string(),
            last_name.to_string(),
            ActorRole::Other,
        )
        .unwrap()
    }

    /// Gouvernement du 1er au 30 juin, dont Anne Durand est membre jusqu'a `end`.
    fn june_history(end: Option<NaiveDate>, decrees: Vec<GovernmentDecree>) -> GovernmentHistory {
        GovernmentHistory::new(
            vec![government("PO1", "UN", day(2026, 6, 1), Some(day(2026, 6, 30)))],
            vec![member("PM1", "PA1", office("PO2", "PO1", "Ministère"), None, day(2026, 6, 1), end)],
            vec![person("PA1", "Anne", "Durand")],
        )
        .with_decrees(decrees)
    }

    const COMPOSITION: &str = "Décret du 1er juin 2026 relatif à la composition du Gouvernement";
    const CESSATION: &str = "Décret du 1er juin 2026 relatif à la cessation des fonctions du Gouvernement";

    fn source_uids(members: Vec<&GovernmentMember>) -> Vec<&str> {
        members.into_iter().map(|m| m.source_uid()).collect()
    }

    #[test]
    fn an_early_departure_is_unexplained_until_a_decree_published_the_day_after_names_the_person() {
        let end = Some(day(2026, 6, 10));
        let ending = decree(COMPOSITION, day(2026, 6, 10), &["Il est mis fin aux fonctions de Mme Anne DURAND."]);

        assert_eq!(source_uids(june_history(end, vec![]).members_without_end_decree()), ["PM1"]);
        assert!(june_history(end, vec![ending]).members_without_end_decree().is_empty());
    }

    #[test]
    fn a_departure_with_the_government_is_explained_by_its_resignation_decree() {
        let end = Some(day(2026, 6, 30));
        let resignation = decree(CESSATION, day(2026, 6, 20), &["Il est mis fin aux fonctions du Gouvernement."]);

        assert_eq!(source_uids(june_history(end, vec![]).members_without_end_decree()), ["PM1"]);
        assert!(june_history(end, vec![resignation]).members_without_end_decree().is_empty());
    }

    #[test]
    fn a_running_membership_needs_no_end_decree() {
        assert!(june_history(None, vec![]).members_without_end_decree().is_empty());
    }

    #[test]
    fn an_appointee_without_membership_starting_on_publication_is_reported() {
        let articles = ["Sont nommés ministres :\nMme Anne DURAND, ministre de la culture ;\nM. Paul MARTIN, ministre des sports."];
        let known = decree(COMPOSITION, day(2026, 5, 31), &articles);
        let later = decree(COMPOSITION, day(2026, 6, 14), &["Mme Anne DURAND est nommée ministre des sports."]);
        let history = june_history(None, vec![known, later]);

        let reported: Vec<(NaiveDate, &str)> = history
            .appointees_without_membership()
            .into_iter()
            .map(|(decree, name)| (decree.published_on(), name))
            .collect();

        assert_eq!(reported, [(day(2026, 6, 1), "Paul MARTIN"), (day(2026, 6, 15), "Anne DURAND")]);
    }

    #[test]
    fn an_appointee_of_a_government_older_than_the_history_is_not_reported() {
        let older = decree(COMPOSITION, day(2026, 5, 1), &["M. Paul MARTIN est nommé ministre des sports."]);

        assert!(june_history(None, vec![older]).appointees_without_membership().is_empty());
    }
}
