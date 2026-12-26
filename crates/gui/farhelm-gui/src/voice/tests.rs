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

/// The saved copy of recordings: its files, their order and what a start makes of them.
mod saved {
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::Path;

    use super::super::files::{Change, Description, Folder, HostCopy, Stopped, Undelivered};
    use super::super::recordings::{self, Subject};
    use super::*;
    use gpui::TestAppContext;
    use uuid::Uuid;

    fn description(started_at: u64) -> Description {
        Description::new(
            "0b0c:7".into(),
            "fix login".into(),
            "Listen:".into(),
            started_at,
        )
    }

    fn mode(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    fn names(folder: &Folder) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(&folder.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// Speech on disk is for this user's eyes only, whatever mode the folder
    /// had before. What a start reads back must be what was said, with the
    /// session it belongs to and the reason it stopped.
    #[test]
    fn private_files_round_trip() {
        let parent = tempfile::tempdir().unwrap();
        let folder = Folder(parent.path().join("voice-recordings"));
        std::fs::create_dir(&folder.0).unwrap();
        std::fs::set_permissions(&folder.0, std::fs::Permissions::from_mode(0o755)).unwrap();
        let id = Uuid::from_u128(1);
        let mut description = description(5);
        for change in [
            Change::Describe(description.clone()),
            Change::Append(vec![i16::MIN, -1]),
            Change::Append(vec![i16::MAX]),
        ] {
            folder.apply(id, &change).unwrap();
        }
        description.stopped = Some(Stopped::Microphone("Unplugged.".into()));
        description.maybe_uploaded = true;
        folder
            .apply(id, &Change::Describe(description.clone()))
            .unwrap();
        assert_eq!(mode(&folder.0), 0o700);
        for name in names(&folder) {
            assert_eq!(mode(&folder.0.join(&name)), 0o600, "{name}");
        }
        let found = folder.read();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, id);
        assert_eq!(found[0].samples, [i16::MIN, -1, i16::MAX]);
        assert_eq!(found[0].description, description);
    }

    /// The description format outlives this version of the app, so a change to
    /// it has to be deliberate. An older file must keep loading.
    #[test]
    fn version_one_descriptions_stay_readable() {
        for (stopped, expected) in [
            ("null", Stopped::Closed),
            (r#"{"why":"not_ready"}"#, Stopped::NotReady),
            (r#"{"why":"closed"}"#, Stopped::Closed),
            (r#"{"why":"switched"}"#, Stopped::Switched),
            (r#"{"why":"left"}"#, Stopped::Left),
            (r#"{"why":"agent_ended"}"#, Stopped::AgentEnded),
            (r#"{"why":"disconnected"}"#, Stopped::Disconnected),
            (r#"{"why":"suspended"}"#, Stopped::Suspended),
            (
                r#"{"why":"upload_refused","detail":"disk full"}"#,
                Stopped::UploadRefused("disk full".into()),
            ),
            (r#"{"why":"upload_unknown"}"#, Stopped::UploadUnknown),
            (
                r#"{"why":"upload_unclear","detail":"Disk full."}"#,
                Stopped::UploadUnclear("Disk full.".into()),
            ),
            (
                r#"{"why":"not_sent","detail":"switched"}"#,
                Stopped::NotSent(Undelivered::Switched),
            ),
            (
                r#"{"why":"not_sent","detail":"waiting"}"#,
                Stopped::NotSent(Undelivered::Waiting),
            ),
            (
                r#"{"why":"not_sent","detail":"agent_ended"}"#,
                Stopped::NotSent(Undelivered::AgentEnded),
            ),
            (
                r#"{"why":"not_sent","detail":"read_ended"}"#,
                Stopped::NotSent(Undelivered::ReadEnded),
            ),
            (
                r#"{"why":"not_sent","detail":"disconnected"}"#,
                Stopped::NotSent(Undelivered::Disconnected),
            ),
            (
                r#"{"why":"not_sent","detail":"full"}"#,
                Stopped::NotSent(Undelivered::Full),
            ),
            (
                r#"{"why":"microphone","detail":"Unplugged."}"#,
                Stopped::Microphone("Unplugged.".into()),
            ),
        ] {
            let parent = tempfile::tempdir().unwrap();
            let folder = Folder(parent.path().to_owned());
            let id = Uuid::from_u128(1);
            std::fs::write(
                parent.path().join(format!("{id}.json")),
                format!(
                    r#"{{"version":1,"session":"0b0c:7","title":"fix login","preamble":"Listen:","started_at":3,"stopped":{stopped}}}"#
                ),
            )
            .unwrap();
            std::fs::write(parent.path().join(format!("{id}.pcm")), [1, 0]).unwrap();
            let found = folder.read().pop().unwrap();
            assert_eq!(found.id, id);
            assert_eq!(found.samples, [1]);
            let mut description = description(3);
            // Neither the original cut-off file nor an older app's explicit Closed has the new field.
            description.incomplete = expected == Stopped::Closed;
            description.stopped = Some(expected);
            assert_eq!(found.description, description);
        }
        let gone: Description = serde_json::from_str(
            r#"{"version":1,"session":"0b0c:7","title":"","preamble":"","started_at":3,"stopped":null,"gone":true,"maybe_uploaded":true,"uploaded":{"session":"0b0c:7","path":"/state/a"}}"#,
        )
        .unwrap();
        assert!(gone.gone && gone.maybe_uploaded && !gone.incomplete);
        assert_eq!(
            gone.uploaded,
            Some(HostCopy {
                session: "0b0c:7".into(),
                path: "/state/a".into(),
            })
        );
    }

    /// A crash can stop a write halfway through a sample. Reading drops the
    /// half. Continuing must drop it too, or everything said afterwards turns
    /// into noise.
    #[test]
    fn half_a_sample_is_dropped() {
        let parent = tempfile::tempdir().unwrap();
        let folder = Folder(parent.path().to_owned());
        let id = Uuid::from_u128(1);
        folder.apply(id, &Change::Describe(description(1))).unwrap();
        std::fs::write(parent.path().join(format!("{id}.pcm")), [1, 0, 9]).unwrap();
        assert_eq!(folder.read()[0].samples, [1]);
        folder.apply(id, &Change::Append(vec![2])).unwrap();
        assert_eq!(folder.read()[0].samples, [1, 2]);
    }

    /// The description goes last, so a crash in the middle of a deletion can't
    /// leave speech that nobody can place. A directory in the samples' place
    /// can't be removed as a file, which stops the deletion between the two.
    #[test]
    fn deleting_removes_the_samples_first() {
        let parent = tempfile::tempdir().unwrap();
        let folder = Folder(parent.path().to_owned());
        let id = Uuid::from_u128(1);
        folder.apply(id, &Change::Describe(description(1))).unwrap();
        let samples = parent.path().join(format!("{id}.pcm"));
        std::fs::create_dir(&samples).unwrap();
        assert!(folder.apply(id, &Change::Delete).is_err());
        assert_eq!(names(&folder).len(), 2);
        std::fs::remove_dir(&samples).unwrap();
        folder.apply(id, &Change::Delete).unwrap();
        assert!(names(&folder).is_empty());
    }

    /// A start can't know what to do with a file it doesn't understand: a newer
    /// app may have written it, or a crash left a description before any audio.
    /// It offers what it can, oldest first, and touches nothing.
    #[test]
    fn a_start_leaves_what_it_cannot_offer() {
        let parent = tempfile::tempdir().unwrap();
        let folder = Folder(parent.path().to_owned());
        for (n, started_at) in [(1, 20), (2, 10)] {
            let id = Uuid::from_u128(n);
            folder
                .apply(id, &Change::Describe(description(started_at)))
                .unwrap();
            folder.apply(id, &Change::Append(vec![n as i16])).unwrap();
        }
        folder
            .apply(Uuid::from_u128(3), &Change::Describe(description(0)))
            .unwrap();
        let newer = Uuid::from_u128(4);
        std::fs::write(
            parent.path().join(format!("{newer}.json")),
            r#"{"version":2}"#,
        )
        .unwrap();
        std::fs::write(parent.path().join(format!("{newer}.pcm")), [1, 0]).unwrap();
        let orphan = Uuid::from_u128(5);
        std::fs::write(parent.path().join(format!("{orphan}.pcm")), [1, 0]).unwrap();
        std::fs::write(parent.path().join("notes.txt"), "mine").unwrap();
        let before = names(&folder);
        let found: Vec<_> = folder.read().into_iter().map(|f| f.samples).collect();
        assert_eq!(found, [[2], [1]]);
        assert_eq!(names(&folder), before);
    }

    fn subject() -> Subject {
        Subject {
            session: "a".into(),
            title: "fix login".into(),
            preamble: "Listen:".into(),
        }
    }

    /// A full disk must not stop anyone from talking. The recording goes on in
    /// memory and says that quitting would lose it, now and after more audio.
    #[gpui::test]
    fn a_refused_write_keeps_the_recording_in_memory(cx: &mut TestAppContext) {
        let parent = tempfile::tempdir().unwrap();
        // A file where the folder belongs refuses every write.
        let blocked = parent.path().join("voice-recordings");
        std::fs::write(&blocked, "").unwrap();
        cx.update(|cx| {
            recordings::install(cx);
            recordings::open(blocked, cx);
        });
        cx.run_until_parked();
        let id = cx.update(|cx| recordings::begin(subject(), vec![1], cx).unwrap());
        cx.run_until_parked();
        cx.update(|cx| {
            recordings::append(id, vec![2], cx);
            recordings::keep(id, Stopped::NotReady, cx);
        });
        cx.run_until_parked();
        cx.update(|cx| {
            assert!(!recordings::kept("a", cx).unwrap().saved);
            assert_eq!(
                recordings::take(id, cx),
                Some((vec![1, 2], "Listen:".into()))
            );
        });
    }

    /// The user threw it away and its bar is gone, but the speech is still on
    /// disk and the next start will offer it. Only a notice can tell them.
    #[gpui::test]
    fn a_failed_deletion_is_reported(cx: &mut TestAppContext) {
        let parent = tempfile::tempdir().unwrap();
        cx.update(|cx| {
            crate::notices::install(cx);
            recordings::install(cx);
            recordings::open(parent.path().to_owned(), cx);
        });
        let id = cx.update(|cx| recordings::begin(subject(), vec![1], cx).unwrap());
        cx.run_until_parked();
        // A directory in the samples' place can't be removed as a file.
        let samples = std::fs::read_dir(parent.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.extension().is_some_and(|kind| kind == "pcm"))
            .unwrap();
        std::fs::remove_file(&samples).unwrap();
        std::fs::create_dir(&samples).unwrap();
        assert!(cx.update(|cx| crate::notices::posted(cx)).is_empty());
        cx.update(|cx| recordings::take(id, cx));
        cx.run_until_parked();
        let posted = cx.update(|cx| crate::notices::posted(cx));
        assert_eq!(posted.len(), 1, "{posted:?}");
        assert!(posted[0].text().contains("offered again"));
    }

    /// Without a folder there is no copy, and the bar may not claim one.
    #[gpui::test]
    fn without_a_folder_nothing_is_saved(cx: &mut TestAppContext) {
        cx.update(|cx| {
            recordings::install(cx);
            let id = recordings::begin(subject(), vec![1], cx).unwrap();
            assert_eq!(recordings::kept("a", cx), None, "still recording");
            assert!(!recordings::is_saved(id, cx));
            recordings::keep(id, Stopped::NotReady, cx);
            assert!(!recordings::kept("a", cx).unwrap().saved);
            assert_eq!(recordings::kept("b", cx), None);
        });
    }

    /// After ten minutes there is no room for more, so nothing may offer to add
    /// to the recording.
    #[gpui::test]
    fn a_full_recording_takes_no_more(cx: &mut TestAppContext) {
        cx.update(|cx| {
            recordings::install(cx);
            let id = recordings::begin(subject(), vec![0; MAX_SAMPLES - 1], cx).unwrap();
            recordings::keep(id, Stopped::NotReady, cx);
            assert!(!recordings::kept("a", cx).unwrap().full);
            recordings::append(id, vec![0], cx);
            let kept = recordings::kept("a", cx).unwrap();
            assert!(kept.full);
            assert_eq!(kept.length.as_secs(), 600);
        });
    }
}
