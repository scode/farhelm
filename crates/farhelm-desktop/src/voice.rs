//! Platform microphone capture. Only an explicit start opens hardware or requests
//! permission. Each start gets a thread with its own Core Foundation run loop so
//! even a slow device open or synchronous AudioQueue disposal can't hold up Quit.

use std::rc::Rc;

use farhelm_gui::voice::{InputDevice, Level, Recording, VoiceEvents, VoiceRecorder};

/// The desktop supplies the same interface on both platforms. This also gives
/// a shortcut on an unsupported platform a way to explain the refusal.
pub(crate) fn recorder() -> Rc<dyn VoiceRecorder> {
    Rc::new(Native::default())
}

#[derive(Default)]
struct Native {
    #[cfg(any(target_os = "macos", test))]
    active: std::cell::RefCell<std::sync::Weak<capture::Control>>,
}

#[cfg(not(target_os = "macos"))]
impl VoiceRecorder for Native {
    fn devices(&self) -> Result<Vec<InputDevice>, String> {
        Err("Voice dictation is macOS-only for now.".into())
    }

    fn start(
        &self,
        _: Option<String>,
        _: usize,
        _: Level,
        _: VoiceEvents,
    ) -> Result<Box<dyn Recording>, String> {
        Err("Voice dictation is macOS-only for now.".into())
    }

    fn quit(&self) {}
}

