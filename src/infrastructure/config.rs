use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

/// Connexions maximales du pool PostgreSQL.
const DB_MAX_CONNECTIONS: u32 = 5;
const DB_MIN_CONNECTIONS: u32 = 0;
/// Une connexion inutilisée est fermée au bout de ce délai.
const DB_IDLE_TIMEOUT: Duration = Duration::from_secs(300);
/// Attente maximale d'une connexion libre dans le pool.
const DB_ACQUIRE_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn try_connect_database() -> Result<PgPool, String> {
    let database_url =
        std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL not set".to_string())?;

    let pool = PgPoolOptions::new()
        .max_connections(DB_MAX_CONNECTIONS)
        .min_connections(DB_MIN_CONNECTIONS)
        .idle_timeout(DB_IDLE_TIMEOUT)
        .acquire_timeout(DB_ACQUIRE_TIMEOUT)
        .connect(&database_url)
        .await
        .map_err(|e| e.to_string())?;

    sqlx::migrate!()
        .run(&pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(pool)
}
