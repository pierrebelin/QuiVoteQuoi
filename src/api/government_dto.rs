use chrono::NaiveDate;
use serde::Serialize;

use crate::domain::government::{Government, GovernmentHistory, GovernmentMember, Office};
use crate::domain::government_decree::GovernmentDecree;

#[derive(Debug, Serialize)]
pub struct OfficeDto {
    pub uid: String,
    pub label: String,
    pub short_label: String,
    /// Rang publié du poste dans l'ordre protocolaire.
    pub precedence: Option<u16>,
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
    pub ongoing: bool,
}

impl From<&Office> for OfficeDto {
    fn from(office: &Office) -> Self {
        Self {
            uid: office.uid().as_str().to_string(),
            label: office.label().to_string(),
            short_label: office.short_label().to_string(),
            precedence: office.precedence(),
            start: office.period().start(),
            end: office.period().end(),
            ongoing: office.is_ongoing(),
        }
    }
}

/// Decret publie au Journal officiel, reference et lien Legifrance.
#[derive(Debug, Serialize)]
pub struct DecreeDto {
    pub nor: String,
    pub title: String,
    pub signed_on: NaiveDate,
    pub published_on: NaiveDate,
    pub url: String,
}

impl From<&GovernmentDecree> for DecreeDto {
    fn from(decree: &GovernmentDecree) -> Self {
        Self {
            nor: decree.nor().to_string(),
            title: decree.title().to_string(),
            signed_on: decree.signed_on(),
            published_on: decree.published_on(),
            url: decree.url(),
        }
    }
}

/// Titulaire precedent ou suivant d'un poste de meme intitule (voir
/// `GovernmentHistory::predecessor_of` et `successor_of`).
#[derive(Debug, Serialize)]
pub struct HolderDto {
    pub actor_uid: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub official_url: Option<String>,
    /// Nom court du gouvernement ou il a exerce, tel que publie.
    pub government_name: Option<String>,
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
}

