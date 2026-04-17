use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("driver error")]
    Driver(#[from] sqlx::Error)
}

pub type Result<T> = std::result::Result<T, Error>;