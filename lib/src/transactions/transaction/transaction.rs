use crate::cryptography::traits::hash_trait::Hasher;
use crate::cryptography::traits::signature_trait::SignatureScheme;
use crate::error::error::Result;
use crate::transactions::error::error::TransactionErr;
use crate::transactions::transaction::{txinput::TxInput, txoutput::TxOutput};
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct Transaction<H: Hasher, S: SignatureScheme> {
    pub inputs: Vec<TxInput<H, S>>,
    pub outputs: Vec<TxOutput>,
}

impl<H: Hasher, S: SignatureScheme> Transaction<H, S> {
    pub fn verify_len(output: &Vec<TxOutput>) -> Result<bool> {
        if output.len() == 0 {
            return Err(TransactionErr::InvalidInputOrOutput.into());
        }
        Ok(true)
    }

    pub fn no_duplicate(
        txs_input: &Vec<TxInput<H, S>>,
        txs_output: &Vec<TxOutput>,
    ) -> Result<()> {
        let mut set_input = HashSet::new();

        for tx_input in txs_input.iter() {
            let correct = set_input.insert((
                tx_input.output_index,
                tx_input.previous_tx_id,
                tx_input.public_key.clone(),
                tx_input.signature.clone(),
            ));
            if !correct {
                return Err(TransactionErr::DoubleSpend.into());
            }
        }

        let mut set_output = HashSet::new();

        for tx_output in txs_output.iter() {
            let correct = set_output.insert(tx_output);
            if !correct {
                return Err(TransactionErr::DoubleSpend.into());
            }
        }

        Ok(())
    }

    pub fn new(
        txs_input: Vec<TxInput<H, S>>,
        txs_output: Vec<TxOutput>,
    ) -> Result<Transaction<H, S>> {
        Self::verify_len(&txs_output)?;
        Self::no_duplicate(&txs_input, &txs_output)?;
        Ok(Transaction {
            inputs: txs_input,
            outputs: txs_output,
        })
    }

    pub fn create_tx_id(&self) -> Result<H::Hash> {
        Self::verify_len(&self.outputs)?;

        let mut sha256 = H::new();

        for tx_input_iter in self.inputs.iter() {
            let out_index_u8 = tx_input_iter.output_index.to_be_bytes();
            let serialize_tx_input = S::serialize(&tx_input_iter.public_key);

            sha256.update(tx_input_iter.previous_tx_id.as_ref());
            sha256.update(&out_index_u8);
            sha256.update(&serialize_tx_input);
        }

        for tx_output_iter in self.outputs.iter() {
            let amount_u8 = tx_output_iter.amount.to_be_bytes();

            sha256.update(&amount_u8);
            sha256.update(&tx_output_iter.recipient);
        }

        Ok(sha256.finalize())
    }
}

#[cfg(test)]
mod tests {

    use crate::cryptography::hash::DefaultHasher;
    use crate::cryptography::signature::DefaulSignature;

    use super::*;

    #[test]
    fn create_genesis_transaction() {
        let tx_output = TxOutput::new(50, [0; 20]).unwrap();
        let mut txs_output = Vec::new();
        txs_output.push(tx_output);

        let genesis_tx = Transaction::<DefaultHasher, DefaulSignature>::new(Vec::new(), txs_output);

        println!("Genesis_Transaction: {:?}", genesis_tx);
        assert!(genesis_tx.is_ok());
    }
    #[test]
    fn create_genesis_transaction_id() {
        let tx_output = TxOutput::new(50, [0; 20]).unwrap();
        let mut txs_output = Vec::new();
        txs_output.push(tx_output);

        let genesis_tx =
            Transaction::<DefaultHasher, DefaulSignature>::new(Vec::new(), txs_output).unwrap();
        let tx_id_genesis = genesis_tx.create_tx_id();
        assert!(tx_id_genesis.is_ok())
    }

    #[test]
    fn create_transaction() {
        let previous_tx_id = [0; 32];
        let output_index = 0;
        let algo_sign = <DefaulSignature>::new();
        let (public_key, secret_key) = algo_sign.generate_keys();
        let digest = TxInput::<DefaultHasher, DefaulSignature>::digest(
            previous_tx_id,
            output_index,
            &public_key,
        );
        let signature = algo_sign.sign(&digest, secret_key);
        let tx_input = TxInput::<DefaultHasher, DefaulSignature>::new(
            previous_tx_id,
            output_index,
            signature,
            public_key,
        )
        .unwrap();
        let mut txs_input = Vec::new();
        txs_input.push(tx_input);
        let tx_output = TxOutput::new(50, [0; 20]).unwrap();
        let mut txs_output = Vec::new();
        txs_output.push(tx_output);

        let transaction = Transaction::<DefaultHasher, DefaulSignature>::new(txs_input, txs_output);

        assert!(transaction.is_ok())
    }

