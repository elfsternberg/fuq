//! An enum to distinguish 64-bit from 128-bit tracking

use rustc_hash::FxHashSet;
use xxhash_rust::xxh3::{xxh3_128, xxh3_64};

/// Tracks which of the hashers to use: 64bit or 128-bit
pub enum First {
    Narrow(FxHashSet<u64>),
    Wide(FxHashSet<u128>),
}

impl First {
    pub fn new(use128: bool) -> Self {
        if use128 {
            Self::Wide(FxHashSet::default())
        } else {
            Self::Narrow(FxHashSet::default())
        }
    }

    pub fn first(&mut self, v: &[u8]) -> bool {
        match self {
            Self::Wide(c) => c.insert(xxh3_128(v)),
            Self::Narrow(c) => c.insert(xxh3_64(v)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum64() {
        let mut hasher = First::new(false);
        assert!(hasher.first("foo".as_bytes()));
        assert!(hasher.first("bar".as_bytes()));
        assert!(!hasher.first("foo".as_bytes()));
    }

    #[test]
    fn enum128() {
        let mut hasher = First::new(true);
        assert!(hasher.first("foo".as_bytes()));
        assert!(hasher.first("bar".as_bytes()));
        assert!(!hasher.first("foo".as_bytes()));
    }
}
