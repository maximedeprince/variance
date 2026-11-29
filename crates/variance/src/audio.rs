//! Voice memos: recording from the default input device (microphone) into a WAV file.
//!
//! The input stream lives on a thread of its own (some audio back ends need their own COM
//! apartment on Windows, which the window's thread already set up for drag and drop); the
//! samples are gathered as 16-bit mono and written as a standard PCM WAV file.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use variance_engine::core::SheetId;

/// Error returned when opening or starting the audio input device fails.
#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    /// The recording thread did not report readiness within the startup timeout.
    #[error("the audio input device does not answer")]
    Timeout,
    /// No default input device was reported by the operating system.
    #[error("no microphone (audio input device) was found")]
    NoInputDevice,
    /// The input device uses a sample format that the recorder does not convert.
    #[error("unsupported audio sample format ({0})")]
    UnsupportedFormat(cpal::SampleFormat),
    /// Querying the default input stream configuration failed.
    #[error("{0}")]
    DefaultConfig(#[from] cpal::DefaultStreamConfigError),
    /// Building the audio input stream failed.
    #[error("{0}")]
    BuildStream(#[from] cpal::BuildStreamError),
    /// Starting audio playback/capture failed.
    #[error("{0}")]
    PlayStream(#[from] cpal::PlayStreamError),
}

/// A recording in progress; dropping it stops the recording and discards it.
pub struct Recorder {
    /// Channel signalling the capture thread to stop and drop the stream.
    stop: mpsc::Sender<()>,
    /// Capture thread owning the `cpal::Stream`.
    thread: Option<std::thread::JoinHandle<()>>,
    /// Accumulated 16-bit mono PCM samples.
    samples: Arc<Mutex<Vec<i16>>>,
    /// Sample rate in Hertz reported by the input device.
    rate: u32,
    /// Instant at which the recording started.
    started: Instant,
    /// Sheet the note will be attached to.
    pub sheet: SheetId,
}

impl Recorder {
    /// Starts recording from the default input device of the system.
    ///
    /// # Errors
    ///
    /// Returns an [`AudioError`] if no input device is available, its sample format is
    /// unsupported, opening or starting the input stream fails, or the capture thread does not
    /// respond within ten seconds.
    pub fn start(sheet: SheetId) -> Result<Self, AudioError> {
        let samples = Arc::new(Mutex::new(Vec::new()));
        let sink = samples.clone();
        let (stop, stopped) = mpsc::channel::<()>();
        let (ready, is_ready) = mpsc::channel::<Result<u32, AudioError>>();
        let thread = std::thread::spawn(move || match open_stream(sink) {
            Ok((stream, rate)) => {
                let _ = ready.send(Ok(rate));
                // Records until asked to stop (or until the recorder is dropped).
                let _ = stopped.recv();
                drop(stream);
            }
            Err(e) => {
                let _ = ready.send(Err(e));
            }
        });
        let rate =
            is_ready.recv_timeout(Duration::from_secs(10)).map_err(|_| AudioError::Timeout)??;
        Ok(Self { stop, thread: Some(thread), samples, rate, started: Instant::now(), sheet })
    }

    /// Time since the start.
    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    /// Level of the last tenth of a second, from 0 to 1 (for a level meter).
    pub fn level(&self) -> f32 {
        let Ok(s) = self.samples.lock() else { return 0.0 };
        let tail = (self.rate as usize / 10).max(1);
        let peak = s.iter().rev().take(tail).map(|v| v.unsigned_abs()).max().unwrap_or(0);
        f32::from(peak) / 32767.0
    }

    /// Stops the recording and returns it as a WAV file.
    pub fn stop(mut self) -> Vec<u8> {
        self.finish();
        let samples = self.samples.lock().map(|s| s.clone()).unwrap_or_default();
        wav_mono16(&samples, self.rate)
    }

    /// Signals the capture thread to stop and waits for it to exit.
    fn finish(&mut self) {
        let _ = self.stop.send(());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.finish();
    }
}

/// Opens and starts the input stream of the default device, returning `(stream, sample_rate)`.
///
/// # Errors
///
/// Returns an [`AudioError`] if no default input device exists, its sample format is not
/// supported, or `cpal` fails to query, build, or start the stream.
fn open_stream(sink: Arc<Mutex<Vec<i16>>>) -> Result<(cpal::Stream, u32), AudioError> {
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or(AudioError::NoInputDevice)?;
    let supported = device.default_input_config()?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = usize::from(config.channels.max(1));
    let rate = config.sample_rate.0;
    let error = |e: cpal::StreamError| log_error(&e.to_string());
    let stream = match format {
        cpal::SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| push(&sink, data, channels, |v| v),
            error,
            None,
        ),
        cpal::SampleFormat::I16 => device.build_input_stream(
            &config,
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
                push(&sink, data, channels, |v| f32::from(v) / 32768.0);
            },
            error,
            None,
        ),
        cpal::SampleFormat::U16 => device.build_input_stream(
            &config,
            move |data: &[u16], _: &cpal::InputCallbackInfo| {
                push(&sink, data, channels, |v| (f32::from(v) - 32768.0) / 32768.0);
            },
            error,
            None,
        ),
        cpal::SampleFormat::I32 => device.build_input_stream(
            &config,
            move |data: &[i32], _: &cpal::InputCallbackInfo| {
                push(&sink, data, channels, |v| v as f32 / 2_147_483_648.0);
            },
            error,
            None,
        ),
        other => return Err(AudioError::UnsupportedFormat(other)),
    }?;
    stream.play()?;
    Ok((stream, rate))
}

/// Writes an audio-stream runtime error to the application log file.
fn log_error(message: &str) {
    crate::prefs_store::log(&format!("audio input: {message}"));
}

/// Mixes the channels of each frame and appends the 16-bit samples.
fn push<T: Copy>(sink: &Mutex<Vec<i16>>, data: &[T], channels: usize, to_f32: impl Fn(T) -> f32) {
    if let Ok(mut s) = sink.lock() {
        for frame in data.chunks(channels) {
            let v = frame.iter().map(|&x| to_f32(x)).sum::<f32>() / frame.len() as f32;
            s.push((v.clamp(-1.0, 1.0) * 32767.0).round() as i16);
        }
    }
}

/// A WAV file (RIFF, PCM, 16 bits, mono).
pub fn wav_mono16(samples: &[i16], rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // size of the format chunk
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes()); // bytes per second
    out.extend_from_slice(&2u16.to_le_bytes()); // bytes per frame
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_files_have_a_pcm_header() {
        let w = wav_mono16(&[0, 1000, -1000, 32767], 48_000);
        assert_eq!(w.len(), 44 + 8);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([w[4], w[5], w[6], w[7]]), 36 + 8);
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes([w[24], w[25], w[26], w[27]]), 48_000);
        assert_eq!(u32::from_le_bytes([w[28], w[29], w[30], w[31]]), 96_000);
        assert_eq!(&w[36..40], b"data");
        assert_eq!(i16::from_le_bytes([w[46], w[47]]), 1000);
        // Stereo frames are mixed to mono.
        let sink = Mutex::new(Vec::new());
        push(&sink, &[0.5_f32, -0.5, 1.0, 1.0], 2, |v| v);
        assert_eq!(*sink.lock().unwrap(), vec![0, 32767]);
    }
}
