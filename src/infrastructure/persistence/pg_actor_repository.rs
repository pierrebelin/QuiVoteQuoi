use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;

use super::db;
use crate::application::ports::deputy_profile_repository::DeputyProfileRepository;
use crate::domain::deputy::{
    Body, BodyUid, Constituency, DeputyFunction, DeputyGroupMembership, DeputyMandate,
    DeputyProfile, GroupPresidency, MandateUid, NewDeputyMandate, Profession, Substitute,
};
use crate::domain::deputy_roster::{DeputyRoster, RosterEntry};
use std::collections::HashMap;
use crate::application::ports::actor_repository::{
    ActorRepository, RegistrySummary, RepositoryError,
};
use crate::domain::actor::{
    Actor, ActorDirectory, ActorRegistry, ActorRole, ActorUid, GroupMembership, GroupUid,
    MembershipPeriod, MembershipQuality, ParliamentaryGroup,
};
use super::pg_government_decree_repository::load_decrees;
use crate::domain::government::{Government, GovernmentHistory, GovernmentMember, GovernmentUid, Office, OfficeUid};

/// Taille des lots d'ecriture. Le referentiel complet tient en quelques lots:
/// il est ecrit par insertion groupee, pas ligne a ligne.
const BATCH_SIZE: usize = 500;

pub struct PgActorRepository {
    pool: PgPool,
}

impl PgActorRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Gouvernements, postes et membres: l'instantane publie, rien de plus.
    /// Une ligne absente de la source est supprimee ; un gouvernement absent
    /// de la source emporte ses postes et ses membres.
    async fn save_government_composition(
        registry: &ActorRegistry,
        tx: &mut sqlx::PgConnection,
    ) -> Result<(), RepositoryError> {
        let government_uids: Vec<&str> = registry
            .governments
            .iter()
            .map(|g| g.uid().as_str())
            .collect();
        sqlx::query("DELETE FROM governments WHERE uid <> ALL($1)")
            .bind(&government_uids)
            .execute(&mut *tx)
            .await
            .map_err(db)?;

        for chunk in registry.governments.chunks(BATCH_SIZE) {
            let uids: Vec<&str> = chunk.iter().map(|g| g.uid().as_str()).collect();
            let names: Vec<&str> = chunk.iter().map(|g| g.name()).collect();
            let starts: Vec<NaiveDate> = chunk.iter().map(|g| g.period().start()).collect();
            let ends: Vec<Option<NaiveDate>> =
                chunk.iter().map(|g| g.period().end()).collect();

            sqlx::query(
                "INSERT INTO governments (uid, name, start_date, end_date)
                 SELECT * FROM UNNEST($1::text[], $2::text[], $3::date[], $4::date[])
                 ON CONFLICT (uid) DO UPDATE SET
                    name = EXCLUDED.name,
                    start_date = EXCLUDED.start_date,
                    end_date = EXCLUDED.end_date,
                    updated_at = NOW()",
            )
            .bind(&uids)
            .bind(&names)
            .bind(&starts)
            .bind(&ends)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }

        let office_uids: Vec<&str> = registry.offices.iter().map(|o| o.uid().as_str()).collect();
        sqlx::query("DELETE FROM government_offices WHERE uid <> ALL($1)")
            .bind(&office_uids)
            .execute(&mut *tx)
            .await
            .map_err(db)?;

        for chunk in registry.offices.chunks(BATCH_SIZE) {
            let uids: Vec<&str> = chunk.iter().map(|o| o.uid().as_str()).collect();
            let government_uids: Vec<&str> = chunk
                .iter()
                .map(|o| o.government_uid().as_str())
                .collect();
            let labels: Vec<&str> = chunk.iter().map(|o| o.label()).collect();
            let short_labels: Vec<&str> = chunk.iter().map(|o| o.short_label()).collect();
            let precedences: Vec<Option<i16>> = chunk
                .iter()
                .map(|o| o.precedence().map(|p| p as i16))
                .collect();
            let starts: Vec<NaiveDate> = chunk.iter().map(|o| o.period().start()).collect();
            let ends: Vec<Option<NaiveDate>> =
                chunk.iter().map(|o| o.period().end()).collect();

            sqlx::query(
                "INSERT INTO government_offices
                    (uid, government_uid, label, short_label, precedence, start_date, end_date)
                 SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[], $5::smallint[], $6::date[], $7::date[])
                 ON CONFLICT (uid) DO UPDATE SET
                    government_uid = EXCLUDED.government_uid,
                    label = EXCLUDED.label,
                    short_label = EXCLUDED.short_label,
                    precedence = EXCLUDED.precedence,
                    start_date = EXCLUDED.start_date,
                    end_date = EXCLUDED.end_date,
                    updated_at = NOW()",
            )
            .bind(&uids)
            .bind(&government_uids)
            .bind(&labels)
            .bind(&short_labels)
            .bind(&precedences)
            .bind(&starts)
            .bind(&ends)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }

        let member_uids: Vec<&str> = registry
            .members
            .iter()
            .map(|m| m.source_uid())
            .collect();
        sqlx::query("DELETE FROM government_memberships WHERE source_uid <> ALL($1)")
            .bind(&member_uids)
            .execute(&mut *tx)
            .await
            .map_err(db)?;

        for chunk in registry.members.chunks(BATCH_SIZE) {
            let source_uids: Vec<&str> = chunk.iter().map(|m| m.source_uid()).collect();
            let actor_uids: Vec<&str> = chunk.iter().map(|m| m.actor_uid().as_str()).collect();
            let office_uids: Vec<&str> =
                chunk.iter().map(|m| m.office().uid().as_str()).collect();
            let qualities: Vec<&str> = chunk.iter().map(|m| m.quality().as_str()).collect();
            let labels: Vec<&str> = chunk.iter().map(|m| m.label()).collect();
            let precedences: Vec<Option<i16>> = chunk
                .iter()
                .map(|m| m.precedence().map(|p| p as i16))
                .collect();
            let starts: Vec<NaiveDate> = chunk.iter().map(|m| m.period().start()).collect();
            let ends: Vec<Option<NaiveDate>> =
                chunk.iter().map(|m| m.period().end()).collect();
            let publication_dates: Vec<Option<NaiveDate>> =
                chunk.iter().map(|m| m.publication_date()).collect();

            sqlx::query(
                "INSERT INTO government_memberships
                    (source_uid, actor_uid, office_uid, quality, label, precedence,
                     start_date, end_date, publication_date)
                 SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[], $5::text[], $6::smallint[],
                     $7::date[], $8::date[], $9::date[])
                 ON CONFLICT (source_uid) DO UPDATE SET
                    actor_uid = EXCLUDED.actor_uid,
                    office_uid = EXCLUDED.office_uid,
                    quality = EXCLUDED.quality,
                    label = EXCLUDED.label,
                    precedence = EXCLUDED.precedence,
                    start_date = EXCLUDED.start_date,
                    end_date = EXCLUDED.end_date,
                    publication_date = EXCLUDED.publication_date,
                    updated_at = NOW()",
            )
            .bind(&source_uids)
            .bind(&actor_uids)
            .bind(&office_uids)
            .bind(&qualities)
            .bind(&labels)
            .bind(&precedences)
            .bind(&starts)
            .bind(&ends)
            .bind(&publication_dates)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }

        Ok(())
    }

}

