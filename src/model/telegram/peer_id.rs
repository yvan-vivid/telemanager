use derive_more::Constructor;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Clone)]
pub enum PeerKind {
    User,
    Group,
    Channel,
}

#[derive(
    Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Constructor, Clone,
)]
pub struct PeerId {
    kind: PeerKind,
    id: i64,
}

impl From<grammers_session::defs::PeerId> for PeerId {
    fn from(value: grammers_session::defs::PeerId) -> Self {
        let id = value.bare_id();
        let kind = match value.kind() {
            grammers_session::defs::PeerKind::User => PeerKind::User,
            grammers_session::defs::PeerKind::UserSelf => PeerKind::User,
            grammers_session::defs::PeerKind::Chat => PeerKind::Group,
            grammers_session::defs::PeerKind::Channel => PeerKind::Channel,
        };
        Self { kind, id }
    }
}

impl From<PeerId> for grammers_session::defs::PeerId {
    fn from(value: PeerId) -> Self {
        match value.kind {
            PeerKind::User => grammers_session::defs::PeerId::user(value.id),
            PeerKind::Group => grammers_session::defs::PeerId::chat(value.id),
            PeerKind::Channel => grammers_session::defs::PeerId::channel(value.id),
        }
    }
}

impl From<PeerId> for grammers_session::defs::PeerRef {
    fn from(value: PeerId) -> Self {
        Self {
            id: value.into(),
            auth: Default::default(),
        }
    }
}
