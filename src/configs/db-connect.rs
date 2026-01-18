use sqlx::postgres::PgPool;
use sqlx::ConnectOptions;
use std::str::FromStr;
use std::time::Duration;

pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let connect_options = sqlx::postgres::PgConnectOptions::from_str(database_url)?
        .connect_timeout(Duration::from_secs(5));

    PgPool::connect_with(
        sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .connect_options(connect_options),
    )
    .await
}

pub async fn test_connection(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1")
        .execute(pool)
        .await?;
    println!("✓ Database connection successful");
    Ok(())
}
