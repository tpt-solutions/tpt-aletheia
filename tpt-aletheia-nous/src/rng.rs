//! Deterministic, dependency-free PRNG (xoroshiro64*/128-style split mix).
//! Kept in `nous` so the search is reproducible from a seed (no external RNG).

/// A small, fast, seedable PRNG.
#[derive(Clone, Copy, Debug)]
pub struct Rng {
    s: u64,
}

impl Rng {
    /// Construct from a seed (non-zero state recommended).
    pub fn new(seed: u64) -> Self {
        Rng {
            s: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    /// Advance and return the next raw 64-bit value.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.s;
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_7333_C58D);
        z ^= z >> 31;
        self.s = x;
        z
    }

    /// Next f64 in `[0, 1)`.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Next f64 in `[lo, hi)`.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.next_f64() * (hi - lo)
    }

    /// True with probability `p`.
    pub fn chance(&mut self, p: f64) -> bool {
        self.next_f64() < p
    }

    /// Pick a random element.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let i = (self.next_u64() as usize) % items.len();
        &items[i]
    }
}
