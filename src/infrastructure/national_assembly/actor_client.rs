use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};

use async_trait::async_trait;

use crate::application::ports::actor_source::{ActorSource, SourceError};
use crate::domain::actor::{
    Actor, ActorRegistry, ActorRole, ActorUid, GroupMembership, GroupUid, MembershipPeriod,
    MembershipQuality, ParliamentaryGroup,
};

use super::actor_parsing::{
    mandates, parse_date, text, RawActorWrapper, RawOrganeWrapper, ASSEMBLY_MANDATE_CODE,
    GROUP_ORGANE_CODE, MINISTRY_MANDATE_CODE, SENATE_MANDATE_CODE,
};
use super::archive_fetcher::ArchiveFetcher;
use super::deputy_records_parsing::{
    parse_body, parse_deputy_functions, parse_deputy_mandates, parse_deputy_profession,
};
use super::government_parsing::{
    parse_government, parse_government_members, parse_office, OFFICE_ORGANE_CODE,
};
use crate::domain::deputy::{Body, DeputyFunction, DeputyMandate, DeputyProfession};
use crate::domain::government::{Government, GovernmentMember, Office};
use crate::domain::legislature::CURRENT_LEGISLATURE_OPENING;

/// Jeu historique: tous les acteurs, tous leurs mandats, tous les organes.
///
/// RM-05 impose ce jeu et non celui des « deputes en exercice »: ce dernier
/// laisse sans reponse les acteurs qui ont quitte l'Assemblee en cours de
/// legislature.
const REGISTRY_URL: &str = "https://data.assemblee-nationale.fr/static/openData/repository/17/amo/tous_acteurs_mandats_organes_xi_legislature/AMO30_tous_acteurs_tous_mandats_tous_organes_historique.json.zip";

const ACTOR_PATH: &str = "acteur/";
const ORGANE_PATH: &str = "organe/";

#[derive(Default)]
struct DeputyRecords {
    mandates: Vec<DeputyMandate>,
    functions: Vec<DeputyFunction>,
    professions: Vec<DeputyProfession>,
    skipped: usize,
}

#[derive(Default)]
struct GovernmentRecords {
    members: Vec<GovernmentMember>,
    skipped: usize,
    missions: usize,
}

struct ParsedActors {
    actors: Vec<Actor>,
    memberships: Vec<GroupMembership>,
    orphan_memberships: usize,
    records: DeputyRecords,
    government: GovernmentRecords,
}

/// Groupes, organes de fonction, gouvernements et postes de l'archive.
struct ParsedBodies {
    groups: Vec<ParliamentaryGroup>,
    bodies: Vec<Body>,
    governments: Vec<Government>,
    offices: Vec<Office>,
}

pub struct AmoActorClient {
    archive: ArchiveFetcher,
}

impl AmoActorClient {
    pub fn new() -> Self {
        Self {
            archive: ArchiveFetcher::new(REGISTRY_URL, "actor registry"),
        }
    }

    async fn get_zip(&self) -> Result<bytes::Bytes, SourceError> {
        self.archive.fetch().await
    }

