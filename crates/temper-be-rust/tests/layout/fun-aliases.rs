pub type W12 =
    Arc<dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32 + Send + Sync>;
pub type W13 = Arc<
    dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32 + Send + Sync,
>;
pub type W14 = Arc<
    dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32
        + Send
        + Sync,
>;
pub type W15 = Arc<
    dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32
        + Send
        + Sync,
>;
pub type W16 = Arc<
    dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32
        + Send
        + Sync,
>;
pub type W17 = Arc<
    dyn Fn(
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
        ) -> i32
        + Send
        + Sync,
>;
pub type W18 = Arc<
    dyn Fn(
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
        ) -> i32
        + Send
        + Sync,
>;
pub type W19 = Arc<
    dyn Fn(
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
        ) -> i32
        + Send
        + Sync,
>;
pub type V12 =
    Arc<dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) + Send + Sync>;
pub type V13 =
    Arc<dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) + Send + Sync>;
pub type V14 =
    Arc<dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) + Send + Sync>;
pub type V15 = Arc<
    dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) + Send + Sync,
>;
pub type V16 = Arc<
    dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32)
        + Send
        + Sync,
>;
pub type V17 = Arc<
    dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32)
        + Send
        + Sync,
>;
pub type V18 = Arc<
    dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32)
        + Send
        + Sync,
>;
pub type V19 = Arc<
    dyn Fn(
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
            i32,
        ) + Send
        + Sync,
>;
pub type G<TIn, TOut> = Arc<
    dyn Fn(
            Arc<Vec<TIn>>,
            Arc<Vec<TOut>>,
            Arc<Vec<TIn>>,
            Arc<Vec<TOut>>,
            Option<Arc<String>>,
        ) -> Arc<Vec<TOut>>
        + Send
        + Sync,
>;
pub type Handler = Arc<
    dyn Fn(
            Arc<String>,
            temper_core::List<Arc<String>>,
            Arc<dyn Fn(Arc<String>, i32) -> temper_core::Result<Option<Arc<String>>> + Send + Sync>,
        ) -> temper_core::Result<()>
        + Send
        + Sync,
>;
pub type Visit<T> = Arc<
    dyn Fn(T, Arc<temper_core::Map<Arc<String>, T>>, i32) -> temper_core::Result<Option<T>>
        + Send
        + Sync,
>;
pub(crate) type Deep = Arc<
    dyn Fn(
            Arc<dyn Fn(Arc<String>, i32) -> temper_core::Result<Option<Arc<String>>> + Send + Sync>,
            Arc<dyn Fn(Arc<String>, i32) -> temper_core::Result<Option<Arc<String>>> + Send + Sync>,
        ) + Send
        + Sync,
>;
type Short = Arc<dyn Fn() + Send + Sync>;
