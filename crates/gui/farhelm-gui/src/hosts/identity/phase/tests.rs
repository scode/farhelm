//! Tests of what a host row says: the phase words and tones for every phase the helm reports, the Too new hover, and
//! the detail lines, ported from the old `hosts.rs` tests at reference commit `24bc0580`
//! (`old_connected_hosts_have_advisory_display_without_skew_classification`,
//! `a_newer_host_reads_too_new_with_both_versions_on_hover`, `a_connected_hosts_detail_reports_its_refresh_health`, the
//! remedy cases). Pure functions of the pushed state; what the row draws from them is tested in `hosts/tests.rs`.

use farhelm_proto::recipes::RecipeSize;
use farhelm_proto::tensorlake::recipes::Tunnel;
use farhelm_proto::ui_channel::{ConnectionStage, HostStateView, HostView, RefreshView};
use farhelm_proto::{LifecycleDirection, TunnelState, TunnelView};

use super::{Kind, Tone, detail_lines, host_tone, tone, tunnel_warning, words};
use crate::host_text::HostSentence;
use crate::hosts::tests::{
    LOCAL_DIAL_FAILURE, aliased, connected, connecting, host, local_down, skew,
};
use crate::local_time::Zone;
use crate::session_list::environment_tests::owned_elsewhere;

/// The detail lines of `state` on an unaliased SSH host, each as (its kind, its accessible name), times in UTC.
fn lines_of(state: HostStateView) -> Vec<(Kind, String)> {
    lines_with_twin(state, |_| None)
}

/// [`lines_of`] with times in `zone`.
fn lines_in(state: HostStateView, zone: Zone) -> Vec<(Kind, String)> {
    detail_lines(&host(2, "ssh", state), |_| None, zone)
        .into_iter()
        .map(|(kind, line)| (kind, line.accessible_name().to_string()))
        .collect()
}

/// [`lines_of`] with `twin` finding hosts by id.
fn lines_with_twin<'a>(
    state: HostStateView,
    twin: impl Fn(i64) -> Option<&'a HostView>,
) -> Vec<(Kind, String)> {
    lines_on("ssh", state, twin)
}

/// [`lines_with_twin`] on a host of `kind`.
fn lines_on<'a>(
    kind: &str,
    state: HostStateView,
    twin: impl Fn(i64) -> Option<&'a HostView>,
) -> Vec<(Kind, String)> {
    detail_lines(&host(2, kind, state), twin, Zone::UTC)
        .into_iter()
        .map(|(kind, line)| (kind, line.accessible_name().to_string()))
        .collect()
}

/// Why this matters: the phase words and their color are the row's whole status at a glance, and R-A3JGM, R-15A3P fix
/// the words that matter most (`Connected`, `Old version`, `Too new`, `Needs update`); the color groups phases by what
/// the user should do, so a phase drawn in the wrong group reads as the wrong urgency. Specified: every phase the helm
/// reports, including the difference between ordinary retries and a stopped remote Farhelm that needs attention.
#[test]
fn every_phase_has_its_words_and_tone() {
    let connected_with = |old_version, newer_version| HostStateView::Connected {
        identity: None,
        build_version: "0.16.0".into(),
        old_version,
        newer_version,
        refresh: RefreshView::Pending,
    };
    let cases = [
        (connected_with(false, false), "Connected", Tone::Connected),
        (connected_with(true, false), "Old version", Tone::Advisory),
        (connected_with(false, true), "Too new", Tone::Advisory),
        (connecting(2, None), "Connecting", Tone::Pending),
        (
            HostStateView::Connecting {
                attempt: 1,
                stage: ConnectionStage::WaitingForSignIn,
                last_error: None,
            },
            "Waiting for sign-in",
            Tone::Advisory,
        ),
        (
            HostStateView::SignInNeeded,
            "Sign-in needed",
            Tone::Advisory,
        ),
        (
            owned_elsewhere(None),
            "Managed by another Farhelm",
            Tone::Attention,
        ),
        (
            HostStateView::Unreachable {
                cause: "transport-failure".into(),
                last_error: "refused".into(),
            },
            "Unreachable, retrying",
            Tone::Advisory,
        ),
        (local_down(""), "Unreachable, retrying", Tone::Advisory),
        (
            crate::hosts::tests::remote_down(),
            "Farhelm not running",
            Tone::Attention,
        ),
        (skew(1, 2), "Needs update", Tone::Attention),
        (skew(3, 2), "Too new", Tone::Attention),
        (
            HostStateView::IdentityMismatch {
                recorded: "a".into(),
                reported: "b".into(),
            },
            "Identity mismatch",
            Tone::Attention,
        ),
        (
            HostStateView::IdentityUnverified {
                recorded: "a".into(),
            },
            "Identity unverified",
            Tone::Attention,
        ),
        (
            HostStateView::Duplicate {
                twin: 3,
                identity: "a".into(),
            },
            "Duplicate",
            Tone::Attention,
        ),
        (
            HostStateView::Retired {
                reason: String::new(),
            },
            "Disconnected",
            Tone::Attention,
        ),
        (
            HostStateView::EnvironmentChanging {
                starting: true,
                direction: LifecycleDirection::Resuming,
                requested_at: Some(0),
                observed_at: None,
            },
            "Starting…",
            Tone::Pending,
        ),
        (
            HostStateView::EnvironmentChanging {
                starting: false,
                direction: LifecycleDirection::Suspending,
                requested_at: Some(0),
                observed_at: None,
            },
            "Suspending…",
            Tone::Pending,
        ),
        (
            HostStateView::EnvironmentChanging {
                starting: false,
                direction: LifecycleDirection::Resuming,
                requested_at: Some(0),
                observed_at: None,
            },
            "Resuming…",
            Tone::Pending,
        ),
        (
            HostStateView::Suspended {
                observed_at: 0,
                suspended_by_farhelm_at: None,
                suspend_cause: farhelm_proto::SuspendCause::Unknown,
                resume_failed: None,
            },
            "Suspended",
            Tone::Quiet,
        ),
        (
            HostStateView::Stopped { start_failed: None },
            "Stopped",
            Tone::Attention,
        ),
        (
            HostStateView::Deleting { failure: None },
            "Deleting…",
            Tone::Pending,
        ),
        (
            HostStateView::Deleting {
                failure: Some("quota".into()),
            },
            "Delete failed",
            Tone::Attention,
        ),
    ];
    for (state, expected_words, expected_tone) in cases {
        assert_eq!(
            (words(&state), tone(&state)),
            (expected_words, expected_tone),
            "{state:?}"
        );
    }
}

