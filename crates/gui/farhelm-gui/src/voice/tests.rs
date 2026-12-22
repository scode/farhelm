use super::*;
use gpui::Modifiers;

/// Escape can discard the receiver before macOS reports a disposal
/// failure. The warning belongs to the window, even if a new recording
/// already has its own receiver by the time the old worker reports it.
#[gpui::test]
fn shutdown_warning_outlives_cancelled_capture(cx: &mut gpui::TestAppContext) {
    let (old, (replacement, rx)) = cx.update(|cx| {
        notices::install(cx);
        let warnings = ShutdownWarnings::new(cx);
        cx.set_global(Recorder {
            backend: None,
            warnings: Some(warnings),
        });
        let (old, rx) = events(cx);
        drop(rx);
        (old, events(cx))
    });
    assert!(old.is_closed());
    assert!(!replacement.is_closed());
    old.shutdown_failed(-1234);
    cx.run_until_parked();
    cx.update(|cx| {
        let posted = notices::posted(cx);
        assert!(matches!(posted.as_slice(), [Notice::VoiceInputFailed(_)]));
        assert!(posted[0].text().contains("macOS error -1234"));
        assert!(posted[0].text().contains("Quit and reopen Farhelm"));
    });
    assert!(rx.is_empty());
    assert!(!replacement.is_closed());
}

/// A raw attachment must be decodable without any out-of-band format
/// information. Check the entire file, including both RIFF lengths and
/// signed sample byte order, independently of the writer's constants.
#[test]
fn wav_preserves_signed_samples() {
    let bytes = wav(&[i16::MIN, -1, 0, i16::MAX]);
    assert_eq!(
        bytes.as_slice(),
        b"RIFF\x2c\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\x08\0\0\0\0\x80\xff\xff\0\0\xff\x7f"
    );
}

/// The transcript must measure the same prefix we encode. A partial
/// millisecond mustn't round a recording up to the next second.
#[test]
fn wav_duration_counts_complete_milliseconds() {
    assert_eq!(wav_duration_ms(15), 0);
    assert_eq!(wav_duration_ms(15_999), 999);
    assert_eq!(wav_duration_ms(16_016), 1_001);
    assert_eq!(wav_duration_ms(9_600_016), 600_000);
}

/// A buffer that straddles the end of the ten minutes must never add a
/// partial extra frame to the prompt or inflate the advertised data length.
#[test]
fn ten_minute_limit() {
    assert_eq!(MAX_SAMPLES, 9_600_000);
    let mut samples = vec![0; MAX_SAMPLES + 1];
    samples[MAX_SAMPLES - 1] = 42;
    let bytes = wav(&samples);
    assert_eq!(bytes.len(), 44 + 19_200_000);
    assert_eq!(&bytes[40..44], &19_200_000u32.to_le_bytes());
    assert_eq!(&bytes[bytes.len() - 2..], &[42, 0]);
}

/// A slow reader sees the most recent RMS rather than a queue of stale
/// peaks. One full-scale sample out of four distinguishes RMS from both
/// peak amplitude and mean absolute amplitude.
#[test]
fn level_tracks_only_latest_buffer() {
    let meter = Level::default();
    let input = meter.clone();
    assert_eq!(meter.read(), 0.);
    input.publish(&[i16::MIN; 32]);
    assert_eq!(meter.read(), 1.);
    input.publish(&[i16::MIN, 0, 0, 0]);
    assert_eq!(meter.read(), 0.5);
    input.publish(&[0; 32]);
    assert_eq!(meter.read(), 0.);
    input.publish(&[]);
    assert_eq!(meter.read(), 0.);
}

/// AppKit reports which key changed alongside the aggregate flags *after*
/// the change. Both Option keys therefore look identical apart from the code.
fn option(code: u16, alt: bool) -> ModifiersChangedEvent {
    ModifiersChangedEvent {
        native_key: Some(NativeKeyIdentity::Mac(code)),
        modifiers: Modifiers {
            alt,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Right Option + Backspace must cancel as soon as Backspace arrives.
/// A later release can neither submit the prompt nor bind a lone modifier.
#[test]
fn modifier_edges_require_a_clean_pair() {
    let mut tracker = ModifierTracker::default();
    assert_eq!(
        tracker.changed(&option(61, true)),
        ModifierEdge::Pressed("right-option")
    );
    assert!(tracker.key_down());
    // Only the first key can cancel this candidate. A repeat or an
    // unrelated key cannot claim a second cancellation.
    assert!(!tracker.key_down());
    assert_eq!(tracker.changed(&option(61, false)), ModifierEdge::None);
    assert_eq!(
        tracker.changed(&option(58, true)),
        ModifierEdge::Pressed("left-option")
    );
    assert_eq!(
        tracker.changed(&option(58, false)),
        ModifierEdge::Released("left-option")
    );
    assert_eq!(
        tracker.changed(&option(61, true)),
        ModifierEdge::Pressed("right-option")
    );
    assert_eq!(tracker.changed(&option(58, true)), ModifierEdge::Cancelled);
}

/// Pressing the other Option changes no logical flags. Neither its press
/// nor the first release may start a new recording in the middle of a chord.
#[test]
fn modifier_overlap_disarms_until_all_released() {
    let mut tracker = ModifierTracker::default();
    assert_eq!(
        tracker.changed(&option(61, true)),
        ModifierEdge::Pressed("right-option")
    );
    assert_eq!(tracker.changed(&option(58, true)), ModifierEdge::Cancelled);
    assert_eq!(tracker.changed(&option(58, true)), ModifierEdge::None);
    assert_eq!(tracker.changed(&option(61, false)), ModifierEdge::None);
    assert_eq!(
        tracker.changed(&option(61, true)),
        ModifierEdge::Pressed("right-option")
    );
    assert_eq!(
        tracker.changed(&option(61, false)),
        ModifierEdge::Released("right-option")
    );
}
