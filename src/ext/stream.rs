use futures::{Stream, StreamExt};
use std::future::ready;

pub trait ResultStream<I, E>: Stream<Item = Result<I, E>> {}
impl<I, E, S: Stream<Item = Result<I, E>>> ResultStream<I, E> for S {}

pub trait IntoStream {
    type Item;
    fn stream(self) -> impl Stream<Item = Self::Item>;
}

pub trait IntoTryStream {
    type Item;
    type Error;
    fn try_stream(self) -> impl ResultStream<Self::Item, Self::Error>;
}

pub trait IncreasingOk {
    type Item;
    type Error;
    fn increasing_ok<C: Default + Ord, F: Fn(&Self::Item) -> C + 'static>(
        self,
        f: F,
    ) -> impl ResultStream<Self::Item, Self::Error>;
}

impl<T: IntoTryStream> IntoStream for T {
    type Item = Result<T::Item, T::Error>;
    fn stream(self) -> impl Stream<Item = Self::Item> {
        self.try_stream()
    }
}

impl<I, E, T: Stream<Item = Result<I, E>> + Sized> IncreasingOk for T {
    type Item = I;
    type Error = E;
    fn increasing_ok<C: Default + Ord, F: Fn(&Self::Item) -> C + 'static>(
        self,
        f: F,
    ) -> impl ResultStream<Self::Item, Self::Error> {
        self.scan(C::default(), move |lb_id, m| match m {
            Ok(item) => {
                let id = f(&item);
                if id > *lb_id {
                    *lb_id = id;
                    ready(Some(Ok(item)))
                } else {
                    ready(None)
                }
            }
            Err(e) => ready(Some(Err(e))),
        })
    }
}
