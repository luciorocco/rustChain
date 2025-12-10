use std::fmt::Debug;
use std::hash::Hash;

pub trait SignatureScheme {

    type PublicKey: Clone + Debug + Hash + Eq + PartialEq;
    type Address: Clone + Debug + Hash + Eq + PartialEq;
    type SecretKey: Clone + Debug  + Eq + PartialEq;
    type Signature: Clone + Debug + Hash + Eq + PartialEq; // messaggio firmato
    type Message: Clone + Debug + Hash + Eq + PartialEq;

    fn new() -> Self;

    fn generate_keys(&self) -> (Self::PublicKey, Self::SecretKey);

    fn sign(&self, message_bytes: &[u8], secret_key: Self::SecretKey) -> Self::Signature;

    fn verify(&self, message_bytes: &[u8], sign_message: &Self::Signature, public_key: &Self::PublicKey) -> bool;
    
    fn serialize(public_key: &Self::PublicKey) -> Vec<u8>;
    
    fn address(public_key: Self::PublicKey) -> Self::Address;
}