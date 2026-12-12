//! Voice memos in the browser: the recorder of the desktop (`crate::audio`) with the same
//! names, which reports that there is no microphone to record from.

use std::time::Duration;
use variance_engine::core::SheetId;

/// Error returned when recording cannot start.
#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    /// No microphone the application can record from.
    #[error("no microphone (audio input device) was found")]
    NoInputDevice,
}

/// A recording in progress (never, in the browser).
pub struct Recorder {
    /// Sheet the note would be attached to.
    pub sheet: SheetId,
}

#[expect(clippy::unused_self, reason = "the same methods as the desktop recorder it stands in for")]
impl Recorder {
    /// Starts recording.
    ///
    /// # Errors
    ///
    /// Always [`AudioError::NoInputDevice`] in the browser.
    pub fn start(_sheet: SheetId) -> Result<Self, AudioError> {
        Err(AudioError::NoInputDevice)
    }

    /// Time since the start.
    pub fn elapsed(&self) -> Duration {
        Duration::ZERO
    }

    /// Level of the last tenth of a second, from 0 to 1.
    pub fn level(&self) -> f32 {
        0.0
    }

    /// Stops the recording and returns it as a WAV file.
    pub fn stop(self) -> Vec<u8> {
        Vec::new()
    }
}
