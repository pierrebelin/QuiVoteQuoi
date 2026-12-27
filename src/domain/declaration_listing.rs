//! Liste des declarations publiee par la HATVP : quelles declarations d'interets
//! reviennent a quel declarant, et lesquelles ne se rattachent a personne.

use std::collections::HashMap;

use chrono::NaiveDate;

use super::actor::ActorUid;
use super::government_decree::is_same_full_name;

/// Type de mandat d'un depute dans la liste de la HATVP.
const DEPUTY_MANDATE: &str = "depute";
/// Type de mandat d'un membre du Gouvernement dans cette liste.
const GOVERNMENT_MANDATE: &str = "gouvernement";
/// Prefixe de l'identifiant d'acteur, que la liste de la HATVP omet.
const ACTOR_UID_PREFIX: &str = "PA";
const DOCUMENT_EXTENSION: &str = ".xml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeclarantCapacity {
    Deputy,
    GovernmentMember,
}

impl DeclarantCapacity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Deputy => "deputy",
            Self::GovernmentMember => "government_member",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "deputy" => Some(Self::Deputy),
            "government_member" => Some(Self::GovernmentMember),
            _ => None,
        }
    }
}

/// Nature d'une declaration d'interets. Le patrimoine n'en a aucune : ses
/// declarations ne sortent jamais de la liste (RM-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclarationKind {
    Initial,
    Amended,
}

impl DeclarationKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Initial => "di",
            Self::Amended => "dim",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "dia" | "di" => Some(Self::Initial),
            "diam" | "dim" => Some(Self::Amended),
            _ => None,
        }
    }
}

/// Nom du fichier d'une declaration publiee : il entre dans une URL, d'ou les
/// seuls signes que la HATVP emploie (accents et parentheses des noms compris).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DocumentName(String);

