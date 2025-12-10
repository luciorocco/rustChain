
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TransactionErr {
    #[error("ERROR - Invalid Amount. The Amount must be higher then zero.")]
    AmountNotValidError,
    #[error("ERROR - Invalid Amount. Insufficient Funds")]
    InsufficientFunds,
    #[error("ERROR - Invalid Input and Output")]
    InvalidInputOrOutput,
    #[error("ERROR - Double Spend")]
    DoubleSpend
}

#[derive(Error, Debug)]
pub enum InputError{
    #[error("ERROR - The output transaction or output index is not present.")]
    TxOutputNotPresent,
    #[error("ERROR - The address NOT match the address of the previous output.")]
    InvalidHashPublicKey,
    #[error("ERROR - Invalid Sign.")]
    InvalidSignMessage,
    #[error("ERROR - The Signature is not valid.")]
    InvalidSignature,
    #[error("ERROR - The Coinbase Transaction is not valid! Already exist")]
    InvalidCoinbaseTransaction,

}

