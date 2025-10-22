use std::sync::Arc;

use tokio::{runtime::Runtime, task::JoinHandle};

/// Wrapper that exposes a shared Tokio runtime for background work inside the GUI.
#[derive(Clone)]
pub struct AppRuntime {
    inner: Arc<Runtime>,
}

impl AppRuntime {
    pub fn new() -> anyhow::Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("zenith-async")
            .build()?;
        Ok(Self {
            inner: Arc::new(runtime),
        })
    }

    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: std::future::Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.inner.spawn(future)
    }

    pub fn block_on<F>(&self, future: F) -> F::Output
    where
        F: std::future::Future,
    {
        self.inner.block_on(future)
    }

    pub fn handle(&self) -> Arc<Runtime> {
        Arc::clone(&self.inner)
    }
}