impl DocumentName {
    pub fn parse(raw: &str) -> Option<Self> {
        let stem = raw.strip_suffix(DOCUMENT_EXTENSION)?;
        let is_safe = !stem.is_empty()
            && stem
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '.' | '(' | ')'));
        is_safe.then(|| Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Une ligne de la liste, telle que la source l'ecrit.
#[derive(Debug, Clone)]
pub struct NewListedDeclaration {
    pub mandate_type: String,
    pub document_type: String,
    pub first_name: String,
    pub last_name: String,
    pub assembly_id: Option<String>,
    pub deposited_on: Option<NaiveDate>,
    pub published_on: Option<NaiveDate>,
    pub document: Option<String>,
    pub page_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedDeclaration {
    capacity: DeclarantCapacity,
    kind: DeclarationKind,
    first_name: String,
    last_name: String,
    assembly_id: Option<String>,
    deposited_on: Option<NaiveDate>,
    published_on: Option<NaiveDate>,
    document: Option<DocumentName>,
    page_path: String,
}

impl ListedDeclaration {
    /// `None` hors declarations d'interets, et hors deputes et membres du
    /// Gouvernement.
    pub fn from_listing(listed: NewListedDeclaration) -> Option<Self> {
        let capacity = match listed.mandate_type.as_str() {
            DEPUTY_MANDATE => DeclarantCapacity::Deputy,
            GOVERNMENT_MANDATE => DeclarantCapacity::GovernmentMember,
            _ => return None,
        };
        Some(Self {
            capacity,
            kind: DeclarationKind::parse(&listed.document_type)?,
            first_name: listed.first_name,
            last_name: listed.last_name,
            assembly_id: listed.assembly_id.filter(|id| !id.is_empty()),
            deposited_on: listed.deposited_on,
            published_on: listed.published_on,
            document: listed.document.as_deref().and_then(DocumentName::parse),
            page_path: listed.page_path,
        })
    }

    pub fn capacity(&self) -> DeclarantCapacity {
        self.capacity
    }

    pub fn kind(&self) -> DeclarationKind {
        self.kind
    }

    pub fn first_name(&self) -> &str {
        &self.first_name
    }

    pub fn last_name(&self) -> &str {
        &self.last_name
    }

    pub fn assembly_id(&self) -> Option<&str> {
        self.assembly_id.as_deref()
    }

    pub fn deposited_on(&self) -> Option<NaiveDate> {
        self.deposited_on
    }

    pub fn published_on(&self) -> Option<NaiveDate> {
        self.published_on
    }

    pub fn document(&self) -> Option<&DocumentName> {
        self.document.as_ref()
    }

    pub fn page_path(&self) -> &str {
        &self.page_path
    }

    fn is_waiting(&self) -> bool {
        self.document.is_none() && self.published_on.is_none()
    }

    fn is_made_since(&self, since: NaiveDate) -> bool {
        self.deposited_on.is_none_or(|deposited| deposited >= since)
    }

    /// Meme qualite et meme nom complet, ni plus ni moins.
    fn may_belong_to(&self, declarant: &Declarant) -> bool {
        self.capacity == declarant.capacity
            && is_same_full_name(
                &format!("{} {}", self.first_name, self.last_name),
                &declarant.first_name,
                &declarant.last_name,
            )
    }

    /// RM-04 : la seule personne de cette qualite qui porte ce nom.
    fn only_namesake(&self, declarants: &[Declarant]) -> Result<usize, UnattachedReason> {
        let mut namesakes = declarants
            .iter()
            .enumerate()
            .filter(|(_, declarant)| self.may_belong_to(declarant));
        match (namesakes.next(), namesakes.next()) {
            (Some((position, _)), None) => Ok(position),
            (Some(_), Some(_)) => Err(UnattachedReason::SharedName),
            (None, _) => Err(UnattachedReason::UnknownPerson),
        }
    }
}

/// Personne dont le site attend une declaration.
#[derive(Debug, Clone)]
pub struct Declarant {
    pub actor_uid: ActorUid,
    pub first_name: String,
    pub last_name: String,
    pub capacity: DeclarantCapacity,
    pub since: NaiveDate,
}

/// Ce que la liste dit d'un declarant.
#[derive(Debug, Clone)]
pub struct DeclarantPlan {
    actor_uid: ActorUid,
    capacity: DeclarantCapacity,
    published: Vec<ListedDeclaration>,
    pending_since: Option<NaiveDate>,
    carried: bool,
}

impl DeclarantPlan {
    /// `attached` : les depots rattaches au declarant depuis son entree en fonction.
    fn settle(
        declarant: &Declarant,
        attached: Vec<ListedDeclaration>,
        unattached: &[UnattachedDeclaration],
    ) -> Self {
        let is_listed_as_published = attached.iter().any(|d| !d.is_waiting());
        let is_doubtful = attached.is_empty()
            && unattached
                .iter()
                .any(|u| u.declaration.may_belong_to(declarant));
        let waiting_since = attached
            .iter()
            .filter(|d| d.is_waiting())
            .filter_map(|d| d.deposited_on)
            .max();
        let mut published: Vec<_> = attached
            .into_iter()
            .filter(|d| d.document.is_some())
            .collect();
        // RM-05 : depot le plus recent d'abord, la modificative a date egale.
        published.sort_by_key(|d| {
            std::cmp::Reverse((d.deposited_on, d.kind == DeclarationKind::Amended))
        });
        let latest = published.first().and_then(|d| d.deposited_on);
        // Une ligne publiee sans fichier accepte interdit de conclure a l'absence.
        let carried = !published.is_empty() || (!is_listed_as_published && !is_doubtful);
        Self {
            actor_uid: declarant.actor_uid.clone(),
            capacity: declarant.capacity,
            pending_since: waiting_since.filter(|day| latest.is_none_or(|latest| *day > latest)),
            published,
            carried,
        }
    }

    pub fn actor_uid(&self) -> &ActorUid {
        &self.actor_uid
    }

    pub fn capacity(&self) -> DeclarantCapacity {
        self.capacity
    }

    pub fn published(&self) -> &[ListedDeclaration] {
        &self.published
    }

    pub fn pending_since(&self) -> Option<NaiveDate> {
        self.pending_since
    }

    pub fn is_carried(&self) -> bool {
        self.carried
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnattachedReason {
    NoIdentifier,
    UnknownPerson,
    SharedName,
    BeforeAppointment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnattachedDeclaration {
    pub declaration: ListedDeclaration,
    pub reason: UnattachedReason,
}

#[derive(Debug, Clone)]
pub struct DeclarationPlan {
    declarants: Vec<DeclarantPlan>,
    unattached: Vec<UnattachedDeclaration>,
}

impl DeclarationPlan {
    /// Un depute est rattache par le seul identifiant de l'Assemblee, un membre
    /// du Gouvernement, qui n'en a pas dans la liste, par son nom complet.
    /// Un depot non rattache anterieur a toute entree en fonction dans sa
    /// qualite est ecarte.
    pub fn from_listing(listed: Vec<ListedDeclaration>, declarants: &[Declarant]) -> Self {
        let deputies: HashMap<&str, usize> = declarants
            .iter()
            .enumerate()
            .filter(|(_, d)| d.capacity == DeclarantCapacity::Deputy)
            .map(|(i, d)| (d.actor_uid.as_str(), i))
            .collect();
        let mut attached = vec![Vec::new(); declarants.len()];
        let mut unattached = Vec::new();
        for declaration in listed {
            let found = match declaration.capacity {
                DeclarantCapacity::Deputy => match &declaration.assembly_id {
                    None => Err(UnattachedReason::NoIdentifier),
                    Some(id) => deputies
                        .get(format!("{ACTOR_UID_PREFIX}{id}").as_str())
                        .copied()
                        .ok_or(UnattachedReason::UnknownPerson),
                },
                DeclarantCapacity::GovernmentMember => declaration.only_namesake(declarants),
            };
            let reason = match found {
                Ok(i) if declaration.is_made_since(declarants[i].since) => {
                    attached[i].push(declaration);
                    continue;
                }
                // Le depot d'avant la legislature d'un depute n'est pas liste.
                Ok(_) if declaration.capacity == DeclarantCapacity::Deputy => continue,
                Ok(_) => UnattachedReason::BeforeAppointment,
                Err(reason) => reason,
            };
            let earliest = declarants
                .iter()
                .filter(|d| d.capacity == declaration.capacity)
                .map(|d| d.since)
                .min();
            if earliest.is_none_or(|since| declaration.is_made_since(since)) {
                unattached.push(UnattachedDeclaration {
                    declaration,
                    reason,
                });
            }
        }
        Self {
            declarants: declarants
                .iter()
                .zip(attached)
                .map(|(declarant, rows)| DeclarantPlan::settle(declarant, rows, &unattached))
                .collect(),
            unattached,
        }
    }

    pub fn declarants(&self) -> &[DeclarantPlan] {
        &self.declarants
    }

    pub fn unattached(&self) -> &[UnattachedDeclaration] {
        &self.unattached
    }

    /// Deputes dont la liste porte un depot, publie ou en attente.
    pub fn declaring_deputies(&self) -> usize {
        self.declarants
            .iter()
            .filter(|p| p.capacity == DeclarantCapacity::Deputy)
            .filter(|p| !p.published.is_empty() || p.pending_since.is_some())
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    /// Declaration d'interets initiale de depute, publiee avec son fichier.
    fn row(assembly_id: &str, document: &str, deposited_on: NaiveDate) -> NewListedDeclaration {
        NewListedDeclaration {
            mandate_type: "depute".to_string(),
            document_type: "di".to_string(),
            first_name: "Jeanne".to_string(),
            last_name: "Martin".to_string(),
            assembly_id: Some(assembly_id.to_string()),
            deposited_on: Some(deposited_on),
            published_on: Some(deposited_on),
            document: Some(document.to_string()),
            page_path: "/pages_nominatives/martin-jeanne".to_string(),
        }
    }

    fn amended(mut row: NewListedDeclaration) -> NewListedDeclaration {
        row.document_type = "dim".to_string();
        row
    }

    fn waiting(mut row: NewListedDeclaration) -> NewListedDeclaration {
        row.published_on = None;
        row.document = None;
        row
    }

    fn deputy(uid: &str, first: &str, last: &str) -> Declarant {
        Declarant {
            actor_uid: ActorUid::new(uid.to_string()).unwrap(),
            first_name: first.to_string(),
            last_name: last.to_string(),
            capacity: DeclarantCapacity::Deputy,
            since: day(2024, 7, 8),
        }
    }

    fn plan_of(rows: Vec<NewListedDeclaration>, declarants: &[Declarant]) -> DeclarationPlan {
        let listed = rows
            .into_iter()
            .filter_map(ListedDeclaration::from_listing)
            .collect();
        DeclarationPlan::from_listing(listed, declarants)
    }

    fn plan_for<'a>(plan: &'a DeclarationPlan, uid: &str) -> Option<&'a DeclarantPlan> {
        plan.declarants()
            .iter()
            .find(|p| p.actor_uid().as_str() == uid)
    }

    fn documents<'a>(plan: &'a DeclarationPlan, uid: &str) -> Vec<&'a str> {
        plan_for(plan, uid)
            .into_iter()
            .flat_map(DeclarantPlan::published)
            .filter_map(|d| d.document().map(DocumentName::as_str))
            .collect()
    }

    fn unattached(plan: &DeclarationPlan) -> Vec<(Option<&str>, UnattachedReason)> {
        plan.unattached()
            .iter()
            .map(|u| {
                (
                    u.declaration.document().map(DocumentName::as_str),
                    u.reason,
                )
            })
            .collect()
    }

    // [RM HATVP/RM-03]
    #[test]
    fn should_attach_a_deputy_declaration_by_its_assembly_identifier() {
        let mut senator = row("1", "senator.xml", day(2024, 9, 1));
        senator.mandate_type = "senateur".to_string();

        let plan = plan_of(
            vec![
                row("1", "jeanne.xml", day(2024, 9, 1)),
                row("999", "stranger.xml", day(2024, 9, 1)),
                senator,
            ],
            &[
                deputy("PA1", "Jeanne", "Martin"),
                deputy("PA2", "Paul", "Durand"),
            ],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["jeanne.xml"]);
        assert_eq!(documents(&plan, "PA2"), Vec::<&str>::new());
        assert_eq!(
            unattached(&plan),
            vec![(Some("stranger.xml"), UnattachedReason::UnknownPerson)]
        );
        assert_eq!(plan.declarants().len(), 2);
        assert_eq!(plan.declaring_deputies(), 1);
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_keep_the_latest_published_deposit_whether_initial_or_amended() {
        let plan = plan_of(
            vec![
                row("1", "initial-old.xml", day(2024, 9, 1)),
                amended(row("1", "amended-new.xml", day(2025, 3, 1))),
                amended(row("2", "amended-old.xml", day(2024, 9, 1))),
                row("2", "initial-new.xml", day(2025, 3, 1)),
            ],
            &[
                deputy("PA1", "Jeanne", "Martin"),
                deputy("PA2", "Paul", "Durand"),
            ],
        );

        assert_eq!(
            documents(&plan, "PA1"),
            vec!["amended-new.xml", "initial-old.xml"]
        );
        assert_eq!(
            documents(&plan, "PA2"),
            vec!["initial-new.xml", "amended-old.xml"]
        );
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_prefer_the_amended_declaration_when_two_share_a_deposit_date() {
        let plan = plan_of(
            vec![
                row("1", "initial.xml", day(2025, 3, 1)),
                amended(row("1", "amended.xml", day(2025, 3, 1))),
            ],
            &[deputy("PA1", "Jeanne", "Martin")],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["amended.xml", "initial.xml"]);
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_report_a_newer_deposit_still_waiting_for_publication() {
        let plan = plan_of(
            vec![
                row("1", "published.xml", day(2024, 9, 1)),
                waiting(row("1", "", day(2025, 3, 1))),
                waiting(row("2", "", day(2025, 4, 1))),
            ],
            &[
                deputy("PA1", "Jeanne", "Martin"),
                deputy("PA2", "Paul", "Durand"),
            ],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["published.xml"]);
        assert_eq!(
            plan_for(&plan, "PA1").and_then(DeclarantPlan::pending_since),
            Some(day(2025, 3, 1))
        );
        assert_eq!(
            plan_for(&plan, "PA2").and_then(DeclarantPlan::pending_since),
            Some(day(2025, 4, 1))
        );
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_report_an_older_waiting_deposit_as_nothing_pending() {
        let plan = plan_of(
            vec![
                waiting(row("1", "", day(2024, 9, 1))),
                row("1", "published.xml", day(2025, 3, 1)),
            ],
            &[deputy("PA1", "Jeanne", "Martin")],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["published.xml"]);
        assert_eq!(
            plan_for(&plan, "PA1").map(DeclarantPlan::pending_since),
            Some(None)
        );
    }

    /// [RM HATVP/RM-05]
    #[test]
    fn should_accept_the_accents_and_parentheses_of_a_published_file_name() {
        for name in [
            "exemple-iñès-dia1-depute-64.xml",
            "exemple-(alpes-maritimes)-jeanne-diam2-depute-06.xml",
        ] {
            let accepted = DocumentName::parse(name);
            assert_eq!(accepted.as_ref().map(DocumentName::as_str), Some(name));
        }
    }

    /// [RM HATVP/RM-05]
    #[test]
    fn should_refuse_a_file_name_that_would_change_the_address_read() {
        for name in [
            "../secret.xml",
            "a/b.xml",
            "a\\b.xml",
            "a%2Fb.xml",
            "a?b.xml",
            "a#b.xml",
            "a b.xml",
            "a:b.xml",
            "a@b.xml",
            ".xml",
            "a.pdf",
        ] {
            assert_eq!(DocumentName::parse(name), None, "{name}");
        }
    }

    // [RM HATVP/RM-01]
    #[test]
    fn should_never_list_a_wealth_declaration_nor_an_unknown_kind() {
        let listed = |document_type: &str| {
            let mut row = row("1", "declaration.xml", day(2024, 9, 1));
            row.document_type = document_type.to_string();
            ListedDeclaration::from_listing(row).map(|d| d.kind())
        };

        assert_eq!(listed("dia"), Some(DeclarationKind::Initial));
        assert_eq!(listed("di"), Some(DeclarationKind::Initial));
        assert_eq!(listed("diam"), Some(DeclarationKind::Amended));
        assert_eq!(listed("dim"), Some(DeclarationKind::Amended));
        assert_eq!(listed("dsp"), None);
        assert_eq!(listed("dspm"), None);
        assert_eq!(listed("dspfm"), None);
    }

    // [RM HATVP/RM-03]
    #[test]
    fn should_leave_out_a_deposit_made_before_the_legislature_mandates() {
        let plan = plan_of(
            vec![
                row("1", "previous.xml", day(2024, 7, 7)),
                row("1", "first-day.xml", day(2024, 7, 8)),
                waiting(row("2", "", day(2022, 8, 1))),
                row("999", "former.xml", day(2022, 8, 1)),
            ],
            &[
                deputy("PA1", "Jeanne", "Martin"),
                deputy("PA2", "Paul", "Durand"),
            ],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["first-day.xml"]);
        assert_eq!(
            plan_for(&plan, "PA2").map(DeclarantPlan::pending_since),
            Some(None)
        );
        assert_eq!(unattached(&plan), Vec::new());
    }

    // [RM HATVP/RM-03]
    // [RM HATVP/RM-04]
    #[test]
    fn should_list_a_deputy_declaration_without_identifier_as_unattached() {
        let mut anonymous = row("1", "anonymous.xml", day(2024, 9, 1));
        anonymous.assembly_id = None;
        let mut blank = row("1", "blank.xml", day(2024, 9, 1));
        blank.assembly_id = Some(String::new());

        let plan = plan_of(
            vec![anonymous, blank],
            &[deputy("PA1", "Paul", "Durand")],
        );

        assert_eq!(
            unattached(&plan),
            vec![
                (Some("anonymous.xml"), UnattachedReason::NoIdentifier),
                (Some("blank.xml"), UnattachedReason::NoIdentifier),
            ]
        );
        assert_eq!(documents(&plan, "PA1"), Vec::<&str>::new());
    }

    // [RM HATVP/RM-03]
    #[test]
    fn should_mark_a_deputy_named_like_an_unattached_declaration_as_not_carried() {
        let mut anonymous = row("1", "anonymous.xml", day(2024, 9, 1));
        anonymous.assembly_id = None;
        anonymous.first_name = "JEANNE".to_string();

        let plan = plan_of(
            vec![anonymous],
            &[
                deputy("PA1", "Jeanne", "Martin"),
                deputy("PA2", "Paul", "Durand"),
            ],
        );

        assert_eq!(
            plan_for(&plan, "PA1").map(DeclarantPlan::is_carried),
            Some(false)
        );
        assert_eq!(
            plan_for(&plan, "PA2").map(DeclarantPlan::is_carried),
            Some(true)
        );
    }

    // [RM HATVP/RM-03]
    #[test]
    fn should_keep_the_attached_declaration_of_a_deputy_named_like_an_unattached_one() {
        let mut anonymous = row("1", "anonymous.xml", day(2025, 3, 1));
        anonymous.assembly_id = None;

        let plan = plan_of(
            vec![row("1", "attached.xml", day(2024, 9, 1)), anonymous],
            &[deputy("PA1", "Jeanne", "Martin")],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["attached.xml"]);
        assert_eq!(
            plan_for(&plan, "PA1").map(DeclarantPlan::is_carried),
            Some(true)
        );
    }

    /// Declaration de membre du Gouvernement : la liste ne lui donne aucun
    /// identifiant.
    fn member_row(
        first_name: &str,
        last_name: &str,
        document: &str,
        deposited_on: NaiveDate,
    ) -> NewListedDeclaration {
        NewListedDeclaration {
            mandate_type: "gouvernement".to_string(),
            first_name: first_name.to_string(),
            last_name: last_name.to_string(),
            assembly_id: None,
            ..row("", document, deposited_on)
        }
    }

    fn member(uid: &str, first: &str, last: &str, since: NaiveDate) -> Declarant {
        Declarant {
            capacity: DeclarantCapacity::GovernmentMember,
            since,
            ..deputy(uid, first, last)
        }
    }

    fn documents_as<'a>(
        plan: &'a DeclarationPlan,
        uid: &str,
        capacity: DeclarantCapacity,
    ) -> Vec<&'a str> {
        plan.declarants()
            .iter()
            .filter(|p| p.actor_uid().as_str() == uid && p.capacity() == capacity)
            .flat_map(DeclarantPlan::published)
            .filter_map(|d| d.document().map(DocumentName::as_str))
            .collect()
    }

    // [RM HATVP/RM-04]
    #[test]
    fn should_attach_a_member_declaration_by_full_name_ignoring_case_accents_and_hyphens() {
        let plan = plan_of(
            vec![member_row(
                "JEAN PIERRE",
                "LEFEVRE",
                "member.xml",
                day(2025, 3, 1),
            )],
            &[
                member("PA1", "Jean-Pierre", "Lefèvre", day(2025, 1, 1)),
                member("PA2", "Paul", "Durand", day(2025, 1, 1)),
            ],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["member.xml"]);
        assert_eq!(documents(&plan, "PA2"), Vec::<&str>::new());
        assert_eq!(unattached(&plan), Vec::new());
    }

    // [RM HATVP/RM-04]
    #[test]
    fn should_not_attach_a_member_declaration_when_two_members_share_the_name() {
        let plan = plan_of(
            vec![member_row(
                "Jeanne",
                "Martin",
                "homonym.xml",
                day(2025, 3, 1),
            )],
            &[
                member("PA1", "Jeanne", "Martin", day(2025, 1, 1)),
                member("PA2", "Jeanne", "Martin", day(2025, 1, 1)),
            ],
        );

        assert_eq!(
            unattached(&plan),
            vec![(Some("homonym.xml"), UnattachedReason::SharedName)]
        );
        assert_eq!(documents(&plan, "PA1"), Vec::<&str>::new());
        assert_eq!(documents(&plan, "PA2"), Vec::<&str>::new());
    }

    // [RM HATVP/RM-04]
    #[test]
    fn should_not_attach_a_member_declaration_deposited_before_the_first_appointment() {
        let plan = plan_of(
            vec![
                member_row("Jeanne", "Martin", "early.xml", day(2024, 12, 31)),
                member_row("Jeanne", "Martin", "first-day.xml", day(2025, 1, 1)),
            ],
            &[
                member("PA1", "Jeanne", "Martin", day(2025, 1, 1)),
                member("PA2", "Paul", "Durand", day(2022, 5, 20)),
            ],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["first-day.xml"]);
        assert_eq!(
            unattached(&plan),
            vec![(Some("early.xml"), UnattachedReason::BeforeAppointment)]
        );
    }

    // [RM HATVP/RM-04]
    #[test]
    fn should_accept_a_member_appointed_before_the_legislature_and_still_in_office() {
        let plan = plan_of(
            vec![member_row(
                "Jeanne",
                "Martin",
                "before.xml",
                day(2022, 6, 1),
            )],
            &[
                member("PA1", "Jeanne", "Martin", day(2022, 5, 20)),
                deputy("PA2", "Paul", "Durand"),
            ],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["before.xml"]);
        assert_eq!(unattached(&plan), Vec::new());
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_keep_deputy_and_member_declarations_of_a_person_apart() {
        let plan = plan_of(
            vec![
                row("1", "deputy.xml", day(2024, 9, 1)),
                member_row("Jeanne", "Martin", "member.xml", day(2025, 3, 1)),
            ],
            &[
                deputy("PA1", "Jeanne", "Martin"),
                member("PA1", "Jeanne", "Martin", day(2025, 1, 1)),
            ],
        );

        assert_eq!(
            documents_as(&plan, "PA1", DeclarantCapacity::Deputy),
            vec!["deputy.xml"]
        );
        assert_eq!(
            documents_as(&plan, "PA1", DeclarantCapacity::GovernmentMember),
            vec!["member.xml"]
        );
        assert_eq!(plan.declaring_deputies(), 1);
    }

    // [RM HATVP/RM-04]
    #[test]
    fn should_never_list_the_wealth_declaration_of_a_member() {
        let listed = |document_type: &str| {
            let mut row = member_row("Jeanne", "Martin", "declaration.xml", day(2025, 3, 1));
            row.document_type = document_type.to_string();
            ListedDeclaration::from_listing(row).map(|d| (d.capacity(), d.kind()))
        };
        let member = DeclarantCapacity::GovernmentMember;

        assert_eq!(listed("di"), Some((member, DeclarationKind::Initial)));
        assert_eq!(listed("dim"), Some((member, DeclarationKind::Amended)));
        assert_eq!(listed("dsp"), None);
        assert_eq!(listed("dspm"), None);
        assert_eq!(listed("dspfm"), None);
    }

    // [RM HATVP/RM-04]
    #[test]
    fn should_not_attach_a_longer_name_that_contains_a_member_name() {
        let plan = plan_of(
            vec![
                member_row("Jeanne", "Martin Durand", "longer.xml", day(2025, 3, 1)),
                member_row("Jeanne", "Martin", "exact.xml", day(2025, 3, 1)),
            ],
            &[member("PA1", "Jeanne", "Martin", day(2025, 1, 1))],
        );

        assert_eq!(documents(&plan, "PA1"), vec!["exact.xml"]);
        assert_eq!(
            unattached(&plan),
            vec![(Some("longer.xml"), UnattachedReason::UnknownPerson)]
        );
    }

    // [RM HATVP/RM-04]
    #[test]
    fn should_mark_a_member_whose_only_declaration_is_unattached_as_not_carried() {
        let plan = plan_of(
            vec![member_row(
                "Jeanne",
                "Martin",
                "homonym.xml",
                day(2025, 3, 1),
            )],
            &[
                member("PA1", "Jeanne", "Martin", day(2025, 1, 1)),
                member("PA2", "Jeanne", "Martin", day(2025, 1, 1)),
                member("PA3", "Paul", "Durand", day(2025, 1, 1)),
            ],
        );

        let carried: Vec<bool> = plan
            .declarants()
            .iter()
            .map(DeclarantPlan::is_carried)
            .collect();
        assert_eq!(carried, vec![false, false, true]);
    }
}
