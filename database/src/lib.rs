use sqlx::mysql::MySqlPoolOptions;
use sqlx::MySqlPool;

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

    async fn setup(&self) {

    }
}