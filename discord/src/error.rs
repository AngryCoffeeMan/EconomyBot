use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("internal error: {0}")]
    Serenity(#[from] serenity::Error),

    #[error("database error: {0}")]
    Database(#[from] database::Error),
}

pub type Result<T> = std::result::Result<T, Error>;