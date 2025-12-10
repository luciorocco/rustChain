pub mod sha256;

#[cfg(feature = "sha256")]
pub type DefaultHasher = sha256::SHA256;