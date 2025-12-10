use thiserror::Error;

#[derive(Error, Debug)]
pub enum UTXOSetError {
    #[error("ERROR - TxId already present")]
    DoubleSpendError,
    #[error("ERROR - The transaction is already present.")]
    TxAlreadyPresent, 
    #[error("ERROR - The transaction is not present.")]
    TxNotPresent,
    #[error("ERROR - No Transactions Present")]
    NotTxsPresent,
    #[error("ERROR - No Transactions Input Present")]
    NotTxsInputPresent,
    #[error("ERROR -Found Not Sufficient")]
    FoundNotSufficient
}