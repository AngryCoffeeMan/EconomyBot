use sqlx::FromRow;

#[derive(FromRow)]
pub struct User {
    pub id: String,
    pub balance: i64
}