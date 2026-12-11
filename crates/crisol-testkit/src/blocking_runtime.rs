use std::future::Future;

pub(crate) struct BlockingRuntime;

impl BlockingRuntime {
    pub(crate) fn run<Work, Output>(work: Work) -> std::thread::Result<Output>
    where
        Work: Future<Output = Output> + Send + 'static,
        Output: Send + 'static,
    {
        std::thread::spawn(move || Self::runtime().block_on(work)).join()
    }

    pub(crate) fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a test runtime starts")
    }
}
