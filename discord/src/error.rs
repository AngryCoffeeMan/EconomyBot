use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("internal error")]
    Serenity(#[from] serenity::Error),
    
    #[error("database error")]
    Database(#[from] database::Error),
}

pub type Result<T> = std::result::Result<T, Error>;