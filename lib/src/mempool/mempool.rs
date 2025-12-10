use crate::error::error::Result;
use crate::mempool::error::error::MempoolError;
use crate::{
    cryptography::traits::{hash_trait::Hasher, signature_trait::SignatureScheme},
    transactions::transaction::transaction::Transaction,
};
use std::collections::HashMap;
use std::time::SystemTime;

const MIN_SIZE: usize = 500;

#[derive(Clone, Debug)]
pub struct MemPoolReference<H: Hasher, S: SignatureScheme> {
    pub transaction: Transaction<H, S>,
    pub fee: u64,
    pub insertion_time: u128,
}

impl<H: Hasher, S: SignatureScheme> MemPoolReference<H, S> {
    pub fn new(transaction: Transaction<H, S>, fee: u64) -> Result<self::MemPoolReference<H, S>> {
        Self::check_fee(fee)?;
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Ok(Self {
            transaction,
            fee,
            insertion_time: timestamp,
        })
    }

    pub fn check_fee(fee: u64) -> Result<()> {
        if fee == 0 {
            return Err(MempoolError::FeeLow.into());
        }

        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct MemPool<H: Hasher, S: SignatureScheme> {
    pub entries: HashMap<H::Hash, MemPoolReference<H, S>>,
    pub max_size: usize,
}

impl<H: Hasher, S: SignatureScheme> MemPool<H, S> {
    pub fn new(max_size: usize) -> Result<self::MemPool<H, S>> {
        Self::check_size_minimum(max_size)?;
        Ok(Self {
            entries: HashMap::new(),
            max_size,
        })
    }

    pub fn check_size_minimum(max_size: usize) -> Result<()> {
        if max_size < MIN_SIZE.into() {
            return Err(MempoolError::InvalidSizeMemPool.into());
        }
        Ok(())
    }

    pub fn present(&self, tx_id: &H::Hash) -> bool {
        match self.entries.get(&tx_id) {
            Some(_) => return true,
            None => return false,
        }
    }

    pub fn push_new_tx(&mut self, transaction: Transaction<H, S>, fee: u64) -> Result<()> {
        //No duplicate in transaction
        Transaction::no_duplicate(&transaction.inputs, &transaction.outputs)?;

        let tx_id = transaction.create_tx_id()?;

        //check no duplicate in mempool
        let present = Self::present(&self, &tx_id);
        
        if present {
            return Err(MempoolError::DuplicateTransaction.into());
        }

        //size control
        if self.entries.len() > self.max_size {
            let compare_tx_id = self.compare_fee(fee)?;
            self.remove_minimum_fee_with_tx_id(compare_tx_id)?;
        }

        let mempool_reference = MemPoolReference::new(transaction, fee)?;

        self.entries.insert(tx_id, mempool_reference);

        Ok(())
    }

    pub fn compare_fee(&self, fee: u64) -> Result<H::Hash> {
        let vec_ordered = self.order_fee();
        let last_tx_id = match vec_ordered.get(vec_ordered.len() - 1){
            Some(val) => val,
            None => return Err(MempoolError::TransactionNotPresent.into())
        };

        let value = self.entries.get(last_tx_id).unwrap();

        if fee > value.fee{
            return Ok(last_tx_id.clone())
        } else {
            return Err(MempoolError::MaximunSize.into());
        }
    }

    pub fn remove_block_txs(&mut self, transactions: Vec<Transaction<H, S>>) -> Result<()> {
        for transaction in transactions.iter() {
            let tx_id = transaction.create_tx_id()?;
            let present = self.present(&tx_id);
            if !present {
                return Err(MempoolError::TransactionNotPresent.into());
            }
            self.entries.remove(&tx_id);
        }
        Ok(())
    }

    pub fn remove_one_tx(&mut self, transaction: Transaction<H, S>) -> Result<()> {
        let tx_id = transaction.create_tx_id()?;
        let present = self.present(&tx_id);
        if !present {
            return Err(MempoolError::TransactionNotPresent.into());
        }
        self.entries.remove(&tx_id);
        Ok(())
    }

    pub fn remove_minimum_fee(&mut self) -> Result<()> {
        let mut vec_ordered = self.order_fee();
        let last_tx_id = match vec_ordered.pop() {
            Some(x) => x,
            None => return Err(MempoolError::TransactionNotPresent.into()),
        };
        match self.entries.remove(&last_tx_id) {
            Some(_) => Ok(()),
            None => return Err(MempoolError::TransactionNotPresent.into()),
        }
    }


    pub fn remove_minimum_fee_with_tx_id(&mut self, tx_id: H::Hash) -> Result<()> {
        match self.entries.remove(&tx_id) {
            Some(_) => Ok(()),
            None => return Err(MempoolError::TransactionNotPresent.into()),
        }
    }

    pub fn order_fee(&self) -> Vec<H::Hash> {
        let mut v: Vec<_> = self.entries.iter().collect();
        v.sort_by(|a, b| b.1.fee.cmp(&a.1.fee));
        v.into_iter().map(|(k, _)| k.clone()).collect()
    }

    //old one first
    pub fn order_time(&self) -> Vec<H::Hash> {
        let mut v: Vec<_> = self.entries.iter().collect();
        v.sort_by(|a, b| a.1.insertion_time.cmp(&b.1.insertion_time));
        v.into_iter().map(|(k, _)| k.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn create_mempool() {}
}