/// Why this matters: a host running a newer Farhelm used to read "Needs update" or plain "Connected", inviting an
/// Update that would install the helm's older build over it, and nothing said the helm was the side behind. R-15A3P:
/// its hover names both versions, and both protocols when they differ. Specified: a connected newer host's hover names
/// its build and this build but no protocol, and says to update the helm; a skewed newer host's names both builds and
/// both protocols; a host's build is escaped; an older skewed host's hover is its words.
#[test]
fn a_newer_host_reads_too_new_with_both_versions_on_hover() {
    let hover =
        |state: &HostStateView| super::hover(HostSentence::new("hover"), state).accessible_name();
    let connected_newer = HostStateView::Connected {
        identity: None,
        build_version: "9.0.0\u{202E}".into(),
        old_version: false,
        newer_version: true,
        refresh: RefreshView::Pending,
    };
    let text = hover(&connected_newer);
    for expected in [
        "This host runs Farhelm 9.0.0<U+202E>, which is newer than your helm (",
        farhelm_proto::BUILD_VERSION,
        "Update Farhelm on this machine.",
    ] {
        assert!(
            text.contains(expected),
            "{expected:?} missing from {text:?}"
        );
    }
    assert!(!text.contains('\u{202E}'));
    assert!(
        !text.contains("protocol"),
        "the same on both sides: {text:?}"
    );
    assert_eq!(
        hover(&skew(3, 2)).as_ref(),
        "This host runs Farhelm 9.0.0 (protocol 3), which is newer than your helm (0.16.0, protocol 2). Update Farhelm on this machine."
    );
    assert_eq!(hover(&skew(1, 2)).as_ref(), "Needs update");
    assert_eq!(hover(&connected()).as_ref(), "Connected");
}

/// Why this matters: for a connected host the one detail line is the version, identity and session count R-NBDPZ has
/// the details reveal, and a failed refresh must read as last-known sessions on a host that is still connected, not as
/// a disconnection. Specified: the build and identity (or "no identity reported") and each refresh state's words.
#[test]
fn a_connected_hosts_detail_reports_its_version_identity_and_sessions() {
    let detail = |identity: Option<&str>, refresh| {
        lines_of(HostStateView::Connected {
            identity: identity.map(str::to_owned),
            build_version: "0.16.0".into(),
            old_version: false,
            newer_version: false,
            refresh,
        })
    };
    let evidence = |words: &str| vec![(Kind::Evidence, words.to_owned())];
    assert_eq!(
        detail(Some("id-1"), RefreshView::Ok { sessions: 3 }),
        evidence("Farhelm 0.16.0 · ID id-1 · 3 sessions")
    );
    assert_eq!(
        detail(Some("id-1"), RefreshView::Ok { sessions: 1 }),
        evidence("Farhelm 0.16.0 · ID id-1 · 1 session")
    );
    assert_eq!(
        detail(None, RefreshView::Ok { sessions: 0 }),
        evidence("Farhelm 0.16.0 · no ID reported · 0 sessions")
    );
    assert_eq!(
        detail(None, RefreshView::Pending),
        evidence("Farhelm 0.16.0 · no ID reported · loading sessions…")
    );
    assert_eq!(
        detail(
            None,
            RefreshView::Failed {
                error: "list timed out".into()
            }
        ),
        evidence(
            "Farhelm 0.16.0 · no ID reported · couldn't refresh sessions (showing last known list): \
             list timed out"
        )
    );
}

/// Why this matters: a connecting host's detail says how far the current attempt got and why the last one failed, the
/// evidence a user reads before deciding whether to wait or fix something (the reference screen
/// `hosts-panel-host-unreachable`). Specified: the first attempt and a later one, each stage's phrase, and the last
/// failure after it; no remedy, since the host is still trying.
#[test]
fn a_connecting_hosts_detail_says_how_far_its_attempt_got() {
    assert_eq!(
        lines_of(connecting(0, None)),
        [(
            Kind::Evidence,
            "Attempt 1: waiting for the next connection attempt…".to_owned()
        )]
    );
    assert_eq!(
        lines_of(connecting(2, Some("connection refused"))),
        [(
            Kind::Evidence,
            "Attempt 2: waiting for the next connection attempt… (last error: connection refused)"
                .to_owned()
        )]
    );
    for (stage, phrase) in [
        (ConnectionStage::ConnectingToHost, "connecting to the host…"),
        (
            ConnectionStage::ConnectingToSupervisor,
            "connecting to the local supervisor…",
        ),
        (
            ConnectionStage::WaitingForHello,
            "waiting for the supervisor to answer…",
        ),
        (ConnectionStage::SettingUp, "finishing connection setup…"),
    ] {
        let lines = lines_of(HostStateView::Connecting {
            attempt: 1,
            stage,
            last_error: None,
        });
        assert_eq!(lines, [(Kind::Evidence, format!("Attempt 1: {phrase}"))]);
    }
}

/// Why this matters: the desktop app starts the supervisor of the helm's own machine whenever it opens and none
/// answers, so reopening it is what fixes a missing one there. Specified: with the helm giving no detail (which it
/// never does in practice), the local host's evidence says no supervisor is running and its remedy is the app's
/// sentence; another unreachable host shows the helm's error, or "The host did not answer", and no remedy.
#[test]
fn the_local_hosts_missing_supervisor_says_to_reopen_the_app() {
    assert_eq!(
        lines_of(local_down("  ")),
        [
            (
                Kind::Evidence,
                "No supervisor is running on this machine".to_owned()
            ),
            (
                Kind::Remedy,
                "Quit and reopen Farhelm to start the local supervisor.".to_owned()
            ),
        ]
    );
    let unreachable = |error: &str| HostStateView::Unreachable {
        cause: "transport-failure".into(),
        last_error: error.into(),
    };
    assert_eq!(
        lines_of(unreachable("ssh: no route")),
        [(Kind::Evidence, "ssh: no route".to_owned())]
    );
    assert_eq!(
        lines_of(unreachable("")),
        [(Kind::Evidence, "The host did not answer".to_owned())]
    );
}

