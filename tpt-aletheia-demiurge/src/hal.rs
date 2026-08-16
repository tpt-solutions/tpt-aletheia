//! Hardware Abstraction Layer: trait plus simulated and real backends.
//!
//! The simulated backend drives an in-memory kinematic/thermal model; the real
//! backends (`RealHal` plus a [`Transport`]) translate the verified directive
//! stream into device-specific command frames for CNC mills, robotic arms, and
//! fluidic synthesis controllers (see §8 of the roadmap).

use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;
use tpt_aletheia_core::{Axis, FabricationDirective};

/// How a [`FabricationDirective`] is rendered into a device command frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameCodec {
    /// Human-debuggable `MOV`/`EXT`/`THC`/`HLT` frames (default, protocol-agnostic).
    Debug,
    /// RS-274 G-code for a CNC mill / 3D extruder (linear moves + extrusion + temp).
    Gcode,
    /// JSON-ish line frames for a 6-DOF robotic assembly arm.
    Robot,
    /// Pump/valve command frames for a fluidic chemical-synthesis controller.
    Fluidic,
}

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

/// Transport that writes each frame to a file (e.g. a ``.gcode``/``.nc`` part
/// program, a ``.jsonl`` arm program, or a ``.ctl`` fluidic script) for later
/// upload to real hardware. Streaming write so arbitrarily long programs fit in
/// bounded memory. (`std` only — requires an OS filesystem.)
#[cfg(feature = "std")]
pub struct FileTransport {
    file: std::fs::File,
}

#[cfg(feature = "std")]
impl FileTransport {
    /// Open (create/truncate) `path` for writing command frames.
    pub fn create(path: &str) -> std::io::Result<Self> {
        Ok(FileTransport {
            file: std::fs::File::create(path)?,
        })
    }
}

#[cfg(feature = "std")]
impl Transport for FileTransport {
    fn send(&mut self, frame: &[u8]) -> Result<(), HalError> {
        use std::io::Write;
        self.file
            .write_all(frame)
            .map_err(|_| HalError::HardwareFault)
    }
}

/// Transport that streams frames to stdout (useful for piping a generated program
/// directly to a device or a simulator). (`std` only.)
#[cfg(feature = "std")]
pub struct StdoutTransport;

#[cfg(feature = "std")]
impl Transport for StdoutTransport {
    fn send(&mut self, frame: &[u8]) -> Result<(), HalError> {
        use std::io::Write;
        std::io::stdout()
            .write_all(frame)
            .map_err(|_| HalError::HardwareFault)
    }
}

/// Encode a single directive into a human-debuggable command frame (CNC/G-code
/// style). A real backend would translate these into device-specific packets.
pub fn encode_directive(d: &FabricationDirective) -> Vec<u8> {
    encode_with(FrameCodec::Debug, d)
}

/// Render one directive into a device command frame for the given [`FrameCodec`].
pub fn encode_with(codec: FrameCodec, d: &FabricationDirective) -> Vec<u8> {
    match codec {
        FrameCodec::Debug => encode_debug(d),
        FrameCodec::Gcode => encode_gcode(d),
        FrameCodec::Robot => encode_robot(d),
        FrameCodec::Fluidic => encode_fluidic(d),
    }
}

fn axis_letter(axis: Axis) -> &'static str {
    match axis {
        Axis::X => "X",
        Axis::Y => "Y",
        Axis::Z => "Z",
        Axis::A => "A",
        Axis::B => "B",
        Axis::C => "C",
    }
}

