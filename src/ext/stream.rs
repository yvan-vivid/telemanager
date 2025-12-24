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
        self.scan(C::default(), move |lb_id, m| {
            ready(Some(match m {
                Ok(item) => {
                    let id = f(&item);
                    if id > *lb_id {
                        *lb_id = id;
                        Some(Ok(item))
                    } else {
                        None
                    }
                }
                Err(e) => Some(Err(e)),
            }))
        })
        .filter_map(|x| async { x })
    }
}

#[cfg(test)]
mod test {
    use super::IncreasingOk;
    use futures::{StreamExt, stream};

    #[tokio::test]
    async fn test_increasing_ok_ordered() {
        let items: Vec<Result<_, bool>> = vec![Ok(1), Ok(2), Ok(3), Ok(4), Ok(5)];
        let stream = stream::iter(items);
        let result: Vec<_> = stream.increasing_ok(|x| *x).collect().await;
        assert_eq!(result, vec![Ok(1), Ok(2), Ok(3), Ok(4), Ok(5)]);
    }

    #[tokio::test]
    async fn test_increasing_ok_out_of_order() {
        let items: Vec<Result<_, bool>> = vec![Ok(1), Ok(3), Ok(2), Ok(5), Ok(4)];
        let stream = stream::iter(items);
        let result: Vec<_> = stream.increasing_ok(|x| *x).collect().await;
        assert_eq!(result, vec![Ok(1), Ok(3), Ok(5)]);
    }

    #[tokio::test]
    async fn test_increasing_ok_duplicate() {
        let items: Vec<Result<_, bool>> = vec![Ok(1), Ok(2), Ok(2), Ok(3)];
        let stream = stream::iter(items);
        let result: Vec<_> = stream.increasing_ok(|x| *x).collect().await;
        assert_eq!(result, vec![Ok(1), Ok(2), Ok(3)]);
    }

    #[tokio::test]
    async fn test_increasing_ok_with_errors() {
        let items = vec![Ok(1), Err("error"), Ok(3), Ok(2), Err("another error")];
        let stream = stream::iter(items);
        let result: Vec<_> = stream.increasing_ok(|x| *x).collect().await;
        assert_eq!(
            result,
            vec![Ok(1), Err("error"), Ok(3), Err("another error")]
        );
    }

    #[tokio::test]
    async fn test_increasing_ok_empty() {
        let items: Vec<Result<i32, &str>> = vec![];
        let stream = stream::iter(items);
        let result: Vec<_> = stream.increasing_ok(|x| *x).collect().await;
        assert_eq!(result, vec![]);
    }

    #[tokio::test]
    async fn test_increasing_ok_single() {
        let items: Vec<Result<_, bool>> = vec![Ok(1)];
        let stream = stream::iter(items);
        let result: Vec<_> = stream.increasing_ok(|x| *x).collect().await;
        assert_eq!(result, vec![Ok(1)]);
    }

    #[tokio::test]
    async fn test_increasing_ok_decreasing() {
        let items: Vec<Result<_, bool>> = vec![Ok(5), Ok(4), Ok(3), Ok(2), Ok(1)];
        let stream = stream::iter(items);
        let result: Vec<_> = stream.increasing_ok(|x| *x).collect().await;
        assert_eq!(result, vec![Ok(5)]);
    }

    #[tokio::test]
    async fn test_increasing_ok_custom_type() {
        #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
        struct Item {
            id: i32,
            value: String,
        }

        let items: Vec<Result<_, ()>> = vec![
            Ok(Item {
                id: 1,
                value: "first".to_string(),
            }),
            Ok(Item {
                id: 3,
                value: "third".to_string(),
            }),
            Ok(Item {
                id: 2,
                value: "second".to_string(),
            }),
            Ok(Item {
                id: 5,
                value: "fifth".to_string(),
            }),
            Ok(Item {
                id: 4,
                value: "fourth".to_string(),
            }),
        ];

        let stream = stream::iter(items);
        let result: Vec<_> = stream.increasing_ok(|x| x.id).collect().await;

        assert_eq!(
            result,
            vec![
                Ok(Item {
                    id: 1,
                    value: "first".to_string()
                }),
                Ok(Item {
                    id: 3,
                    value: "third".to_string()
                }),
                Ok(Item {
                    id: 5,
                    value: "fifth".to_string()
                }),
            ]
        );
    }
}
