use thiserror::Error;

#[derive(Error, Debug)]
pub enum CriptographyError {
    #[error("ERROR - Invalid Amount. The Amount must be higher then zero.")]
    AmountNotValidError,
}
