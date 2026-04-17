mod models;
mod error;

use sqlx::mysql::MySqlPoolOptions;
use sqlx::MySqlPool;
use crate::models::User;
use crate::error::Result;
pub use crate::error::Error;

pub struct Database {
    pool: MySqlPool
}

impl Database {
    pub async fn new(url: &str) -> Database {
        let pool = MySqlPoolOptions::new()
            .max_connections(20)
            .connect(url).await
            .expect("Failed to connect to MySQL");

        let db = Database { pool };
        db.setup().await;

        return db;
    }

    pub async fn get_balance(&self, user_id: &str) -> Result<i64> {
        let user: Option<User> = sqlx::query_as("SELECT id, balance FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_optional(&self.pool).await?;

        Ok(
            user.map(|u| u.balance)
                .unwrap_or(0)
        )
    }

    async fn setup(&self) {

    }
}