//! Contenu d'une declaration d'interets, repris tel que declare.

use std::fmt;

use chrono::{DateTime, Duration, NaiveDate, Utc};

use super::actor::ActorUid;
use super::declaration_listing::{
    DeclarantCapacity, DeclarantPlan, DeclarationKind, DeclarationPlan, DocumentName,
    ListedDeclaration,
};
use super::deputy_roster::sort_key;

pub const COLLABORATOR_NOTICE: &str = "[nom non repris]";
pub const WITHHELD_MARKER: &str = "[Données non publiées]";

const CIVILITIES: [&str; 5] = ["m", "mme", "mlle", "monsieur", "madame"];
/// Mots d'un nom qui, seuls, ne designent personne.
const NAME_PARTICLES: [&str; 14] = [
    "de", "du", "des", "la", "le", "les", "et", "van", "von", "der", "den", "di", "da", "el",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    ProfessionalActivities,
    ConsultingActivities,
    GoverningBodies,
    FinancialHoldings,
    SpouseActivity,
    VolunteerRoles,
    ElectiveMandates,
    Collaborators,
    Observations,
}

impl SectionKind {
    /// Ordre du document publie.
    pub const ALL: [Self; 9] = [
        Self::ProfessionalActivities,
        Self::ConsultingActivities,
        Self::GoverningBodies,
        Self::FinancialHoldings,
        Self::SpouseActivity,
        Self::VolunteerRoles,
        Self::ElectiveMandates,
        Self::Collaborators,
        Self::Observations,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearlyAmount {
    pub year: String,
    pub amount: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remuneration {
    pub basis: Option<String>,
    pub years: Vec<YearlyAmount>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Holding {
    pub valuation: Option<String>,
    pub income: Option<String>,
    pub capital_share: Option<String>,
    pub shares: Option<String>,
    pub consulting: Option<String>,
    pub consulting_body: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclaredEntry {
    pub title: Option<String>,
    pub detail: Option<String>,
    pub comment: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub kept: Option<bool>,
    pub remuneration: Option<Remuneration>,
    pub holding: Option<Holding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionContent {
    DeclaredNothing,
    LeftBlank,
    Entries(Vec<DeclaredEntry>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredSection {
    pub kind: SectionKind,
    pub content: SectionContent,
}

/// Ligne lue par la source, avec le collaborateur qu'elle nomme.
pub struct RawEntry {
    pub declared: DeclaredEntry,
    pub collaborator_name: Option<String>,
}

pub enum RawContent {
    DeclaredNothing,
    LeftBlank,
    Entries(Vec<RawEntry>),
}

pub struct RawSection {
    pub kind: SectionKind,
    pub content: RawContent,
}

pub struct RawDeclaration {
    pub sections: Vec<RawSection>,
}

/// Ecrit a la main : les noms lus ne doivent atteindre aucun journal (RM-07).
impl fmt::Debug for RawDeclaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RawDeclaration")
            .field("sections", &self.sections.len())
            .finish_non_exhaustive()
    }
}

impl RawDeclaration {
    fn collaborator_names(&self) -> Vec<CollaboratorName> {
        self.sections
            .iter()
            .filter_map(|section| match &section.content {
                RawContent::Entries(entries) => Some(entries),
                RawContent::DeclaredNothing | RawContent::LeftBlank => None,
            })
            .flatten()
            .filter_map(|entry| entry.collaborator_name.as_deref())
            .map(CollaboratorName::read)
            .collect()
    }

    fn masked(self) -> Vec<DeclaredSection> {
        let full_names: Vec<Vec<String>> = self
            .collaborator_names()
            .iter()
            .flat_map(CollaboratorName::orders)
            .collect();
        self.sections
            .into_iter()
            .map(|section| DeclaredSection {
                kind: section.kind,
                content: match section.content {
                    RawContent::DeclaredNothing => SectionContent::DeclaredNothing,
                    RawContent::LeftBlank => SectionContent::LeftBlank,
                    RawContent::Entries(entries) => SectionContent::Entries(
                        entries
                            .into_iter()
                            .map(|entry| entry.masked(&full_names))
                            .collect(),
                    ),
                },
            })
            .collect()
    }
}

impl RawEntry {
    /// Le nom entier est masque partout, une partie du nom dans la seule ligne
    /// qui le porte (RM-07).
    fn masked(self, full_names: &[Vec<String>]) -> DeclaredEntry {
        let mut names = full_names.to_vec();
        if let Some(raw) = &self.collaborator_name {
            names.extend(
                CollaboratorName::read(raw)
                    .parts()
                    .map(|part| vec![part.clone()]),
            );
        }
        let mut entry = self.declared;
        for text in entry.texts_mut() {
            *text = mask(text, &names);
        }
        entry
    }
}

impl DeclaredEntry {
    fn texts_mut(&mut self) -> impl Iterator<Item = &mut String> {
        let mut texts: Vec<&mut String> = [
            &mut self.title,
            &mut self.detail,
            &mut self.comment,
            &mut self.start,
            &mut self.end,
        ]
        .into_iter()
        .flatten()
        .collect();
        if let Some(remuneration) = &mut self.remuneration {
            texts.extend(&mut remuneration.basis);
            for yearly in &mut remuneration.years {
                texts.push(&mut yearly.year);
                texts.push(&mut yearly.amount);
            }
        }
        if let Some(holding) = &mut self.holding {
            texts.extend(
                [
                    &mut holding.valuation,
                    &mut holding.income,
                    &mut holding.capital_share,
                    &mut holding.shares,
                    &mut holding.consulting,
                    &mut holding.consulting_body,
                ]
                .into_iter()
                .flatten(),
            );
        }
        texts.into_iter()
    }
}

/// Mots comparables d'un nom de collaborateur, sans civilite.
struct CollaboratorName(Vec<String>);

impl CollaboratorName {
    fn read(raw: &str) -> Self {
        let name = raw.replace(WITHHELD_MARKER, " ");
        Self(
            words(&name)
                .into_iter()
                .map(|word| word.key)
                .skip_while(|key| CIVILITIES.contains(&key.as_str()))
                .collect(),
        )
    }

    /// Prenom puis nom, ou l'inverse : la source ecrit le nom d'un seul tenant,
    /// toute rotation de ses mots est donc un ordre possible.
    fn orders(&self) -> impl Iterator<Item = Vec<String>> + '_ {
        (0..self.0.len()).map(|start| {
            let mut order = self.0.clone();
            order.rotate_left(start);
            order
        })
    }

    fn parts(&self) -> impl Iterator<Item = &String> {
        self.0
            .iter()
            .filter(|key| key.chars().count() > 1 && !NAME_PARTICLES.contains(&key.as_str()))
    }
}

/// Mot d'un texte : sa forme comparable et sa place dans le texte d'origine.
struct Word {
    key: String,
    start: usize,
    end: usize,
}

fn words(text: &str) -> Vec<Word> {
    let is_in_word = |c: char| c.is_alphanumeric() || is_combining_mark(c);
    let mut words = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (start, is_in_word(c)) {
            (None, true) => start = Some(i),
            (Some(from), false) => {
                words.push(Word {
                    key: word_key(&text[from..i]),
                    start: from,
                    end: i,
                });
                start = None;
            }
            _ => {}
        }
    }
    words
}

/// Accent ecrit a part de sa lettre (forme decomposee).
fn is_combining_mark(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

/// Sans casse ni accents, y compris ceux des noms d'origine etrangere.
fn word_key(word: &str) -> String {
    sort_key(word)
        .chars()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| match c {
            'á' | 'ã' | 'å' => 'a',
            'í' | 'ì' => 'i',
            'ñ' => 'n',
            'ó' | 'ò' | 'õ' | 'ø' => 'o',
            'ú' => 'u',
            other => other,
        })
        .collect()
}

/// Remplace par la mention chaque suite de mots egale a l'un des noms, la plus
/// longue d'abord ; le reste du texte est rendu tel quel.
fn mask(text: &str, names: &[Vec<String>]) -> String {
    let words = words(text);
    let mut masked = String::with_capacity(text.len());
    let mut copied = 0;
    let mut next = 0;
    while next < words.len() {
        let matched = names
            .iter()
            .filter(|name| {
                words[next..].len() >= name.len()
                    && name.iter().zip(&words[next..]).all(|(n, w)| *n == w.key)
            })
            .map(Vec::len)
            .max();
        let Some(length) = matched else {
            next += 1;
            continue;
        };
        masked.push_str(&text[copied..words[next].start]);
        masked.push_str(COLLABORATOR_NOTICE);
        copied = words[next + length - 1].end;
        next += length;
    }
    masked.push_str(&text[copied..]);
    masked
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterestDeclaration {
    document: Option<DocumentName>,
    kind: DeclarationKind,
    deposited_on: Option<NaiveDate>,
    published_on: Option<NaiveDate>,
    page_path: String,
    read_at: DateTime<Utc>,
    sections: Vec<DeclaredSection>,
}

/// Contenu conserve, deja masque a sa lecture.
pub struct StoredDeclaration {
    pub document: Option<DocumentName>,
    pub kind: DeclarationKind,
    pub deposited_on: Option<NaiveDate>,
    pub published_on: Option<NaiveDate>,
    pub page_path: String,
    pub read_at: DateTime<Utc>,
    pub sections: Vec<DeclaredSection>,
}

impl InterestDeclaration {
    pub fn from_raw(
        listed: &ListedDeclaration,
        raw: RawDeclaration,
        read_at: DateTime<Utc>,
    ) -> Self {
        let mut sections = raw.masked();
        // Les noms sont lus avant : ils restent masques dans les autres rubriques.
        if listed.capacity() == DeclarantCapacity::GovernmentMember {
            sections.retain(|section| section.kind != SectionKind::Collaborators);
        }
        Self {
            document: listed.document().cloned(),
            kind: listed.kind(),
            deposited_on: listed.deposited_on(),
            published_on: listed.published_on(),
            page_path: listed.page_path().to_string(),
            read_at,
            sections,
        }
    }

    pub fn restore(stored: StoredDeclaration) -> Self {
        Self {
            document: stored.document,
            kind: stored.kind,
            deposited_on: stored.deposited_on,
            published_on: stored.published_on,
            page_path: stored.page_path,
            read_at: stored.read_at,
            sections: stored.sections,
        }
    }

    pub fn document(&self) -> Option<&DocumentName> {
        self.document.as_ref()
    }

    pub fn kind(&self) -> DeclarationKind {
        self.kind
    }

    pub fn deposited_on(&self) -> Option<NaiveDate> {
        self.deposited_on
    }

    pub fn published_on(&self) -> Option<NaiveDate> {
        self.published_on
    }

    pub fn page_path(&self) -> &str {
        &self.page_path
    }

    pub fn read_at(&self) -> DateTime<Utc> {
        self.read_at
    }

    pub fn sections(&self) -> &[DeclaredSection] {
        &self.sections
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclarationState {
    Published {
        declaration: InterestDeclaration,
        pending_since: Option<NaiveDate>,
    },
    NothingPublished {
        pending_since: Option<NaiveDate>,
    },
    NotCarried,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarantRecord {
    pub actor_uid: ActorUid,
    pub capacity: DeclarantCapacity,
    pub state: DeclarationState,
}

impl DeclarantRecord {
    /// Le nouveau contenu, a defaut le precedent tant que la liste publie
    /// toujours son document (RM-05).
    pub fn settle(
        plan: &DeclarantPlan,
        previous: Option<DeclarantRecord>,
        fetched: Option<InterestDeclaration>,
    ) -> Self {
        let pending_since = plan.pending_since();
        let is_still_published = |declaration: &InterestDeclaration| {
            plan.published()
                .iter()
                .any(|listed| listed.document() == declaration.document())
        };
        let state = if !plan.published().is_empty() {
            let kept = || match previous?.state {
                DeclarationState::Published { declaration, .. } => {
                    Some(declaration).filter(is_still_published)
                }
                DeclarationState::NothingPublished { .. } | DeclarationState::NotCarried => None,
            };
            fetched
                .or_else(kept)
                .map_or(DeclarationState::NotCarried, |declaration| {
                    DeclarationState::Published {
                        declaration,
                        pending_since,
                    }
                })
        } else if plan.is_carried() {
            DeclarationState::NothingPublished { pending_since }
        } else {
            DeclarationState::NotCarried
        };
        Self {
            actor_uid: plan.actor_uid().clone(),
            capacity: plan.capacity(),
            state,
        }
    }
}

/// Un contenu lu depuis plus longtemps est relu.
const REREAD_AFTER_HOURS: i64 = 20;

impl DeclarantPlan {
    /// Le depot le plus recent, s'il est nouveau ou si son contenu a vieilli.
    pub fn due_for_reading(
        &self,
        previous: Option<&DeclarantRecord>,
        now: DateTime<Utc>,
    ) -> Option<&ListedDeclaration> {
        let latest = self.published().first()?;
        let is_current = previous.is_some_and(|record| match &record.state {
            DeclarationState::Published { declaration, .. } => {
                declaration.document() == latest.document()
                    && now - declaration.read_at() <= Duration::hours(REREAD_AFTER_HOURS)
            }
            DeclarationState::NothingPublished { .. } | DeclarationState::NotCarried => false,
        });
        (!is_current).then_some(latest)
    }
}

impl DeclarationPlan {
    /// Nombre de deputes declarants deja conserves, quand la liste en porte moins
    /// de la moitie.
    pub fn shrunk_from(&self, records: &[DeclarantRecord]) -> Option<usize> {
        let previous = records
            .iter()
            .filter(|record| record.capacity == DeclarantCapacity::Deputy)
            .filter(|record| {
                matches!(
                    record.state,
                    DeclarationState::Published { .. }
                        | DeclarationState::NothingPublished {
                            pending_since: Some(_)
                        }
                )
            })
            .count();
        (self.declaring_deputies() * 2 < previous).then_some(previous)
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;
    use crate::domain::declaration_listing::{Declarant, DeclarationPlan, NewListedDeclaration};

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn read_at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2025, 6, 1, 8, 0, 0).unwrap()
    }

    fn row(document: Option<&str>, deposited_on: NaiveDate) -> NewListedDeclaration {
        NewListedDeclaration {
            mandate_type: "depute".into(),
            document_type: "di".into(),
            first_name: "Jeanne".into(),
            last_name: "Martin".into(),
            assembly_id: Some("1".into()),
            deposited_on: Some(deposited_on),
            published_on: document.map(|_| deposited_on),
            document: document.map(str::to_string),
            page_path: "/pages_nominatives/martin-jeanne".into(),
        }
    }

    fn listed(document: &str) -> ListedDeclaration {
        ListedDeclaration::from_listing(row(Some(document), day(2024, 9, 1))).unwrap()
    }

    fn plan_of(rows: Vec<NewListedDeclaration>) -> DeclarantPlan {
        let declarant = Declarant {
            actor_uid: ActorUid::new("PA1".into()).unwrap(),
            first_name: "Jeanne".into(),
            last_name: "Martin".into(),
            capacity: DeclarantCapacity::Deputy,
            since: day(2024, 7, 8),
        };
        let listed = rows
            .into_iter()
            .filter_map(ListedDeclaration::from_listing)
            .collect();
        DeclarationPlan::from_listing(listed, &[declarant]).declarants()[0].clone()
    }

    fn text(value: &str) -> Option<String> {
        Some(value.to_string())
    }

    fn line(title: &str, detail: &str, comment: &str) -> DeclaredEntry {
        DeclaredEntry {
            title: text(title),
            detail: text(detail),
            comment: text(comment),
            ..DeclaredEntry::default()
        }
    }

    fn plain(declared: DeclaredEntry) -> RawEntry {
        RawEntry {
            declared,
            collaborator_name: None,
        }
    }

    fn collaborator(name: &str, declared: DeclaredEntry) -> RawEntry {
        RawEntry {
            declared,
            collaborator_name: text(name),
        }
    }

    fn entries(kind: SectionKind, entries: Vec<RawEntry>) -> RawSection {
        RawSection {
            kind,
            content: RawContent::Entries(entries),
        }
    }

    fn read(sections: Vec<RawSection>) -> Vec<DeclaredSection> {
        InterestDeclaration::from_raw(&listed("a.xml"), RawDeclaration { sections }, read_at())
            .sections()
            .to_vec()
    }

    fn kept(kind: SectionKind, entries: Vec<DeclaredEntry>) -> DeclaredSection {
        DeclaredSection {
            kind,
            content: SectionContent::Entries(entries),
        }
    }

    fn declaration(document: &str) -> InterestDeclaration {
        InterestDeclaration::from_raw(
            &listed(document),
            RawDeclaration {
                sections: vec![RawSection {
                    kind: SectionKind::Observations,
                    content: RawContent::DeclaredNothing,
                }],
            },
            read_at(),
        )
    }

    fn published(document: &str) -> DeclarantRecord {
        DeclarantRecord {
            actor_uid: ActorUid::new("PA1".into()).unwrap(),
            capacity: DeclarantCapacity::Deputy,
            state: DeclarationState::Published {
                declaration: declaration(document),
                pending_since: None,
            },
        }
    }

    // [RM HATVP/RM-09]
    #[test]
    fn should_keep_declared_texts_and_amounts_unchanged() {
        let declared = DeclaredEntry {
            title: text("fondateur trésorier de l'association"),
            detail: text("SARL  Les Trois Chênes"),
            comment: text("jusqu'au 1er  tour"),
            start: text("03/2019"),
            end: text("06/2024"),
            kept: Some(true),
            remuneration: Some(Remuneration {
                basis: text("Net"),
                years: vec![
                    YearlyAmount {
                        year: "2023".into(),
                        amount: "42 000".into(),
                    },
                    YearlyAmount {
                        year: "2024".into(),
                        amount: "0".into(),
                    },
                ],
            }),
            holding: Some(Holding {
                valuation: text("12 500,50"),
                income: text("néant"),
                capital_share: text("33 %"),
                shares: text("125"),
                consulting: text("Non"),
                consulting_body: text("Cabinet des Tilleuls"),
            }),
        };

        let sections = read(vec![entries(
            SectionKind::FinancialHoldings,
            vec![plain(declared.clone())],
        )]);

        assert_eq!(
            sections,
            vec![kept(SectionKind::FinancialHoldings, vec![declared])]
        );
    }

    // [RM HATVP/RM-09]
    #[test]
    fn should_tell_a_section_declared_empty_from_one_left_blank() {
        let sections = read(vec![
            RawSection {
                kind: SectionKind::ConsultingActivities,
                content: RawContent::DeclaredNothing,
            },
            RawSection {
                kind: SectionKind::VolunteerRoles,
                content: RawContent::LeftBlank,
            },
        ]);

        assert_eq!(
            sections,
            vec![
                DeclaredSection {
                    kind: SectionKind::ConsultingActivities,
                    content: SectionContent::DeclaredNothing,
                },
                DeclaredSection {
                    kind: SectionKind::VolunteerRoles,
                    content: SectionContent::LeftBlank,
                },
            ]
        );
    }

    // [RM HATVP/RM-07]
    #[test]
    fn should_replace_every_collaborator_name_by_the_notice() {
        let sections = read(vec![entries(
            SectionKind::Collaborators,
            vec![
                collaborator(
                    "Camille Lefort",
                    line("Camille Lefort", "Agence du Parc", "à mi-temps"),
                ),
                collaborator(
                    "Sacha Verneuil",
                    line("Sacha Verneuil", "Librairie du Port", "le samedi"),
                ),
            ],
        )]);

        assert_eq!(
            sections,
            vec![kept(
                SectionKind::Collaborators,
                vec![
                    line(COLLABORATOR_NOTICE, "Agence du Parc", "à mi-temps"),
                    line(COLLABORATOR_NOTICE, "Librairie du Port", "le samedi"),
                ]
            )]
        );
    }

    // [RM HATVP/RM-07]
    #[test]
    fn should_mask_a_full_name_written_elsewhere_in_either_order() {
        let sections = read(vec![
            entries(
                SectionKind::Collaborators,
                vec![collaborator(
                    "Zoé Prévôt",
                    DeclaredEntry {
                        title: text("Zoé Prévôt"),
                        ..DeclaredEntry::default()
                    },
                )],
            ),
            entries(
                SectionKind::Observations,
                vec![plain(line(
                    "Contrat de PREVOT Zoe, à temps plein",
                    "suivi par zoé prévôt.",
                    "Zoe PREVOT et Prévôt Zoé",
                ))],
            ),
        ]);

        assert_eq!(
            sections.get(1),
            Some(&kept(
                SectionKind::Observations,
                vec![line(
                    "Contrat de [nom non repris], à temps plein",
                    "suivi par [nom non repris].",
                    "[nom non repris] et [nom non repris]",
                )]
            ))
        );
    }

    // [RM HATVP/RM-07]
    #[test]
    fn should_mask_a_part_of_the_name_inside_its_own_line() {
        let sections = read(vec![entries(
            SectionKind::Collaborators,
            vec![collaborator(
                "Zoé Prévôt",
                line(
                    "Zoé Prévôt",
                    "PREVOT : second employeur",
                    "zoe gère l'agenda",
                ),
            )],
        )]);

        assert_eq!(
            sections,
            vec![kept(
                SectionKind::Collaborators,
                vec![line(
                    COLLABORATOR_NOTICE,
                    "[nom non repris] : second employeur",
                    "[nom non repris] gère l'agenda",
                )]
            )]
        );
    }

    // [RM HATVP/RM-07]
    #[test]
    fn should_keep_a_word_equal_to_a_name_part_outside_that_line() {
        let neighbour = line("Fondation Pierre et Marie", "12 rue Martin", "Pierre");

        let sections = read(vec![
            entries(
                SectionKind::Collaborators,
                vec![
                    collaborator("Pierre Vasseur", line("Pierre Vasseur", "Mairie", "")),
                    collaborator("Lou Martin", line("Lou Martin", "Théâtre", "")),
                    plain(neighbour.clone()),
                ],
            ),
            entries(SectionKind::VolunteerRoles, vec![plain(neighbour.clone())]),
        ]);

        assert_eq!(
            sections,
            vec![
                kept(
                    SectionKind::Collaborators,
                    vec![
                        line(COLLABORATOR_NOTICE, "Mairie", ""),
                        line(COLLABORATOR_NOTICE, "Théâtre", ""),
                        neighbour.clone(),
                    ]
                ),
                kept(SectionKind::VolunteerRoles, vec![neighbour]),
            ]
        );
    }

    // [RM HATVP/RM-09]
    #[test]
    fn should_keep_the_withheld_marker_of_the_source() {
        let withheld = line(WITHHELD_MARKER, "Données publiées au registre", "");

        let sections = read(vec![
            entries(
                SectionKind::Collaborators,
                vec![collaborator(WITHHELD_MARKER, withheld.clone())],
            ),
            entries(SectionKind::Observations, vec![plain(withheld.clone())]),
        ]);

        assert_eq!(
            sections,
            vec![
                kept(SectionKind::Collaborators, vec![withheld.clone()]),
                kept(SectionKind::Observations, vec![withheld]),
            ]
        );
    }

    // [RM HATVP/RM-07]
    #[test]
    fn should_leave_name_particles_in_the_text() {
        let sections = read(vec![entries(
            SectionKind::Collaborators,
            vec![collaborator(
                "Anne de la Rive",
                line(
                    "Anne de la Rive",
                    "chargée de la communication",
                    "RIVE, à la mairie de la ville",
                ),
            )],
        )]);

        assert_eq!(
            sections,
            vec![kept(
                SectionKind::Collaborators,
                vec![line(
                    COLLABORATOR_NOTICE,
                    "chargée de la communication",
                    "[nom non repris], à la mairie de la ville",
                )]
            )]
        );
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_settle_on_the_new_content_when_it_was_read() {
        let plan = plan_of(vec![
            row(Some("b.xml"), day(2025, 3, 1)),
            row(None, day(2025, 5, 1)),
        ]);

        let record =
            DeclarantRecord::settle(&plan, Some(published("a.xml")), Some(declaration("b.xml")));

        assert_eq!(
            record,
            DeclarantRecord {
                actor_uid: ActorUid::new("PA1".into()).unwrap(),
                capacity: DeclarantCapacity::Deputy,
                state: DeclarationState::Published {
                    declaration: declaration("b.xml"),
                    pending_since: Some(day(2025, 5, 1)),
                },
            }
        );
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_settle_on_the_previous_content_while_it_is_still_published() {
        let plan = plan_of(vec![
            row(Some("a.xml"), day(2024, 9, 1)),
            row(Some("b.xml"), day(2025, 3, 1)),
            row(None, day(2025, 5, 1)),
        ]);

        let record = DeclarantRecord::settle(&plan, Some(published("a.xml")), None);

        assert_eq!(
            record.state,
            DeclarationState::Published {
                declaration: declaration("a.xml"),
                pending_since: Some(day(2025, 5, 1)),
            }
        );
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_settle_on_not_carried_when_no_published_content_is_readable() {
        let plan = plan_of(vec![row(Some("b.xml"), day(2025, 3, 1))]);

        let withdrawn = DeclarantRecord::settle(&plan, Some(published("a.xml")), None);
        let never_read = DeclarantRecord::settle(&plan, None, None);

        assert_eq!(withdrawn.state, DeclarationState::NotCarried);
        assert_eq!(never_read.state, DeclarationState::NotCarried);
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_settle_on_nothing_published_when_the_listing_has_no_document() {
        let waiting = plan_of(vec![row(None, day(2025, 5, 1))]);
        let mut namesake = row(Some("n.xml"), day(2025, 3, 1));
        namesake.assembly_id = None;
        let ambiguous = plan_of(vec![namesake]);

        let pending = DeclarantRecord::settle(&waiting, Some(published("a.xml")), None);
        let unsure = DeclarantRecord::settle(&ambiguous, Some(published("a.xml")), None);

        assert_eq!(
            pending.state,
            DeclarationState::NothingPublished {
                pending_since: Some(day(2025, 5, 1)),
            }
        );
        assert_eq!(unsure.state, DeclarationState::NotCarried);
    }

    // [RM HATVP/RM-05]
    #[test]
    fn should_settle_on_not_carried_when_a_published_deposit_has_no_accepted_file() {
        let mut without_file = row(None, day(2025, 3, 1));
        without_file.published_on = Some(day(2025, 3, 1));
        let mut refused_name = without_file.clone();
        refused_name.document = Some("../b.xml".into());

        for unreadable in [without_file, refused_name] {
            let record =
                DeclarantRecord::settle(&plan_of(vec![unreadable]), Some(published("a.xml")), None);

            assert_eq!(record.state, DeclarationState::NotCarried);
        }
    }

    // [RM HATVP/RM-04]
    #[test]
    fn should_leave_out_the_collaborator_section_of_a_government_member() {
        let mut member_row = row(Some("a.xml"), day(2025, 3, 1));
        member_row.mandate_type = "gouvernement".into();
        member_row.assembly_id = None;
        let listed = ListedDeclaration::from_listing(member_row);
        assert_eq!(
            listed.as_ref().map(ListedDeclaration::capacity),
            Some(DeclarantCapacity::GovernmentMember)
        );

        let raw = RawDeclaration {
            sections: vec![
                entries(
                    SectionKind::Collaborators,
                    vec![collaborator("Paul Durand", line("Assistant", "", ""))],
                ),
                entries(
                    SectionKind::Observations,
                    vec![plain(line("Note", "avec Paul Durand", ""))],
                ),
            ],
        };
        let declaration = InterestDeclaration::from_raw(&listed.unwrap(), raw, read_at());

        assert_eq!(
            declaration.sections(),
            [kept(
                SectionKind::Observations,
                vec![line("Note", &format!("avec {COLLABORATOR_NOTICE}"), "")]
            )]
        );
    }
}
