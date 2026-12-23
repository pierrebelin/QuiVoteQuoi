use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;

use super::{db, invalid_row};
use crate::application::ports::government_decree_repository::{
    GovernmentDecreeRepository, RepositoryError,
};
use crate::domain::government_decree::GovernmentDecree;

pub struct PgGovernmentDecreeRepository {
    pool: PgPool,
}

impl PgGovernmentDecreeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct DecreeRow {
    id: String,
    nor: String,
    signed_on: NaiveDate,
    published_on: NaiveDate,
    title: String,
    articles: Vec<String>,
}

/// Decrets conserves, relus avec la composition des gouvernements.
pub(super) async fn load_decrees(pool: &PgPool) -> Result<Vec<GovernmentDecree>, RepositoryError> {
    sqlx::query_as::<_, DecreeRow>(
        "SELECT id, nor, signed_on, published_on, title, articles
         FROM government_decrees
         ORDER BY published_on, id",
    )
    .fetch_all(pool)
    .await
    .map_err(db)?
    .into_iter()
    .map(|row| {
        GovernmentDecree::new(
            row.id,
            row.nor,
            row.signed_on,
            row.published_on,
            row.title,
            row.articles,
        )
        .map_err(invalid_row)
    })
    .collect()
}

#[async_trait]
impl GovernmentDecreeRepository for PgGovernmentDecreeRepository {
    async fn last_archive(&self) -> Result<Option<String>, RepositoryError> {
        sqlx::query_scalar("SELECT MAX(name COLLATE \"C\") FROM government_decree_archives")
            .fetch_one(&self.pool)
            .await
            .map_err(db)
    }

    async fn save_archive(
        &self,
        archive: &str,
        decrees: &[GovernmentDecree],
    ) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await.map_err(db)?;
        for decree in decrees {
            sqlx::query(
                "INSERT INTO government_decrees (id, nor, signed_on, published_on, title, articles)
                 VALUES ($1, $2, $3, $4, $5, $6)
                 ON CONFLICT (id) DO UPDATE SET
                    nor = EXCLUDED.nor,
                    signed_on = EXCLUDED.signed_on,
                    published_on = EXCLUDED.published_on,
                    title = EXCLUDED.title,
                    articles = EXCLUDED.articles,
                    updated_at = NOW()",
            )
            .bind(decree.id())
            .bind(decree.nor())
            .bind(decree.signed_on())
            .bind(decree.published_on())
            .bind(decree.title())
            .bind(decree.articles())
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }
        sqlx::query(
            "INSERT INTO government_decree_archives (name) VALUES ($1) ON CONFLICT (name) DO NOTHING",
        )
        .bind(archive)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)
    }
}
