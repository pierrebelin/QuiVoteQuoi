//! Lecture d'une declaration d'interets publiee en XML par la HATVP.
//!
//! Chaque rubrique porte `neant` et ses lignes sous `items/items`. L'etat civil,
//! les pieces jointes et le nom du conjoint (non publie) ne sont pas lus.

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::application::ports::SourceError;
use crate::domain::declaration_listing::DeclarationKind;
use crate::domain::interest_declaration::{
    DeclaredEntry, Holding, RawContent, RawDeclaration, RawEntry, RawSection, Remuneration,
    SectionKind, YearlyAmount,
};

const ROOT: &str = "declaration";
/// `rubrique/items/items`, sous la racine.
const ENTRY_DEPTH: usize = 4;

/// Les neuf rubriques, dans l'ordre du document publie. Les messages d'erreur ne
/// citent rien du document : il nomme des personnes.
pub fn parse_declaration(xml: &str) -> Result<RawDeclaration, SourceError> {
    let mut reader = Reader::from_str(xml);
    let mut document = Document::default();
    let mut path: Vec<String> = Vec::new();
    let mut text = String::new();
    loop {
        let event = reader.read_event().map_err(|_| malformed(&reader))?;
        match event {
            Event::Start(start) => {
                path.push(String::from_utf8_lossy(start.name().as_ref()).into_owned());
                document.open(&path);
                text.clear();
            }
            Event::Empty(start) => {
                path.push(String::from_utf8_lossy(start.name().as_ref()).into_owned());
                document.open(&path);
                path.pop();
                text.clear();
            }
            Event::Text(piece) => {
                text.push_str(&piece.unescape().map_err(|_| malformed(&reader))?);
            }
            Event::CData(data) => text.push_str(&String::from_utf8_lossy(&data)),
            Event::End(_) => {
                if !text.trim().is_empty() {
                    document.close(&path, &text);
                }
                path.pop();
                text.clear();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    // Un document tronque se termine sans erreur, balises ouvertes.
    if !path.is_empty() {
        return Err(malformed(&reader));
    }
    document.finish()
}

fn malformed(reader: &Reader<&[u8]>) -> SourceError {
    SourceError::Parse(format!("malformed XML at byte {}", reader.buffer_position()))
}

fn section_tag(kind: SectionKind) -> &'static str {
    match kind {
        SectionKind::ProfessionalActivities => "activProfCinqDerniereDto",
        SectionKind::ConsultingActivities => "activConsultantDto",
        SectionKind::GoverningBodies => "participationDirigeantDto",
        SectionKind::FinancialHoldings => "participationFinanciereDto",
        SectionKind::SpouseActivity => "activProfConjointDto",
        SectionKind::VolunteerRoles => "fonctionBenevoleDto",
        SectionKind::ElectiveMandates => "mandatElectifDto",
        SectionKind::Collaborators => "activCollaborateursDto",
        SectionKind::Observations => "observationInteretDto",
    }
}

#[derive(Default)]
struct Section {
    declared_nothing: bool,
    entries: Vec<RawEntry>,
}

#[derive(Default)]
struct Document {
    type_id: String,
    /// Dans l'ordre de `SectionKind::ALL`.
    sections: [Section; SectionKind::ALL.len()],
}

impl Document {
    fn section(&mut self, tag: &str) -> Option<(SectionKind, &mut Section)> {
        SectionKind::ALL
            .into_iter()
            .zip(&mut self.sections)
            .find(|(kind, _)| section_tag(*kind) == tag)
    }

    fn open(&mut self, path: &[String]) {
        let [root, tag, outer, inner] = path else {
            return;
        };
        if root != ROOT || outer != "items" || inner != "items" {
            return;
        }
        if let Some((_, section)) = self.section(tag) {
            section.entries.push(RawEntry {
                declared: DeclaredEntry::default(),
                collaborator_name: None,
            });
        }
    }

    /// Texte non vide d'une balise, repris sans retouche.
    fn close(&mut self, path: &[String], text: &str) {
        let path: Vec<&str> = path.iter().map(String::as_str).collect();
        match path.as_slice() {
            [ROOT, "general", "typeDeclaration", "id"] => self.type_id = text.trim().to_string(),
            [ROOT, tag, "neant"] => {
                if let Some((_, section)) = self.section(tag) {
                    section.declared_nothing = text.trim() == "true";
                }
            }
            [ROOT, tag, "items", "items", field @ ..] if path.len() > ENTRY_DEPTH => {
                if let Some((kind, section)) = self.section(tag) {
                    if let Some(entry) = section.entries.last_mut() {
                        fill(kind, entry, field, text);
                    }
                }
            }
            _ => {}
        }
    }

    fn finish(self) -> Result<RawDeclaration, SourceError> {
        if DeclarationKind::parse(&self.type_id.to_ascii_lowercase()).is_none() {
            return Err(SourceError::Parse(
                "document is not a declaration of interests".to_string(),
            ));
        }
        let sections = SectionKind::ALL
            .into_iter()
            .zip(self.sections)
            .map(|(kind, section)| RawSection {
                kind,
                content: if section.declared_nothing {
                    RawContent::DeclaredNothing
                } else if section.entries.is_empty() {
                    RawContent::LeftBlank
                } else {
                    RawContent::Entries(section.entries)
                },
            })
            .collect();
        Ok(RawDeclaration { sections })
    }
}

fn fill(kind: SectionKind, entry: &mut RawEntry, field: &[&str], text: &str) {
    use SectionKind::*;

    let declared = &mut entry.declared;
    let value = Some(text.to_string());
    match (kind, field) {
        (_, ["commentaire"]) => declared.comment = value,
        (_, ["dateDebut"]) => declared.start = value,
        (_, ["dateFin"]) => declared.end = value,
        (_, ["conservee"]) => declared.kept = text.trim().parse().ok(),
        (ProfessionalActivities | ConsultingActivities, ["description"])
        | (GoverningBodies | FinancialHoldings, ["nomSociete"])
        | (SpouseActivity, ["activiteProf"])
        | (VolunteerRoles, ["nomStructure"])
        | (ElectiveMandates, ["descriptionMandat"])
        | (Collaborators, ["descriptionActivite"]) => declared.title = value,
        (ProfessionalActivities | Collaborators, ["employeur"])
        | (ConsultingActivities, ["nomEmployeur"])
        | (GoverningBodies, ["activite"])
        | (SpouseActivity, ["employeurConjoint"])
        | (VolunteerRoles, ["descriptionActivite"])
        | (Observations, ["contenu"]) => declared.detail = value,
        (Collaborators, ["nom"]) => entry.collaborator_name = value,
        (FinancialHoldings, ["evaluation"]) => holding(declared).valuation = value,
        (FinancialHoldings, ["remuneration"]) => holding(declared).income = value,
        (FinancialHoldings, ["capitalDetenu"]) => holding(declared).capital_share = value,
        (FinancialHoldings, ["nombreParts"]) => holding(declared).shares = value,
        (FinancialHoldings, ["actiConseil"]) => holding(declared).consulting = value,
        (FinancialHoldings, ["nomOrganisationConseil"]) => {
            holding(declared).consulting_body = value
        }
        (_, ["remuneration", "brutNet"]) => remuneration(declared).basis = value,
        (_, ["remuneration", "montant", "montant", part @ ("annee" | "montant")]) => {
            let years = &mut remuneration(declared).years;
            // `annee` ouvre chaque montant annuel.
            if *part == "annee" || years.is_empty() {
                years.push(YearlyAmount {
                    year: String::new(),
                    amount: String::new(),
                });
            }
            if let Some(yearly) = years.last_mut() {
                if *part == "annee" {
                    yearly.year = text.to_string();
                } else {
                    yearly.amount = text.to_string();
                }
            }
        }
        _ => {}
    }
}

fn holding(entry: &mut DeclaredEntry) -> &mut Holding {
    entry.holding.get_or_insert_with(Holding::default)
}

fn remuneration(entry: &mut DeclaredEntry) -> &mut Remuneration {
    entry.remuneration.get_or_insert_with(|| Remuneration {
        basis: None,
        years: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::interest_declaration::{
        DeclaredEntry, Holding, RawContent, RawEntry, Remuneration, SectionKind, YearlyAmount,
    };

    fn document(type_id: &str, sections: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<declaration><dateDepot>18/12/2024 10:00:00</dateDepot>
<general><typeDeclaration><id>{type_id}</id></typeDeclaration>
<declarant><civilite>M.</civilite><nom>EXEMPLE</nom><prenom>Jean</prenom></declarant></general>
{sections}
</declaration>"#
        )
    }

    fn section(tag: &str, items: &str) -> String {
        format!("<{tag}><items><items>{items}</items></items><neant>false</neant></{tag}>")
    }

    fn entries(xml: &str, kind: SectionKind) -> Vec<RawEntry> {
        let declaration = parse_declaration(xml).unwrap();
        let section = declaration
            .sections
            .into_iter()
            .find(|section| section.kind == kind)
            .unwrap();
        match section.content {
            RawContent::Entries(entries) => entries,
            _ => panic!("section without entries"),
        }
    }

    fn text(value: &str) -> Option<String> {
        Some(value.to_string())
    }

    fn yearly(year: &str, amount: &str) -> YearlyAmount {
        YearlyAmount {
            year: year.to_string(),
            amount: amount.to_string(),
        }
    }

    // [RM HATVP/RM-09]
    #[test]
    fn should_read_the_nine_sections_in_document_order() {
        let sections = [
            "<activConsultantDto><neant>true</neant></activConsultantDto>".to_string(),
            section(
                "activProfCinqDerniereDto",
                "<motif><id>CREATION</id><label>Nouvelle activité</label></motif><commentaire>à  temps partiel</commentaire><description>Avocat</description><employeur>Cabinet Exemple</employeur><dateDebut>10/2017</dateDebut><dateFin>06/2022</dateFin><conservee>false</conservee>",
            ),
            "<activProfConjointDto><items/><neant>false</neant></activProfConjointDto>".to_string(),
            section(
                "fonctionBenevoleDto",
                "<nomStructure>Association Exemple</nomStructure><descriptionActivite>Trésorier</descriptionActivite>",
            ),
            section(
                "mandatElectifDto",
                "<descriptionMandat>Conseiller municipal</descriptionMandat><dateDebut>05/2020</dateDebut><conservee>true</conservee>",
            ),
            section(
                "participationDirigeantDto",
                "<nomSociete>SARL Exemple</nomSociete><activite>Gérant</activite>",
            ),
            "<participationFinanciereDto><neant>true</neant></participationFinanciereDto>".to_string(),
            "<activCollaborateursDto><neant>true</neant></activCollaborateursDto>".to_string(),
            section("observationInteretDto", "<contenu>Aucune autre activité &amp; rien</contenu>"),
        ]
        .concat();

        let declaration = parse_declaration(&document("DIA", &sections)).unwrap();

        let kinds: Vec<SectionKind> = declaration.sections.iter().map(|s| s.kind).collect();
        assert_eq!(kinds, SectionKind::ALL);
        let shapes: Vec<&str> = declaration
            .sections
            .iter()
            .map(|section| match section.content {
                RawContent::DeclaredNothing => "nothing",
                RawContent::LeftBlank => "blank",
                RawContent::Entries(_) => "entries",
            })
            .collect();
        assert_eq!(
            shapes,
            [
                "entries", "nothing", "entries", "nothing", "blank", "entries", "entries",
                "nothing", "entries"
            ]
        );
        let declared: Vec<DeclaredEntry> = declaration
            .sections
            .into_iter()
            .filter_map(|section| match section.content {
                RawContent::Entries(entries) => Some(entries),
                _ => None,
            })
            .flatten()
            .map(|entry| entry.declared)
            .collect();
        assert_eq!(
            declared,
            [
                DeclaredEntry {
                    title: text("Avocat"),
                    detail: text("Cabinet Exemple"),
                    comment: text("à  temps partiel"),
                    start: text("10/2017"),
                    end: text("06/2022"),
                    kept: Some(false),
                    ..DeclaredEntry::default()
                },
                DeclaredEntry {
                    title: text("SARL Exemple"),
                    detail: text("Gérant"),
                    ..DeclaredEntry::default()
                },
                DeclaredEntry {
                    title: text("Association Exemple"),
                    detail: text("Trésorier"),
                    ..DeclaredEntry::default()
                },
                DeclaredEntry {
                    title: text("Conseiller municipal"),
                    start: text("05/2020"),
                    kept: Some(true),
                    ..DeclaredEntry::default()
                },
                DeclaredEntry {
                    detail: text("Aucune autre activité & rien"),
                    ..DeclaredEntry::default()
                },
            ]
        );
    }

    // [RM HATVP/RM-09]
    #[test]
    fn should_read_yearly_amounts_with_their_basis() {
        let xml = document(
            "DIA",
            &section(
                "activProfCinqDerniereDto",
                "<description>Avocat</description><remuneration><brutNet>Net</brutNet><montant><montant><annee>2019</annee><montant>31 816</montant></montant><montant><annee>2020</annee><montant>0</montant></montant></montant></remuneration>",
            ),
        );

        let entries = entries(&xml, SectionKind::ProfessionalActivities);

        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0].declared.remuneration,
            Some(Remuneration {
                basis: text("Net"),
                years: vec![yearly("2019", "31 816"), yearly("2020", "0")],
            })
        );
    }

    // [RM HATVP/RM-09]
    #[test]
    fn should_read_a_free_text_income_as_written() {
        let xml = document(
            "DIAM",
            &section(
                "participationFinanciereDto",
                "<nomSociete>SCI Exemple</nomSociete><evaluation>163200</evaluation><remuneration>[Données non publiées]\n    pas de dividendes</remuneration><capitalDetenu>60</capitalDetenu><nombreParts>4000</nombreParts><actiConseil>Oui</actiConseil><nomOrganisationConseil>Conseil Exemple</nomOrganisationConseil>",
            ),
        );

        let entries = entries(&xml, SectionKind::FinancialHoldings);

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].declared.title, text("SCI Exemple"));
        assert_eq!(entries[0].declared.remuneration, None);
        assert_eq!(
            entries[0].declared.holding,
            Some(Holding {
                valuation: text("163200"),
                income: text("[Données non publiées]\n    pas de dividendes"),
                capital_share: text("60"),
                shares: text("4000"),
                consulting: text("Oui"),
                consulting_body: text("Conseil Exemple"),
            })
        );
    }

    // [RM HATVP/RM-01]
    #[test]
    fn should_refuse_a_wealth_declaration() {
        let xml = document(
            "DSP",
            &section("observationInteretDto", "<contenu>Patrimoine</contenu>"),
        );

        assert!(matches!(parse_declaration(&xml), Err(SourceError::Parse(_))));
    }

    // [RM HATVP/RM-09]
    #[test]
    fn should_hand_over_collaborator_names_apart_from_the_sections() {
        let xml = document(
            "DIA",
            &section(
                "activCollaborateursDto",
                "<nom>Camille TEMOIN</nom><employeur>Association Exemple</employeur><descriptionActivite>Secrétariat</descriptionActivite>",
            ),
        );

        let entries = entries(&xml, SectionKind::Collaborators);

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].collaborator_name, text("Camille TEMOIN"));
        assert_eq!(
            entries[0].declared,
            DeclaredEntry {
                title: text("Secrétariat"),
                detail: text("Association Exemple"),
                ..DeclaredEntry::default()
            }
        );
    }

    // [RM HATVP/RM-01]
    #[test]
    fn should_never_name_a_person_in_a_parse_error() {
        let broken = [
            "<declaration><general><Temoin></general></declaration>".to_string(),
            document("Temoin", ""),
            document("DIA", "<activCollaborateursDto><nom>Temoin &Temoin;</nom></activCollaborateursDto>"),
        ];

        for xml in broken {
            let Err(SourceError::Parse(message)) = parse_declaration(&xml) else {
                panic!("a broken document is a parse error");
            };
            assert!(!message.is_empty());
            assert!(!message.contains("Temoin"), "the message quotes the document");
        }
    }
}
