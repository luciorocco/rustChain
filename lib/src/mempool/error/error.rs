use thiserror::Error;

#[derive(Error, Debug)]
pub enum MempoolError {
    #[error("ERROR - Invalid Size of Mempool")]
    InvalidSizeMemPool,
    #[error("ERROR - Maximum size reached")]
    MaximunSize,
    #[error("ERROR - Duplicate Transaction")]
    DuplicateTransaction,
    #[error("ERROR - DTransaction Not Present")]
    TransactionNotPresent,
    #[error("ERROR - Fee should be greatest than zero")]
    FeeLow,
}