#[async_trait]
impl ActorRepository for PgActorRepository {
    async fn save_registry(
        &self,
        registry: &ActorRegistry,
    ) -> Result<RegistrySummary, RepositoryError> {
        let mut tx = self.pool.begin().await.map_err(db)?;

        for chunk in registry.groups.chunks(BATCH_SIZE) {
            let uids: Vec<&str> = chunk.iter().map(|g| g.uid().as_str()).collect();
            let legislatures: Vec<i16> = chunk.iter().map(|g| g.legislature() as i16).collect();
            let labels: Vec<&str> = chunk.iter().map(|g| g.label()).collect();
            let abbrevs: Vec<&str> = chunk.iter().map(|g| g.abbrev()).collect();
            let colors: Vec<Option<&str>> = chunk.iter().map(|g| g.color()).collect();
            let starts: Vec<Option<NaiveDate>> = chunk.iter().map(|g| g.start_date()).collect();
            let ends: Vec<Option<NaiveDate>> = chunk.iter().map(|g| g.end_date()).collect();

            sqlx::query(
                "INSERT INTO parliamentary_groups (uid, legislature, label, abbrev, color, start_date, end_date)
                 SELECT * FROM UNNEST($1::text[], $2::smallint[], $3::text[], $4::text[], $5::text[], $6::date[], $7::date[])
                 ON CONFLICT (uid) DO UPDATE SET
                    legislature = EXCLUDED.legislature,
                    label = EXCLUDED.label,
                    abbrev = EXCLUDED.abbrev,
                    color = EXCLUDED.color,
                    start_date = EXCLUDED.start_date,
                    end_date = EXCLUDED.end_date,
                    updated_at = NOW()",
            )
            .bind(&uids)
            .bind(&legislatures)
            .bind(&labels)
            .bind(&abbrevs)
            .bind(&colors)
            .bind(&starts)
            .bind(&ends)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }

        for chunk in registry.actors.chunks(BATCH_SIZE) {
            let uids: Vec<&str> = chunk.iter().map(|a| a.uid().as_str()).collect();
            let civilities: Vec<Option<&str>> = chunk.iter().map(|a| a.civility()).collect();
            let first_names: Vec<&str> = chunk.iter().map(|a| a.first_name()).collect();
            let last_names: Vec<&str> = chunk.iter().map(|a| a.last_name()).collect();
            let roles: Vec<&str> = chunk.iter().map(|a| a.role().as_str()).collect();

            sqlx::query(
                "INSERT INTO actors (uid, civility, first_name, last_name, role)
                 SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[], $5::text[])
                 ON CONFLICT (uid) DO UPDATE SET
                    civility = EXCLUDED.civility,
                    first_name = EXCLUDED.first_name,
                    last_name = EXCLUDED.last_name,
                    role = EXCLUDED.role,
                    updated_at = NOW()",
            )
            .bind(&uids)
            .bind(&civilities)
            .bind(&first_names)
            .bind(&last_names)
            .bind(&roles)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }

