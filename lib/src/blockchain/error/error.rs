use thiserror::Error;

#[derive(Error, Debug)]
pub enum BlockchainErrorS {
    #[error("ERROR - Invalid Block Hash")]
    HashNotCorrect,
    #[error("ERROR - Invalid The Previous Hash in not euqal to hash in previous block.")]
    PreviousHashError,
    #[error("ERROR - Invalid Index")]
    InvalidIndex,
    #[error("ERROR - Invalid Blockchain Name")]
    InvalidName,
    #[error("ERROR - Block already present")]
    BlockAlreadyPresent,
    #[error("ERROR - Only genesis block is present")]
    OnlyGenesisIsPresent,
    
}
