use std::thread::available_parallelism;
use tokio::runtime::Builder;
use database::Database;
use dotenvy::dotenv;

async fn start() {
    // Setup MySQL Database
    let database = Database::new(
        &std::env::var("DB_URL").expect("DB_URL environment variable must be set")
    ).await;
}

fn main() {
    // Load .env file if it exists
    dotenv().ok();

    // Setup Tokio Runtime
    let rt = Builder::new_multi_thread()
        .worker_threads(
            available_parallelism().expect("Failed to fetch CPU Threads").get()
        )
        .enable_all()
        .build().expect("Failed to build tokio runtime");

    // Start Async App
    rt.block_on(start());
}
