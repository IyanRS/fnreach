//! Stable hashing. `std`'s default hasher is not guaranteed stable across
//! Rust versions, and these hashes are persisted in the lock file.

pub fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

pub fn hex(h: u64) -> String {
    format!("{h:016x}")
}

pub fn hash_str(s: &str) -> String {
    hex(fnv(s))
}
