//! Hardware Abstraction Layer: trait plus simulated and stub-real backends.

use tpt_aletheia_core::{Axis, FabricationDirective};

/// Errors surfaced by a HAL backend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HalError {
    /// The backend is a stub and not yet implemented.
    Unimplemented,
    /// A directive referenced an out-of-range parameter.
    InvalidDirective,
    /// The hardware reported a fault during execution.
    HardwareFault,
}

impl core::fmt::Display for HalError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            HalError::Unimplemented => write!(f, "HAL backend not implemented"),
            HalError::InvalidDirective => write!(f, "invalid fabrication directive"),
            HalError::HardwareFault => write!(f, "hardware fault during execution"),
        }
    }
}

/// Summary of a completed fabrication execution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExecutionReport {
    pub directives_executed: usize,
    pub peak_temperature_c: f64,
    pub total_extruded_ul: f64,
    pub final_position: [f64; 3],
}

/// The Hardware Abstraction Layer implemented by every fabrication substrate.
pub trait Hal {
    /// Execute a stream of fabrication directives, returning a report on success.
    fn execute(&mut self, directives: &[FabricationDirective])
        -> Result<ExecutionReport, HalError>;
}

/// Mutable hardware state tracked by the simulated backend.
#[derive(Clone, Copy, Debug, Default)]
pub struct HalState {
    pub position: [f64; 3],
    pub peak_temperature_c: f64,
    pub total_extruded_ul: f64,
}

/// Simulated HAL: deterministically "executes" directives against an in-memory
/// kinematic/thermal model. No real hardware required.
pub struct SimulatedHal {
    pub state: HalState,
}

impl SimulatedHal {
    pub fn new() -> Self {
        SimulatedHal {
            state: HalState::default(),
        }
    }
}

impl Default for SimulatedHal {
    fn default() -> Self {
        Self::new()
    }
}

impl Hal for SimulatedHal {
    fn execute(
        &mut self,
        directives: &[FabricationDirective],
    ) -> Result<ExecutionReport, HalError> {
        let mut executed = 0usize;
        for d in directives {
            match d {
                FabricationDirective::MoveKinematicAxis {
                    axis,
                    position_mm,
                    velocity,
                } => {
                    if !velocity.is_finite() || !position_mm.is_finite() {
                        return Err(HalError::InvalidDirective);
                    }
                    let i = match axis {
                        tpt_aletheia_core::Axis::X => 0,
                        tpt_aletheia_core::Axis::Y => 1,
                        tpt_aletheia_core::Axis::Z => 2,
                        _ => continue, // rotary axes ignored in this kinematic model
                    };
                    self.state.position[i] = *position_mm;
                    executed += 1;
                }
                FabricationDirective::ExtrudeMaterial {
                    material_id: _,
                    volume_ul,
                } => {
                    if !volume_ul.is_finite() || *volume_ul < 0.0 {
                        return Err(HalError::InvalidDirective);
                    }
                    self.state.total_extruded_ul += *volume_ul;
                    executed += 1;
                }
                FabricationDirective::ApplyThermalCycle {
                    target_celsius,
                    duration_ms: _,
                } => {
                    if !target_celsius.is_finite() {
                        return Err(HalError::InvalidDirective);
                    }
                    if *target_celsius > self.state.peak_temperature_c {
                        self.state.peak_temperature_c = *target_celsius;
                    }
                    executed += 1;
                }
                FabricationDirective::Halt(_) => {
                    executed += 1;
                    break;
                }
            }
        }
        Ok(ExecutionReport {
            directives_executed: executed,
            peak_temperature_c: self.state.peak_temperature_c,
            total_extruded_ul: self.state.total_extruded_ul,
            final_position: self.state.position,
        })
    }
}

/// A byte transport for fabricated command frames (serial / ethernet / CNC
/// controller). Real hardware backends implement this; the in-memory variants
/// below let the rest of the stack be exercised without a device attached.
pub trait Transport {
    /// Transmit one command frame. Implementations perform the actual I/O (e.g.
    /// write to a serial port) and surface hardware faults as [`HalError`].
    fn send(&mut self, frame: &[u8]) -> Result<(), HalError>;
}

