use crate::blockchain::error::error::BlockchainErrorS;
use crate::error::error::Result;
use crate::utxo_set::utxo_set::UtxoSet;
use crate::{
    block::block::Block,
    cryptography::traits::{hash_trait::Hasher, signature_trait::SignatureScheme},
};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Blockchain<H: Hasher, S: SignatureScheme> {
    pub id: String,
    pub utxo_set: UtxoSet<H>,
    pub blocks: Vec<Block<H, S>>,
    pub block_by_hash: HashMap<H::Hash, usize>,
}

impl<H: Hasher, S: SignatureScheme> Blockchain<H, S> {
    pub fn prev_block_hash_exsist(&self, prev_block_hash: &H::Hash) -> Result<bool> {
        let last_block = self.blocks.last().unwrap();

        (last_block.hash == *prev_block_hash)
            .then(|| ())
            .ok_or(BlockchainErrorS::PreviousHashError)?;

        Ok(true)
    }

    pub fn check_last_block_index(&self, block_index: u32) -> Result<bool> {
        let _ = (self.blocks.last().unwrap().index == block_index - 1)
            .then(|| ())
            .ok_or(BlockchainErrorS::InvalidIndex);

        Ok(true)
    }

    pub fn is_genesis(&self) -> bool {
        self.blocks.len() == 0
    }

    pub fn block_hash_is_correct(block: &Block<H, S>) -> Result<bool> {
        let block_idx = Block::<H, S>::block_idx(
            block.index,
            &block.prev_block_hash,
            block.timestamp,
            &block.transactions,
            &block.author,
        )?;
        let _ = (block_idx == block.hash)
            .then(|| ())
            .ok_or(BlockchainErrorS::HashNotCorrect);

        Ok(true)
    }

    pub fn block_id_not_present(&self, block_hash: &H::Hash) -> Result<bool> {
        if self.is_genesis() {
            return Err(BlockchainErrorS::OnlyGenesisIsPresent.into());
        }
        let _ = (!self.block_by_hash.contains_key(block_hash))
            .then(|| ())
            .ok_or(BlockchainErrorS::BlockAlreadyPresent);

        Ok(true)
    }

    pub fn add_block(&mut self, block: Block<H, S>) -> Result<bool> {
        //Verify Block Hash
        Self::block_hash_is_correct(&block)?;

        //verify that exsist only one genesis block
        let genesis = self.is_genesis();

        //verify that the previous block exsist

        if !genesis {
            //Verify The block is not present
            self.block_id_not_present(&block.hash)?;

            //verify that this block is not in blockchain

            self.prev_block_hash_exsist(&block.prev_block_hash)?;

            //verify the index of the precedent block in minor of one

            self.check_last_block_index(block.index)?;
        }

        self.utxo_set.push_new_tx(&block.transactions)?;

        self.block_by_hash.insert(block.hash, self.blocks.len());
        self.blocks.push(block);

        Ok(true)
    }

    pub fn verify_id(id: &String) -> Result<bool> {
        let _ = (id.len() != 0)
            .then(|| ())
            .ok_or(BlockchainErrorS::InvalidName);
        Ok(true)
    }

    pub fn new(id: String) -> Result<self::Blockchain<H, S>> {
        let _ = Self::verify_id(&id)?;
        Ok(Self {
            id,
            utxo_set: UtxoSet::new(),
            blocks: Vec::<Block<H, S>>::new(),
            block_by_hash: HashMap::<H::Hash, usize>::new(),
        })
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::cryptography::hash::DefaultHasher;
    use crate::cryptography::signature::DefaulSignature;

    #[test]
    fn create_blockchain() {
        let name = String::from("Best Blockchain in the world");

        let blockchain = Blockchain::<DefaultHasher, DefaulSignature>::new(name);
        assert!(blockchain.is_ok())
    }
}
