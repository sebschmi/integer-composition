#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("k does not fit in usize")]
    KDoesntFitInUsize,

    #[error("k is zero")]
    KIsZero,
}