/// Transport that discards frames (no hardware attached).
pub struct NoopTransport;

impl Transport for NoopTransport {
    fn send(&mut self, _frame: &[u8]) -> Result<(), HalError> {
        Ok(())
    }
}

/// Transport that buffers frames in memory (tests, logging, replay).
pub struct BufferTransport {
    pub frames: Vec<Vec<u8>>,
}

impl BufferTransport {
    pub fn new() -> Self {
        BufferTransport { frames: Vec::new() }
    }
}

impl Transport for BufferTransport {
    fn send(&mut self, frame: &[u8]) -> Result<(), HalError> {
        self.frames.push(frame.to_vec());
        Ok(())
    }
}

impl Default for BufferTransport {
    fn default() -> Self {
        Self::new()
    }
}

/// Encode a single directive into a human-debuggable command frame (CNC/G-code
/// style). A real backend would translate these into device-specific packets.
pub fn encode_directive(d: &FabricationDirective) -> Vec<u8> {
    let s = match d {
        FabricationDirective::MoveKinematicAxis {
            axis,
            position_mm,
            velocity,
        } => {
            let a = match axis {
                Axis::X => "X",
                Axis::Y => "Y",
                Axis::Z => "Z",
                Axis::A => "A",
                Axis::B => "B",
                Axis::C => "C",
            };
            format!("MOV {a} {position_mm:.3} {velocity:.3}\n")
        }
        FabricationDirective::ExtrudeMaterial {
            material_id,
            volume_ul,
        } => format!("EXT {} {volume_ul:.3}\n", material_id.0),
        FabricationDirective::ApplyThermalCycle {
            target_celsius,
            duration_ms,
        } => format!("THC {target_celsius:.2} {duration_ms}\n"),
        FabricationDirective::Halt(reason) => format!("HLT {reason}\n"),
    };
    s.into_bytes()
}

/// Real (CNC / robotic / fluidic) HAL backend.
///
/// Compiles the directive stream into command frames and transmits them via a
/// [`Transport`]. The fabricated structure and its verification guarantees are
/// unchanged; only the execution path differs from the simulated backend. A
/// `NoopTransport` (or `BufferTransport`) is used when no device is attached; a
/// real serial/ethernet transport would be wired here (see §8 of the roadmap).
pub struct RealHal {
    transport: Box<dyn Transport>,
}

impl RealHal {
    pub fn new<T: Transport + 'static>(transport: T) -> Self {
        RealHal {
            transport: Box::new(transport),
        }
    }
}

impl Hal for RealHal {
    fn execute(
        &mut self,
        directives: &[FabricationDirective],
    ) -> Result<ExecutionReport, HalError> {
        let mut state = HalState::default();
        let mut executed = 0usize;
        for d in directives {
            self.transport.send(&encode_directive(d))?;
            match d {
                FabricationDirective::MoveKinematicAxis {
                    axis,
                    position_mm,
                    velocity,
                } => {
                    if !velocity.is_finite() || !position_mm.is_finite() {
                        return Err(HalError::InvalidDirective);
                    }
                    let i = match axis {
                        Axis::X => 0,
                        Axis::Y => 1,
                        Axis::Z => 2,
                        _ => continue,
                    };
                    state.position[i] = *position_mm;
                    executed += 1;
                }
                FabricationDirective::ExtrudeMaterial { volume_ul, .. } => {
                    if !volume_ul.is_finite() || *volume_ul < 0.0 {
                        return Err(HalError::InvalidDirective);
                    }
                    state.total_extruded_ul += *volume_ul;
                    executed += 1;
                }
                FabricationDirective::ApplyThermalCycle { target_celsius, .. } => {
                    if !target_celsius.is_finite() {
                        return Err(HalError::InvalidDirective);
                    }
                    if *target_celsius > state.peak_temperature_c {
                        state.peak_temperature_c = *target_celsius;
                    }
                    executed += 1;
                }
                FabricationDirective::Halt(_) => {
                    executed += 1;
                    break;
                }
            }
        }
        Ok(ExecutionReport {
            directives_executed: executed,
            peak_temperature_c: state.peak_temperature_c,
            total_extruded_ul: state.total_extruded_ul,
            final_position: state.position,
        })
    }
}
