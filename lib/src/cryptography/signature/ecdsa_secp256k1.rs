use secp256k1::rand;
use secp256k1::{Message, PublicKey, Secp256k1, SecretKey, ecdsa::Signature, All};

use crate::cryptography::traits::hash_trait::Hasher;
use crate::cryptography::hash::DefaultHasher;
use crate::cryptography::traits::signature_trait;

#[derive(Clone, Debug)]
pub struct SECP256K1{
    algorithm : Secp256k1<All>
}

impl SECP256K1 {
    pub fn create_message<H>(hash_msg: H::Hash) -> Message 
    where 
        H: Hasher,
        H::Hash: Into<[u8; 32]>
    {
        Message::from_digest(hash_msg.into())
    }

    pub fn hash_digest_bytes<H: Hasher>(digest_bytes: &[u8]) -> H::Hash {
        let mut crypto_func = H::new();
        crypto_func.update(digest_bytes);
        crypto_func.finalize()
    }
}

impl signature_trait::SignatureScheme for SECP256K1 {
    type PublicKey = PublicKey;
    type SecretKey = SecretKey;
    type Signature = Signature;
    type Message = Message;
    type Address = [u8; 20];

    fn new() -> self::SECP256K1{
        Self { algorithm: Secp256k1::new() }
    }

    fn generate_keys(&self) -> ( Self::PublicKey, Self::SecretKey) {
        let (secret_key, public_key) = self.algorithm.generate_keypair(&mut rand::rng());
        (public_key, secret_key)
    }

    fn sign(&self, message_bytes: &[u8], secret_key: Self::SecretKey) -> Self::Signature {
        let sha_msg = SECP256K1::hash_digest_bytes::<DefaultHasher>(message_bytes);
        self.algorithm.sign_ecdsa(SECP256K1::create_message::<DefaultHasher>(sha_msg), &secret_key)
    }

    fn verify(
        &self,
        message_bytes: &[u8],
        sign_message: &Self::Signature,
        public_key: &Self::PublicKey,
    ) -> bool {
        let secp = Secp256k1::new();
        secp.verify_ecdsa(
            SECP256K1::create_message::<DefaultHasher>(SECP256K1::hash_digest_bytes::<DefaultHasher>(message_bytes)),
            &sign_message,
            &public_key,
        )
        .is_ok()
    }

    fn address(public_key: Self::PublicKey) -> Self::Address {
        let slice = &public_key.serialize()[0..20]; 
        let addr: [u8; 20] = slice.try_into().unwrap(); 
        addr
    }
    
    fn serialize(public_key: &Self::PublicKey) -> Vec<u8> {
        public_key.serialize().to_vec().clone()
    }
}

#[cfg(test)]
mod tests {

    use crate::cryptography::traits::signature_trait::SignatureScheme;

    use super::*;

    #[test]

    fn it_works_rng() {
        let secp = SECP256K1::new();
        let (public_key, secret_key) = secp.generate_keys();

        let message = String::from("Ciao");

        let message_firmed = secp.sign(message.as_bytes(), secret_key);

        let verify_message = secp.verify(message.as_bytes(), &message_firmed, &public_key);

        assert_eq!(verify_message, true);
    }
}