    #[test]
    fn create_transaction_with_more_elements() {
        let previous_tx_id = [0; 32];
        let output_index = 0;
        let algo_sign = <DefaulSignature>::new();
        let (public_key, secret_key) = algo_sign.generate_keys();
        let digest = TxInput::<DefaultHasher, DefaulSignature>::digest(
            previous_tx_id,
            output_index,
            &public_key,
        );
        let signature = algo_sign.sign(&digest, secret_key);
        let tx_input = TxInput::<DefaultHasher, DefaulSignature>::new(
            previous_tx_id,
            output_index,
            signature,
            public_key,
        )
        .unwrap();
        let tx_input_2 = TxInput::<DefaultHasher, DefaulSignature>::new(
            previous_tx_id,
            output_index,
            signature,
            public_key,
        )
        .unwrap();
        let mut txs_input = Vec::new();
        txs_input.push(tx_input);
        txs_input.push(tx_input_2);
        let tx_output = TxOutput::new(50, [0; 20]).unwrap();
        let tx_output_2 = TxOutput::new(100, [0; 20]).unwrap();
        let mut txs_output = Vec::new();
        txs_output.push(tx_output);
        txs_output.push(tx_output_2);

        let transaction = Transaction::<DefaultHasher, DefaulSignature>::new(txs_input, txs_output);

        assert!(transaction.is_err())
    }

    #[test]
    fn create_transaction_id() {
        let previous_tx_id = [0; 32];
        let output_index = 0;
        let algo_sign = <DefaulSignature>::new();
        let (public_key, secret_key) = algo_sign.generate_keys();
        let digest = TxInput::<DefaultHasher, DefaulSignature>::digest(
            previous_tx_id,
            output_index,
            &public_key,
        );
        let signature = algo_sign.sign(&digest, secret_key);
        let tx_input = TxInput::<DefaultHasher, DefaulSignature>::new(
            previous_tx_id,
            output_index,
            signature,
            public_key,
        )
        .unwrap();
        let mut txs_input = Vec::new();
        txs_input.push(tx_input);
        let tx_output = TxOutput::new(50, [0; 20]).unwrap();
        let mut txs_output = Vec::new();
        txs_output.push(tx_output);

        let transaction =
            Transaction::<DefaultHasher, DefaulSignature>::new(txs_input, txs_output).unwrap();

        let tx_id = transaction.create_tx_id();

        assert!(tx_id.is_ok());
    }

    #[test]
    fn double_spend_input() {
        let previous_tx_id = [0; 32];
        let output_index = 0;
        let algo_sign = <DefaulSignature>::new();
        let (public_key, secret_key) = algo_sign.generate_keys();
        let digest = TxInput::<DefaultHasher, DefaulSignature>::digest(
            previous_tx_id,
            output_index,
            &public_key,
        );
        let signature = algo_sign.sign(&digest, secret_key);
        let tx_input = TxInput::<DefaultHasher, DefaulSignature>::new(
            previous_tx_id,
            output_index,
            signature,
            public_key,
        )
        .unwrap();
        let mut txs_input = Vec::new();
        txs_input.push(tx_input.clone());
        txs_input.push(tx_input.clone());

        let tx_output = TxOutput::new(50, [0; 20]).unwrap();
        let mut txs_output = Vec::new();
        txs_output.push(tx_output);

        let transaction = Transaction::<DefaultHasher, DefaulSignature>::new(txs_input, txs_output);

        println!("TRANSACTION ERR: {:?}", transaction);
        assert!(transaction.is_err());
    }

    #[test]
    fn double_spend_output() {
        let previous_tx_id = [0; 32];
        let output_index = 0;
        let algo_sign = <DefaulSignature>::new();
        let (public_key, secret_key) = algo_sign.generate_keys();
        let digest = TxInput::<DefaultHasher, DefaulSignature>::digest(
            previous_tx_id,
            output_index,
            &public_key,
        );
        let signature = algo_sign.sign(&digest, secret_key);
        let tx_input = TxInput::<DefaultHasher, DefaulSignature>::new(
            previous_tx_id,
            output_index,
            signature,
            public_key,
        )
        .unwrap();
        let mut txs_input = Vec::new();
        txs_input.push(tx_input);

        let tx_output = TxOutput::new(50, [0; 20]).unwrap();
        let mut txs_output = Vec::new();
        txs_output.push(tx_output.clone());
        txs_output.push(tx_output.clone());

        let transaction = Transaction::<DefaultHasher, DefaulSignature>::new(txs_input, txs_output);

        println!("TRANSACTION ERR: {:?}", transaction);
        assert!(transaction.is_err());
    }


}
