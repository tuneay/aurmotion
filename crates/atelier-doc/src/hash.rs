//! The state hash (`spec/05` §1).

use std::fmt;

/// The BLAKE3 `derive_key` context of the state hash, exactly as `spec/05` §1 writes it.
pub const STATE_HASH_CONTEXT: &str = "atelier 2026-10-23 intent document state hash v1";

/// The identity of a document state: BLAKE3 `derive_key` over its canonical bytes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StateHash(pub [u8; 32]);

impl StateHash {
    /// The hash of canonical bytes.
    #[must_use]
    pub fn of(canonical: &[u8]) -> StateHash {
        StateHash(blake3::derive_key(STATE_HASH_CONTEXT, canonical))
    }

    /// 64 lowercase hex characters.
    #[must_use]
    pub fn to_hex(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for StateHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for b in self.0 {
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for StateHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StateHash({self})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// BLAKE3's official vectors: input byte i is `i % 251`.
    fn input(len: usize) -> Vec<u8> {
        (0..len).map(|i| u8::try_from(i % 251).unwrap()).collect()
    }

    #[test]
    fn derive_key_matches_the_official_test_vectors() {
        const CONTEXT: &str = "BLAKE3 2019-12-27 16:29:52 test vectors context";
        let cases = [
            (
                0,
                "2cc39783c223154fea8dfb7c1b1660f2ac2dcbd1c1de8277b0b0dd39b7e50d7d",
            ),
            (
                1,
                "b3e2e340a117a499c6cf2398a19ee0d29cca2bb7404c73063382693bf66cb06c",
            ),
            (
                1023,
                "74a16c1c3d44368a86e1ca6df64be6a2f64cce8f09220787450722d85725dea5",
            ),
        ];
        for (len, hex) in cases {
            assert_eq!(
                StateHash(blake3::derive_key(CONTEXT, &input(len))).to_hex(),
                hex
            );
        }
    }

    #[test]
    fn the_context_separates_states_from_assets() {
        let bytes = br#"{"schema":1}"#;
        assert_ne!(StateHash::of(bytes).0, *blake3::hash(bytes).as_bytes());
    }
}