/// Why this matters: the local row's remedy is the app's sentence alone, because the desktop app starts this machine's
/// supervisor when it opens, and the helm's dial failure is shown only as evidence of what happened (the deviation for
/// the local row in `docs/gpui/parity/settings-and-hosts.md` records the decision). Specified: with the helm's real
/// dial failure ([`LOCAL_DIAL_FAILURE`]), the local host's evidence is that failure verbatim and its remedy is the
/// app's sentence alone.
#[test]
fn the_local_remedy_is_the_apps_sentence_alone_and_the_helms_detail_stays_evidence() {
    assert_eq!(
        lines_of(local_down(LOCAL_DIAL_FAILURE)),
        [
            (Kind::Evidence, LOCAL_DIAL_FAILURE.to_owned()),
            (
                Kind::Remedy,
                "Quit and reopen Farhelm to start the local supervisor.".to_owned()
            ),
        ]
    );
}

/// Why this matters: the phases that wait for a person must say what to do, and the duplicate's names the entry that
/// already holds the machine by the name the user knows it by (R-JWFRY). Specified: each phase's evidence and remedy,
/// the skew's remedy verbatim from the helm (none when blank), and the duplicate with and without the twin's name.
#[test]
fn phases_that_wait_for_a_person_say_what_to_do() {
    let mut skewed = skew(1, 2);
    assert_eq!(
        lines_of(skewed.clone()),
        [
            (
                Kind::Evidence,
                "Host runs Farhelm 9.0.0 (protocol 1), but this helm runs Farhelm 0.16.0 (protocol 2)."
                    .to_owned()
            ),
            (Kind::Remedy, "update the host".to_owned()),
        ]
    );
    if let HostStateView::VersionSkew { remediation, .. } = &mut skewed {
        *remediation = " ".into();
    }
    assert_eq!(lines_of(skewed).len(), 1, "a blank remedy is no remedy");
    assert_eq!(
        lines_of(HostStateView::IdentityMismatch {
            recorded: "old-id".into(),
            reported: "new-id".into(),
        }),
        [
            (
                Kind::Evidence,
                "Expected host ID old-id, but this address now reports new-id. Farhelm won't connect until you \
                 choose what to do from this host's menu."
                    .to_owned()
            ),
            (
                Kind::Remedy,
                "Choose Adopt from this host's menu, or fix its SSH destination in Host settings. If you adopt, the old \
                sessions disappear from your session list. They may still be running on the old host. Adopting resets \
                all five permissions to ask. Farhelm clears this host's credential choices and outbound tunnels. It \
                clears recent container setups and disables container templates that use this host."
                    .to_owned()
            ),
        ]
    );
    assert_eq!(
        lines_of(HostStateView::IdentityUnverified {
            recorded: "old-id".into(),
        }),
        [
            (
                Kind::Evidence,
                "This host didn't report a host ID, so Farhelm can't verify it matches the expected host (old-id)."
                    .to_owned()
            ),
            (
                Kind::Remedy,
                "Fix or update Farhelm on this host, change its SSH destination, or remove it. Farhelm keeps \
                 retrying and will reconnect automatically once it reports its ID again."
                    .to_owned()
            ),
        ]
    );
    let duplicate = HostStateView::Duplicate {
        twin: 3,
        identity: "id-9".into(),
    };
    let gpu = aliased(host(3, "ssh", connected()), "gpu-1", "dev@gpu-1.invalid");
    assert_eq!(
        lines_with_twin(duplicate.clone(), |id| (id == 3).then_some(&gpu)),
        [
            (
                Kind::Evidence,
                "This address points to the same machine as gpu-1 (host ID id-9), so Farhelm didn't connect it \
                 again."
                    .to_owned()
            ),
            (
                Kind::Remedy,
                "Remove gpu-1 or change this host's SSH destination, then choose Retry.".to_owned()
            ),
        ]
    );
    assert_eq!(
        lines_of(duplicate),
        [
            (
                Kind::Evidence,
                "This address points to the same machine as host 3 (host ID id-9), so Farhelm didn't connect it \
                 again."
                    .to_owned()
            ),
            (
                Kind::Remedy,
                "Remove the other host or change this host's SSH destination, then choose Retry.".to_owned()
            ),
        ]
    );
    assert_eq!(
        lines_of(HostStateView::Retired {
            reason: String::new()
        }),
        [
            (
                Kind::Evidence,
                "Farhelm stopped trying to connect to this host.".to_owned()
            ),
            (
                Kind::Remedy,
                "Choose Retry from this host's menu to reconnect.".to_owned()
            ),
        ]
    );
}

/// Why this matters: an aliased host's row shows the alias, so the details are the one place its real destination shows
/// (R-SD8RV: "The host details view keeps the real destination visible"); an unaliased host's name already is its
/// destination, and repeating it would be noise. Specified: an aliased host's details start with "Destination: " and
/// its destination; an unaliased one's do not.
#[test]
fn the_destination_shows_only_behind_an_alias() {
    let mut aliased = host(2, "ssh", connected());
    aliased.alias = Some("build-box".into());
    aliased.name = "build-box".into();
    let first = detail_lines(&aliased, |_| None, Zone::UTC)
        .first()
        .map(|(_, line)| line.accessible_name().to_string());
    assert_eq!(first.as_deref(), Some("Destination: dev@build-box.invalid"));
    assert!(
        !lines_of(connected())
            .iter()
            .any(|(_, line)| line.starts_with("Destination")),
        "no destination line without an alias"
    );
}

