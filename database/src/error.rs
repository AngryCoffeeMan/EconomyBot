use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("driver error: {0}")]
    Driver(#[from] sqlx::Error)
}

pub type Result<T> = std::result::Result<T, Error>;