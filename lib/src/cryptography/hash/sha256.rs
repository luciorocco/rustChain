use crate::cryptography::traits::hash_trait::Hasher;
use sha2::{Digest, Sha256};

#[derive(Clone, Debug)]
pub struct SHA256 {
    hasher: Sha256,
}

impl Hasher for SHA256 {
    type Hash = [u8; 32];

    fn new() -> Self {
        Self {
            hasher: Sha256::new(),
        }
    }

    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn finalize(self) -> Self::Hash {
        self.hasher.finalize().into()
    }
}

#[cfg(test)]
mod tests {

    use crate::cryptography::traits::hash_trait::Hasher;

    use super::*;

    #[test]

    fn it_works_u8() {
        let val_u8 = b"hello world";
        let mut crypto_function = SHA256::new();
        crypto_function.update(val_u8);
        let result = crypto_function.finalize();
        assert_eq!(result.len(), 32);
    }
}