/// Why this matters: the environment phases' details carry the time something was asked or noticed, and the maintainer
/// decided on 2026-11-15 that every time the app shows is the viewer's local time; the helm pushes milliseconds, so a
/// detail that forgot to divide would read as a date tens of thousands of years away. Specified: five hours west of
/// UTC, a suspended host's detail carries the local time the helm noticed the suspension, and a host whose provider was
/// asked to suspend carries the local time it was asked, each to the second with no zone named (the stamp's own format
/// is pinned in `local_time_tests.rs`).
#[test]
fn environment_times_read_in_the_viewers_zone() {
    let west = Zone::fixed(-5 * 3_600);
    let suspended = HostStateView::Suspended {
        observed_at: 1_700_000_000_000,
        suspended_by_farhelm_at: None,
        suspend_cause: farhelm_proto::SuspendCause::Unknown,
        resume_failed: Some("quota".into()),
    };
    assert_eq!(
        lines_in(suspended, west),
        [(
            Kind::Evidence,
            "Found suspended at 2023-11-14 17:13:20. Resume failed: quota".to_owned()
        )]
    );
    let asked = HostStateView::EnvironmentChanging {
        starting: false,
        direction: LifecycleDirection::Suspending,
        requested_at: Some(1_700_000_000_000),
        observed_at: None,
    };
    assert_eq!(
        lines_in(asked, west)[0].1,
        "Requested suspend at 2023-11-14 17:13:20. Waiting for confirmation."
    );
}

/// Why this matters: R-ZTSHZ has identities shown so that two different ones never look alike, and the detail lines are
/// where the user compares a recorded install id with the one a host now reports, or with its twin's; the old app
/// spelled them with `display_identity`. A space or a look-alike letter drawn as itself would make "id 1" and "id 1 "
/// read the same. Specified: in the connected line, the mismatch, the unverified and the duplicate lines, an install id
/// holding a space, a trailing space and a Cyrillic look-alike letter is spelled with `<U+XXXX>` for each, while an
/// ordinary id reads as itself.
#[test]
fn install_ids_are_spelled_so_two_ids_never_look_alike() {
    let spelled = "id<U+0020>1<U+0020>";
    let tricky = "id 1 ";
    let connected = lines_of(HostStateView::Connected {
        identity: Some(tricky.into()),
        build_version: "0.16.0".into(),
        old_version: false,
        newer_version: false,
        refresh: RefreshView::Ok { sessions: 0 },
    });
    assert!(
        connected[0].1.contains(&format!("ID {spelled} ·")),
        "{connected:?}"
    );
    let mismatch = lines_of(HostStateView::IdentityMismatch {
        recorded: "id-1".into(),
        reported: "\u{0456}d-1".into(),
    });
    assert!(
        mismatch[0]
            .1
            .starts_with("Expected host ID id-1, but this address now reports <U+0456>d-1."),
        "{mismatch:?}"
    );
    let unverified = lines_of(HostStateView::IdentityUnverified {
        recorded: tricky.into(),
    });
    assert!(
        unverified[0].1.ends_with(&format!("({spelled}).")),
        "{unverified:?}"
    );
    let duplicate = lines_of(HostStateView::Duplicate {
        twin: 3,
        identity: tricky.into(),
    });
    assert!(
        duplicate[0].1.contains(&format!("(host ID {spelled}),")),
        "{duplicate:?}"
    );
}

/// Why this matters: an SSH address can lead back to the computer Farhelm runs on, or to a sandbox or container it
/// manages. "Remove Local (this machine)" cannot be followed, since that entry has no Remove, and following "Remove
/// build-sandbox" would delete the sandbox and what is in it. The entry to give up is the new one (R-JWFRY).
///
/// Specified: for an SSH entry that duplicates the local host, a sandbox, a container or a host of a kind this build
/// does not know, the remedy is to remove this host or change its SSH destination, and the evidence still names the
/// other entry. The two cases where the other entry can be given up, an SSH host and one no longer listed, are
/// [`phases_that_wait_for_a_person_say_what_to_do`]'s.
#[test]
fn a_duplicate_never_advises_removing_a_host_that_is_not_just_forgotten() {
    for kind in ["local", "tensorlake", "podman", "future-kind"] {
        let mut other = host(3, kind, connected());
        other.name = "the-other".into();
        let duplicate = HostStateView::Duplicate {
            twin: 3,
            identity: "id-9".into(),
        };
        assert_eq!(
            lines_with_twin(duplicate, |id| (id == 3).then_some(&other)),
            [
                (
                    Kind::Evidence,
                    "This address points to the same machine as the-other (host ID id-9), so Farhelm didn't connect \
                     it again."
                        .to_owned()
                ),
                (
                    Kind::Remedy,
                    "Remove this host, or change its SSH destination and choose Retry.".to_owned()
                ),
            ],
            "{kind}"
        );
    }
}

