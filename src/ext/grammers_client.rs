use async_stream::try_stream;
use futures::Stream;
use grammers_client::{
    InvocationError, Update,
    client::{dialogs::DialogIter, messages::MessageIter, updates::UpdateStream},
    types::{Dialog, Message},
};

use super::stream::IntoTryStream;

impl IntoTryStream for MessageIter {
    type Item = Message;
    type Error = InvocationError;
    fn try_stream(self) -> impl Stream<Item = Result<Self::Item, Self::Error>> {
        try_stream! {
            let mut b = self;
            while let Some(item) = b.next().await? {
                yield item
            }
        }
    }
}

impl IntoTryStream for DialogIter {
    type Item = Dialog;
    type Error = InvocationError;
    fn try_stream(self) -> impl Stream<Item = Result<Self::Item, Self::Error>> {
        try_stream! {
            let mut b = self;
            while let Some(item) = b.next().await? {
                yield item
            }
        }
    }
}

impl IntoTryStream for UpdateStream {
    type Item = Update;
    type Error = InvocationError;
    fn try_stream(self) -> impl Stream<Item = Result<Self::Item, Self::Error>> {
        try_stream! {
            let mut b = self;
            loop { yield b.next().await? }
        }
    }
}
