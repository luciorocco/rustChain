use crate::cryptography::traits::hash_trait::Hasher;
use crate::cryptography::traits::signature_trait::SignatureScheme;
use crate::error::error::Result;
use crate::transactions::transaction::transaction::Transaction;
use crate::transactions::transaction::txoutput::TxOutput;
use crate::utxo_set::error::error::UTXOSetError;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Debug)]
pub struct BlockDiff<H: Hasher>
{
    new_outputs: UtxoSet<H>,
    spent: HashSet<UtxoReference<H::Hash>>,
}

impl<H: Hasher> BlockDiff<H>
{
    pub fn new() -> self::BlockDiff<H> {
        Self {
            new_outputs: UtxoSet::<H>::new(),
            spent: HashSet::<UtxoReference<H::Hash>>::new(),
        }
    }
}

#[derive(Eq, PartialEq, Hash, Clone, Debug)]
pub struct UtxoReference<HashId>
where
    HashId: Debug + Clone + Copy + Eq + PartialEq + Hash + AsRef<[u8]>,
{
    pub txid: HashId,
    pub output_index: u32,
}

impl<HashId> UtxoReference<HashId>
where
    HashId: Debug + Clone + Copy + Eq + PartialEq + Hash + AsRef<[u8]>,
{
    pub fn new(txid: HashId, output_index: u32) -> self::UtxoReference<HashId> {
        Self { txid, output_index }
    }
}


#[derive(Clone, Debug)]
pub struct UtxoSet<H: Hasher> {
    utxo_set: HashMap<UtxoReference<H::Hash>, TxOutput>,
}

impl<H: Hasher> UtxoSet<H> {
    pub fn new() -> self::UtxoSet<H> {
        UtxoSet {
            utxo_set: HashMap::new(),
        }
    }

    pub fn length(&self) -> usize {
        self.utxo_set.len()
    }

    pub fn get_output(&self, k: &UtxoReference<H::Hash>) -> Result<TxOutput> {
        match self.utxo_set.get(k) {
            Some(val) => Ok(val.clone()),
            None => return Err(UTXOSetError::NotTxsInputPresent.into()),
        }
    }

    pub fn is_present(&self, k: &UtxoReference<H::Hash>) -> bool {
        self.utxo_set.contains_key(k)
    }

    pub fn delete_transaction(&mut self, k: &UtxoReference<H::Hash>) -> Result<()> {
        match self.utxo_set.remove(k) {
            Some(_) => Ok(()),
            None => {
                return Err(UTXOSetError::NotTxsInputPresent.into());
            }
        }
    }

    pub fn verify_found<S: SignatureScheme>(
        &self,
        transactions: &Vec<Transaction<H, S>>,
    ) -> Result<BlockDiff<H>>
    {
        let mut block_diff = BlockDiff::<H>::new();

        for transaction in transactions.iter() {
            let mut tot_input = 0;
            let mut tot_output = 0;

            for tx_input in transaction.inputs.iter() {
                let reference = UtxoReference::<H::Hash>::new(tx_input.previous_tx_id, tx_input.output_index);
                if block_diff.new_outputs.is_present(&reference) {
                    tot_input += block_diff
                        .new_outputs
                        .get_output(&reference)
                        .unwrap()
                        .amount;

                    // delete previous_tx_id
                    block_diff.new_outputs.delete_transaction(&reference)?;
                } else if self.is_present(&reference) {
                    tot_input += self.get_output(&reference).unwrap().amount;
                    match block_diff.spent.insert(reference.clone()) {
                        true => continue,
                        false => return Err(UTXOSetError::DoubleSpendError.into()),
                    }
                } else {
                    return Err(UTXOSetError::NotTxsInputPresent.into());
                }
            }

            for tx_output in transaction.outputs.iter() {
                tot_output += tx_output.amount;
            }

            if tot_output > tot_input {
                return Err(UTXOSetError::FoundNotSufficient.into());
            }

            let tx_id = transaction.create_tx_id()?;

            for (index, tx_output) in transaction.outputs.iter().enumerate() {
                let u_32 = u32::try_from(index).unwrap();
                let ref_utxo = UtxoReference::new(tx_id, u_32);
                block_diff
                    .new_outputs
                    .utxo_set
                    .insert(ref_utxo, tx_output.clone());
            }
        }

        Ok(block_diff)
    }

    pub fn push_new_tx<S: SignatureScheme>(
        &mut self,
        transactions: &Vec<Transaction<H, S>>,
    ) -> Result<()> {
        //Verify found -> for all the transactions.
        let block_diff = self.verify_found(transactions)?;

        //Push new transaction

        for transaction_to_delete in block_diff.spent.iter(){
            self.delete_transaction(transaction_to_delete)?;
        }

        for new_output in block_diff.new_outputs.utxo_set.iter(){
            self.utxo_set.insert(new_output.0.clone(), new_output.1.clone());
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {

    use crate::cryptography::hash::DefaultHasher;

    use super::*;
    #[test]
    fn create_new_utxo() {
        let mut _new_utxo = UtxoSet::<DefaultHasher>::new();
    }

    #[test]
    fn insert_new_tx() {}
}