/// Why this matters: only an ordinary SSH host has a destination, credentials and outbound tunnels in Host settings. A
/// sandbox told to fix its SSH destination, or warned about credentials it does not have, sends the user looking for
/// settings that are not there; its own way out is Delete sandbox (R-NEN0F, R-JWFRY, R-DRFP1, R-NQMYN).
///
/// Specified, for a sandbox, a container, the computer Farhelm runs on and a host of a kind this build does not know:
/// the advice for a changed identity, for a missing one, and for a duplicate of an SSH entry, of an entry no longer
/// listed and of an entry that cannot simply be forgotten (this computer beside the sandbox and container, a sandbox
/// beside this computer). The last case has no advice on a host that cannot be deleted either, only the evidence line,
/// which still names the other entry. None of these mentions an SSH destination, credentials or tunnels. An SSH host's
/// own words, which do, are [`phases_that_wait_for_a_person_say_what_to_do`]'s and
/// [`a_duplicate_never_advises_removing_a_host_that_is_not_just_forgotten`]'s.
/// Of the four kinds here only this computer can hold containers, so only it gets that warning.
#[test]
fn identity_advice_names_only_what_the_kind_of_host_has() {
    let forgettable = aliased(host(3, "ssh", connected()), "gpu-1", "dev@gpu-1.invalid");
    let mut this_computer = host(4, "local", connected());
    this_computer.name = "Local".into();
    let mut a_sandbox = host(5, "tensorlake", connected());
    a_sandbox.name = "build-sandbox".into();
    let listed = [&forgettable, &this_computer, &a_sandbox];
    // What the row says to do about `state`. The premise, on every call: the evidence line is there whether or not
    // there is advice, and it names the entry that holds the machine.
    let advice = |kind: &str, state: HostStateView| -> Option<String> {
        let holder = match &state {
            HostStateView::Duplicate { twin, .. } => Some(
                listed
                    .iter()
                    .find(|host| host.id == *twin)
                    .map_or_else(|| format!("host {twin}"), |host| host.name.clone()),
            ),
            _ => None,
        };
        let lines = lines_on(kind, state, |id| {
            listed.iter().find(|host| host.id == id).copied()
        });
        assert_eq!(lines[0].0, Kind::Evidence, "{kind}: {lines:?}");
        if let Some(holder) = holder {
            assert!(lines[0].1.contains(&holder), "{kind}: {lines:?}");
        }
        assert!(lines.len() <= 2, "{kind}: {lines:?}");
        lines.into_iter().nth(1).map(|(line, words)| {
            assert_eq!(line, Kind::Remedy, "{kind}: {words}");
            words
        })
    };
    let changed = || HostStateView::IdentityMismatch {
        recorded: "old-id".into(),
        reported: "new-id".into(),
    };
    let missing = || HostStateView::IdentityUnverified {
        recorded: "old-id".into(),
    };
    let duplicate_of = |twin| HostStateView::Duplicate {
        twin,
        identity: "id-9".into(),
    };
    let unlisted = 9;

    for (kind, delete) in [
        ("tensorlake", "Delete sandbox"),
        ("podman", "Delete container"),
    ] {
        let expected = [
            (
                changed(),
                format!(
                    "Choose Adopt from this host's menu if you expected this change, or choose {delete}. \
                     If you adopt, the old sessions disappear from your session list. They may still be running on the \
                     old host. Adopting resets all five permissions to ask."
                ),
            ),
            (
                missing(),
                format!(
                    "Fix or update Farhelm on this host, or choose {delete} from its menu. Farhelm keeps retrying and \
                     will reconnect automatically once it reports its ID again."
                ),
            ),
            (
                duplicate_of(forgettable.id),
                format!("Remove gpu-1 and choose Retry, or choose {delete} from this host's menu."),
            ),
            (
                duplicate_of(unlisted),
                "Choose Retry from this host's menu to connect it.".to_owned(),
            ),
            (
                duplicate_of(this_computer.id),
                format!("Choose {delete} from this host's menu."),
            ),
        ];
        for (state, words) in expected {
            assert_eq!(advice(kind, state), Some(words), "{kind}");
        }
    }
    for (kind, warning) in [
        (
            "local",
            "Choose Adopt from this host's menu if you expected this change. If you adopt, the old sessions disappear \
                from your session list. They may still be running on the old host. Adopting resets all five \
                permissions to ask. It clears recent container setups and disables container templates that use this \
                host.",
        ),
        (
            "future-kind",
            "Choose Adopt from this host's menu if you expected this change. If you adopt, the old sessions disappear \
                from your session list. They may still be running on the old host. Adopting resets all five \
                permissions to ask.",
        ),
    ] {
        let expected = [
            (changed(), Some(warning)),
            (
                missing(),
                Some(
                    "Fix or update Farhelm on this host. Farhelm keeps retrying and will reconnect automatically once \
                     it reports its ID again.",
                ),
            ),
            (
                duplicate_of(forgettable.id),
                Some("Remove gpu-1, then choose Retry."),
            ),
            (
                duplicate_of(unlisted),
                Some("Choose Retry from this host's menu to connect it."),
            ),
            (duplicate_of(a_sandbox.id), None),
        ];
        for (state, words) in expected {
            assert_eq!(advice(kind, state).as_deref(), words, "{kind}");
        }
    }
}

// ---- Sandboxes and containers --------------------------------------------------------------------------------------

/// `host`'s detail lines, each as (its kind, its accessible name), times in UTC.
fn lines_for(host: &farhelm_proto::ui_channel::HostView) -> Vec<(Kind, String)> {
    detail_lines(host, |_| None, Zone::UTC)
        .into_iter()
        .map(|(kind, line)| (kind, line.accessible_name().to_string()))
        .collect()
}

/// A Tensorlake sandbox host `farhelm-host-k7q2` from `rust-dev` at 2 CPUs and 4 GB, connected, with `tunnels`.
fn sandbox(tunnels: Option<TunnelView>) -> farhelm_proto::ui_channel::HostView {
    let mut view = host(4, "tensorlake", connected());
    view.environment = Some(farhelm_proto::EnvironmentHostView {
        name: "farhelm-host-k7q2".into(),
        place_name: None,
        target: farhelm_proto::LaunchTarget::Environment {
            recipe: "rust-dev".into(),
            place: farhelm_proto::Place::TensorlakeAccount,
        },
        setup_unfinished: false,
        confirmed_missing: false,
        running_state: farhelm_proto::EnvironmentRunningState::Running,
        size: Some(RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 20,
        }),
        tunnels,
    });
    view
}

/// Billing status alone can't distinguish a missing machine from one that never
/// started. Even a positive answer must leave sign-in, ownership and lifecycle
/// remedies alone until the host is back on the ordinary connection ladder.
#[test]
fn absence_only_changes_the_ordinary_connection_ladder() {
    use crate::session_list::environment_tests::{deleting, suspended_at};

    let mut view = sandbox(None);
    view.state = connecting(1, Some("sandbox no longer exists"));
    view.environment.as_mut().unwrap().running_state =
        farhelm_proto::EnvironmentRunningState::NotRunning;
    assert!(super::missing_environment(&view).is_none());
    view.environment.as_mut().unwrap().confirmed_missing = true;
    assert!(super::missing_environment(&view).is_some());
    for state in [
        HostStateView::Connecting {
            stage: ConnectionStage::WaitingForSignIn,
            attempt: 1,
            last_error: None,
        },
        HostStateView::SignInNeeded,
        owned_elsewhere(None),
        HostStateView::Stopped { start_failed: None },
        suspended_at(0),
        deleting(None),
        deleting(Some("permission denied")),
        connected(),
    ] {
        view.state = state;
        assert!(
            super::missing_environment(&view).is_none(),
            "{:?}",
            view.state
        );
    }
}

/// Forwards of one port in `state`.
fn forwards(state: TunnelState) -> TunnelView {
    TunnelView {
        tunnels: vec![Tunnel {
            sandbox_port: 8080,
            host: "127.0.0.1".into(),
            port: 9090,
        }],
        state,
    }
}

