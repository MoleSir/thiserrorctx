pub use thiserror;

pub use thiserrorctx_impl::error as Error;

pub trait Context<E> {
    type Ok;

    fn context<C>(self, ctx: C) -> Result<Self::Ok, E>
    where
        C: std::fmt::Display + Send + Sync + 'static;

    fn with_context<C, F>(self, f: F) -> Result<Self::Ok, E>
    where
        C: std::fmt::Display + Send + Sync + 'static,
        F: FnOnce() -> C;
}