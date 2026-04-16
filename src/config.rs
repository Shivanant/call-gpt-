/// Server configuration constants.

/// Address the server binds to.
pub const HOST: &str = "0.0.0.0";

/// Port the server listens on.
pub const PORT: u16 = 8765;

/// JPEG quality for screen frames (1-100). Lower = smaller + faster.
pub const CAPTURE_QUALITY: i32 = 40;

/// Target frames per second for streaming.
pub const CAPTURE_FPS: u32 = 15;

/// Scale factor for captured frames (0.5 = half resolution).
pub const CAPTURE_SCALE: f32 = 0.5;

/// Length of the pairing PIN.
pub const PIN_LENGTH: usize = 6;

/// How long a session token stays valid (hours).
pub const TOKEN_EXPIRY_HOURS: u64 = 24;
