use std::future::ready;

use derive_more::Constructor;
use futures::{Stream, StreamExt, TryStreamExt, stream};
use grammers_client::{Client, InvocationError, UpdatesConfiguration, types::Update};
use grammers_session::{defs::PeerRef, updates::UpdatesLike};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::{
    ext::stream::{IncreasingOk, IntoTryStream},
    model::telegram::{dialogs::Dialogs, message::Message, peer_id::PeerId},
};

#[derive(Constructor)]
pub struct Telegram<'a> {
    client: &'a Client,
}

impl Telegram<'_> {
    fn update_config(&self) -> UpdatesConfiguration {
        UpdatesConfiguration {
            catch_up: true,
            ..Default::default()
        }
    }

    pub async fn snapshot_dialogs(&self) -> Result<Dialogs, InvocationError> {
        self.client
            .iter_dialogs()
            .try_stream()
            .map_ok(|d| d.peer().clone())
            .try_collect()
            .await
    }

    pub fn read_history(
        &self,
        peer: PeerId,
    ) -> impl Stream<Item = Result<Message, InvocationError>> {
        self.client
            .iter_messages(PeerRef::from(peer))
            .try_stream()
            .map_ok(Into::into)
    }

    pub async fn get_ordered_history(&self, peer: PeerId) -> Result<Vec<Message>, InvocationError> {
        let mut history: Vec<_> = self.read_history(peer).try_collect().await?;
        history.reverse();
        Ok(history)
    }

    pub fn stream_updates(
        &self,
        updates: UnboundedReceiver<UpdatesLike>,
        peer: PeerId,
    ) -> impl Stream<Item = Result<Message, InvocationError>> {
        self.client
            .stream_updates(updates, self.update_config())
            .try_stream()
            .try_filter_map(move |update| {
                let p = peer.clone();
                ready(Ok(if let Update::NewMessage(message) = update {
                    let message = Message::from(message);
                    if message.dialog_id == p {
                        Some(message)
                    } else {
                        None
                    }
                } else {
                    None
                }))
            })
    }

    pub async fn running_history(
        &self,
        updates: UnboundedReceiver<UpdatesLike>,
        peer: PeerId,
    ) -> Result<impl Stream<Item = Result<Message, InvocationError>>, InvocationError> {
        let history = self.get_ordered_history(peer.clone()).await?;
        let live = stream::iter(history.into_iter().map(Result::Ok));
        let running = live.chain(self.stream_updates(updates, peer));
        Ok(running.increasing_ok(|m| m.id.clone()))
    }
}