/// Saving an SSH host's mappings can precede the reconnect that installs them. Details show only the
/// live snapshot, including the failed mapping and reason, and a blocking phase keeps its red dot.
#[test]
fn ssh_host_details_follow_live_tunnels_only() {
    let mut ssh = host(2, "ssh", connected());
    let live = forwards(TunnelState::Up);
    ssh.outbound_tunnels = Some(live.tunnels.clone());
    let saved_only = lines_for(&ssh);
    assert_eq!(host_tone(&ssh), Tone::Connected);
    ssh.tunnels = Some(live);
    let up = lines_for(&ssh);
    assert_eq!(up[2..], saved_only);
    assert_eq!(
        up[..2],
        [
            (Kind::Evidence, "Tunnels up".to_owned()),
            (Kind::Evidence, "127.0.0.1:8080 → 127.0.0.1:9090".to_owned()),
        ]
    );
    ssh.tunnels = Some(forwards(TunnelState::Failed {
        reason: "port taken".into(),
    }));
    let failed = lines_for(&ssh);
    assert_eq!(
        failed[0],
        (Kind::Evidence, "Tunnels failed: port taken".into())
    );
    assert_eq!(failed[1], up[1]);
    assert_eq!(host_tone(&ssh), Tone::Advisory);
    ssh.state = skew(28, 29);
    assert_eq!(host_tone(&ssh), Tone::Attention);
    assert_eq!(tunnel_warning(&ssh), None);
}

/// Why this matters: the details are where a sandbox's or container's row says which machine it is, what it runs and
/// how its forwards are doing (the old `host-tensorlake-detail`, `host-environment-detail` and `TunnelDetails`), since
/// its destination is Farhelm's own and says nothing to the user.
///
/// Specified: a sandbox's details start "Sandbox: farhelm-host-k7q2 · Recipe: rust-dev · 2 CPUs · 4 GB memory", then
/// its forwards' health and one line per forward ("127.0.0.1:8080 → 127.0.0.1:9090"), in each health: up, failed with
/// the reason, retrying after a failure ("retrying in 4s") and connecting; a container placed on a container host
/// starts "Container: crate-1 · Recipe: dev · Container host: build-box". A sandbox with one CPU reads "1 CPU".
#[test]
fn a_machines_details_name_it_and_its_forwards() {
    let up = lines_for(&sandbox(Some(forwards(TunnelState::Up))));
    assert_eq!(
        up[..3],
        [
            (
                Kind::Evidence,
                "Sandbox: farhelm-host-k7q2 · Recipe: rust-dev · 2 CPUs · 4 GB memory".to_owned()
            ),
            (Kind::Evidence, "Tunnels up".to_owned()),
            (Kind::Evidence, "127.0.0.1:8080 → 127.0.0.1:9090".to_owned()),
        ]
    );
    let mut one_cpu = sandbox(None);
    one_cpu
        .environment
        .as_mut()
        .and_then(|environment| environment.size.as_mut())
        .expect("the fixture has a size")
        .cpus = 1;
    assert_eq!(
        lines_for(&one_cpu)[0].1,
        "Sandbox: farhelm-host-k7q2 · Recipe: rust-dev · 1 CPU · 4 GB memory"
    );
    for (state, health) in [
        (
            TunnelState::Failed {
                reason: "listen port taken".into(),
            },
            "Tunnels failed: listen port taken",
        ),
        (
            TunnelState::Retrying {
                reason: Some("remote port forwarding failed".into()),
                delay_secs: 4,
            },
            "Tunnels failed (retrying in 4s): remote port forwarding failed",
        ),
        (
            TunnelState::Retrying {
                reason: None,
                delay_secs: 1,
            },
            "Tunnels connecting…",
        ),
    ] {
        assert_eq!(lines_for(&sandbox(Some(forwards(state))))[1].1, health);
    }
    let mut container = host(5, "podman", connected());
    container.environment = Some(farhelm_proto::EnvironmentHostView {
        name: "crate-1".into(),
        place_name: Some("build-box".into()),
        target: farhelm_proto::LaunchTarget::Environment {
            recipe: "dev".into(),
            place: farhelm_proto::Place::PodmanHost(2),
        },
        tunnels: None,
        setup_unfinished: false,
        confirmed_missing: false,
        running_state: farhelm_proto::EnvironmentRunningState::Running,
        size: None,
    });
    assert_eq!(
        lines_for(&container)[0].1,
        "Container: crate-1 · Recipe: dev · Container host: build-box"
    );
}

/// Why this matters: a failed deletion may leave a sandbox and its snapshots billing, which the old row said in the
/// provider's words, and those words come from the one per-provider module.
///
/// Specified: a sandbox being deleted says "Farhelm is deleting this sandbox, its files and its snapshots"; failed, it
/// says Farhelm could not finish, that some may remain and bill, and that Retry finishes it, then the reason; a
/// container's say "this container"; the remedy stays "Retry to delete it again".
#[test]
fn a_deletion_is_worded_for_the_hosts_provider() {
    let mut deleting = sandbox(None);
    deleting.state = HostStateView::Deleting { failure: None };
    assert!(
        lines_for(&deleting).iter().any(
            |(_, line)| line == "Farhelm is deleting this sandbox, its files and its snapshots"
        )
    );
    deleting.state = HostStateView::Deleting {
        failure: Some("Tensorlake refused".into()),
    };
    let failed = lines_for(&deleting);
    assert!(failed.iter().any(|(_, line)| line
        == "Couldn't finish deleting this sandbox and its snapshots — some may still exist and keep billing. \
            Click Retry to try again: Tensorlake refused"));
    assert_eq!(
        failed.last(),
        Some(&(
            Kind::Remedy,
            "Choose Retry to try deleting it again.".to_owned()
        ))
    );
    let mut container = host(5, "podman", HostStateView::Deleting { failure: None });
    container.name = "crate-1".into();
    assert!(
        lines_for(&container)
            .iter()
            .any(|(_, line)| line == "Farhelm is deleting this container and its files")
    );
}

