//! Fabrication directives and hardware-axis vocabulary.

/// A kinematic axis controlled by the fabrication substrate.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
    /// Rotary axis A.
    A = 3,
    /// Rotary axis B.
    B = 4,
    /// Rotary axis C.
    C = 5,
}

impl Axis {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::X),
            1 => Some(Self::Y),
            2 => Some(Self::Z),
            3 => Some(Self::A),
            4 => Some(Self::B),
            5 => Some(Self::C),
            _ => None,
        }
    }
}

/// Identifier for a feedstock material known to the fabrication substrate.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct MaterialId(pub u16);

impl MaterialId {
    pub const fn new(id: u16) -> Self {
        MaterialId(id)
    }
}

/// A single atomic instruction for physical-reality manipulation.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FabricationDirective {
    MoveKinematicAxis {
        axis: Axis,
        position_mm: f64,
        velocity: f64,
    },
    ExtrudeMaterial {
        material_id: MaterialId,
        volume_ul: f64,
    },
    ApplyThermalCycle {
        target_celsius: f64,
        duration_ms: u64,
    },
    Halt(String16),
}

/// A bounded string payload for `Halt` reasons (no allocation on the hot path).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct String16(crate::text::FixedString<16>);

impl String16 {
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        String16(crate::text::FixedString::from_str(s))
    }
}

#[cfg(feature = "std")]
impl core::fmt::Display for String16 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}
