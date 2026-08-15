//! A tiny fixed-capacity UTF-8 string for `no_std` diagnostics.

/// A stack-allocated, N-byte bounded string.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FixedString<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> FixedString<N> {
    pub const fn new() -> Self {
        FixedString {
            buf: [0u8; N],
            len: 0,
        }
    }

    /// Construct from a byte slice, truncating to capacity.
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let mut s = Self::new();
        let n = bytes.len().min(N);
        s.buf[..n].copy_from_slice(&bytes[..n]);
        s.len = n;
        s
    }

    /// Construct from a `&str` (must fit; truncated otherwise).
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        Self::from_bytes(s.as_bytes())
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        N
    }

    pub fn as_str_lossy(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

impl<const N: usize> Default for FixedString<N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "std")]
impl<const N: usize> core::fmt::Display for FixedString<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // Lossy: any non-ASCII byte is rendered as '?'.
        for &b in &self.buf[..self.len] {
            if b.is_ascii() {
                write!(f, "{}", b as char)?;
            } else {
                write!(f, "?")?;
            }
        }
        Ok(())
    }
}