        // L'historique publie (AMO30) garde les appartenances closes: elles
        // portent les actes de leur periode. Une ligne absente de la source
        // est en revanche supprimee: l'Assemblee remplace parfois un mandat
        // de groupe par un autre uid, et l'ancienne ligne restee ouverte
        // ferait compter le depute dans deux groupes. La suppression se borne
        // aux legislatures de l'instantane, et un instantane sans appartenance
        // ne vide rien.
        let membership_uids: Vec<&str> =
            registry.memberships.iter().map(|m| m.source_uid()).collect();
        let mut membership_legislatures: Vec<i16> = registry
            .memberships
            .iter()
            .map(|m| m.legislature() as i16)
            .collect();
        membership_legislatures.sort_unstable();
        membership_legislatures.dedup();
        if !membership_uids.is_empty() {
            sqlx::query(
                "DELETE FROM group_memberships
                 WHERE legislature = ANY($1) AND source_uid <> ALL($2)",
            )
            .bind(&membership_legislatures)
            .bind(&membership_uids)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }
        for chunk in registry.memberships.chunks(BATCH_SIZE) {
            let source_uids: Vec<&str> = chunk.iter().map(|m| m.source_uid()).collect();
            let actor_uids: Vec<&str> = chunk.iter().map(|m| m.actor_uid().as_str()).collect();
            let group_uids: Vec<&str> = chunk.iter().map(|m| m.group_uid().as_str()).collect();
            let legislatures: Vec<i16> = chunk.iter().map(|m| m.legislature() as i16).collect();
            let starts: Vec<NaiveDate> = chunk.iter().map(|m| m.period().start()).collect();
            let ends: Vec<Option<NaiveDate>> = chunk.iter().map(|m| m.period().end()).collect();
            let qualities: Vec<&str> = chunk.iter().map(|m| m.quality().as_str()).collect();

            sqlx::query(
                "INSERT INTO group_memberships (source_uid, actor_uid, group_uid, legislature, start_date, end_date, quality)
                 SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::smallint[], $5::date[], $6::date[], $7::text[])
                 ON CONFLICT (source_uid) DO UPDATE SET
                    actor_uid = EXCLUDED.actor_uid,
                    group_uid = EXCLUDED.group_uid,
                    legislature = EXCLUDED.legislature,
                    start_date = EXCLUDED.start_date,
                    end_date = EXCLUDED.end_date,
                    quality = EXCLUDED.quality,
                    updated_at = NOW()",
            )
            .bind(&source_uids)
            .bind(&actor_uids)
            .bind(&group_uids)
            .bind(&legislatures)
            .bind(&starts)
            .bind(&ends)
            .bind(&qualities)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }

        // Mandats, fonctions et professions: l'instantane publie, rien de plus.
        // Une ligne absente de la source est supprimee (RM-08).
        let mandate_uids: Vec<&str> = registry.mandates.iter().map(|m| m.uid().as_str()).collect();
        sqlx::query("DELETE FROM deputy_mandates WHERE source_uid <> ALL($1)")
            .bind(&mandate_uids)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        let function_uids: Vec<&str> = registry.functions.iter().map(|f| f.source_uid()).collect();
        sqlx::query("DELETE FROM deputy_functions WHERE source_uid <> ALL($1)")
            .bind(&function_uids)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        let profession_uids: Vec<&str> = registry
            .professions
            .iter()
            .map(|p| p.actor_uid.as_str())
            .collect();
        sqlx::query("DELETE FROM deputy_professions WHERE actor_uid <> ALL($1)")
            .bind(&profession_uids)
            .execute(&mut *tx)
            .await
            .map_err(db)?;

        for chunk in registry.mandates.chunks(BATCH_SIZE) {
            let source_uids: Vec<&str> = chunk.iter().map(|m| m.uid().as_str()).collect();
            let actor_uids: Vec<&str> = chunk.iter().map(|m| m.actor_uid().as_str()).collect();
            let legislatures: Vec<i16> = chunk.iter().map(|m| m.legislature() as i16).collect();
            let department_codes: Vec<Option<&str>> = chunk
                .iter()
                .map(|m| m.constituency().map(|c| c.department_code()))
                .collect();
            let department_names: Vec<Option<&str>> = chunk
                .iter()
                .map(|m| m.constituency().and_then(|c| c.department_name()))
                .collect();
            let numbers: Vec<Option<String>> = chunk
                .iter()
                .map(|m| m.constituency().and_then(|c| c.number()).map(|n| n.to_string()))
                .collect();
            let took_office: Vec<Option<NaiveDate>> =
                chunk.iter().map(|m| m.took_office()).collect();
            let ended: Vec<Option<NaiveDate>> = chunk.iter().map(|m| m.ended()).collect();
            let entry_causes: Vec<Option<&str>> = chunk.iter().map(|m| m.entry_cause()).collect();
            let end_causes: Vec<Option<&str>> = chunk.iter().map(|m| m.end_cause()).collect();
            let resumed: Vec<Option<&str>> = chunk
                .iter()
                .map(|m| m.resumed_mandate().map(|r| r.as_str()))
                .collect();
            let substitutes: Vec<Option<&str>> = chunk
                .iter()
                .map(|m| m.substitute().map(|s| s.actor_uid().as_str()))
                .collect();
            let substitute_starts: Vec<Option<NaiveDate>> = chunk
                .iter()
                .map(|m| m.substitute().and_then(|s| s.start()))
                .collect();
            let substitute_ends: Vec<Option<NaiveDate>> = chunk
                .iter()
                .map(|m| m.substitute().and_then(|s| s.end()))
                .collect();

            sqlx::query(
                "INSERT INTO deputy_mandates
                    (source_uid, actor_uid, legislature, department_code, department_name,
                     constituency_number, took_office, ended, entry_cause, end_cause,
                     resumed_mandate_uid, substitute_uid, substitute_start, substitute_end)
                 SELECT * FROM UNNEST($1::text[], $2::text[], $3::smallint[], $4::text[], $5::text[],
                     $6::text[], $7::date[], $8::date[], $9::text[], $10::text[],
                     $11::text[], $12::text[], $13::date[], $14::date[])
                 ON CONFLICT (source_uid) DO UPDATE SET
                    actor_uid = EXCLUDED.actor_uid,
                    legislature = EXCLUDED.legislature,
                    department_code = EXCLUDED.department_code,
                    department_name = EXCLUDED.department_name,
                    constituency_number = EXCLUDED.constituency_number,
                    took_office = EXCLUDED.took_office,
                    ended = EXCLUDED.ended,
                    entry_cause = EXCLUDED.entry_cause,
                    end_cause = EXCLUDED.end_cause,
                    resumed_mandate_uid = EXCLUDED.resumed_mandate_uid,
                    substitute_uid = EXCLUDED.substitute_uid,
                    substitute_start = EXCLUDED.substitute_start,
                    substitute_end = EXCLUDED.substitute_end,
                    updated_at = NOW()",
            )
            .bind(&source_uids)
            .bind(&actor_uids)
            .bind(&legislatures)
            .bind(&department_codes)
            .bind(&department_names)
            .bind(&numbers)
            .bind(&took_office)
            .bind(&ended)
            .bind(&entry_causes)
            .bind(&end_causes)
            .bind(&resumed)
            .bind(&substitutes)
            .bind(&substitute_starts)
            .bind(&substitute_ends)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }

        for chunk in registry.functions.chunks(BATCH_SIZE) {
            let source_uids: Vec<&str> = chunk.iter().map(|f| f.source_uid()).collect();
            let actor_uids: Vec<&str> = chunk.iter().map(|f| f.actor_uid().as_str()).collect();
            let body_uids: Vec<&str> = chunk.iter().map(|f| f.body().uid().as_str()).collect();
            let body_kinds: Vec<&str> = chunk.iter().map(|f| f.body().kind()).collect();
            let body_labels: Vec<&str> = chunk.iter().map(|f| f.body().label()).collect();
            let qualities: Vec<&str> = chunk.iter().map(|f| f.quality().as_str()).collect();
            let labels: Vec<&str> = chunk.iter().map(|f| f.label()).collect();
            let starts: Vec<NaiveDate> = chunk.iter().map(|f| f.period().start()).collect();
            let ends: Vec<Option<NaiveDate>> = chunk.iter().map(|f| f.period().end()).collect();

            sqlx::query(
                "INSERT INTO deputy_functions
                    (source_uid, actor_uid, body_uid, body_kind, body_label, quality, label, start_date, end_date)
                 SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[], $5::text[],
                     $6::text[], $7::text[], $8::date[], $9::date[])
                 ON CONFLICT (source_uid) DO UPDATE SET
                    actor_uid = EXCLUDED.actor_uid,
                    body_uid = EXCLUDED.body_uid,
                    body_kind = EXCLUDED.body_kind,
                    body_label = EXCLUDED.body_label,
                    quality = EXCLUDED.quality,
                    label = EXCLUDED.label,
                    start_date = EXCLUDED.start_date,
                    end_date = EXCLUDED.end_date,
                    updated_at = NOW()",
            )
            .bind(&source_uids)
            .bind(&actor_uids)
            .bind(&body_uids)
            .bind(&body_kinds)
            .bind(&body_labels)
            .bind(&qualities)
            .bind(&labels)
            .bind(&starts)
            .bind(&ends)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }

        for chunk in registry.professions.chunks(BATCH_SIZE) {
            let actor_uids: Vec<&str> = chunk.iter().map(|p| p.actor_uid.as_str()).collect();
            let labels: Vec<Option<&str>> = chunk.iter().map(|p| p.profession.label()).collect();
            let categories: Vec<Option<&str>> =
                chunk.iter().map(|p| p.profession.category()).collect();
            let families: Vec<Option<&str>> = chunk.iter().map(|p| p.profession.family()).collect();

            sqlx::query(
                "INSERT INTO deputy_professions (actor_uid, label, socio_category, socio_family)
                 SELECT actor_uid, COALESCE(label, ''), socio_category, socio_family
                 FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[])
                    AS t(actor_uid, label, socio_category, socio_family)
                 ON CONFLICT (actor_uid) DO UPDATE SET
                    label = EXCLUDED.label,
                    socio_category = EXCLUDED.socio_category,
                    socio_family = EXCLUDED.socio_family,
                    updated_at = NOW()",
            )
            .bind(&actor_uids)
            .bind(&labels)
            .bind(&categories)
            .bind(&families)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }

        Self::save_government_composition(registry, &mut tx).await?;

        tx.commit().await.map_err(db)?;

        Ok(RegistrySummary {
            actors: registry.actors.len(),
            groups: registry.groups.len(),
            memberships: registry.memberships.len(),
        })
    }

    async fn load_government_history(
        &self,
    ) -> Result<GovernmentHistory, RepositoryError> {
        let government_rows = sqlx::query_as::<_, GovernmentRow>(
            "SELECT uid, name, start_date, end_date FROM governments",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let office_rows = sqlx::query_as::<_, OfficeRow>(
            "SELECT uid, government_uid, label, short_label, precedence, start_date, end_date
             FROM government_offices
             ORDER BY uid",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let member_rows = sqlx::query_as::<_, MemberRow>(
            "SELECT source_uid, actor_uid, office_uid, quality, label, precedence,
                    start_date, end_date, publication_date
             FROM government_memberships
             ORDER BY source_uid",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let governments: Vec<Government> = government_rows
            .into_iter()
            .filter_map(GovernmentRow::into_government)
            .collect();
        let offices: HashMap<String, Office> = office_rows
            .into_iter()
            .filter_map(OfficeRow::into_office)
            .map(|office| (office.uid().as_str().to_string(), office))
            .collect();
        let rows = member_rows.len();
        let mut members = Vec::new();
        let mut actor_uids = Vec::new();
        for row in member_rows {
            if let Some(member) = row.into_member(&offices) {
                actor_uids.push(member.actor_uid().as_str().to_string());
                members.push(member);
            }
        }
        let dropped = rows - members.len();
        if dropped > 0 {
            tracing::warn!(dropped, "invalid government membership rows skipped");
        }

        // Identite des membres: lue au referentiel, qui conserve tout acteur.
        let actor_rows = if actor_uids.is_empty() {
            Vec::new()
        } else {
            sqlx::query_as::<_, ActorRow>(
                "SELECT uid, civility, first_name, last_name, role FROM actors WHERE uid = ANY($1)",
            )
            .bind(&actor_uids)
            .fetch_all(&self.pool)
            .await
            .map_err(db)?
        };

        Ok(GovernmentHistory::new(
            governments,
            members,
            actor_rows.into_iter().filter_map(ActorRow::into_actor).collect(),
        )
        .with_decrees(load_decrees(&self.pool).await?))
    }

    async fn load_directory_for(
        &self,
        actor_uids: &[ActorUid],
    ) -> Result<ActorDirectory, RepositoryError> {
        if actor_uids.is_empty() {
            return Ok(ActorDirectory::new(vec![], vec![], vec![]));
        }

        let uids: Vec<String> = actor_uids.iter().map(|u| u.as_str().to_string()).collect();

        let actor_rows = sqlx::query_as::<_, ActorRow>(
            "SELECT uid, civility, first_name, last_name, role FROM actors WHERE uid = ANY($1)",
        )
        .bind(&uids)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        // Toutes les appartenances de ces acteurs, closes comprises: le groupe
        // se lit a la date de l'acte, pas a aujourd'hui (RM-01).
        let membership_rows = sqlx::query_as::<_, MembershipRow>(
            "SELECT source_uid, actor_uid, group_uid, legislature, start_date, end_date, quality
             FROM group_memberships
             WHERE actor_uid = ANY($1)
             ORDER BY start_date",
        )
        .bind(&uids)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let group_rows = sqlx::query_as::<_, GroupRow>(
            "SELECT uid, legislature, label, abbrev, color, start_date, end_date
             FROM parliamentary_groups",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        Ok(ActorDirectory::new(
            actor_rows
                .into_iter()
                .filter_map(ActorRow::into_actor)
                .collect(),
            group_rows
                .into_iter()
                .filter_map(GroupRow::into_group)
                .collect(),
            membership_rows
                .into_iter()
                .filter_map(MembershipRow::into_membership)
                .collect(),
        ))
    }
}

