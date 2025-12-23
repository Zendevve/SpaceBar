use anyhow::Result;
use sqlx::{sqlite::SqlitePool, Row};
use std::path::PathBuf;

const SCHEMA_SQL: &str = include_str!("schema.sql");

pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(data_dir: &PathBuf) -> Result<Self> {
        // Ensure data directory exists
        tokio::fs::create_dir_all(data_dir).await?;

        let db_path = data_dir.join("openberry.db");
        let db_url = format!("sqlite:{}", db_path.display());

        // Create connection pool
        let pool = SqlitePool::connect(&db_url).await?;

        // Initialize schema
        Self::init_schema(&pool).await?;

        Ok(Self { pool })
    }

    async fn init_schema(pool: &SqlitePool) -> Result<()> {
        // Execute schema SQL (creates tables if not exist)
        sqlx::query(SCHEMA_SQL).execute(pool).await?;
        Ok(())
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub async fn get_config(&self, key: &str) -> Result<Option<String>> {
        let row = sqlx::query("SELECT value FROM config WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| r.get(0)))
    }

    pub async fn set_config(&self, key: &str, value: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO config (key, value, updated_at) VALUES (?, ?, datetime('now'))
             ON CONFLICT(key) DO UPDATE SET value = ?, updated_at = datetime('now')"
        )
        .bind(key)
        .bind(value)
        .bind(value)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_database_init() {
        let temp_dir = tempdir().unwrap();
        let db = Database::new(&temp_dir.path().to_path_buf()).await.unwrap();

        // Verify schema created
        let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM sqlite_master WHERE type='table'")
            .fetch_one(db.pool())
            .await
            .unwrap();

        assert!(row.0 >= 5, "Expected at least 5 tables");
    }

    #[tokio::test]
    async fn test_config_get_set() {
        let temp_dir = tempdir().unwrap();
        let db = Database::new(&temp_dir.path().to_path_buf()).await.unwrap();

        // Set config
        db.set_config("test_key", "test_value").await.unwrap();

        // Get config
        let value = db.get_config("test_key").await.unwrap();
        assert_eq!(value, Some("test_value".to_string()));

        //Update config
        db.set_config("test_key", "new_value").await.unwrap();
        let value = db.get_config("test_key").await.unwrap();
        assert_eq!(value, Some("new_value".to_string()));
    }
}
