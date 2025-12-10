use crate::error::error::Result;
use crate::transactions::error::error::TransactionErr;

#[derive(Hash, Eq, PartialEq,Clone, Debug)]
pub struct TxOutput {
    pub amount: u64,
    pub recipient: [u8; 20],
}

impl TxOutput {
    pub fn verify_amount_no_zero_or_max(amount: u64) -> Result<bool> {
        if amount == 0 || amount > u64::MAX {
            return Err(TransactionErr::AmountNotValidError.into());
        }
        Ok(true)
    }

    pub fn new(amount: u64, recipient: [u8; 20]) -> Result<self::TxOutput> {
        Self::verify_amount_no_zero_or_max(amount)?;
        Ok(TxOutput { amount, recipient })
    }
}

/*



*/

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn create_output_tx() {
        let amount = 10;
        let recipient = [0; 20];

        let new_tx_output = TxOutput::new(amount, recipient);
        assert!(new_tx_output.is_ok())
    }

    #[test]
    fn create_output_tx_err_val_zero() {
        let amount = 0;
        let recipient = [0; 20];

        let new_tx_output = TxOutput::new(amount, recipient);
        assert!(new_tx_output.is_err())
    }
}