    /// Groupes parlementaires de la legislature demandee (RM-07), organes de
    /// fonction, et gouvernements en fonction pendant la legislature avec leurs
    /// postes.
    ///
    /// Les non-inscrits en font partie: la source les publie comme un organe de
    /// type GP a part entiere (RM-03).
    ///
    /// Les postes sont lus en deux temps: chaque poste se rattache a son
    /// gouvernement, et l'ordre des fichiers dans l'archive ne garantit pas
    /// que le gouvernement vient avant.
    fn parse_bodies(
        archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
        legislature: u16,
        opening: chrono::NaiveDate,
    ) -> ParsedBodies {
        let mut groups = Vec::new();
        let mut bodies = Vec::new();
        let mut governments: HashMap<String, Government> = HashMap::new();
        let mut office_files: Vec<String> = Vec::new();

        for i in 0..archive.len() {
            let Ok(mut file) = archive.by_index(i) else {
                continue;
            };

            let name = file.name().to_string();
            if !name.contains(ORGANE_PATH) || !name.ends_with(".json") {
                continue;
            }

            let mut content = String::new();
            if file.read_to_string(&mut content).is_err() {
                continue;
            }

            if let Some(body) = parse_body(&content) {
                bodies.push(body);
            }

            if let Some(government) = parse_government(&content, opening) {
                governments.insert(government.uid().as_str().to_string(), government);
            }

            let Ok(wrapper) = serde_json::from_str::<RawOrganeWrapper>(&content) else {
                continue;
            };
            let raw = wrapper.organe;

            // Les postes sont relus une fois tous les gouvernements connus.
            if raw.code_type.as_deref() == Some(OFFICE_ORGANE_CODE) {
                office_files.push(content);
            }

            if raw.code_type.as_deref() != Some(GROUP_ORGANE_CODE) {
                continue;
            }
            if raw
                .legislature
                .as_deref()
                .and_then(|l| l.parse::<u16>().ok())
                != Some(legislature)
            {
                continue;
            }

            let Ok(uid) = GroupUid::new(raw.uid.clone()) else {
                continue;
            };

            let label = text(&raw.libelle).unwrap_or_default().to_string();
            let abbrev = text(&raw.libelle_abrev)
                .or_else(|| text(&raw.libelle_abrege))
                .unwrap_or_default()
                .to_string();

            let (start_date, end_date) = raw
                .vie_mode
                .as_ref()
                .map(|v| {
                    (
                        parse_date(v.date_debut.as_deref()),
                        parse_date(v.date_fin.as_deref()),
                    )
                })
                .unwrap_or((None, None));

            match ParliamentaryGroup::new(
                uid,
                legislature,
                label,
                abbrev,
                text(&raw.couleur_associee).map(String::from),
                start_date,
                end_date,
            ) {
                Ok(group) => groups.push(group),
                Err(e) => tracing::warn!("Skipping group {}: {e}", raw.uid),
            }
        }

        let offices = office_files
            .iter()
            .filter_map(|content| parse_office(content, &governments))
            .collect::<Vec<Office>>();
        let governments = governments.into_values().collect::<Vec<Government>>();

        tracing::info!(
            "Government composition parsed: {} governments, {} offices",
            governments.len(),
            offices.len()
        );

        ParsedBodies {
            groups,
            bodies,
            governments,
            offices,
        }
    }

    /// Acteurs et appartenances.
    ///
    /// L'identite des acteurs est conservee sans filtre de legislature: un
    /// initiateur senateur ou ministre doit garder son nom (RM-04), faute de
    /// quoi le site afficherait un identifiant brut. RM-07 s'applique aux
    /// groupes et aux appartenances, qui sont bien restreints.
    fn parse_actors(
        archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
        legislature: u16,
        known_groups: &HashSet<String>,
        bodies: &[Body],
        offices: &HashMap<String, Office>,
    ) -> ParsedActors {
        let mut records = DeputyRecords::default();
        let mut actors = Vec::new();
        let mut memberships = Vec::new();
        let mut orphan_memberships = 0;
        let mut government = GovernmentRecords::default();
        let target = legislature.to_string();

        for i in 0..archive.len() {
            let Ok(mut file) = archive.by_index(i) else {
                continue;
            };

            let name = file.name().to_string();
            if !name.contains(ACTOR_PATH) || !name.ends_with(".json") {
                continue;
            }

            let mut content = String::new();
            if file.read_to_string(&mut content).is_err() {
                continue;
            }

            let Ok(wrapper) = serde_json::from_str::<RawActorWrapper>(&content) else {
                tracing::warn!("Skipping unreadable actor file {name}");
                continue;
            };
            let raw = wrapper.acteur;

            let Ok(uid) = ActorUid::new(raw.uid.as_str().to_string()) else {
                continue;
            };

            let ident = raw.etat_civil.as_ref().and_then(|e| e.ident.as_ref());
            let civility = ident.and_then(|i| text(&i.civ)).map(String::from);
            let first_name = ident
                .and_then(|i| text(&i.prenom))
                .unwrap_or_default()
                .to_string();
            let last_name = ident
                .and_then(|i| text(&i.nom))
                .unwrap_or_default()
                .to_string();

            if let Some(parsed) = parse_deputy_mandates(&content, legislature) {
                let functions = parse_deputy_functions(&content, bodies, legislature);
                records.skipped += parsed.skipped + functions.skipped;
                records.mandates.extend(parsed.mandates);
                records.functions.extend(functions.functions);
                records.professions.extend(parse_deputy_profession(&content));
            }

            let mandats = mandates(&raw.mandats);
            let role = Self::infer_role(mandats, &target);

            let members = parse_government_members(&content, offices);
            government.skipped += members.skipped;
            government.missions += members.missions;
            government.members.extend(members.members);

            match Actor::new(uid.clone(), civility, first_name, last_name, role) {
                Ok(actor) => actors.push(actor),
                Err(e) => {
                    tracing::warn!("Skipping actor {uid}: {e}");
                    continue;
                }
            }

            for mandat in mandats {
                if mandat.type_organe.as_deref() != Some(GROUP_ORGANE_CODE) {
                    continue;
                }
                if mandat.legislature.as_deref() != Some(target.as_str()) {
                    continue;
                }

                let Some(group_ref) = mandat.organes.as_ref().and_then(|o| o.first_ref()) else {
                    orphan_memberships += 1;
                    continue;
                };
                if !known_groups.contains(group_ref) {
                    orphan_memberships += 1;
                    tracing::warn!(
                        "Membership {} points to unknown group {group_ref}",
                        mandat.uid
                    );
                    continue;
                }

                let Some(start) = parse_date(mandat.date_debut.as_deref()) else {
                    orphan_memberships += 1;
                    tracing::warn!("Membership {} has no usable start date", mandat.uid);
                    continue;
                };
                let end = parse_date(mandat.date_fin.as_deref());

                let Ok(period) = MembershipPeriod::new(start, end) else {
                    orphan_memberships += 1;
                    tracing::warn!("Membership {} has a reversed period", mandat.uid);
                    continue;
                };

                // RM-02: la qualite est conservee telle quelle, aucune n'est filtree.
                let quality_code = mandat
                    .infos_qualite
                    .as_ref()
                    .and_then(|q| text(&q.code_qualite))
                    .unwrap_or("Membre");
                let Ok(quality) = MembershipQuality::new(quality_code.to_string()) else {
                    orphan_memberships += 1;
                    continue;
                };

                let Ok(group_uid) = GroupUid::new(group_ref.to_string()) else {
                    orphan_memberships += 1;
                    continue;
                };

                memberships.push(GroupMembership::new(
                    mandat.uid.clone(),
                    uid.clone(),
                    group_uid,
                    legislature,
                    period,
                    quality,
                ));
            }
        }

        ParsedActors {
            actors,
            memberships,
            orphan_memberships,
            records,
            government,
        }
    }