/// Why this matters: agents may work while their inference endpoint is unreachable, so a connected host whose forwards
/// failed must read as needing attention in its row and on the rail (the old "tunnel failures make a connected host
/// amber"), while forwards still starting claim nothing and a host that is not connected keeps its own phase's color.
///
/// Specified: connected with failed forwards, or retrying after a failure, the host's tone is advisory and
/// `tunnel_warning` is present, while the phase's own tone stays connected; with forwards up or connecting it is
/// connected; an unreachable host with failed forwards keeps its phase's tone and does not count as failed forwards.
#[test]
fn failed_forwards_make_a_connected_host_advisory() {
    for state in [
        TunnelState::Failed {
            reason: "listen port taken".into(),
        },
        TunnelState::Retrying {
            reason: Some("refused".into()),
            delay_secs: 4,
        },
    ] {
        let failed = sandbox(Some(forwards(state)));
        assert!(tunnel_warning(&failed).is_some());
        assert_eq!(host_tone(&failed), Tone::Advisory);
        assert_eq!(
            tone(&failed.state),
            Tone::Connected,
            "the phase is unchanged"
        );
    }
    for state in [
        TunnelState::Up,
        TunnelState::Retrying {
            reason: None,
            delay_secs: 1,
        },
    ] {
        let fine = sandbox(Some(forwards(state)));
        assert_eq!(tunnel_warning(&fine), None);
        assert_eq!(host_tone(&fine), Tone::Connected);
    }
    let mut away = sandbox(Some(forwards(TunnelState::Failed {
        reason: "gone".into(),
    })));
    away.state = HostStateView::Unreachable {
        cause: "transport-failure".into(),
        last_error: "socket closed".into(),
    };
    assert_eq!(tunnel_warning(&away), None);
    assert_eq!(host_tone(&away), tone(&away.state));
}

/// Why this matters: an agent in a sandbox or container whose credentials the helm could not deliver may run without
/// the keys it needs, and delivery can fail during setup too, so the old row said why and turned amber whatever its
/// phase ("connected credential warnings remain readable").
///
/// Specified: a sandbox whose credentials were not delivered has the details line "Credentials not delivered: the
/// vault refused" after its machine's line, and its host tone is advisory both connected and connecting, while the
/// phase's own tone is unchanged.
#[test]
fn credentials_not_delivered_are_said_and_turn_the_host_amber() {
    let mut undelivered = sandbox(None);
    undelivered.credential_warning = Some("the vault refused".into());
    assert_eq!(
        lines_for(&undelivered)[1],
        (
            Kind::Evidence,
            "Credentials not delivered: the vault refused".to_owned()
        )
    );
    assert_eq!(host_tone(&undelivered), Tone::Advisory);
    undelivered.state = connecting(1, None);
    assert_eq!(host_tone(&undelivered), Tone::Advisory);
    assert_eq!(tone(&undelivered.state), Tone::Pending);
}

/// An SSH host has no environment. A failed delivery must still turn it amber
/// and show the escaped reason, just as for a recipe's credentials.
#[test]
fn an_ssh_hosts_top_level_credential_warning_is_said_and_turns_it_amber() {
    let mut ssh = host(2, "ssh", connected());
    assert_eq!(host_tone(&ssh), Tone::Connected, "the premise: no warning");
    ssh.credential_warning = Some("the supervisor\u{202e} refused".into());
    assert_eq!(
        lines_for(&ssh)[0],
        (
            Kind::Evidence,
            "Credentials not delivered: the supervisor<U+202E> refused".to_owned()
        )
    );
    assert_eq!(host_tone(&ssh), Tone::Advisory);
    assert_eq!(tone(&ssh.state), Tone::Connected);
}

/// Why this matters: a red phase (a skew, an identity or ownership refusal, a duplicate, a retired entry, a stopped
/// environment, a failed delete) stays as it is until someone acts. Undelivered credentials used to turn every host
/// amber, so such a host's rail dot and Hosts row read as merely worth knowing about while it could not be used at all
/// (R-X5SGW: the dot keeps the phase's meaning). Specified: an SSH host in each red phase, the premise checked for each,
/// keeps its red tone beside a credential warning. The same holds for a sandbox whose deletion failed.
#[test]
fn a_red_phase_stays_red_beside_undelivered_credentials() {
    let red = [
        skew(1, 2),
        skew(3, 2),
        HostStateView::IdentityMismatch {
            recorded: "a".into(),
            reported: "b".into(),
        },
        HostStateView::IdentityUnverified {
            recorded: "a".into(),
        },
        HostStateView::OwnedElsewhere {
            suspending_observed_at: None,
            host_identity: "a".into(),
            owner: farhelm_proto::HelmOwnerRefusal {
                tag: "cd34".into(),
                owner_revision: "owner-2".into(),
                connected: true,
                last_connected_at: 42,
            },
        },
        HostStateView::Duplicate {
            twin: 3,
            identity: "a".into(),
        },
        HostStateView::Retired {
            reason: String::new(),
        },
        HostStateView::Stopped { start_failed: None },
        HostStateView::Deleting {
            failure: Some("quota".into()),
        },
    ];
    for state in red {
        let mut ssh = host(2, "ssh", state);
        assert_eq!(
            tone(&ssh.state),
            Tone::Attention,
            "the premise: {:?} is red",
            ssh.state
        );
        ssh.credential_warning = Some("the supervisor refused".into());
        assert_eq!(host_tone(&ssh), Tone::Attention, "{:?}", ssh.state);
    }

    let mut deleting = sandbox(None);
    deleting.state = HostStateView::Deleting {
        failure: Some("quota".into()),
    };
    deleting.credential_warning = Some("the vault refused".into());
    assert_eq!(host_tone(&deleting), Tone::Attention);
}

/// An external suspension has no request clock. Show when the helm saw it
/// without attributing the request to Farhelm or claiming it has completed.
#[test]
fn an_observed_suspension_has_no_request_time() {
    let mut view = sandbox(None);
    view.state = HostStateView::EnvironmentChanging {
        starting: false,
        direction: LifecycleDirection::Suspending,
        requested_at: None,
        observed_at: Some(1_700_000_000_000),
    };
    view.environment.as_mut().unwrap().running_state =
        farhelm_proto::EnvironmentRunningState::Uncertain;
    assert_eq!(words(&view.state), "Suspending…");
    assert_eq!(super::asked_ago(&view, std::time::UNIX_EPOCH), None);
    let lines = lines_for(&view);
    assert!(
        lines.iter().any(|(_, line)| line
            == "Found suspending at 2023-11-14 22:13:20. Waiting for confirmation."),
        "{lines:?}"
    );
}

