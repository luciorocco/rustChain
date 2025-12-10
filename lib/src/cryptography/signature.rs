pub mod ecdsa_secp256k1;

#[cfg(feature = "secp256k1")]
pub type DefaulSignature = ecdsa_secp256k1::SECP256K1;