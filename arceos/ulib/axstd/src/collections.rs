#![cfg(feature = "alloc")]

use core::hash::{Hash, Hasher};

use crate::vec::Vec;

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

struct FnvHasher {
    state: u64,
}

impl FnvHasher {
    fn new() -> Self {
        Self {
            state: FNV_OFFSET_BASIS,
        }
    }
}

impl Hasher for FnvHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.state ^= byte as u64;
            self.state = self.state.wrapping_mul(FNV_PRIME);
        }
    }

    fn finish(&self) -> u64 {
        let mut h = self.state;
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^= h >> 33;
        h
    }
}

fn hash_of<Q: Hash + ?Sized>(key: &Q) -> u64 {
    let mut hasher = FnvHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}

pub struct HashMap<K, V> {
    buckets: Vec<Vec<(K, V)>>,
    len: usize,
}

impl<K: Hash + Eq, V> HashMap<K, V> {
    pub fn new() -> Self {
        Self {
            buckets: Vec::new(),
            len: 0,
        }
    }

    pub fn insert(&mut self, key: K, value: V) {
        if self.len + 1 > self.buckets.len() * 3 / 4 {
            let count = if self.buckets.is_empty() {
                8
            } else {
                self.buckets.len() * 2
            };
            self.resize(count);
        }

        let index = hash_of(&key) as usize & (self.buckets.len() - 1);
        for (k, v) in self.buckets[index].iter_mut() {
            if *k == key {
                *v = value;
                return;
            }
        }

        self.buckets[index].push((key, value));
        self.len += 1;
    }

    pub fn iter(&self) -> impl Iterator<Item = &(K, V)> {
        self.buckets.iter().flat_map(|bucket| bucket.iter())
    }

    fn resize(&mut self, count: usize) {
        let mut buckets: Vec<Vec<(K, V)>> = Vec::new();
        buckets.reserve(count);
        for _ in 0..count {
            buckets.push(Vec::new());
        }

        for bucket in core::mem::take(&mut self.buckets) {
            for (key, value) in bucket {
                let index = hash_of(&key) as usize & (count - 1);
                buckets[index].push((key, value));
            }
        }

        self.buckets = buckets;
    }
}