/// In the frozen ownership case (R-Y54PP), show the owner and observation
/// together so the detail explains both Take over and Retry.
#[test]
fn an_ownership_refusal_shows_when_retry_found_a_suspension() {
    let mut view = sandbox(None);
    view.state = crate::session_list::environment_tests::owned_elsewhere(Some(1_700_000_000_000));
    view.environment.as_mut().unwrap().running_state =
        farhelm_proto::EnvironmentRunningState::Uncertain;
    let lines = lines_for(&view);
    assert!(
        lines.iter().any(|(_, line)| line.contains("cd34") && line.ends_with(
            "connected now. Suspending… (noticed at 2023-11-14 22:13:20). Choose Retry in Hosts to check again."
        )),
        "{lines:?}"
    );
}

/// Why this matters: while a sandbox or container changes, its details say whom Farhelm asked and when, so a change
/// that hangs can be told from one just asked; the old row named the provider ("Asked Tensorlake …", "Asked the
/// container host …"), which the shared words without a provider cannot.
///
/// A sandbox names Tensorlake. A container names its host and distinguishes starting a stopped container from
/// resuming a suspended one. Every request time is shown in the viewer's zone.
#[test]
fn a_change_names_whom_farhelm_asked() {
    let mut sandbox = sandbox(None);
    sandbox.state = HostStateView::EnvironmentChanging {
        starting: false,
        direction: LifecycleDirection::Resuming,
        requested_at: Some(1_700_000_000_000),
        observed_at: None,
    };
    assert!(
        lines_for(&sandbox).iter().any(|(_, line)| line
            == "Asked Tensorlake to resume at 2023-11-14 22:13:20. Waiting for confirmation."),
        "{:?}",
        lines_for(&sandbox)
    );
    for (direction, starting, verb) in [
        (LifecycleDirection::Suspending, false, "suspend"),
        (LifecycleDirection::Resuming, false, "resume"),
        (LifecycleDirection::Resuming, true, "start"),
    ] {
        let container = host(
            5,
            "podman",
            HostStateView::EnvironmentChanging {
                starting,
                direction,
                requested_at: Some(1_700_000_000_000),
                observed_at: None,
            },
        );
        let lines = lines_for(&container);
        let expected = format!(
            "Asked the container host to {verb} at 2023-11-14 22:13:20. Waiting for confirmation."
        );
        assert!(lines.iter().any(|(_, line)| line == &expected), "{lines:?}");
    }
}

/// Both provider-specific explanations lead into command output. Keep the provider's lines
/// separate so a second error stays readable beside the app's explanation.
#[test]
fn start_and_delete_evidence_keep_the_providers_lines() {
    let reason = "command failed\nquota exceeded";
    for state in [
        HostStateView::Stopped {
            start_failed: Some(reason.into()),
        },
        HostStateView::Deleting {
            failure: Some(reason.into()),
        },
    ] {
        let container = host(5, "podman", state);
        let evidence = super::host_evidence(
            HostSentence::new("evidence"),
            &container,
            &|_| None,
            Zone::UTC,
        );
        assert!(evidence.accessible_name().ends_with(reason));
        let drawn = evidence.drawn_text();
        assert!(crate::host_text::tests::painted_words(&drawn).ends_with(reason));
        for part in reason.split('\n') {
            assert!(crate::host_text::tests::paints_isolated(&drawn, part));
        }
    }
}

/// A stopped machine always has a remedy, so its line names Resume and keeps the last start's failure beside it,
/// including when the host has no provider to name.
#[test]
fn stopped_details_name_the_machine_and_its_resume() {
    for (kind, expected) in [
        (
            "podman",
            "Container is stopped. Resume to start it again — your files are kept.",
        ),
        (
            "tensorlake",
            "Sandbox is stopped. Resume to start it again.",
        ),
        ("ssh", "Environment is stopped. Resume to start it again."),
    ] {
        let lines = lines_for(&host(
            5,
            kind,
            HostStateView::Stopped {
                start_failed: Some("quota".into()),
            },
        ));
        let expected = format!("{expected} Start failed: quota");
        assert!(lines.iter().any(|(_, line)| line == &expected), "{lines:?}");
    }
}

/// Why this matters: the changing row's count is the only sign a slow provider is still being waited on (R-6HA0W,
/// R-8AHAF), and it reads the helm's timestamp against the viewer's clock, which can run behind it: the old
/// `lifecycle_age_secs` clamped that rather than show a negative age. A host that is not changing, or has no provider,
/// counts nothing.
///
/// Specified: a sandbox asked 12 seconds before `now` reads "asked Tensorlake 12s ago"; one asked 5 seconds after
/// `now` reads "asked Tensorlake 0s ago"; a container asked 3 seconds before reads "asked the container host 3s
/// ago"; a connected sandbox and a changing SSH host give nothing.
#[test]
fn the_count_since_farhelm_asked_clamps_and_names_whom_it_asked() {
    use std::time::{Duration, UNIX_EPOCH};

    use super::asked_ago;

    let now = UNIX_EPOCH + Duration::from_secs(1_000_000);
    let asked = |kind: &str, at: i64| {
        host(
            4,
            kind,
            HostStateView::EnvironmentChanging {
                starting: false,
                direction: LifecycleDirection::Suspending,
                requested_at: Some(at),
                observed_at: None,
            },
        )
    };
    assert_eq!(
        asked_ago(&asked("tensorlake", 999_988_000), now).as_deref(),
        Some("asked Tensorlake 12s ago")
    );
    assert_eq!(
        asked_ago(&asked("tensorlake", 1_000_005_000), now).as_deref(),
        Some("asked Tensorlake 0s ago"),
        "a viewer clock behind the helm's"
    );
    assert_eq!(
        asked_ago(&asked("podman", 999_997_000), now).as_deref(),
        Some("asked the container host 3s ago")
    );
    assert_eq!(asked_ago(&host(4, "tensorlake", connected()), now), None);
    assert_eq!(
        asked_ago(&asked("ssh", 999_988_000), now),
        None,
        "no provider"
    );
}
