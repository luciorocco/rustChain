use std::collections::HashMap;

use secp256k1::{PublicKey, SecretKey};

use crate::cryptography::hash::sha256::SHA256;
use crate::cryptography::signature::ecdsa_secp256k1::SECP256K1;
use crate::cryptography::traits::hash_trait::Hasher;
use crate::transactions::traits::transaction_trait;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PrevOut {
    pub txid: [u8; 32], //tx a cui faccio riferimento
    pub vout: u32,      // indice dell’output (0, 1, 2…)
}

impl PrevOut {
    pub fn new(txid: [u8; 32], vout: u32) -> Self {
        PrevOut { txid, vout }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockingCondition {
    P2PKH { pubkey_hash: [u8; 32] },
    P2WPKH { pubkey_hash: [u8; 32] },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptSigP2PKH {
    pub signature_plus_sighash: Vec<u8>,
    pub pubkey: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WitnessP2WPKH {
    pub items: [Vec<u8>; 2],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpendProof {
    LegacyP2PKH {
        script_sig: ScriptSigP2PKH,
        sighash_type: u8,
    },

    SegwitP2WPKH {
        witness: WitnessP2WPKH,
        sighash_type: u8,
        prev_utxo_amount: u64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TxOut {
    pub amount: u64,
    pub locking: LockingCondition,
}

impl TxOut {
    pub fn new_output(amount: u64, locking: LockingCondition) -> Self {
        TxOut { amount, locking }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TxIn {
    pub PrevOut: PrevOut,
    pub Sequence: u32,
    pub Unlock: SpendProof,
}

impl TxIn {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UTXO {
    pub map: HashMap<PrevOut, (u64, LockingCondition)>,
}

impl UTXO {
    pub fn new() -> Self {
        UTXO {
            map: HashMap::new(),
        }
    }

    pub fn push(&mut self, prev_out: PrevOut, amount: u64, locking: LockingCondition) {
        self.map.insert(prev_out, (amount, locking));
    }

    pub fn get(&self, prev_out: &PrevOut) -> Option<&(u64, LockingCondition)> {
        self.map.get(prev_out)
    }

    pub fn build_tx_id(&self, tx_out: TxOut) -> [u8; 32] {
        let mut hasher = SHA256::new();
        hasher.update(&tx_out.amount.to_le_bytes());
        if let LockingCondition::P2PKH { pubkey_hash } = tx_out.locking {
            hasher.update(&pubkey_hash);
        }
        hasher.finalize().into()
    }
}

pub struct Transaction {
    pub Version: u32,
    pub TxIn: TxIn,
    pub TxOut: TxOut,
    pub LockTime: u32,
}

impl Transaction {
    pub fn new(tx_in: TxIn, tx_out: TxOut, version: u32, lockTime: u32) -> Self {
        Transaction {
            TxIn: tx_in,
            TxOut: tx_out,
            Version: version,
            LockTime: lockTime,
        }
    }
    pub fn pubkey_hash(pubKey: &Vec<u8>) -> [u8; 32] {
        SHA256::hash_u8(&pubKey)
    }

    pub fn compute_digest(
        prev_out: &PrevOut,
        tx_out: &TxOut,
        version: u32,
        lock_time: u32,
    ) -> [u8; 32] {
        let mut hasher = SHA256::new();

        hasher.update(&version.to_le_bytes());
        hasher.update(&prev_out.txid);
        hasher.update(&prev_out.vout.to_le_bytes());
        hasher.update(&tx_out.amount.to_le_bytes());

        if let LockingCondition::P2PKH { pubkey_hash } = tx_out.locking {
            hasher.update(&pubkey_hash);
        }

        hasher.update(&lock_time.to_le_bytes());

        hasher.finalize().into()
    }
}

#[cfg(test)]
mod tests {
    use std::result;

    use secp256k1::Secp256k1;

    use crate::{
        cryptography::traits::signature_trait::SignatureScheme,
        transactions::traits::transaction_trait::OutputTx,
    };

    use super::*;

    fn account_alice() -> (PublicKey, SecretKey) {
        let secp = Secp256k1::new();
        let secret = SecretKey::from_slice(&[1u8; 32]).unwrap();
        let public = PublicKey::from_secret_key(&secp, &secret);
        (public, secret)
    }

    fn account_bob() -> (PublicKey, SecretKey) {
        let secp = Secp256k1::new();
        let secret = SecretKey::from_slice(&[2u8; 32]).unwrap();
        let public = PublicKey::from_secret_key(&secp, &secret);
        (public, secret)
    }

    #[test]
    fn create_output_p2pkh() {
        let (public_key_bob, _) = account_bob();
        let locking = LockingCondition::P2PKH {
            pubkey_hash: Transaction::pubkey_hash(&public_key_bob.serialize().to_vec()),
        };
        TxOut::new_output(54, locking);
    }

    fn create_output_p2pkh_helper() -> TxOut {
        let (public_key_bob, _) = account_bob();
        let locking = LockingCondition::P2PKH {
            pubkey_hash: Transaction::pubkey_hash(&public_key_bob.serialize().to_vec()),
        };
        TxOut::new_output(54, locking)
    }

    #[test]
    fn create_output_p2wpkh() {
        let (public_key_bob, _) = account_bob();
        let locking = LockingCondition::P2WPKH {
            pubkey_hash: Transaction::pubkey_hash(&public_key_bob.serialize().to_vec()),
        };
        TxOut::new_output(54, locking);
    }

    fn create_output_p2wpkh_helper() -> TxOut {
        let (public_key_bob, _) = account_bob();
        let locking = LockingCondition::P2WPKH {
            pubkey_hash: Transaction::pubkey_hash(&public_key_bob.serialize().to_vec()),
        };
        TxOut::new_output(54, locking)
    }

    #[test]
    fn insert_output_p2pkh() {
        let output_for_bob = create_output_p2pkh_helper();
        let mut new_utxo = UTXO::new(); // Container 
        let tx_id = new_utxo.build_tx_id(output_for_bob); //fake_txid
        let new_prevOut = PrevOut::new(tx_id, 0);
        new_utxo.push(new_prevOut, output_for_bob.amount, output_for_bob.locking);
    }

    fn insert_output_p2pkh_helper() -> (PrevOut, UTXO, TxOut) {
        let output_for_bob = create_output_p2pkh_helper();
        let mut new_utxo = UTXO::new(); // Container 
        let tx_id = new_utxo.build_tx_id(output_for_bob); //fake_txid
        let new_prevOut = PrevOut::new(tx_id, 0);
        new_utxo.push(new_prevOut, output_for_bob.amount, output_for_bob.locking);
        (new_prevOut, new_utxo, output_for_bob)
    }

    #[test]
    fn create_input() {
        let (public_key_bob, secret_key_bob) = account_bob();
        let (prev_out, setUtxo, output_for_bob) = insert_output_p2pkh_helper();
        let output = setUtxo.get(&prev_out).unwrap();
        let digest = Transaction::compute_digest(&prev_out, &output_for_bob, 0x01, 0x00);
        let sign_digest = SECP256K1::sign(&digest, secret_key_bob);
        let tx_in = TxIn {
            PrevOut: prev_out,
            Sequence: 0xFFFF_FFFF,
            Unlock: SpendProof::LegacyP2PKH {
                script_sig: ScriptSigP2PKH {
                    signature_plus_sighash: sign_digest.serialize_der().to_vec(),
                    pubkey: public_key_bob.serialize().to_vec(),
                },
                sighash_type: 0x01, //SONO RESPONSABILE DI TUTTA LA TRANSAZIONE
            },
        };

        let tx = Transaction::new(tx_in, output_for_bob, 0x01, 0x00);

        let verify = SECP256K1::verify(&digest, &sign_digest, &public_key_bob);
        assert_eq!(verify, true);
    }
}