impl HolderDto {
    fn new(member: &GovernmentMember, history: &GovernmentHistory) -> Self {
        let actor = history.actor(member.actor_uid());
        let government_name = history
            .governments()
            .iter()
            .find(|government| government.uid() == member.office().government_uid())
            .map(|government| government.name().to_string());
        Self {
            actor_uid: member.actor_uid().as_str().to_string(),
            first_name: actor.map(|actor| actor.first_name().to_string()),
            last_name: actor.map(|actor| actor.last_name().to_string()),
            official_url: actor.and_then(|actor| actor.official_url()),
            government_name,
            start: member.period().start(),
            end: member.period().end(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct GovernmentMemberDto {
    pub source_uid: String,
    pub actor_uid: String,
    /// `None` quand la source cite un acteur qu'elle ne publie pas.
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    /// Page de la fiche depute : émise seulement si l'acteur a siege pendant la
    /// legislature, selon le role lu au referentiel (ACTEURS RM-04).
    pub official_url: Option<String>,
    pub office: OfficeDto,
    pub quality: String,
    pub label: String,
    /// Rang publié du membre dans l'ordre protocolaire du Gouvernement.
    pub precedence: Option<u16>,
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
    pub ongoing: bool,
    /// Date de publication publiee par l'Assemblee nationale, pas celle d'un
    /// decret : le jeu de donnees n'en porte aucun.
    pub publication_date: Option<NaiveDate>,
    /// Decret de nomination ; `None` si aucun n'est rattache avec certitude.
    pub appointment_decree: Option<DecreeDto>,
    /// Decrets d'attributions de sa fonction, du plus ancien au plus recent.
    pub attribution_decrees: Vec<DecreeDto>,
    /// Decret qui met fin au mandat ou change la fonction de la personne.
    pub end_decree: Option<DecreeDto>,
    /// `None` quand aucun titulaire precedent ne porte le meme intitule.
    pub predecessor: Option<HolderDto>,
    /// `None` quand aucun titulaire suivant ne le nomme comme predecesseur.
    pub successor: Option<HolderDto>,
}

impl GovernmentMemberDto {
    pub fn new(member: &GovernmentMember, history: &GovernmentHistory) -> Self {
        let actor = history.actor(member.actor_uid());
        let (first_name, last_name, official_url) = match actor {
            Some(actor) => (
                Some(actor.first_name().to_string()),
                Some(actor.last_name().to_string()),
                actor.official_url(),
            ),
            None => (None, None, None),
        };
        Self {
            source_uid: member.source_uid().to_string(),
            actor_uid: member.actor_uid().as_str().to_string(),
            first_name,
            last_name,
            official_url,
            office: OfficeDto::from(member.office()),
            quality: member.quality().as_str().to_string(),
            label: member.label().to_string(),
            precedence: member.precedence(),
            start: member.period().start(),
            end: member.period().end(),
            ongoing: member.is_ongoing(),
            publication_date: member.publication_date(),
            appointment_decree: history.appointment_decree_of(member).map(DecreeDto::from),
            attribution_decrees: history
                .attribution_decrees_of(member)
                .into_iter()
                .map(DecreeDto::from)
                .collect(),
            end_decree: history.end_decree_of(member).map(DecreeDto::from),
            predecessor: history
                .predecessor_of(member)
                .map(|predecessor| HolderDto::new(predecessor, history)),
            successor: history
                .successor_of(member)
                .map(|successor| HolderDto::new(successor, history)),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct GovernmentDto {
    pub uid: String,
    /// Nom court publie par l'Assemblee nationale.
    pub name: String,
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
    pub ongoing: bool,
    /// Decret mettant fin aux fonctions du gouvernement ; sa date precede
    /// `end` tant que le gouvernement a expedie les affaires courantes.
    pub cessation_decree: Option<DecreeDto>,
    /// Membres dans l'ordre protocolaire publie ; vide si la source n'en
    /// publie aucun pour ce gouvernement.
    pub members: Vec<GovernmentMemberDto>,
}

impl GovernmentDto {
    pub fn new(government: &Government, history: &GovernmentHistory) -> Self {
        Self {
            uid: government.uid().as_str().to_string(),
            name: government.name().to_string(),
            start: government.period().start(),
            end: government.period().end(),
            ongoing: government.is_ongoing(),
            cessation_decree: history.cessation_decree_of(government).map(DecreeDto::from),
            members: history
                .members_of(government.uid())
                .into_iter()
                .map(|member| GovernmentMemberDto::new(member, history))
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct GovernmentResponse {
    /// Du plus recent au plus ancien.
    pub governments: Vec<GovernmentDto>,
}

impl From<&GovernmentHistory> for GovernmentResponse {
    fn from(history: &GovernmentHistory) -> Self {
        Self {
            governments: history
                .governments()
                .iter()
                .map(|government| GovernmentDto::new(government, history))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::actor::{Actor, ActorRole, ActorUid, MembershipPeriod, MembershipQuality};
    use crate::domain::government::{GovernmentHistory, GovernmentMember, GovernmentUid, Office, OfficeUid};

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn member(
        actor_uid: &str,
        source: &str,
        start: NaiveDate,
        end: Option<NaiveDate>,
    ) -> GovernmentMember {
        let office = Office::new(
            OfficeUid::new("PO10".to_string()).unwrap(),
            GovernmentUid::new("PO1".to_string()).unwrap(),
            "Justice".to_string(),
            "Justice".to_string(),
            Some(20),
            MembershipPeriod::new(day(2024, 9, 22), None).unwrap(),
        )
        .unwrap();
        GovernmentMember::new(
            source.to_string(),
            ActorUid::new(actor_uid.to_string()).unwrap(),
            office,
            MembershipQuality::new("Ministre délégué".to_string()).unwrap(),
            "Ministre déléguée".to_string(),
            Some(40),
            MembershipPeriod::new(start, end).unwrap(),
            Some(start),
        )
        .unwrap()
    }

    fn actor(uid: &str, role: ActorRole) -> Actor {
        Actor::new(
            ActorUid::new(uid.to_string()).unwrap(),
            Some("Mme".to_string()),
            "Olga".to_string(),
            "Givernet".to_string(),
            role,
        )
        .unwrap()
    }

    fn history(actors: Vec<Actor>) -> GovernmentHistory {
        GovernmentHistory::new(
            vec![Government::new(
                GovernmentUid::new("PO1".to_string()).unwrap(),
                "BARNIER".to_string(),
                MembershipPeriod::new(day(2024, 9, 6), Some(day(2024, 12, 13))).unwrap(),
            )
            .unwrap()],
            vec![
                member("PA1", "PM1", day(2024, 9, 22), Some(day(2024, 12, 13))),
                member("PA2", "PM2", day(2025, 10, 13), None),
            ],
            actors,
        )
    }

    #[test]
    fn serves_each_government_with_its_published_name_and_period() {
        let response = GovernmentResponse::from(&history(Vec::new()));

        assert_eq!(response.governments.len(), 1);
        let government = &response.governments[0];
        assert_eq!(government.uid, "PO1");
        assert_eq!(government.name, "BARNIER");
        assert_eq!(government.start, day(2024, 9, 6));
        assert_eq!(government.end, Some(day(2024, 12, 13)));
        assert!(!government.ongoing);
    }

    #[test]
    fn serves_a_member_with_published_labels_rank_and_dates() {
        let response = GovernmentResponse::from(&history(vec![actor("PA1", ActorRole::Minister)]));
        let member = &response.governments[0].members[0];

        assert_eq!(member.source_uid, "PM1");
        assert_eq!(member.actor_uid, "PA1");
        assert_eq!(member.first_name.as_deref(), Some("Olga"));
        assert_eq!(member.last_name.as_deref(), Some("Givernet"));
        assert_eq!(member.office.uid, "PO10");
        assert_eq!(member.office.label, "Justice");
        assert_eq!(member.office.precedence, Some(20));
        assert_eq!(member.quality, "Ministre délégué");
        assert_eq!(member.label, "Ministre déléguée");
        assert_eq!(member.precedence, Some(40));
        assert_eq!(member.start, day(2024, 9, 22));
        assert_eq!(member.end, Some(day(2024, 12, 13)));
        assert!(!member.ongoing);
        assert_eq!(member.publication_date, Some(day(2024, 9, 22)));
    }

    #[test]
    fn links_a_member_to_the_deputy_page_only_when_the_registry_knows_a_deputy() {
        let response = GovernmentResponse::from(&history(vec![
            actor("PA1", ActorRole::Minister),
            actor("PA2", ActorRole::Deputy),
        ]));
        let minister = &response.governments[0].members[0];
        let deputy = &response.governments[0].members[1];

        assert_eq!(minister.official_url, None);
        assert_eq!(
            deputy.official_url.as_deref(),
            Some("https://www.assemblee-nationale.fr/dyn/deputes/PA2")
        );
    }

    #[test]
    fn leaves_a_member_unnamed_when_the_source_does_not_publish_the_actor() {
        let response = GovernmentResponse::from(&history(Vec::new()));
        let member = &response.governments[0].members[1];

        assert_eq!(member.first_name, None);
        assert_eq!(member.last_name, None);
        assert_eq!(member.official_url, None);
        assert!(member.ongoing);
    }

    #[test]
    fn serializes_an_unpublished_actor_with_null_names_and_an_ongoing_member_without_end() {
        let response = GovernmentResponse::from(&history(Vec::new()));
        let json = serde_json::to_value(&response).unwrap();
        let member = &json["governments"][0]["members"][1];

        assert_eq!(member["first_name"], serde_json::Value::Null);
        assert_eq!(member["official_url"], serde_json::Value::Null);
        assert_eq!(member["end"], serde_json::Value::Null);
        assert_eq!(member["ongoing"], true);
    }

    #[test]
    fn serves_the_previous_holder_of_the_same_office_label_with_its_government() {
        let response = GovernmentResponse::from(&history(vec![actor("PA1", ActorRole::Deputy)]));
        let first = &response.governments[0].members[0];
        let second = &response.governments[0].members[1];

        assert!(first.predecessor.is_none());
        let predecessor = second.predecessor.as_ref().unwrap();
        assert_eq!(predecessor.actor_uid, "PA1");
        assert_eq!(predecessor.last_name.as_deref(), Some("Givernet"));
        assert_eq!(
            predecessor.official_url.as_deref(),
            Some("https://www.assemblee-nationale.fr/dyn/deputes/PA1")
        );
        assert_eq!(predecessor.government_name.as_deref(), Some("BARNIER"));
        assert_eq!(predecessor.start, day(2024, 9, 22));
        assert_eq!(predecessor.end, Some(day(2024, 12, 13)));
    }

    #[test]
    fn serves_the_next_holder_of_the_same_office_label_with_its_government() {
        let response = GovernmentResponse::from(&history(Vec::new()));
        let first = &response.governments[0].members[0];
        let second = &response.governments[0].members[1];

        let successor = first.successor.as_ref().unwrap();
        assert_eq!(successor.actor_uid, "PA2");
        assert_eq!(successor.start, day(2025, 10, 13));
        assert!(successor.end.is_none());
        assert!(second.successor.is_none());
    }
}
