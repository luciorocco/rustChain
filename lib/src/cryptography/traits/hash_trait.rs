use std::hash::Hash;
use std::fmt::Debug;
pub trait Hasher{
    type Hash:  Debug + Clone + Copy + Eq + PartialEq + Hash + AsRef<[u8]> ;
    //fn hash_u8(value: &[u8]) -> Self::Hash;
    fn new() -> Self;
    fn update(&mut self, data: &[u8]);
    fn finalize(self) -> Self::Hash;

}