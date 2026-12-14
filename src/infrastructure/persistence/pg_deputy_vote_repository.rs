use async_trait::async_trait;
use sqlx::{PgPool, Row};

use super::{db, invalid_row};
use crate::application::ports::deputy_vote_repository::{
    DeputyVote, DeputyVotePage, DeputyVoteQuery, DeputyVoteRepository, RepositoryError,
    VoteCorrectionView,
};
use crate::domain::actor::{ActorUid, GroupUid};
use crate::domain::deputy::PublishedGroup;
use crate::domain::deputy_participation::LedgerEntry;
use crate::domain::scrutin::{NonVotingCause, VotePosition};

/// Le scrutin porte un rattachement de thème ouvert, éventuellement d'une famille donnée.
const HAS_THEME: &str = "EXISTS (
    SELECT 1 FROM scrutin_debated_texts l
    JOIN theme_assignments a
      ON a.subject_kind = 'text' AND a.subject_id = l.text_key AND a.closed_on IS NULL
    WHERE l.scrutin_uid = s.uid AND ($1::text IS NULL OR a.family_code = $1))";

pub struct PgDeputyVoteRepository {
    pool: PgPool,
}

impl PgDeputyVoteRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn position(raw: &str) -> Result<VotePosition, RepositoryError> {
    VotePosition::parse(raw).ok_or_else(|| invalid_row(format!("position {raw}")))
}

#[async_trait]
impl DeputyVoteRepository for PgDeputyVoteRepository {
    async fn votes_of(
        &self,
        uid: &ActorUid,
        query: &DeputyVoteQuery,
    ) -> Result<DeputyVotePage, RepositoryError> {
        let family = query.family().map(|f| f.as_str());
        let wanted = query.position().map(|p| p.as_str());
        let offset = (query.page() - 1) * query.per_page();

        let rows = sqlx::query(&format!(
            "SELECT s.uid, s.number, s.legislature, s.scrutin_date, s.subject,
                    s.ballot_type_label, s.outcome_label,
                    v.position, v.cause_code, v.by_delegation, v.group_uid,
                    g.label AS group_label, c.claimed_position, c.malfunction
             FROM scrutin_votes v
             JOIN scrutins s ON s.uid = v.scrutin_uid
             LEFT JOIN parliamentary_groups g ON g.uid = v.group_uid
             LEFT JOIN scrutin_vote_corrections c
               ON c.scrutin_uid = v.scrutin_uid AND c.actor_uid = v.actor_uid
             WHERE v.actor_uid = $2 AND s.legislature = $3
               AND ($4::text IS NULL OR v.position = $4)
               AND ($1::text IS NULL OR {HAS_THEME})
             ORDER BY s.scrutin_date DESC,
                      NULLIF(regexp_replace(s.number, '\\D', '', 'g'), '')::bigint DESC NULLS LAST,
                      s.uid DESC
             LIMIT $5 OFFSET $6"
        ))
        .bind(family)
        .bind(uid.as_str())
        .bind(query.legislature() as i16)
        .bind(wanted)
        .bind(query.per_page())
        .bind(offset)
        .persistent(false)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        let mut items = Vec::with_capacity(rows.len());
        for row in &rows {
            let group = match row.get::<Option<String>, _>("group_uid") {
                Some(raw) => PublishedGroup::Known {
                    uid: GroupUid::new(raw).map_err(invalid_row)?,
                    label: row.get("group_label"),
                },
                None => PublishedGroup::Unpublished,
            };
            let cause = row
                .get::<Option<String>, _>("cause_code")
                .map(NonVotingCause::new)
                .transpose()
                .map_err(invalid_row)?;
            let correction = match row.get::<Option<String>, _>("claimed_position") {
                Some(raw) => Some(VoteCorrectionView {
                    claimed_position: position(&raw)?,
                    malfunction: row.get("malfunction"),
                }),
                None => None,
            };
            items.push(DeputyVote {
                scrutin_uid: row.get("uid"),
                number: row.get("number"),
                legislature: row.get::<i16, _>("legislature") as u16,
                date: row.get("scrutin_date"),
                subject: row.get("subject"),
                ballot_type_label: row.get("ballot_type_label"),
                outcome_label: row.get("outcome_label"),
                position: position(&row.get::<String, _>("position"))?,
                cause,
                by_delegation: row.get("by_delegation"),
                group,
                correction,
            });
        }

        let counts = sqlx::query(&format!(
            "SELECT COUNT(*) FILTER (WHERE $1::text IS NULL OR {HAS_THEME}) AS total,
                    COUNT(*) FILTER (WHERE NOT EXISTS (
                        SELECT 1 FROM scrutin_debated_texts l
                        JOIN theme_assignments a
                          ON a.subject_kind = 'text' AND a.subject_id = l.text_key
                         AND a.closed_on IS NULL
                        WHERE l.scrutin_uid = s.uid)) AS without_theme
             FROM scrutin_votes v
             JOIN scrutins s ON s.uid = v.scrutin_uid
             WHERE v.actor_uid = $2 AND s.legislature = $3
               AND ($4::text IS NULL OR v.position = $4)"
        ))
        .bind(family)
        .bind(uid.as_str())
        .bind(query.legislature() as i16)
        .bind(wanted)
        .persistent(false)
        .fetch_one(&self.pool)
        .await
        .map_err(db)?;

        Ok(DeputyVotePage {
            items,
            total: counts.get("total"),
            without_theme: family.map(|_| counts.get("without_theme")),
        })
    }

    async fn participation_ledger(
        &self,
        uid: &ActorUid,
        legislature: u16,
    ) -> Result<Vec<LedgerEntry>, RepositoryError> {
        let rows = sqlx::query(
            "SELECT s.scrutin_date, v.position, v.cause_code
             FROM scrutins s
             LEFT JOIN scrutin_votes v ON v.scrutin_uid = s.uid AND v.actor_uid = $1
             WHERE s.legislature = $2
             ORDER BY s.scrutin_date, s.uid",
        )
        .bind(uid.as_str())
        .bind(legislature as i16)
        .persistent(false)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;

        rows.iter()
            .map(|row| {
                Ok(LedgerEntry {
                    date: row.get("scrutin_date"),
                    position: row
                        .get::<Option<String>, _>("position")
                        .map(|raw| position(&raw))
                        .transpose()?,
                    cause: row
                        .get::<Option<String>, _>("cause_code")
                        .map(NonVotingCause::new)
                        .transpose()
                        .map_err(invalid_row)?,
                })
            })
            .collect()
    }
}
