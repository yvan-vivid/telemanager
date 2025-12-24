use super::peer_id::PeerId;
use chrono::{DateTime, Utc};
use derive_more::From;
use serde::{Deserialize, Serialize};

#[derive(
    Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, From, Hash, Default, Clone,
)]
#[serde(transparent)]
pub struct MessageId(i32);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, From, Hash, Clone)]
#[serde(transparent)]
pub struct Timestamp(DateTime<Utc>);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub date: Timestamp,
    pub sender_id: Option<PeerId>,
    pub dialog_id: PeerId,
    pub text: String,
}

impl From<grammers_client::types::Message> for Message {
    fn from(value: grammers_client::types::Message) -> Self {
        Self {
            id: value.id().into(),
            date: value.date().into(),
            sender_id: value.sender().map(|s| s.id()).map(Into::into),
            dialog_id: value.peer().map_or_else(|p| p.id, |s| s.id()).into(),
            text: value.text().to_owned(),
        }
    }
}

impl From<grammers_client::types::update::Message> for Message {
    fn from(value: grammers_client::types::update::Message) -> Self {
        Self {
            id: value.id().into(),
            date: value.date().into(),
            sender_id: value.sender().map(|s| s.id()).map(Into::into),
            dialog_id: value.peer().map_or_else(|p| p.id, |s| s.id()).into(),
            text: value.text().to_owned(),
        }
    }
}
