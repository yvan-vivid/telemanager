use thiserror::Error;

use crate::components::authorizer::AuthorizerError;

#[derive(Error, Debug)]
pub enum TeleManagerError {
    #[error("Cannot get peer authorization: {0}")]
    PeerAuth(String),

    #[error("Authorization error: {0}")]
    Authorization(#[from] AuthorizerError),

    #[error("Telegram API error: {0}")]
    TelegramApiError(#[from] grammers_client::InvocationError),

    #[error("Session error: {0}")]
    SessionError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Sqlite error: {0}")]
    SqliteError(#[from] sqlite::Error),
}

pub type Result<T, Error = TeleManagerError> = std::result::Result<T, Error>;
