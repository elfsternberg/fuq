mod hasher;

use rustc_hash::FxHashSet;
use xxhash_rust::xxh3::{xxh3_64, xxh3_128};

pub trait Uniquely<T> {
    fn hash(v: &[u8]) -> T;

    pub fn check<S: AsRef<str>>(&mut self, s: S) -> bool {
        let bytes = s.as_bytes();
        let score = self.hash(bytes);
        if self.collection.contains(score) {
            return true;
        }

        self.collection.insert(score);
        false
    }
}

struct Uniquely64 {
    collection: FxHashSet<u64>
}

impl Uniquely<u64> for Uniquely64 {
    fn hash(v: &[u8]) -> u64 {
        xxh3_64(v)
    }

struct Uniquely128 {
    collection: FxHashSet<u128>
}

impl Uniquely<u128> for Uniquely128 {
    fn hash(v: &[u8]) -> u128 {
        xxh3_128(v)
    }
}