#[async_trait]
impl DeputyProfileRepository for PgActorRepository {
    async fn list_deputies(
        &self,
        legislature: u16,
    ) -> Result<DeputyRoster, RepositoryError> {
        let actor_rows = sqlx::query_as::<_, ActorRow>(
            "SELECT uid, civility, first_name, last_name, role FROM actors
             WHERE uid IN (SELECT actor_uid FROM deputy_mandates WHERE legislature = $1)",
        )
        .bind(legislature as i16)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let mandate_rows = sqlx::query_as::<_, MandateRow>(
            "SELECT m.source_uid, m.actor_uid, m.legislature, m.department_code, m.department_name,
                    m.constituency_number, m.took_office, m.ended, m.entry_cause, m.end_cause,
                    m.resumed_mandate_uid, m.substitute_uid, m.substitute_start, m.substitute_end,
                    s.first_name AS substitute_first_name, s.last_name AS substitute_last_name
             FROM deputy_mandates m
             LEFT JOIN actors s ON s.uid = m.substitute_uid
             WHERE m.legislature = $1",
        )
        .bind(legislature as i16)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let membership_rows = sqlx::query_as::<_, DeputyMembershipRow>(
            "SELECT ms.actor_uid, g.uid AS group_uid, g.label AS group_label, ms.start_date,
                    ms.end_date, ms.quality
             FROM group_memberships ms
             JOIN parliamentary_groups g ON g.uid = ms.group_uid
             WHERE ms.legislature = $1",
        )
        .bind(legislature as i16)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let mut mandates: HashMap<ActorUid, Vec<DeputyMandate>> = HashMap::new();
        for (mandate, _) in mandate_rows.into_iter().filter_map(MandateRow::into_mandate) {
            mandates
                .entry(mandate.actor_uid().clone())
                .or_default()
                .push(mandate);
        }
        let mut memberships: HashMap<ActorUid, Vec<DeputyGroupMembership>> = HashMap::new();
        for (actor_uid, membership) in membership_rows
            .into_iter()
            .filter_map(DeputyMembershipRow::into_membership)
        {
            memberships.entry(actor_uid).or_default().push(membership);
        }
        let entries = actor_rows
            .into_iter()
            .filter_map(ActorRow::into_actor)
            .filter_map(|actor| {
                RosterEntry::from_records(
                    legislature,
                    actor.clone(),
                    mandates.remove(actor.uid()).unwrap_or_default(),
                    memberships.remove(actor.uid()).unwrap_or_default(),
                )
            })
            .collect();
        Ok(DeputyRoster::from_entries(legislature, entries))
    }

