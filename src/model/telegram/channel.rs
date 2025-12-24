use grammers_client::types::Channel;

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord)]
pub struct ChannelInfo {
    title: String,
}

impl From<Channel> for ChannelInfo {
    fn from(value: Channel) -> Self {
        Self {
            title: value.title().to_owned(),
        }
    }
}
