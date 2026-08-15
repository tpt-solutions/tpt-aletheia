//! Universally-unique identifiers.
//!
//! Ids are generated from a monotonic per-process counter combined with a fixed
//! process seed, guaranteeing uniqueness within a single runtime without any
//! allocation or RNG dependency (and thus `no_std` compatibility).

use core::sync::atomic::{AtomicU64, Ordering};

/// A 128-bit unique identifier.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Uuid(u128);

impl Uuid {
    /// The process-unique seed. On `std` platforms it is mixed with the wall-clock
    /// time so that ids generated in different process runs do not collide with
    /// persisted entities from a previous run. In a `no_std` build (where the
    /// substrate is not persisted) a fixed basis keeps ids reproducible within a
    /// single runtime; uniqueness comes from the monotonic counter.
    fn seed() -> u64 {
        #[cfg(feature = "std")]
        {
            use std::time::SystemTime;
            let nanos = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x9E37_79B9_7F4A_7C15);
            nanos ^ 0x9E37_79B9_7F4A_7C15
        }
        #[cfg(not(feature = "std"))]
        {
            0x9E37_79B9_7F4A_7C15
        }
    }

    /// Generate a new unique id.
    pub fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let high = (Self::seed() ^ (seq << 13)) as u128;
        let low = seq as u128;
        Uuid((high << 64) | low)
    }

    /// Construct from raw bits (used when replaying a persisted entity).
    pub const fn from_u128(v: u128) -> Self {
        Uuid(v)
    }

    /// View as raw bits (used when persisting).
    pub const fn as_u128(self) -> u128 {
        self.0
    }
}

impl Default for Uuid {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "std")]
impl core::fmt::Display for Uuid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let v = self.0;
        write!(
            f,
            "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
            (v >> 96) as u32,
            (v >> 80) as u16,
            (v >> 64) as u16,
            (v >> 48) as u16,
            v & 0x0000_FFFF_FFFF_FFFF_FFFF
        )
    }
}
