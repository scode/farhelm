//! Microphone capture belongs to the desktop host. The GUI owns the gesture,
//! the audio format, and the decision to turn a recording into an attachment.
//! A device switch ends one capture and starts another within the same prompt.
//!
//! [`controller`] turns gestures into captures. [`recordings`] owns what was said until it's delivered or thrown away,
//! and [`files`] is its private copy on disk. [`overlay`] draws the recording pill and the bar of a kept recording.

pub(crate) mod controller;
pub(crate) mod files;
pub(crate) mod notice;
pub(crate) mod overlay;
pub(crate) mod recordings;

use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::notices::{self, Notice};
use gpui::{App, Global, ModifiersChangedEvent, NativeKeyIdentity};

/// All inputs deliver signed mono samples at this rate. Otherwise a device
/// switch would require resampling before the segments could share a WAV.
pub const SAMPLE_RATE: u32 = 16_000;

/// Ten minutes of audio, independent of time spent waiting for permission or
/// for an input to open.
pub const MAX_SAMPLES: usize = SAMPLE_RATE as usize * 60 * 10;

/// Keep the raw device name (R-07RYQ). Select by UID because names can change or coincide.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputDevice {
    pub uid: String,
    pub name: String,
    /// The system default at enumeration time. If unknown, no input is marked.
    pub default: bool,
}

/// Cancelling a capture drops its receiver immediately. The user still
/// needs to know if the device may be live, even after a session reset.
pub struct VoiceEvents {
    capture: async_channel::Sender<VoiceEvent>,
    warnings: Option<async_channel::Sender<i32>>,
}

impl VoiceEvents {
    /// Even a late binding or readiness report belongs only to this capture.
    pub fn try_send(
        &self,
        event: VoiceEvent,
    ) -> Result<(), async_channel::TrySendError<VoiceEvent>> {
        self.capture.try_send(event)
    }

    /// A cancelled capture cannot deliver samples to a later recording.
    pub fn is_closed(&self) -> bool {
        self.capture.is_closed()
    }

    /// Report failed disposal even if cancellation races with the worker's
    /// last send. One pending warning suffices since the remedy is the same.
    pub fn shutdown_failed(&self, status: i32) {
        tracing::warn!(status, "could not dispose microphone queue");
        if let Some(warnings) = &self.warnings {
            let _ = warnings.try_send(status);
        }
    }
}

/// The worker must be able to report readiness, audio and completion without
/// blocking on the GUI, or losing any of it while the GUI is busy. The
/// ten-minute limit already bounds what can pile up here.
pub fn events(cx: &App) -> (VoiceEvents, async_channel::Receiver<VoiceEvent>) {
    let (capture, rx) = async_channel::unbounded();
    let warnings = crate::bootstrap::installed::<Recorder>(cx)
        .and_then(|slot| slot.warnings.as_ref())
        .map(|warnings| warnings.sender.clone());
    (VoiceEvents { capture, warnings }, rx)
}

/// Only a nonempty audio buffer makes a microphone ready. An open request
/// can fail or be stopped before that happens.
pub enum VoiceEvent {
    /// The raw name of the input opened for System Default. None clears
    /// the provisional name if the recorder couldn't read the bound one.
    /// This says nothing about whether any audio has arrived.
    Bound(Option<String>),
    Ready,
    /// Audio since the last delivery, about every 100 ms while recording.
    /// A microphone failure preserves these. Quit or a crash can lose what isn't saved yet.
    Samples(Vec<i16>),
    /// `samples` is only what [VoiceEvent::Samples] hasn't delivered yet.
    /// A stop during opening can return none at all. A device switch may
    /// continue from there, but an empty prompt has nothing to upload.
    Finished {
        samples: Vec<i16>,
        capped: bool,
    },
    /// Deliver any audio still held as [VoiceEvent::Samples] first. The
    /// message says what to do about the microphone, not what happened to
    /// the recording, which only the GUI knows.
    Failed(String),
}

