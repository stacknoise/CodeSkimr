//! A fast hasher for the sets and maps that the analysis of one file fills with keys that the code
//! under analysis cannot choose: node ids of the syntax tree, node kinds of the grammar and ids that
//! the scan hands out in order. The hasher has no key and is easy to invert, so a table whose keys
//! are texts from the analysed source (token texts, names) must keep the standard hasher: someone
//! could write many different tokens with one hash and make every lookup slow. The hashing was a
//! visible part of the time of a scan (one lookup per node).

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

use crate::consts::{FAST_HASH_FINISH_ROTATE, FAST_HASH_MULTIPLIER, FAST_HASH_ROTATE, WORD_BYTES};

/// Builds the hasher; a set or map made with it is created with `default()`.
pub(crate) type FastState = BuildHasherDefault<FastHasher>;
/// A hash map with the fast hasher.
pub(crate) type FastMap<K, V> = HashMap<K, V, FastState>;
/// A hash set with the fast hasher.
pub(crate) type FastSet<K> = HashSet<K, FastState>;

/// Mixes the words of a key with a rotation, a xor and a multiplication per word.
#[derive(Default, Clone, Copy)]
pub(crate) struct FastHasher {
    state: u64,
}

impl FastHasher {
    fn add(&mut self, word: u64) {
        self.state =
            (self.state.rotate_left(FAST_HASH_ROTATE) ^ word).wrapping_mul(FAST_HASH_MULTIPLIER);
    }
}

impl Hasher for FastHasher {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<WORD_BYTES>();
        for word in words {
            self.add(u64::from_le_bytes(*word));
        }
        let rest = rest.iter().fold(u64::default(), |word, byte| {
            (word << u8::BITS) | u64::from(*byte)
        });
        // The length keeps "a" and "\0a" apart.
        self.add(rest.wrapping_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX)));
    }

    fn write_u8(&mut self, value: u8) {
        self.add(u64::from(value));
    }

    fn write_u32(&mut self, value: u32) {
        self.add(u64::from(value));
    }

    fn write_u64(&mut self, value: u64) {
        self.add(value);
    }

    fn write_usize(&mut self, value: usize) {
        self.add(u64::try_from(value).unwrap_or(u64::MAX));
    }

    /// The high bits of the product are the well mixed ones; the table takes the low bits.
    fn finish(&self) -> u64 {
        self.state.rotate_left(FAST_HASH_FINISH_ROTATE)
    }
}

#[cfg(test)]
mod tests {
    use std::hash::BuildHasher;

    use super::{FastMap, FastSet, FastState};

    #[test]
    fn equal_keys_give_equal_hashes_and_other_keys_other_ones() {
        let state = FastState::default();
        assert_eq!(
            state.hash_one("line_comment"),
            state.hash_one("line_comment")
        );
        assert_ne!(
            state.hash_one("line_comment"),
            state.hash_one("block_comment")
        );
        assert_ne!(state.hash_one("a"), state.hash_one("a\0"));
        assert_ne!(state.hash_one("a"), state.hash_one("\0a"));
    }

    #[test]
    fn keys_that_are_multiples_of_eight_spread_over_the_low_bits() {
        let state = FastState::default();
        let slots: std::collections::HashSet<u64> = (1_usize..=64)
            .map(|id| state.hash_one(id * 8) & 0x3f)
            .collect();
        assert!(slots.len() > 32, "only {} of 64 slots used", slots.len());
    }

    #[test]
    fn a_set_and_a_map_work_with_texts_and_ids() {
        let mut kinds: FastSet<String> = FastSet::default();
        kinds.insert("comment".to_owned());
        assert!(kinds.contains("comment"));
        assert!(!kinds.contains("commen"));
        let mut counts: FastMap<usize, u32> = FastMap::default();
        *counts.entry(4096).or_default() += 1;
        *counts.entry(4096).or_default() += 1;
        assert_eq!(counts.get(&4096), Some(&2));
    }
}