#[cfg(any(target_os = "macos", test))]
mod capture {
    use farhelm_gui::voice::{MAX_SAMPLES, VoiceEvent};
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    };

    use super::*;

    /// Stop delivers the last samples. Dropping the handle or quitting drops
    /// whatever hasn't been delivered (at most about a tenth of a second),
    /// including when authorization comes back after the user gave up.
    #[derive(Default)]
    pub(super) struct Control {
        pub stop: AtomicBool,
        pub discard: AtomicBool,
    }

    impl Native {
        /// Quit cannot wait for TCC, the audio driver or a worker join.
        pub(super) fn cancel(&self) {
            if let Some(active) = self.active.take().upgrade() {
                active.discard.store(true, Relaxed);
            }
        }

        /// A replacement never shares a stop flag with its predecessor. An old
        /// handle can still be dropping when the next recording starts.
        pub(super) fn begin(&self) -> Arc<Control> {
            self.cancel();
            let active = Arc::new(Control::default());
            self.active.replace(Arc::downgrade(&active));
            active
        }
    }

    /// The GUI owns this handle for the lifetime of its event receiver.
    pub(super) struct Handle(pub Arc<Control>);

    impl Recording for Handle {
        fn stop(&self) {
            self.0.stop.store(true, Relaxed);
        }
    }

    impl Drop for Handle {
        fn drop(&mut self) {
            self.0.discard.store(true, Relaxed);
        }
    }

    /// How often the GUI gets what was heard. This bounds only the audio
    /// still on the worker at Quit (R-37E83). An unplugged
    /// microphone costs nothing: the rest is delivered before the error.
    #[cfg(target_os = "macos")]
    pub(super) const HANDOVER: std::time::Duration = std::time::Duration::from_millis(100);

    /// Only the audio callback appends, and only the worker that runs it takes
    /// the audio out again. Preallocate the entire remaining allowance so the
    /// callback never reallocates, even if the worker falls behind.
    pub(super) struct Audio {
        pub samples: Vec<i16>,
        /// Samples already delivered. They still count against the limit.
        delivered: usize,
        limit: usize,
        level: Level,
    }

    impl Audio {
        pub fn new(remaining: usize, level: Level) -> Self {
            let limit = remaining.min(MAX_SAMPLES);
            Self {
                samples: Vec::with_capacity(limit),
                delivered: 0,
                limit,
                level,
            }
        }

        /// Everything heard so far, delivered or not.
        pub fn heard(&self) -> usize {
            self.delivered + self.samples.len()
        }

        pub fn full(&self) -> bool {
            self.heard() == self.limit
        }

        /// The audio since the last delivery. This allocates, so it's for the
        /// worker's loop. The callback's own buffer keeps its capacity.
        pub fn take(&mut self) -> Vec<i16> {
            let samples = self.samples.to_vec();
            self.delivered += samples.len();
            self.samples.clear();
            samples
        }

        /// Empty callbacks aren't evidence of readiness. Silence (a buffer
        /// containing zero-valued samples) counts just like speech.
        pub fn append(&mut self, pcm: &[i16]) {
            let take = pcm.len().min(self.limit - self.heard());
            if take > 0 {
                let accepted = &pcm[..take];
                self.samples.extend_from_slice(accepted);
                self.level.publish(accepted);
            }
        }
    }

    /// End a capture that wasn't cancelled. The audio the last delivery missed
    /// goes first, even on an error: a microphone that fails has still heard
    /// everything until then, and the GUI keeps what it was given.
    pub(super) fn finish(
        result: Result<(), String>,
        audio: Option<Audio>,
        control: &Control,
        mut deliver: impl FnMut(VoiceEvent),
    ) {
        if control.discard.load(Relaxed) {
            return;
        }
        let capped = audio.as_ref().is_some_and(Audio::full);
        let samples = audio.map(|mut audio| audio.take()).unwrap_or_default();
        let last = match result {
            Ok(()) => VoiceEvent::Finished { samples, capped },
            Err(message) => {
                if !samples.is_empty() {
                    deliver(VoiceEvent::Samples(samples));
                }
                VoiceEvent::Failed(message)
            }
        };
        deliver(last);
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// GPUI can exit without dropping the handle. Quit must revoke the
        /// current capture itself, even if a send was already requested.
        #[farhelm_testtrace::test]
        fn quit_discards_the_active_recording() {
            let recorder = Native::default();
            let old = recorder.begin();
            let current = recorder.begin();
            assert!(old.discard.load(Relaxed));
            let handle = Handle(current.clone());
            handle.stop();
            assert!(current.stop.load(Relaxed));
            assert!(!current.discard.load(Relaxed));
            recorder.cancel();
            assert!(current.discard.load(Relaxed));
        }

        /// Switching microphones must not reset the allowance. A buffer
        /// straddling the cap contributes exactly the remaining samples.
        #[farhelm_testtrace::test]
        fn partial_buffer_at_the_cap() {
            assert_eq!(MAX_SAMPLES, 600 * 16_000);
            let mut audio = Audio::new(3, Level::default());
            audio.append(&[]);
            assert!(audio.samples.is_empty());
            audio.append(&[0]);
            assert_eq!(audio.samples, [0]);
            assert!(!audio.full());
            audio.append(&[1, -2, 3]);
            audio.append(&[4]);
            assert!(audio.full());
            assert_eq!(audio.samples, [0, 1, -2]);
        }

        /// Delivering audio early must not give the user more than ten
        /// minutes, repeat a sample, or let the callback's buffer shrink.
        #[farhelm_testtrace::test]
        fn deliveries_count_against_the_cap() {
            let mut audio = Audio::new(3, Level::default());
            let capacity = audio.samples.capacity();
            audio.append(&[1, 2]);
            assert_eq!(audio.take(), [1, 2]);
            assert!(audio.take().is_empty());
            assert_eq!(audio.heard(), 2);
            assert!(!audio.full());
            audio.append(&[3, 4]);
            assert!(audio.full());
            assert_eq!(audio.take(), [3]);
            assert!(audio.full());
            assert_eq!(audio.samples.capacity(), capacity);
        }

        /// What the GUI receives from the end of a capture.
        fn finished(
            result: Result<(), String>,
            audio: Audio,
            control: &Control,
        ) -> Vec<VoiceEvent> {
            let mut events = Vec::new();
            finish(result, Some(audio), control, |event| events.push(event));
            events
        }

        /// An unplugged microphone used to take the whole recording with it.
        /// What it heard since the last delivery has to arrive before the
        /// error, because nothing after the error is read.
        #[farhelm_testtrace::test]
        fn a_failure_delivers_the_last_audio_first() {
            let mut audio = Audio::new(MAX_SAMPLES, Level::default());
            audio.append(&[1, 2]);
            audio.take();
            audio.append(&[3]);
            let events = finished(Err("Unplugged.".into()), audio, &Control::default());
            assert!(matches!(
                events.as_slice(),
                [VoiceEvent::Samples(samples), VoiceEvent::Failed(message)]
                    if samples == &[3] && message == "Unplugged."
            ));
        }

        /// The last delivery carries only what is new, and says when the
        /// ten minutes ran out even if every sample had already gone.
        #[farhelm_testtrace::test]
        fn a_stop_delivers_only_the_rest() {
            for (last_handover, rest) in [(1, vec![2]), (2, vec![])] {
                let mut audio = Audio::new(2, Level::default());
                for sample in [1, 2] {
                    audio.append(&[sample]);
                    if sample == last_handover {
                        audio.take();
                    }
                }
                let events = finished(Ok(()), audio, &Control::default());
                assert!(matches!(
                    events.as_slice(),
                    [VoiceEvent::Finished { samples, capped: true }] if *samples == rest
                ));
            }
        }

        /// Cancel and Quit both end here. Neither may deliver anything
        /// more, or a cancelled prompt could come back.
        #[farhelm_testtrace::test]
        fn a_discarded_capture_delivers_nothing() {
            let mut audio = Audio::new(2, Level::default());
            audio.append(&[1]);
            let control = Control::default();
            control.discard.store(true, Relaxed);
            assert!(finished(Ok(()), audio, &control).is_empty());
        }
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::{Arc, atomic::Ordering::Relaxed, mpsc};
    use std::time::{Duration, Instant};

    use block2::RcBlock;
    use core_foundation::{base::TCFType, string::CFString};
    use core_foundation_sys::{
        runloop::{CFRunLoopGetCurrent, CFRunLoopRef, CFRunLoopRunInMode, kCFRunLoopDefaultMode},
        string::CFStringRef,
    };
    use farhelm_gui::voice::{SAMPLE_RATE, VoiceEvent};
    use objc2::{class, msg_send, runtime::Bool};
    use objc2_foundation::{NSBundle, NSString};

    use super::{
        capture::{Audio, Control, HANDOVER, Handle, finish},
        *,
    };

    impl VoiceRecorder for Native {
        fn devices(&self) -> Result<Vec<InputDevice>, String> {
            devices()
        }

        fn start(
            &self,
            uid: Option<String>,
            remaining: usize,
            level: Level,
            events: VoiceEvents,
        ) -> Result<Box<dyn Recording>, String> {
            let active = self.begin();
            let handle = Handle(active.clone());
            std::thread::Builder::new()
                .name("voice".into())
                .spawn(move || {
                    objc2::rc::autoreleasepool(|_| {
                        let result = record(uid, remaining, level, &active, &events);
                        // The queue is closed by now, so no callback can still append.
                        let audio = INPUT.take().map(|input| input.audio);
                        finish(result, audio, &active, |event| {
                            let _ = events.try_send(event);
                        });
                    });
                })
                .map_err(|error| {
                    format!("Couldn’t start microphone capture ({error}). Try again.")
                })?;
            Ok(Box::new(handle))
        }

        fn quit(&self) {
            self.cancel();
        }
    }

    /// A stopped recording and a discarded one both stop admitting samples.
    fn stopping(control: &Control) -> bool {
        control.stop.load(Relaxed) || control.discard.load(Relaxed)
    }

    // MARK: Microphone access

    #[link(name = "AVFoundation", kind = "framework")]
    unsafe extern "C" {
        static AVMediaTypeAudio: &'static NSString;
    }

    /// A bundle with a missing purpose string can be killed by macOS when
    /// requesting microphone access (e.g. an interrupted install). Check the
    /// running bundle even if permission was granted to an earlier version.
    fn authorize(control: &Control) -> Result<(), String> {
        let key = NSString::from_str("NSMicrophoneUsageDescription");
        let bundle = NSBundle::mainBundle();
        let purpose = bundle.objectForInfoDictionaryKey(&key);
        if purpose
            .as_ref()
            .and_then(|s| s.downcast_ref::<NSString>())
            .is_none_or(|s| s.to_string().trim().is_empty())
        {
            // A devbuild runs the bare executable. Reinstalling a different
            // copy cannot fix the missing bundle for this process.
            if !bundle.bundlePath().to_string().ends_with(".app") {
                return Err("Voice dictation requires Farhelm.app. This build is running outside an app bundle.".into());
            }
            return Err("This copy of Farhelm isn’t set up to request microphone access. Reinstall Farhelm and open Farhelm.app.".into());
        }
        let denied = "Allow Farhelm to use the microphone in System Settings → Privacy & Security → Microphone.";
        // SAFETY: AVAuthorizationStatus is NSInteger, the completion block
        // takes a BOOL and AVFoundation copies it for asynchronous delivery.
        let status: isize = unsafe {
            msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: AVMediaTypeAudio]
        };
        match status {
            3 => return Ok(()),
            1 => return Err("Microphone access is restricted on this Mac. Check Screen Time or contact your administrator.".into()),
            0 => {}
            _ => return Err(denied.into()),
        }
        if stopping(control) {
            return Ok(());
        }
        let (send, recv) = mpsc::channel();
        let reply = RcBlock::new(move |granted: Bool| {
            let _ = send.send(granted.as_bool());
        });
        unsafe {
            let _: () = msg_send![class!(AVCaptureDevice), requestAccessForMediaType: AVMediaTypeAudio, completionHandler: &*reply];
        }
        // Only the channel sender survives a cancelled permission prompt.
        // A later grant cannot start a microphone by itself.
        while !stopping(control) {
            match recv.recv_timeout(Duration::from_millis(50)) {
                Ok(true) => return Ok(()),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                _ => return Err(denied.into()),
            }
        }
        Ok(())
    }

    // MARK: CoreAudio device properties

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }

    const SYSTEM: u32 = 1;

    #[link(name = "CoreAudio", kind = "framework")]
    unsafe extern "C" {
        fn AudioObjectGetPropertyDataSize(
            object: u32,
            address: &Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: &mut u32,
        ) -> i32;
        fn AudioObjectGetPropertyData(
            object: u32,
            address: &Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: &mut u32,
            data: *mut c_void,
        ) -> i32;
    }

    /// HAL returns variable-sized values. Read into aligned storage and use
    /// the actual returned byte count, since devices may come and go between
    /// the two calls. A size race is a failed query the picker can retry.
    /// For stream configurations, return just the channel count per buffer.
    /// Padding and pointers in AudioBufferList are not sample data.
    fn property(object: u32, selector: &[u8; 4], scope: &[u8; 4]) -> Result<Vec<u32>, String> {
        let address = Address {
            selector: u32::from_be_bytes(*selector),
            scope: u32::from_be_bytes(*scope),
            element: 0,
        };
        let mut size = 0;
        // SAFETY: All selectors used here have no qualifier. Device IDs
        // and flags are UInt32. AudioBufferList requires pointer alignment.
        unsafe {
            check(
                AudioObjectGetPropertyDataSize(object, &address, 0, null(), &mut size),
                "read microphone information",
            )?;
            if size == 0 {
                return Ok(vec![]);
            }
            let mut words =
                vec![std::mem::MaybeUninit::<u64>::uninit(); (size as usize).div_ceil(8)];
            check(
                AudioObjectGetPropertyData(
                    object,
                    &address,
                    0,
                    null(),
                    &mut size,
                    words.as_mut_ptr().cast(),
                ),
                "read microphone information",
            )?;
            let data = words.as_ptr().cast::<u32>();
            let len = size as usize / 4;
            if selector == b"slay" {
                if len < 2 {
                    return Ok(Vec::new());
                }
                // On macOS the count and padding take two words. Each
                // AudioBuffer has channels, size and a two-word pointer.
                let count = (*data as usize).min((len - 2) / 4);
                return Ok((0..count).map(|i| *data.add(2 + i * 4)).collect());
            }
            Ok(std::slice::from_raw_parts(data, len).to_vec())
        }
    }

    /// HAL gives the caller a retained CFString for both UID and name.
    fn text(device: u32, selector: &[u8; 4]) -> Result<String, String> {
        let address = Address {
            selector: u32::from_be_bytes(*selector),
            scope: u32::from_be_bytes(*b"glob"),
            element: 0,
        };
        let mut string: CFStringRef = null();
        let mut size = size_of::<CFStringRef>() as u32;
        // SAFETY: Both selectors write a single CFStringRef. Take ownership
        // only on success, keeping the reference alive through conversion.
        unsafe {
            check(
                AudioObjectGetPropertyData(
                    device,
                    &address,
                    0,
                    null(),
                    &mut size,
                    (&raw mut string).cast(),
                ),
                "identify the microphone",
            )?;
            if string.is_null() {
                return Err(MISSING.into());
            }
            Ok(CFString::wrap_under_create_rule(string).to_string())
        }
    }

    /// Output-only devices share the device list but have no input channels.
    fn has_input(device: u32) -> Result<bool, String> {
        Ok(property(device, b"slay", b"inpt")?
            .iter()
            .any(|&channels| channels > 0))
    }

    /// Read a fresh snapshot for each picker. Names remain raw here (R-07RYQ).
    fn devices() -> Result<Vec<InputDevice>, String> {
        // A missing default leaves every connected input available to pin.
        // Only opening System Default in resolve requires this read to succeed.
        let default = property(SYSTEM, b"dIn ", b"glob")
            .ok()
            .and_then(|ids| ids.first().copied());
        let mut inputs = Vec::new();
        for id in property(SYSTEM, b"dev#", b"glob")? {
            // One driver may fail a query, or the device may be gone by
            // now. Leave the other devices available for recovery.
            if has_input(id).unwrap_or(false)
                && let (Ok(uid), Ok(name)) = (text(id, b"uid "), text(id, b"lnam"))
            {
                inputs.push(InputDevice {
                    uid,
                    name,
                    default: default == Some(id),
                });
            }
        }
        Ok(inputs)
    }

    const MISSING: &str = "Microphone unavailable. Reconnect it or choose another input.";

    /// Resolve System Default at each start and bind even that choice to a
    /// concrete UID for this queue. Losing a mic must never silently fall back.
    fn resolve(pin: Option<String>) -> Result<(u32, String), String> {
        let default = if pin.is_none() {
            property(SYSTEM, b"dIn ", b"glob")?.first().copied()
        } else {
            None
        };
        for id in property(SYSTEM, b"dev#", b"glob")? {
            if pin.is_none() && default != Some(id) {
                continue;
            }
            let Ok(uid) = text(id, b"uid ") else {
                continue;
            };
            if pin.as_ref().is_none_or(|p| p == &uid) && has_input(id).unwrap_or(false) {
                return Ok((id, uid));
            }
        }
        Err(MISSING.into())
    }

    /// Keep the operation and native error code together for diagnostics.
    fn check(status: i32, action: &str) -> Result<(), String> {
        if status == 0 {
            Ok(())
        } else {
            Err(format!(
                "Couldn’t {action} (macOS error {status}). Check the microphone and try again."
            ))
        }
    }

    // MARK: AudioToolbox input queue

    type QueueRef = *mut c_void;

    /// AudioStreamBasicDescription for packed signed 16-bit mono PCM.
    #[repr(C)]
    struct Format {
        rate: f64,
        format: u32,
        flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels: u32,
        bits: u32,
        reserved: u32,
    }

    /// Only the prefix of AudioQueueBuffer through mAudioDataByteSize is used.
    #[repr(C)]
    struct Buffer {
        capacity: u32,
        data: *mut i16,
        bytes: u32,
    }

    type Callback =
        unsafe extern "C" fn(*mut c_void, QueueRef, *mut Buffer, *const c_void, u32, *const c_void);

    #[link(name = "AudioToolbox", kind = "framework")]
    unsafe extern "C" {
        fn AudioQueueNewInput(
            format: &Format,
            callback: Callback,
            context: *mut c_void,
            run_loop: CFRunLoopRef,
            mode: CFStringRef,
            flags: u32,
            out: &mut QueueRef,
        ) -> i32;
        fn AudioQueueSetProperty(
            queue: QueueRef,
            property: u32,
            data: *const c_void,
            size: u32,
        ) -> i32;
        fn AudioQueueAllocateBuffer(queue: QueueRef, size: u32, out: &mut *mut Buffer) -> i32;
        fn AudioQueueEnqueueBuffer(
            queue: QueueRef,
            buffer: *mut Buffer,
            packets: u32,
            descriptions: *const c_void,
        ) -> i32;
        fn AudioQueueStart(queue: QueueRef, time: *const c_void) -> i32;
        fn AudioQueueStop(queue: QueueRef, immediate: u8) -> i32;
        fn AudioQueueDispose(queue: QueueRef, immediate: u8) -> i32;
    }

    /// The queue delivers callbacks on this recording's private run loop.
    /// Keep its state on that thread so no callback ever follows a pointer
    /// to a dropped recording, even if disposal itself fails.
    struct Input {
        audio: Audio,
        control: Arc<Control>,
        status: i32,
    }

    thread_local! {
        static INPUT: RefCell<Option<Input>> = const { RefCell::new(None) };
    }

    /// No allocations, GUI calls or waits on this path. The run loop returns
    /// to the owner after servicing the source, including on the first buffer.
    unsafe extern "C" fn receive(
        _: *mut c_void,
        queue: QueueRef,
        buffer: *mut Buffer,
        _: *const c_void,
        _: u32,
        _: *const c_void,
    ) {
        INPUT.with_borrow_mut(|slot| {
            let Some(input) = slot else { return };
            if stopping(&input.control) || input.status != 0 || input.audio.full() {
                return;
            }
            // SAFETY: AudioQueue owns this buffer and lends its initialized,
            // interleaved PCM to this callback until we enqueue it again.
            unsafe {
                let bytes = (*buffer).bytes;
                if bytes > 0 {
                    let pcm = std::slice::from_raw_parts((*buffer).data, (bytes / 2) as usize);
                    input.audio.append(pcm);
                }
                if !input.audio.full() && !stopping(&input.control) {
                    input.status = AudioQueueEnqueueBuffer(queue, buffer, 0, null());
                }
            }
        });
    }

    /// Own the queue as soon as creation succeeds, including through errors
    /// while pinning the device or preparing the initial buffers.
    struct Queue<'a> {
        raw: QueueRef,
        events: &'a VoiceEvents,
    }

    impl<'a> Queue<'a> {
        /// Select a specific device before the queue can capture any samples.
        fn open(uid: &str, events: &'a VoiceEvents) -> Result<Self, String> {
            let format = Format {
                rate: f64::from(SAMPLE_RATE),
                format: u32::from_be_bytes(*b"lpcm"),
                flags: 4 | 8, // kAudioFormatFlagIsSignedInteger | kAudioFormatFlagIsPacked
                bytes_per_packet: 2,
                frames_per_packet: 1,
                bytes_per_frame: 2,
                channels: 1,
                bits: 16,
                reserved: 0,
            };
            let mut raw = null_mut();
            let device = CFString::new(uid);
            let value = device.as_concrete_TypeRef();
            // SAFETY: The worker services its own run loop. The property setter
            // receives the address of a live CFStringRef. Queue-owned buffers
            // stay valid until disposal, including on a partial setup failure.
            unsafe {
                check(
                    AudioQueueNewInput(
                        &format,
                        receive,
                        null_mut(),
                        CFRunLoopGetCurrent(),
                        kCFRunLoopDefaultMode,
                        0,
                        &mut raw,
                    ),
                    "open the microphone",
                )?;
                let queue = Self { raw, events };
                check(
                    AudioQueueSetProperty(
                        raw,
                        u32::from_be_bytes(*b"aqcd"),
                        (&raw const value).cast(),
                        size_of::<CFStringRef>() as u32,
                    ),
                    "select the microphone",
                )?;
                // Three 20 ms buffers give the callback headroom without
                // adding a large delay before the first readiness signal.
                for _ in 0..3 {
                    let mut buffer = null_mut();
                    check(
                        AudioQueueAllocateBuffer(raw, SAMPLE_RATE * 2 / 50, &mut buffer),
                        "prepare the microphone",
                    )?;
                    check(
                        AudioQueueEnqueueBuffer(raw, buffer, 0, null()),
                        "prepare the microphone",
                    )?;
                }
                Ok(queue)
            }
        }
    }

    impl Queue<'_> {
        /// Only successful disposal confirms the microphone closed. Consume
        /// the pointer even on error since another disposal might use freed
        /// memory. Drop handles early returns before explicit close.
        fn close(&mut self) -> Result<(), String> {
            let raw = std::mem::replace(&mut self.raw, null_mut());
            if raw.is_null() {
                return Ok(());
            }
            // SAFETY: Only this worker owns the queue. Dispose synchronously
            // here, never on GPUI's quit path. A partially opened queue
            // may already be stopped.
            unsafe {
                AudioQueueStop(raw, 1);
                let status = AudioQueueDispose(raw, 1);
                if status != 0 {
                    // Drop runs on setup failures too. The capture receiver
                    // may be gone before either close path gets here.
                    self.events.shutdown_failed(status);
                    return Err("Couldn’t finish recording. Quit and reopen Farhelm.".into());
                }
            }
            Ok(())
        }
    }

    impl Drop for Queue<'_> {
        fn drop(&mut self) {
            let _ = self.close();
        }
    }

    /// Record until stopped, full or failed, delivering audio on the way. The
    /// caller delivers the rest, after this has closed the queue. Stop during
    /// permission or device setup can legitimately yield an empty segment.
    fn record(
        uid: Option<String>,
        remaining: usize,
        level: Level,
        control: &Arc<Control>,
        events: &VoiceEvents,
    ) -> Result<(), String> {
        if stopping(control) {
            return Ok(());
        }
        authorize(control)?;
        if stopping(control) {
            return Ok(());
        }
        let system_default = uid.is_none();
        let (id, uid) = resolve(uid)?;
        if stopping(control) {
            return Ok(());
        }
        let mut queue = Queue::open(&uid, events)?;
        // The default may have changed during the permission prompt. Name
        // the device this queue bound, even if macOS has moved on again.
        if system_default {
            let _ = events.try_send(VoiceEvent::Bound(text(id, b"lnam").ok()));
        }
        if stopping(control) {
            return Ok(());
        }
        INPUT.set(Some(Input {
            audio: Audio::new(remaining, level),
            control: control.clone(),
            status: 0,
        }));
        if stopping(control) {
            return Ok(());
        }
        // SAFETY: The queue is initialized with three empty buffers. A null
        // timestamp requests the earliest possible start.
        check(
            unsafe { AudioQueueStart(queue.raw, null()) },
            "start recording",
        )?;
        let mut previous = 0;
        let mut progress = Instant::now();
        let mut checked = progress;
        let mut delivered = progress;
        while !stopping(control) {
            // SAFETY: This worker is the sole owner of the current run loop.
            // Bound idle waits so even a stalled mic can be promptly cancelled.
            unsafe {
                CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.010, 1);
            }
            let (len, full, status) = INPUT
                .with_borrow(|slot| {
                    slot.as_ref()
                        .map(|s| (s.audio.heard(), s.audio.full(), s.status))
                })
                .ok_or(MISSING)?;
            check(status, "continue recording")?;
            if len > previous {
                if previous == 0 && events.try_send(VoiceEvent::Ready).is_err() {
                    return Ok(());
                }
                progress = Instant::now();
                previous = len;
            }
            if full {
                break;
            }
            // Here on the worker, between callbacks, copying and sending can't
            // hold up the audio.
            if delivered.elapsed() >= HANDOVER {
                delivered = Instant::now();
                let samples = INPUT
                    .with_borrow_mut(|slot| slot.as_mut().map(|input| input.audio.take()))
                    .unwrap_or_default();
                if !samples.is_empty() {
                    let _ = events.try_send(VoiceEvent::Samples(samples));
                }
            }
            // Some devices stop delivering buffers entirely on unplug. The
            // HAL alive flag also catches devices still delivering silence.
            if checked.elapsed() >= Duration::from_millis(250) {
                // Removal can invalidate the object ID before HAL ever reports zero.
                if property(id, b"livn", b"glob")
                    .ok()
                    .and_then(|v| v.first().copied())
                    != Some(1)
                {
                    return Err(MISSING.into());
                }
                checked = Instant::now();
            }
            if progress.elapsed() > Duration::from_secs(5) {
                if previous == 0 {
                    return Err("The microphone didn’t deliver any audio. Reconnect it or choose another input.".into());
                }
                return Err("The microphone stopped delivering audio. Reconnect it or choose another input.".into());
            }
        }
        // Stop immediately. Draining a partly filled buffer could capture
        // speech after release. Keep only buffers already accepted.
        check(
            INPUT
                .with_borrow(|slot| slot.as_ref().map(|input| input.status))
                .ok_or(MISSING)?,
            "continue recording",
        )?;
        queue.close()
    }
}