fn encode_debug(d: &FabricationDirective) -> Vec<u8> {
    let s = match d {
        FabricationDirective::MoveKinematicAxis {
            axis,
            position_mm,
            velocity,
        } => {
            format!(
                "MOV {} {position_mm:.3} {velocity:.3}\n",
                axis_letter(*axis)
            )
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

/// RS-274 G-code (CNC mill / extruder): linear moves `G1`, extrusion on `E`,
/// hotend temperature on `M104 S`, program stop on `M0`.
fn encode_gcode(d: &FabricationDirective) -> Vec<u8> {
    let s = match d {
        FabricationDirective::MoveKinematicAxis {
            axis,
            position_mm,
            velocity,
        } => {
            let f = (velocity * 60.0) as i64; // mm/min from mm/s
            format!("G1 {}{position_mm:.3} F{f}\n", axis_letter(*axis))
        }
        FabricationDirective::ExtrudeMaterial {
            material_id,
            volume_ul,
        } => format!("G1 E{volume_ul:.3} ; material {}\n", material_id.0),
        FabricationDirective::ApplyThermalCycle {
            target_celsius,
            duration_ms: _,
        } => format!("M104 S{target_celsius:.1}\n"),
        FabricationDirective::Halt(reason) => format!("M0 ; {reason}\n"),
    };
    s.into_bytes()
}

/// 6-DOF robotic arm frames: one JSON object per line, mapping the directive to a
/// named joint action with its payload.
fn encode_robot(d: &FabricationDirective) -> Vec<u8> {
    let s = match d {
        FabricationDirective::MoveKinematicAxis {
            axis,
            position_mm,
            velocity,
        } => format!(
            "{{\"op\":\"move\",\"joint\":\"{}\",\"pos_mm\":{position_mm:.3},\"vel\":{velocity:.3}}}\n",
            axis_letter(*axis)
        ),
        FabricationDirective::ExtrudeMaterial {
            material_id,
            volume_ul,
        } => format!(
            "{{\"op\":\"dispense\",\"material\":{},\"volume_ul\":{volume_ul:.3}}}\n",
            material_id.0
        ),
        FabricationDirective::ApplyThermalCycle {
            target_celsius,
            duration_ms,
        } => format!(
            "{{\"op\":\"thermal\",\"target_c\":{target_celsius:.2},\"dur_ms\":{duration_ms}}}\n"
        ),
        FabricationDirective::Halt(reason) => format!("{{\"op\":\"halt\",\"reason\":\"{reason}\"}}\n"),
    };
    s.into_bytes()
}

/// Fluidic synthesis controller: pump/valve commands keyed by material channel.
fn encode_fluidic(d: &FabricationDirective) -> Vec<u8> {
    let s = match d {
        FabricationDirective::MoveKinematicAxis {
            axis,
            position_mm,
            velocity: _,
        } => format!("STAGE {} {position_mm:.3}\n", axis_letter(*axis)),
        FabricationDirective::ExtrudeMaterial {
            material_id,
            volume_ul,
        } => format!("PUMP {} {volume_ul:.3}\n", material_id.0),
        FabricationDirective::ApplyThermalCycle {
            target_celsius,
            duration_ms,
        } => format!("THERM {target_celsius:.2} {duration_ms}\n"),
        FabricationDirective::Halt(reason) => format!("STOP {reason}\n"),
    };
    s.into_bytes()
}

/// Real (CNC / robotic / fluidic) HAL backend.
///
/// Compiles the directive stream into device-specific command frames (selected by
/// [`FrameCodec`]) and transmits them via a [`Transport`]. The fabricated
/// structure and its verification guarantees are unchanged; only the execution
/// path differs from the simulated backend. A `NoopTransport` / `BufferTransport`
/// is used when no device is attached; a real serial/ethernet [`Transport`] is
/// wired here for deployment (see §8 of the roadmap).
pub struct RealHal {
    transport: Box<dyn Transport>,
    codec: FrameCodec,
}

impl RealHal {
    pub fn new<T: Transport + 'static>(transport: T) -> Self {
        RealHal {
            transport: Box::new(transport),
            codec: FrameCodec::Debug,
        }
    }

    /// Construct with an explicit frame codec (e.g. [`FrameCodec::Gcode`] for a
    /// CNC mill, [`FrameCodec::Robot`] for a 6-DOF arm, [`FrameCodec::Fluidic`]
    /// for a synthesis controller).
    pub fn with_codec<T: Transport + 'static>(transport: T, codec: FrameCodec) -> Self {
        RealHal {
            transport: Box::new(transport),
            codec,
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
            self.transport.send(&encode_with(self.codec, d))?;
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
