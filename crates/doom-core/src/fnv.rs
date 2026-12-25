//! FNV-1a, 64 bit: the hash used in every output line.

pub const INIT: u64 = 0xcbf2_9ce4_8422_2325;

pub fn fnv(mut h: u64, data: &[u8]) -> u64 {
    for &b in data {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_values() {
        assert_eq!(fnv(INIT, b""), INIT);
        assert_eq!(fnv(INIT, b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv(INIT, b"foobar"), 0x8594_4171_f739_67e8);
    }
}
