use grammers_client::types::Group;

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord)]
pub struct GroupInfo {
    title: Option<String>,
}

impl From<Group> for GroupInfo {
    fn from(value: Group) -> Self {
        Self {
            title: value.title().map(ToString::to_string),
        }
    }
}
