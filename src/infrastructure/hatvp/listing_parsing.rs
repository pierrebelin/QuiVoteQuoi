//! Lecture de la liste CSV des declarations publiee par la HATVP.
//!
//! Les colonnes sont designees par leur nom dans l'en-tete : une colonne
//! manquante refuse la liste entiere.

use chrono::NaiveDate;
use csv::{ReaderBuilder, StringRecord};

use crate::application::ports::SourceError;
use crate::domain::declaration_listing::{ListedDeclaration, NewListedDeclaration};

const SEPARATOR: u8 = b';';
const END_MARKER: &str = "\u{1}";

/// Declarations des deputes et des membres du Gouvernement, dans l'ordre de la
/// liste.
pub fn parse_listing(csv: &str) -> Result<Vec<ListedDeclaration>, SourceError> {
    let mut records = records(csv.trim_start_matches('\u{feff}'))?.into_iter();
    let columns = Columns::read(&records.next().unwrap_or_default())?;
    let mut listed = Vec::new();
    for (row, record) in records.enumerate() {
        // Ligne 1 : l'en-tete.
        let line = columns.line(&record, row + 2)?;
        listed.extend(ListedDeclaration::from_listing(line));
    }
    Ok(listed)
}

/// Place de chaque colonne lue.
struct Columns {
    width: usize,
    mandate_type: usize,
    document_type: usize,
    first_name: usize,
    last_name: usize,
    assembly_id: usize,
    deposited_on: usize,
    published_on: usize,
    document: usize,
    page_path: usize,
}

impl Columns {
    fn read(header: &StringRecord) -> Result<Self, SourceError> {
        let at = |name: &str| {
            header
                .iter()
                .position(|column| column == name)
                .ok_or_else(|| SourceError::Parse(format!("listing without column {name}")))
        };
        Ok(Self {
            width: header.len(),
            mandate_type: at("type_mandat")?,
            document_type: at("type_document")?,
            first_name: at("prenom")?,
            last_name: at("nom")?,
            assembly_id: at("id_origine")?,
            deposited_on: at("date_depot")?,
            published_on: at("date_publication")?,
            document: at("open_data")?,
            page_path: at("url_dossier")?,
        })
    }

    fn line(
        &self,
        record: &StringRecord,
        number: usize,
    ) -> Result<NewListedDeclaration, SourceError> {
        let refused = |why: &str| SourceError::Parse(format!("listing line {number}: {why}"));
        if record.len() != self.width {
            return Err(refused("unexpected number of fields"));
        }
        let filled = |at: usize| Some(record[at].to_string()).filter(|value| !value.is_empty());
        let day = |at: usize| {
            filled(at)
                .map(|value| NaiveDate::parse_from_str(&value, "%Y-%m-%d"))
                .transpose()
                .map_err(|_| refused("unreadable date"))
        };
        Ok(NewListedDeclaration {
            mandate_type: record[self.mandate_type].to_string(),
            document_type: record[self.document_type].to_string(),
            first_name: record[self.first_name].to_string(),
            last_name: record[self.last_name].to_string(),
            assembly_id: filled(self.assembly_id),
            deposited_on: day(self.deposited_on)?,
            published_on: day(self.published_on)?,
            document: filled(self.document),
            page_path: record[self.page_path].to_string(),
        })
    }
}

