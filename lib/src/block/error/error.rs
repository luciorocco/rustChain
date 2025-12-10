use thiserror::Error;

#[derive(Error, Debug)]
pub enum BlockError {
    #[error("ERROR - Invalid Sign.")]
    InvalidSignMessage,
    #[error("ERROR - Invalid Block Hash.")]
    InvalidBlockHash,
    #[error("ERROR - Transaction Duplicated.")]
    DuplicateTransaction,
}
