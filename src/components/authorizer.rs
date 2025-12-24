use grammers_client::{Client, InvocationError, SignInError, types::User};
use inquire::Text;
use log::info;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AuthorizerError {
    #[error("Sign in error: {0}")]
    SignIn(Box<SignInError>),

    #[error("Telegram API error: {0}")]
    TelegramApiError(#[from] InvocationError),

    #[error("Inquire error: {0}")]
    Inquire(#[from] inquire::InquireError),
}

impl From<SignInError> for AuthorizerError {
    fn from(value: SignInError) -> Self {
        Self::SignIn(Box::new(value))
    }
}

pub type Result<T, Error = AuthorizerError> = std::result::Result<T, Error>;

pub async fn authorizer(client: &Client, phone: &str, api_hash: &str) -> Result<User> {
    let token = client.request_login_code(phone, api_hash).await?;
    let code = Text::new("Authorizing: Enter the code you received: ").prompt()?;
    Ok(client.sign_in(&token, &code).await?)
}

pub async fn declare_authorized(client: &Client, phone: &str, api_hash: &str) -> Result<User> {
    let user = if !client.is_authorized().await? {
        info!("User not authorized. Authorizing");
        authorizer(client, phone, api_hash).await?
    } else {
        info!("User already authorized.");
        client.get_me().await?
    };
    let username = user.username().or(user.phone()).unwrap_or("[USER]");
    info!("Signed in as [{username}]");
    Ok(user)
}
