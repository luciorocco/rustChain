use crate::block::error::error::BlockError;
use crate::cryptography::traits::hash_trait::Hasher;
use crate::cryptography::traits::signature_trait::SignatureScheme;
use crate::error::error::Result;
use crate::transactions::transaction::transaction::Transaction;
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct Block<H: Hasher, S: SignatureScheme> {
    pub hash: H::Hash,
    pub index: u32,
    pub prev_block_hash: H::Hash,
    pub timestamp: u128,
    pub transactions: Vec<Transaction<H, S>>,
    pub author: S::PublicKey,
    pub signature: S::Signature,
}

impl<H: Hasher, S: SignatureScheme> Block<H, S> {
    pub fn block_idx(
        index: u32,
        prev_block_hash: &H::Hash,
        timestamp: u128,
        transactions: &Vec<Transaction<H, S>>,
        author: &S::PublicKey,
    ) -> Result<H::Hash> {
        let mut hasher = H::new();
        let index_as_u8 = index.to_be_bytes();
        let timestamp_as_u8 = timestamp.to_be_bytes();

        hasher.update(&index_as_u8);
        hasher.update(prev_block_hash.as_ref());
        hasher.update(&timestamp_as_u8);

        for transaction in transactions.iter() {
            let tx_id = transaction.create_tx_id()?;

            hasher.update(tx_id.as_ref());
        }

        hasher.update(&S::serialize(author));

        Ok(hasher.finalize())
    }

    pub fn verify_no_txs_duplicate(transactions: &Vec<Transaction<H, S>>) -> Result<()>{
        let mut h_set = HashSet::new();
        for transaction in transactions{
            let tx_id = transaction.create_tx_id()?;
            match h_set.insert(tx_id)  {
                true => continue,
                false => return Err(BlockError::DuplicateTransaction.into())
            };
        }
        Ok(())
    }

    pub fn new(
        hash: H::Hash,
        index: u32,
        prev_block_hash: H::Hash,
        timestamp: u128,
        transactions: Vec<Transaction<H, S>>,
        author: &S::PublicKey,
        signature: S::Signature,
    ) -> Result<self::Block<H, S>> {
        
        Self::verify_no_txs_duplicate(&transactions)?;
        
        let block_id_hash =
            Self::block_idx(index, &prev_block_hash, timestamp, &transactions, &author)?;

        (hash == block_id_hash)
            .then(|| ())
            .ok_or(BlockError::InvalidBlockHash)?;

        let algo_sign = S::new();
        let verify = algo_sign.verify(hash.as_ref(), &signature, &author);

        (verify).then(|| ()).ok_or(BlockError::InvalidBlockHash)?;

        Ok(Block {
            hash,
            index,
            prev_block_hash,
            timestamp,
            transactions,
            author: author.clone(),
            signature,
        })
    }
}

#[cfg(test)]
mod tests {

    use crate::{
        cryptography::hash::DefaultHasher,
        cryptography::signature::DefaulSignature,
        transactions::transaction::{txinput::TxInput, txoutput::TxOutput},
    };
    use std::time::SystemTime;

    use super::*;

    #[test]
    fn create_genesis_block() {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let index = 0;
        let prev_block_hash = [0; 32];

        let tx_output = TxOutput::new(50, [0; 20]).unwrap();
        let mut txs_output = Vec::new();
        txs_output.push(tx_output);

        let genesis_tx = Transaction::<DefaultHasher, DefaulSignature>::new(Vec::new(), txs_output).unwrap();
        let _tx_id_genesis = genesis_tx.create_tx_id();
        let mut vec_genesis = Vec::new();
        vec_genesis.push(genesis_tx);
        
        let algo_sign = <DefaulSignature>::new();
        let (author_public_key, author_private_key) = algo_sign.generate_keys();
        
        let genesis_block_id = Block::<DefaultHasher, DefaulSignature>::block_idx(
            index,
            &prev_block_hash,
            timestamp,
            &vec_genesis,
            &author_public_key,
        ).unwrap();

        let message_sign = algo_sign.sign(&genesis_block_id, author_private_key);

        let block = Block::<DefaultHasher, DefaulSignature>::new(
            genesis_block_id,
            index,
            prev_block_hash,
            timestamp,
            vec_genesis,
            &author_public_key,
            message_sign,
        );
        assert!(block.is_ok());

    }

    #[test]
    fn create_block() {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let index = 0;
        let prev_block_hash = [0; 32];
        //Transaction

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

        let transactions = Transaction::<DefaultHasher, DefaulSignature>::new(txs_input, txs_output).unwrap();

        let mut vec_transactions = Vec::new();
        vec_transactions.push(transactions);
        let (author_public_key, author_private_key) = algo_sign.generate_keys();

        let block_id = Block::<DefaultHasher, DefaulSignature>::block_idx(
            index,
            &prev_block_hash,
            timestamp,
            &vec_transactions,
            &author_public_key,
        )
        .unwrap();

        let message_sign = algo_sign.sign(&block_id, author_private_key);

        let block = Block::<DefaultHasher, DefaulSignature>::new(
            block_id,
            index,
            prev_block_hash,
            timestamp,
            vec_transactions,
            &author_public_key,
            message_sign,
        );
        assert!(block.is_ok());
    }


    #[test]
    fn duplicate_transaction() {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let index = 0;
        let prev_block_hash = [0; 32];
        //Transaction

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

        let transactions = Transaction::<DefaultHasher, DefaulSignature>::new(txs_input, txs_output).unwrap();

        let mut vec_transactions = Vec::new();
        vec_transactions.push(transactions.clone());
        vec_transactions.push(transactions.clone());
        let (author_public_key, author_private_key) = algo_sign.generate_keys();

        let block_id = Block::<DefaultHasher, DefaulSignature>::block_idx(
            index,
            &prev_block_hash,
            timestamp,
            &vec_transactions,
            &author_public_key,
        )
        .unwrap();

        let message_sign = algo_sign.sign(&block_id, author_private_key);

        let block = Block::<DefaultHasher, DefaulSignature>::new(
            block_id,
            index,
            prev_block_hash,
            timestamp,
            vec_transactions,
            &author_public_key,
            message_sign,
        );
        assert!(block.is_err());
    }
}
