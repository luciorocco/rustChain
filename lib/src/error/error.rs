use thiserror::Error;
use crate::transactions::error::error::{InputError, TransactionErr};
use crate::block::error::error::{BlockError};
use crate::blockchain::error::error::{BlockchainErrorS};
use crate::utxo_set::error::error::{UTXOSetError};
use crate::mempool::error::error::{MempoolError};

#[derive(Debug,Error)]
pub enum BlockchainError {
    #[error(transparent)]
    TransactionInputError(#[from] InputError),
    #[error(transparent)]
    TransactionErr(#[from] TransactionErr),
    #[error(transparent)]
    BlockError(#[from] BlockError),
    #[error(transparent)]
    BlockchainErrorS(#[from] BlockchainErrorS),
    #[error(transparent)]
    UTXOSetError(#[from] UTXOSetError),
    #[error(transparent)]
    MempoolError(#[from] MempoolError)
}

pub type Result<T> = std::result::Result<T, BlockchainError>;