    fn infer_role(mandats: &[super::actor_parsing::RawMandat], legislature: &str) -> ActorRole {
        let mut has_ministry = false;
        let mut has_senate = false;

        for mandat in mandats {
            match mandat.type_organe.as_deref() {
                Some(ASSEMBLY_MANDATE_CODE)
                    if mandat.legislature.as_deref() == Some(legislature) =>
                {
                    return ActorRole::Deputy;
                }
                Some(MINISTRY_MANDATE_CODE) => has_ministry = true,
                Some(SENATE_MANDATE_CODE) => has_senate = true,
                _ => {}
            }
        }

        if has_ministry {
            ActorRole::Minister
        } else if has_senate {
            ActorRole::Senator
        } else {
            ActorRole::Other
        }
    }

    fn parse_registry(data: &[u8], legislature: u16) -> Result<ActorRegistry, SourceError> {
        let cursor = Cursor::new(data);
        let mut archive =
            zip::ZipArchive::new(cursor).map_err(|e| SourceError::Parse(e.to_string()))?;

        let ParsedBodies {
            groups,
            bodies,
            governments,
            offices,
        } = Self::parse_bodies(&mut archive, legislature, CURRENT_LEGISLATURE_OPENING);
        let known_groups: HashSet<String> = groups
            .iter()
            .map(|g| g.uid().as_str().to_string())
            .collect();
        let offices_by_uid: HashMap<String, Office> = offices
            .iter()
            .map(|office| (office.uid().as_str().to_string(), office.clone()))
            .collect();

        let ParsedActors {
            actors,
            memberships,
            orphan_memberships: orphans,
            records,
            government,
        } = Self::parse_actors(&mut archive, legislature, &known_groups, &bodies, &offices_by_uid);

        if records.skipped > 0 {
            tracing::warn!(
                "{} deputy records skipped: unusable at the source",
                records.skipped
            );
        }

        if government.skipped > 0 {
            tracing::warn!(
                "{} government memberships skipped: unusable at the source",
                government.skipped
            );
        }

        if orphans > 0 {
            tracing::warn!("{orphans} memberships discarded: unusable at the source");
        }

        let by_group: HashMap<&str, usize> =
            memberships
                .iter()
                .fold(HashMap::new(), |mut acc, membership| {
                    *acc.entry(membership.group_uid().as_str()).or_default() += 1;
                    acc
                });

        tracing::info!(
            "Registry parsed: {} actors, {} groups (legislature {legislature}), {} memberships across {} groups",
            actors.len(),
            groups.len(),
            memberships.len(),
            by_group.len(),
        );

        tracing::info!(
            "Government composition parsed: {} members ({} mission mandates ignored)",
            government.members.len(),
            government.missions,
        );

        Ok(ActorRegistry {
            actors,
            groups,
            memberships,
            mandates: records.mandates,
            functions: records.functions,
            professions: records.professions,
            governments,
            offices,
            members: government.members,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
        use std::io::Write;
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in files {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    /// Les membres referencent leur poste en base: un registre qui perd les
    /// postes lus fait echouer l'ecriture de toute la composition.
    #[test]
    fn the_registry_carries_the_offices_read_from_the_archive() {
        let government = r#"{"organe":{"uid":"PO873634","codeType":"GOUVERNEMENT","libelleAbrege":"LECORNU II","viMoDe":{"dateDebut":"2025-10-11","dateFin":null}}}"#;
        let office = r#"{"organe":{"uid":"PO873637","codeType":"MINISTERE","libelle":"Europe et affaires etrangeres","libelleAbrege":"Europe","organeParent":"PO873634","preseance":"30","viMoDe":{"dateDebut":"2025-10-11","dateFin":null}}}"#;
        let data = zip_of(&[
            ("json/organe/PO873634.json", government),
            ("json/organe/PO873637.json", office),
        ]);

        let registry = AmoActorClient::parse_registry(&data, 17).unwrap();

        assert_eq!(registry.governments.len(), 1);
        let offices: Vec<&str> = registry.offices.iter().map(|o| o.uid().as_str()).collect();
        assert_eq!(offices, vec!["PO873637"]);
    }

    /// Verifie le parseur contre l'archive officielle.
    ///
    /// Ignore par defaut: telecharger l'archive rendrait la suite dependante du
    /// reseau. Pour l'executer:
    ///   AMO30_ZIP=/chemin/AMO30....zip cargo test -- --ignored
    #[test]
    #[ignore]
    fn parses_the_official_archive() {
        let path = std::env::var("AMO30_ZIP").expect("AMO30_ZIP must point to the archive");
        let data = std::fs::read(path).expect("archive must be readable");

        let registry = AmoActorClient::parse_registry(&data, 17).unwrap();

        assert!(!registry.actors.is_empty());
        assert!(!registry.groups.is_empty());
        assert!(!registry.memberships.is_empty());

        // RM-03: les non-inscrits sont un groupe, pas une absence d'appartenance.
        assert!(registry
            .groups
            .iter()
            .any(|g| g.label().to_lowercase().contains("non inscrit")));

        // RM-02: les presidents de groupe restent dans leur groupe.
        assert!(registry
            .memberships
            .iter()
            .any(|m| m.quality().as_str() == "Pr\u{00e9}sident"));

        // RM-07: aucune appartenance d'une autre legislature.
        assert!(registry.memberships.iter().all(|m| m.legislature() == 17));

        // Toute appartenance pointe vers un groupe connu.
        let known: HashSet<&str> = registry.groups.iter().map(|g| g.uid().as_str()).collect();
        assert!(registry
            .memberships
            .iter()
            .all(|m| known.contains(m.group_uid().as_str())));
    }

    /// Verifie la composition des gouvernements contre l'archive officielle.
    ///
    /// Meme lecture de `AMO30_ZIP` que `parses_the_official_archive`.
    #[test]
    #[ignore]
    fn parses_government_composition_from_the_official_archive() {
        let path = std::env::var("AMO30_ZIP").expect("AMO30_ZIP must point to the archive");
        let data = std::fs::read(path).expect("archive must be readable");

        let registry = AmoActorClient::parse_registry(&data, 17).unwrap();

        for government in &registry.governments {
            let members = registry
                .members
                .iter()
                .filter(|m| m.office().government_uid() == government.uid())
                .count();
            eprintln!("{} | {} | {members} members", government.uid().as_str(), government.name());
        }

        assert!(!registry.governments.is_empty());
        assert!(!registry.offices.is_empty());
        assert!(!registry.members.is_empty());
        // Au moins un gouvernement en fonction aujourd'hui.
        assert!(registry.governments.iter().any(|g| g.is_ongoing()));

        // Contraintes de la base: chaque membre pointe vers un acteur et un
        // poste ecrits dans le meme registre.
        let actors: HashSet<&str> = registry.actors.iter().map(|a| a.uid().as_str()).collect();
        let offices: HashSet<&str> = registry.offices.iter().map(|o| o.uid().as_str()).collect();
        let orphans: Vec<&str> = registry
            .members
            .iter()
            .filter(|m| !actors.contains(m.actor_uid().as_str()) || !offices.contains(m.office().uid().as_str()))
            .map(|m| m.source_uid())
            .collect();
        assert!(orphans.is_empty(), "members without actor or office: {orphans:?}");
        let governments: HashSet<&str> = registry.governments.iter().map(|g| g.uid().as_str()).collect();
        assert!(registry.offices.iter().all(|o| governments.contains(o.government_uid().as_str())));
    }

    /// Verifie mandats, fonctions et professions contre l'archive officielle.
    ///
    /// Meme lecture de `AMO30_ZIP` que `parses_the_official_archive`.
    #[test]
    #[ignore]
    fn parses_deputy_records_from_the_official_archive() {
        let path = std::env::var("AMO30_ZIP").expect("AMO30_ZIP must point to the archive");
        let data = std::fs::read(path).expect("archive must be readable");

        let registry = AmoActorClient::parse_registry(&data, 17).unwrap();

        // RM-02: tous les mandats ASSEMBLEE de la 17e des deputes du perimetre.
        let of_17 = registry
            .mandates
            .iter()
            .filter(|m| m.legislature() == 17)
            .count();
        // L'archive evolue (685 au 30/11/2026, 687 au 12/12/2026) : borne basse.
        assert!(of_17 >= 685, "{of_17} mandats de la 17e");

        let mandate = |uid: &str| {
            registry
                .mandates
                .iter()
                .find(|m| m.uid().as_str() == uid)
                .unwrap_or_else(|| panic!("mandat {uid} absent"))
        };

        // Depute devenu ministre : cause de fin telle que publiee.
        let to_government = mandate("PM842372");
        assert_eq!(to_government.actor_uid().as_str(), "PA718674");
        assert_eq!(to_government.legislature(), 17);
        assert_eq!(
            to_government.ended(),
            chrono::NaiveDate::from_ymd_opt(2024, 10, 21)
        );
        assert_eq!(
            to_government.end_cause(),
            Some("Nomination comme membre du Gouvernement")
        );

        // Reprise du mandat a la sortie du Gouvernement : lien par uid.
        let resumed = mandate("PM858386");
        assert_eq!(resumed.actor_uid().as_str(), "PA718674");
        assert_eq!(
            resumed.resumed_mandate().map(|m| m.as_str()),
            Some("PM842372")
        );

        // Depute remplace : le mandat du remplacant designe celui qu'il remplace.
        let replacement = mandate("PM880221");
        assert_eq!(replacement.actor_uid().as_str(), "PA794518");
        assert_eq!(
            replacement.resumed_mandate().map(|m| m.as_str()),
            Some("PM849133")
        );
        assert!(replacement
            .entry_cause()
            .is_some_and(|c| c.starts_with("remplacement d") && c.contains("incompatibilit")));
        assert!(mandate("PM849133").ended().is_some());

        // RM-05: fonctions de Bureau et de commissions permanentes (President, Vice-President).
        // Meme evolution de l'archive (377 au 30/11/2026, 384 au 12/12/2026).
        assert!(registry.functions.len() >= 377, "{} fonctions", registry.functions.len());
        let bodies: HashSet<&str> = registry
            .functions
            .iter()
            .map(|f| f.body().uid().as_str())
            .collect();
        assert_eq!(bodies.len(), 10);

        // Le Bureau d'age est un organe distinct du Bureau de l'Assemblee.
        let bureau_labels: HashSet<(&str, &str)> = registry
            .functions
            .iter()
            .filter(|f| f.body().kind() == "BUREAU")
            .map(|f| (f.body().uid().as_str(), f.body().label()))
            .collect();
        assert_eq!(bureau_labels.len(), 2);
        assert!(bureau_labels
            .iter()
            .any(|(uid, label)| *uid == "PO845352" && label.starts_with("Bureau d'\u{00e2}ge")));
        assert!(bureau_labels
            .iter()
            .any(|(uid, label)| *uid == "PO845377" && *label == "Bureau de l'Assembl\u{00e9}e nationale"));

        // RM-06: la profession publiee garde son prefixe (« Ancien cadre »).
        assert!(registry
            .professions
            .iter()
            .any(|p| p.profession.label() == Some("Ancien cadre")));
    }
}

#[async_trait]
impl ActorSource for AmoActorClient {
    async fn fetch_registry(&self, legislature: u16) -> Result<ActorRegistry, SourceError> {
        let zip_data = self.get_zip().await?;

        tokio::task::spawn_blocking(move || Self::parse_registry(&zip_data, legislature))
            .await
            .map_err(|e| SourceError::Parse(e.to_string()))?
    }
}
