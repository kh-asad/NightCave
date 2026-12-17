//! Talks to the two devices over their vendor HID channels.
//!
//! Rules this crate keeps:
//! - settings are read from the device first, and a write only changes the bytes it means to;
//! - every write is acknowledged or read back before it counts as done;
//! - no firmware commands exist here, on purpose.

pub use hidapi::HidApi;

pub mod bluetooth;
pub mod keyboard;
pub mod mouse;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// Receiver (or cable) not plugged in.
    Absent,
    /// Receiver present, device not answering.
    Asleep,
    /// The value isn't one the device accepts.
    Invalid(String),
    /// Anything else, in words.
    Failed(String),
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fault::Absent => f.write_str("Not connected."),
            Fault::Asleep => f.write_str("Not responding. It may be asleep."),
            Fault::Invalid(m) | Fault::Failed(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for Fault {}

impl From<hidapi::HidError> for Fault {
    fn from(e: hidapi::HidError) -> Self {
        Fault::Failed(format!("Connection lost ({e})."))
    }
}

pub type Result<T> = std::result::Result<T, Fault>;

pub(crate) fn sum8(b: &[u8]) -> u8 {
    b.iter().fold(0, |a, &x| a.wrapping_add(x))
}