/// Lignes de la liste, en-tete comprise. La crate `csv` accepte un guillemet
/// jamais referme et lui fait avaler la suite : une ligne temoin ajoutee en fin
/// de texte doit ressortir seule, sans quoi la liste est refusee.
fn records(text: &str) -> Result<Vec<StringRecord>, SourceError> {
    let marked = format!("{text}\n{END_MARKER}");
    let mut records = ReaderBuilder::new()
        .delimiter(SEPARATOR)
        .has_headers(false)
        .flexible(true)
        .from_reader(marked.as_bytes())
        .records()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| SourceError::Parse("listing: unreadable CSV".to_string()))?;
    let is_closed = records
        .pop()
        .is_some_and(|last| last.iter().eq([END_MARKER]));
    if !is_closed {
        return Err(SourceError::Parse(
            "listing: unclosed quoted field".to_string(),
        ));
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::declaration_listing::{DeclarantCapacity, DeclarationKind};
    use chrono::NaiveDate;

    const HEADER: &str = "civilite;prenom;nom;classement;type_mandat;qualite;type_document;departement;date_publication;date_depot;nom_fichier;url_dossier;open_data;statut_publication;id_origine;url_photo";

    fn listing(rows: &[&str]) -> String {
        format!("{HEADER}\n{}\n", rows.join("\n"))
    }

    fn day(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(year, month, day)
    }

    // [RM HATVP/RM-01]
    #[test]
    fn should_read_every_column_the_listing_names() {
        let csv = listing(&[
            "M.;Jean;EXEMPLE;EXEMPLE Jean1;depute;Député du Rhône;diam;69;2025-06-18;2024-12-18;exemple-jean-diam1-depute-69.pdf;/pages_nominatives/exemple-jean-1;exemple-jean-diam1-depute-69.xml;Livrée;1001;https://example.org/1001.jpg",
            "Mme;Anne;MODELE;MODELE Anne2;depute;Députée du Nord;dia;59;;2026-12-02;;/pages_nominatives/modele-anne-2;;Déclaration déposée - publication à venir;;",
        ]);

        let listed = parse_listing(&csv).unwrap();

        assert_eq!(listed.len(), 2);
        let first = &listed[0];
        assert_eq!(first.capacity(), DeclarantCapacity::Deputy);
        assert_eq!(first.kind(), DeclarationKind::Amended);
        assert_eq!(first.first_name(), "Jean");
        assert_eq!(first.last_name(), "EXEMPLE");
        assert_eq!(first.assembly_id(), Some("1001"));
        assert_eq!(first.published_on(), day(2025, 6, 18));
        assert_eq!(first.deposited_on(), day(2024, 12, 18));
        assert_eq!(
            first.document().map(|d| d.as_str()),
            Some("exemple-jean-diam1-depute-69.xml")
        );
        assert_eq!(first.page_path(), "/pages_nominatives/exemple-jean-1");
        let second = &listed[1];
        assert_eq!(second.kind(), DeclarationKind::Initial);
        assert_eq!(second.assembly_id(), None);
        assert_eq!(second.published_on(), None);
        assert_eq!(second.deposited_on(), day(2026, 12, 2));
        assert_eq!(second.document(), None);
    }

    // [RM HATVP/RM-09]
    #[test]
    fn should_read_a_quoted_field_holding_a_separator() {
        let csv = listing(&[
            r#"M.;Jean;EXEMPLE;EXEMPLE Jean1;depute;"Député du Rhône ; vice-président ""délégué""";di;69;2025-06-18;2024-12-18;;"/pages_nominatives/exemple;jean""1";;Livrée;1001;"#,
        ]);

        let listed = parse_listing(&csv).unwrap();

        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].page_path(), "/pages_nominatives/exemple;jean\"1");
        assert_eq!(listed[0].assembly_id(), Some("1001"));
    }

    // [RM HATVP/RM-06]
    #[test]
    fn should_refuse_a_listing_with_an_unclosed_quoted_field() {
        let row = |last: &str| {
            format!("M.;Jean;EXEMPLE;EXEMPLE Jean1;depute;Député;di;69;2025-06-18;2024-12-18;;/p/1;;Livrée;1001;{last}")
        };

        for csv in [
            listing(&[&row(r#""coupée"#), &row("")]),
            listing(&[&row("").replace("Député", r#""Député"#), &row("")]),
        ] {
            assert!(matches!(parse_listing(&csv), Err(SourceError::Parse(_))));
        }
    }

    // [RM HATVP/RM-01]
    #[test]
    fn should_refuse_a_listing_without_the_expected_header() {
        let page = "<!DOCTYPE html>\n<html><body>Maintenance</body></html>\n";

        assert!(matches!(parse_listing(page), Err(SourceError::Parse(_))));
    }
}