/// Dropping the handle cancels capture, including a pending permission request.
/// Collect queued audio before dropping the receiver on interruption. Cancel discards it.
pub trait Recording {
    /// Ask for the last samples and keep the handle alive until Finished or Failed.
    fn stop(&self);
}

/// The desktop supplies the native implementation. Tests can deliver the
/// same events in process without a microphone, permission prompt or timer.
pub trait VoiceRecorder {
    /// Enumerate current inputs on demand so newly connected devices appear.
    fn devices(&self) -> Result<Vec<InputDevice>, String>;

    /// None follows the system default. Report [VoiceEvent::Bound] when
    /// opening that input succeeds. A missing pinned UID must fail.
    /// `remaining` is the prompt's sample budget after any earlier devices.
    /// Success means opening has started. Wait for [VoiceEvent::Ready] before
    /// telling the user to speak.
    ///
    /// Starting again cuts off an unfinished capture. To get its last samples
    /// across a device switch, stop and wait for [VoiceEvent::Finished]
    /// first. A channel closing without a terminal event means capture failed.
    fn start(
        &self,
        uid: Option<String>,
        remaining: usize,
        level: Level,
        events: VoiceEvents,
    ) -> Result<Box<dyn Recording>, String>;

    /// Stop without waiting for teardown. Only what reached disk is
    /// saved, and the next start offers it. GPUI may exit without
    /// dropping the recording handle and gives all quit handlers 200 ms total.
    fn quit(&self);
}

/// Bare GUI tests install no native backend. The desktop supplies one even
/// on an unsupported platform, so it can explain why capture is unavailable.
#[derive(Default)]
pub(crate) struct Recorder {
    backend: Option<Rc<dyn VoiceRecorder>>,
    warnings: Option<ShutdownWarnings>,
}

/// Own the listener alongside the backend. It can post a banner but has
/// no handle to any controller, recording or attachment queue.
struct ShutdownWarnings {
    sender: async_channel::Sender<i32>,
    _listener: gpui::Task<()>,
}

impl ShutdownWarnings {
    /// The listener starts at installation so a slow shutdown never has
    /// to wait for the next interaction with the microphone.
    fn new(cx: &mut App) -> Self {
        let (sender, rx) = async_channel::bounded(1);
        let listener = cx.spawn(async move |cx| {
            while let Ok(status) = rx.recv().await {
                cx.update(|cx| {
                    let message = format!(
                        "Couldn’t confirm the microphone stopped (macOS error {status}). Quit and reopen Farhelm."
                    );
                    notices::post(Notice::VoiceInputFailed(message.into()), cx);
                });
            }
        });
        Self {
            sender,
            _listener: listener,
        }
    }
}

impl Global for Recorder {}

/// Bootstrap replaces the empty slot before opening a window. Tests can
/// supply a fake here after installing the same app-wide state.
pub(crate) fn install(recorder: Rc<dyn VoiceRecorder>, cx: &mut App) {
    let warnings = ShutdownWarnings::new(cx);
    cx.set_global(Recorder {
        backend: Some(recorder),
        warnings: Some(warnings),
    });
}

/// The backend outlives UI sessions. A recording handle belongs to the
/// session that started it and should never be kept here.
pub fn recorder(cx: &App) -> Option<Rc<dyn VoiceRecorder>> {
    crate::bootstrap::installed::<Recorder>(cx)?.backend.clone()
}

/// Latest normalized RMS, shared by the audio callback and the GUI ticker.
/// This sample carries no ordering information about readiness or completion,
/// so the atomic needs no synchronization with any other memory.
#[derive(Clone, Default)]
pub struct Level(Arc<AtomicU32>);

impl Level {
    /// Publish in place without allocating or scheduling a redraw. Square
    /// after widening so full-scale negative samples can't overflow.
    pub fn publish(&self, samples: &[i16]) {
        let energy: f64 = samples.iter().map(|&s| f64::from(s).powi(2)).sum();
        let rms = (energy / samples.len().max(1) as f64).sqrt() / 32768.;
        self.0.store((rms as f32).to_bits(), Ordering::Relaxed);
    }

