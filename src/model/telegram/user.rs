use grammers_client::types::User;

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord)]
pub struct UserInfo {
    handle: Option<String>,
    name: String,
}

impl From<User> for UserInfo {
    fn from(value: User) -> Self {
        Self {
            handle: value.username().map(ToString::to_string),
            name: value.full_name(),
        }
    }
}
