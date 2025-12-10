use crate::cryptography::traits::hash_trait::Hasher;
use crate::cryptography::traits::signature_trait::SignatureScheme;
use crate::transactions::error::error::InputError;
use crate::error::error::Result;

use std::hash::Hash;
use std::fmt::Debug;

#[derive(PartialEq, Clone, Debug)]
pub struct TxInput<H, S>
where
    H: Hasher,
    H::Hash: Debug + Clone + Copy + Eq + PartialEq + Hash + AsRef<[u8]>,
    S: SignatureScheme,
    S::Signature: Clone + Debug + Hash + Eq + PartialEq,
    S::PublicKey: Clone + Debug + Hash + Eq + PartialEq,
{
    pub previous_tx_id: H::Hash,
    pub output_index: u32,
    pub signature: S::Signature,
    pub public_key: S::PublicKey,
}

impl<H: Hasher, S: SignatureScheme> TxInput<H, S> {
    pub fn digest(
        previous_tx_id: H::Hash,
        output_index: u32,
        public_key: &S::PublicKey,
    ) -> H::Hash {
        let mut sha256 = H::new();
        let out_index_u8 = output_index.to_be_bytes();
        let serialize_pub_key = S::serialize(&public_key);

        sha256.update(previous_tx_id.as_ref());
        sha256.update(&out_index_u8);
        sha256.update(&serialize_pub_key);

        sha256.finalize()
    }

    pub fn new(
        previous_tx_id: H::Hash,
        output_index: u32,
        signature: S::Signature,
        public_key: S::PublicKey,
    ) -> Result<self::TxInput<H, S>> {
        //The previous transaction MUST exist in the UTXO set
        //The output index MUST be valid for that transaction
        //The hash of the public key MUST match the recipient address of the previous output
        //The signature MUST be valid for the transaction data
        let algo = S::new();
        let message_bytes = Self::digest(previous_tx_id, output_index, &public_key);
        let verify = algo.verify(message_bytes.as_ref(), &signature, &public_key);

        (verify)
            .then(|| ())
            .ok_or(InputError::InvalidHashPublicKey)?;

        Ok(TxInput {
            previous_tx_id,
            output_index,
            signature: signature,
            public_key: public_key,
        })
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::cryptography::hash::DefaultHasher;
    use crate::cryptography::signature::DefaulSignature;

    #[test]
    fn create_tx_input() {
        let algo_sign = <DefaulSignature>::new();
        let (pub_key, secret_key) = algo_sign.generate_keys();
        let previous_tx_id: [u8; 32] = [0; 32];
        let output_index: u32 = 0;
        let digest = TxInput::<DefaultHasher, DefaulSignature>::digest(
            previous_tx_id,
            output_index,
            &pub_key,
        );
        let signature = algo_sign.sign(&digest, secret_key);
        let new_transaction = TxInput::<DefaultHasher, DefaulSignature>::new(
            previous_tx_id,
            output_index,
            signature,
            pub_key,
        );
        assert!(new_transaction.is_ok())
    }

    #[test]
    fn wrong_sign() {
        let algo_sign = <DefaulSignature>::new();
        let (pub_key, secret_key) = algo_sign.generate_keys();
        let (wrong_pub_key, _) = algo_sign.generate_keys();
        let previous_tx_id: [u8; 32] = [0; 32];
        let output_index: u32 = 0;
        let digest = TxInput::<DefaultHasher, DefaulSignature>::digest(
            previous_tx_id,
            output_index,
            &pub_key,
        );
        let signature = algo_sign.sign(&digest, secret_key);
        let new_transaction = TxInput::<DefaultHasher, DefaulSignature>::new(
            previous_tx_id,
            output_index,
            signature,
            wrong_pub_key,
        );
        assert!(new_transaction.is_err())
    }

    #[test]
    fn wrong_digest() {
        let algo_sign = <DefaulSignature>::new();
        let (pub_key, secret_key) = algo_sign.generate_keys();
        let previous_tx_id: [u8; 32] = [0; 32];
        let output_index: u32 = 0;
        let digest =
            TxInput::<DefaultHasher, DefaulSignature>::digest([1; 32], output_index, &pub_key);
        let signature = algo_sign.sign(&digest, secret_key);
        let new_transaction = TxInput::<DefaultHasher, DefaulSignature>::new(
            previous_tx_id,
            output_index,
            signature,
            pub_key,
        );
        assert!(new_transaction.is_err())
    }
}
