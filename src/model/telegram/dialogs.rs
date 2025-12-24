use std::collections::HashMap;

use grammers_client::types::Peer;

use crate::model::telegram::{
    channel::ChannelInfo, group::GroupInfo, peer_id::PeerId, user::UserInfo,
};

#[derive(Debug, PartialEq, Eq, Default)]
pub struct Dialogs {
    pub users: HashMap<PeerId, UserInfo>,
    pub groups: HashMap<PeerId, GroupInfo>,
    pub channels: HashMap<PeerId, ChannelInfo>,
}

impl Extend<Peer> for Dialogs {
    fn extend<T: IntoIterator<Item = Peer>>(&mut self, iter: T) {
        for peer in iter {
            let id = PeerId::from(peer.id());
            match peer {
                Peer::User(user) => {
                    self.users.insert(id, user.into());
                }
                Peer::Group(group) => {
                    self.groups.insert(id, group.into());
                }
                Peer::Channel(channel) => {
                    self.channels.insert(id, channel.into());
                }
            }
        }
    }
}