    /// Silence and a newly opened stream both read as zero.
    pub fn read(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

/// Length of the audio the WAV will contain, in whole milliseconds.
/// Count the joined samples once so switching inputs adds no time and
/// loses no fractional milliseconds between segments.
fn wav_duration_ms(sample_count: usize) -> u64 {
    sample_count.min(MAX_SAMPLES) as u64 * 1_000 / u64::from(SAMPLE_RATE)
}

/// Frame the captured PCM once after joining all devices' samples. The cap
/// also keeps both RIFF sizes well within their 32-bit fields.
pub fn wav(samples: &[i16]) -> Vec<u8> {
    let samples = &samples[..samples.len().min(MAX_SAMPLES)];
    let data_bytes = samples.len() as u32 * 2;
    let mut bytes = Vec::with_capacity(44 + data_bytes as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(2 * SAMPLE_RATE).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes()); // bytes per frame
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

/// A press can start capture immediately, but only a clean release can
/// complete a binding in Settings or finish a hold-to-talk gesture.
#[derive(Debug, Eq, PartialEq)]
pub enum ModifierEdge {
    Pressed(&'static str),
    Released(&'static str),
    Cancelled,
    None,
}

/// Observe every modifier change, including those after a combo cancelled
/// the candidate. Reset on focus loss, where a release can go to another app.
#[derive(Default)]
pub struct ModifierTracker {
    held: bool,
    candidate: Option<&'static str>,
}

impl ModifierTracker {
    /// Tests of missed releases need to know whether the press reached us.
    #[cfg(test)]
    pub(crate) fn held(&self) -> bool {
        self.held
    }

    /// A key held when the window became active has no press here. Even
    /// if the next event identifies its side, wait for all keys to come up.
    pub(crate) fn at_activation(flags: gpui::Modifiers) -> Self {
        Self {
            held: flags.modified(),
            candidate: None,
        }
    }

    /// True disqualifies a lone modifier. The caller knows whether
    /// that gesture still owns a recording and can consume the key.
    pub fn key_down(&mut self) -> bool {
        self.candidate.take().is_some()
    }

    /// Aggregate modifier flags lose the distinction between e.g. both Option
    /// keys. A second change while still modified disqualifies the whole chord
    /// until all modifiers are up, even if the flags look unchanged.
    pub fn changed(&mut self, event: &ModifiersChangedEvent) -> ModifierEdge {
        let flags = event.modifiers;
        let was_held = self.held;
        self.held = flags.modified();
        let (side, down) = match event.native_key {
            Some(NativeKeyIdentity::Mac(54)) => ("right-command", flags.platform),
            Some(NativeKeyIdentity::Mac(55)) => ("left-command", flags.platform),
            Some(NativeKeyIdentity::Mac(56)) => ("left-shift", flags.shift),
            Some(NativeKeyIdentity::Mac(58)) => ("left-option", flags.alt),
            Some(NativeKeyIdentity::Mac(59)) => ("left-control", flags.control),
            Some(NativeKeyIdentity::Mac(60)) => ("right-shift", flags.shift),
            Some(NativeKeyIdentity::Mac(61)) => ("right-option", flags.alt),
            Some(NativeKeyIdentity::Mac(62)) => ("right-control", flags.control),
            _ => {
                return if self.key_down() {
                    ModifierEdge::Cancelled
                } else {
                    ModifierEdge::None
                };
            }
        };
        if let Some(candidate) = self.candidate.take() {
            return if !self.held && candidate == side {
                ModifierEdge::Released(side)
            } else {
                ModifierEdge::Cancelled
            };
        }
        if !was_held && down && flags.number_of_modifiers() == 1 {
            self.candidate = Some(side);
            return ModifierEdge::Pressed(side);
        }
        ModifierEdge::None
    }
}

#[cfg(test)]
mod tests;