    async fn load_profile(
        &self,
        uid: &ActorUid,
        legislature: u16,
    ) -> Result<Option<DeputyProfile>, RepositoryError> {
        let actor_row = sqlx::query_as::<_, ActorRow>(
            "SELECT uid, civility, first_name, last_name, role FROM actors WHERE uid = $1",
        )
        .bind(uid.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(db)?;
        let Some(actor) = actor_row.and_then(ActorRow::into_actor) else {
            return Ok(None);
        };

        // Un libelle vide est la trace d'une profession publiee sans libelle.
        let profession_row = sqlx::query_as::<_, ProfessionRow>(
            "SELECT NULLIF(label, '') AS label, socio_category, socio_family
             FROM deputy_professions WHERE actor_uid = $1",
        )
        .bind(uid.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(db)?;

        let mandate_rows = sqlx::query_as::<_, MandateRow>(
            "SELECT m.source_uid, m.actor_uid, m.legislature, m.department_code, m.department_name,
                    m.constituency_number, m.took_office, m.ended, m.entry_cause, m.end_cause,
                    m.resumed_mandate_uid, m.substitute_uid, m.substitute_start, m.substitute_end,
                    s.first_name AS substitute_first_name, s.last_name AS substitute_last_name
             FROM deputy_mandates m
             LEFT JOIN actors s ON s.uid = m.substitute_uid
             WHERE m.actor_uid = $1",
        )
        .bind(uid.as_str())
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let function_rows = sqlx::query_as::<_, FunctionRow>(
            "SELECT source_uid, actor_uid, body_uid, body_kind, body_label, quality, label,
                    start_date, end_date
             FROM deputy_functions WHERE actor_uid = $1
             ORDER BY start_date DESC, source_uid",
        )
        .bind(uid.as_str())
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let membership_rows = sqlx::query_as::<_, DeputyMembershipRow>(
            "SELECT ms.actor_uid, g.uid AS group_uid, g.label AS group_label, ms.start_date,
                    ms.end_date, ms.quality
             FROM group_memberships ms
             JOIN parliamentary_groups g ON g.uid = ms.group_uid
             WHERE ms.actor_uid = $1 AND ms.legislature = $2
             ORDER BY ms.start_date DESC, ms.source_uid",
        )
        .bind(uid.as_str())
        .bind(legislature as i16)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let rows = mandate_rows.len() + function_rows.len() + membership_rows.len();
        let mut substitute_names = HashMap::new();
        let mut mandates = Vec::new();
        for row in mandate_rows {
            if let Some((mandate, name)) = row.into_mandate() {
                if let (Some(substitute), Some(name)) = (mandate.substitute(), name) {
                    substitute_names.insert(substitute.actor_uid().clone(), name);
                }
                mandates.push(mandate);
            }
        }
        let functions: Vec<DeputyFunction> = function_rows
            .into_iter()
            .filter_map(FunctionRow::into_function)
            .collect();
        let memberships: Vec<DeputyGroupMembership> = membership_rows
            .into_iter()
            .filter_map(DeputyMembershipRow::into_membership)
            .map(|(_, membership)| membership)
            .collect();
        let dropped = rows - (mandates.len() + functions.len() + memberships.len());
        if dropped > 0 {
            tracing::warn!(actor = %uid, dropped, "invalid deputy record rows skipped");
        }
        let group_presidencies: Vec<GroupPresidency> = memberships
            .iter()
            .filter(|m| is_presidency(m.quality.as_str()))
            .map(|m| GroupPresidency {
                group_uid: m.group_uid.clone(),
                group_label: m.group_label.clone(),
                period: m.period.clone(),
            })
            .collect();

        Ok(DeputyProfile::from_records(
            actor,
            legislature,
            profession_row.map(ProfessionRow::into_profession),
            mandates,
            functions,
            group_presidencies,
            substitute_names,
        )
        .map(|profile| profile.with_group_memberships(memberships)))
    }
}

/// Meme filtre que l'ancien `quality ILIKE 'Pr_sident%'` : la lettre accentuee
/// est quelconque, la casse ignoree.
fn is_presidency(quality: &str) -> bool {
    let lower: Vec<char> = quality.to_lowercase().chars().collect();
    lower.len() >= 9 && lower[..2] == ['p', 'r'] && lower[3..9] == ['s', 'i', 'd', 'e', 'n', 't']
}

#[derive(sqlx::FromRow)]
struct ProfessionRow {
    label: Option<String>,
    socio_category: Option<String>,
    socio_family: Option<String>,
}

impl ProfessionRow {
    fn into_profession(self) -> Profession {
        Profession::new(self.label, self.socio_category, self.socio_family)
    }
}

#[derive(sqlx::FromRow)]
struct MandateRow {
    source_uid: String,
    actor_uid: String,
    legislature: i16,
    department_code: Option<String>,
    department_name: Option<String>,
    constituency_number: Option<String>,
    took_office: Option<NaiveDate>,
    ended: Option<NaiveDate>,
    entry_cause: Option<String>,
    end_cause: Option<String>,
    resumed_mandate_uid: Option<String>,
    substitute_uid: Option<String>,
    substitute_start: Option<NaiveDate>,
    substitute_end: Option<NaiveDate>,
    substitute_first_name: Option<String>,
    substitute_last_name: Option<String>,
}

impl MandateRow {
    /// Le mandat, et le nom du suppleant quand le referentiel le connait.
    fn into_mandate(self) -> Option<(DeputyMandate, Option<String>)> {
        let name = match (self.substitute_first_name, self.substitute_last_name) {
            (Some(first), Some(last)) => Some(format!("{first} {last}").trim().to_string()),
            _ => None,
        };
        let substitute = match self.substitute_uid {
            Some(raw) => Some(Substitute::new(
                ActorUid::new(raw).ok()?,
                self.substitute_start,
                self.substitute_end,
            )),
            None => None,
        };
        let resumed_mandate = match self.resumed_mandate_uid {
            Some(raw) => Some(MandateUid::new(raw).ok()?),
            None => None,
        };
        let constituency = self.department_code.map(|code| {
            Constituency::new(
                code,
                self.department_name,
                self.constituency_number.and_then(|n| n.parse().ok()),
            )
        });
        let mandate = DeputyMandate::new(NewDeputyMandate {
            uid: MandateUid::new(self.source_uid).ok()?,
            actor_uid: ActorUid::new(self.actor_uid).ok()?,
            legislature: self.legislature as u16,
            constituency,
            took_office: self.took_office,
            ended: self.ended,
            entry_cause: self.entry_cause,
            end_cause: self.end_cause,
            resumed_mandate,
            substitute,
        });
        Some((mandate, name))
    }
}

#[derive(sqlx::FromRow)]
struct FunctionRow {
    source_uid: String,
    actor_uid: String,
    body_uid: String,
    body_kind: String,
    body_label: String,
    quality: String,
    label: String,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
}

impl FunctionRow {
    fn into_function(self) -> Option<DeputyFunction> {
        Some(DeputyFunction::new(
            self.source_uid,
            ActorUid::new(self.actor_uid).ok()?,
            Body::new(
                BodyUid::new(self.body_uid).ok()?,
                self.body_kind,
                self.body_label,
            ),
            MembershipQuality::new(self.quality).ok()?,
            self.label,
            MembershipPeriod::new(self.start_date, self.end_date).ok()?,
        ))
    }
}

#[derive(sqlx::FromRow)]
struct DeputyMembershipRow {
    actor_uid: String,
    group_uid: String,
    group_label: String,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
    quality: String,
}

impl DeputyMembershipRow {
    fn into_membership(self) -> Option<(ActorUid, DeputyGroupMembership)> {
        Some((
            ActorUid::new(self.actor_uid).ok()?,
            DeputyGroupMembership {
                group_uid: GroupUid::new(self.group_uid).ok()?,
                group_label: self.group_label,
                quality: MembershipQuality::new(self.quality).ok()?,
                period: MembershipPeriod::new(self.start_date, self.end_date).ok()?,
            },
        ))
    }
}

#[derive(sqlx::FromRow)]
struct ActorRow {
    uid: String,
    civility: Option<String>,
    first_name: String,
    last_name: String,
    role: String,
}

impl ActorRow {
    fn into_actor(self) -> Option<Actor> {
        let uid = ActorUid::new(self.uid).ok()?;
        let role = ActorRole::parse(&self.role).unwrap_or(ActorRole::Other);
        Actor::new(uid, self.civility, self.first_name, self.last_name, role).ok()
    }
}

#[derive(sqlx::FromRow)]
struct GroupRow {
    uid: String,
    legislature: i16,
    label: String,
    abbrev: String,
    color: Option<String>,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
}

impl GroupRow {
    fn into_group(self) -> Option<ParliamentaryGroup> {
        let uid = GroupUid::new(self.uid).ok()?;
        ParliamentaryGroup::new(
            uid,
            self.legislature as u16,
            self.label,
            self.abbrev,
            self.color,
            self.start_date,
            self.end_date,
        )
        .ok()
    }
}

#[derive(sqlx::FromRow)]
struct GovernmentRow {
    uid: String,
    name: String,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
}

impl GovernmentRow {
    fn into_government(self) -> Option<Government> {
        Government::new(
            GovernmentUid::new(self.uid).ok()?,
            self.name,
            MembershipPeriod::new(self.start_date, self.end_date).ok()?,
        )
        .ok()
    }
}

#[derive(sqlx::FromRow)]
struct OfficeRow {
    uid: String,
    government_uid: String,
    label: String,
    short_label: String,
    precedence: Option<i16>,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
}

impl OfficeRow {
    fn into_office(self) -> Option<Office> {
        Office::new(
            OfficeUid::new(self.uid).ok()?,
            GovernmentUid::new(self.government_uid).ok()?,
            self.label,
            self.short_label,
            self.precedence.map(|p| p as u16),
            MembershipPeriod::new(self.start_date, self.end_date).ok()?,
        )
        .ok()
    }
}

#[derive(sqlx::FromRow)]
struct MemberRow {
    source_uid: String,
    actor_uid: String,
    office_uid: String,
    quality: String,
    label: String,
    precedence: Option<i16>,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
    publication_date: Option<NaiveDate>,
}

impl MemberRow {
    fn into_member(self, offices: &HashMap<String, Office>) -> Option<GovernmentMember> {
        GovernmentMember::new(
            self.source_uid,
            ActorUid::new(self.actor_uid).ok()?,
            offices.get(&self.office_uid)?.clone(),
            MembershipQuality::new(self.quality).ok()?,
            self.label,
            self.precedence.map(|p| p as u16),
            MembershipPeriod::new(self.start_date, self.end_date).ok()?,
            self.publication_date,
        )
        .ok()
    }
}

#[derive(sqlx::FromRow)]
struct MembershipRow {
    source_uid: String,
    actor_uid: String,
    group_uid: String,
    legislature: i16,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
    quality: String,
}

impl MembershipRow {
    fn into_membership(self) -> Option<GroupMembership> {
        Some(GroupMembership::new(
            self.source_uid,
            ActorUid::new(self.actor_uid).ok()?,
            GroupUid::new(self.group_uid).ok()?,
            self.legislature as u16,
            MembershipPeriod::new(self.start_date, self.end_date).ok()?,
            MembershipQuality::new(self.quality).ok()?,
        ))
    }
}
