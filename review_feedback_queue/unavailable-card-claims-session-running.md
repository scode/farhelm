# The unavailable card says a session is still running when it has ended or its machine is being deleted

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a host cannot be reached, the card over a session always says "The session is still running there, and Farhelm will
reconnect automatically." It says so directly under a line reading "Exited" or "Interrupted", while the sandbox holding
the session is being deleted at your request, and even when the sandbox no longer exists.

## Details

Bucket: `other`. Wrong reassurance in an ordinary display. No action follows from it and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-session-pane-3/f2`, `gui-session-pane-3/f1`, `gui-session-pane-4/f1`,
`gui-goldens-4/f3`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-08DR0 (CONTRACT/session-view.md) asks for cause, remedy and diagnostics; it neither
prescribes nor accepts the sentence.

Location: `crates/gui/farhelm-gui/src/session_pane/unavailable.rs:296`.

notice() (crates/gui/farhelm-gui/src/session_pane/unavailable.rs:221-315) is given no session status; Notice::of
(unavailable.rs:167-196) has the row but passes only host_name and host. The fallback sentence at unavailable.rs:294-298
is used whenever phase::remedy returns None (crates/gui/farhelm-gui/src/hosts/identity/phase.rs:692-698), which includes
Unreachable, Connecting and Deleting{failure:None}. (1) Status: the pane draws Band::of (unavailable.rs:627) from the
same row, so an exited row shows 'Exited (code 0)' above a card saying it is still running. The helm serves cached rows
of a non-connected host as stale with their last status (crates/farhelm-helm/src/sessions.rs:3320, 3448). (2) Deletion:
forget_host_locked holds the connection as HostState::Deleting{failure:None} for every kind whose removal deletes the
machine (crates/farhelm-helm/src/hosts.rs:1741-1745; store.rs:1498 Tensorlake and Podman), including a standalone
Tensorlake sandbox deleted from Hosts. environment_notice's Deleting override (unavailable.rs:342) runs only when
Environment::of_host is Some, which requires is_session_owned
(crates/gui/farhelm-gui/src/session_list/environment.rs:178-182). So a standalone sandbox gets the heading 'Session
unavailable - host being deleted' (crates/gui/farhelm-gui/src/session_list/status.rs:537) over 'buildbox isn't
responding. The session is still running there, and Farhelm will reconnect automatically.'

Verify by calling notice() with a tensorlake host in Deleting{failure:None}, is_session_owned false.

Fix: word the fallback from the row's last-known status (claim running only for a live last status, and as last known),
and give Deleting{failure:None} its own sentence for every host.

Missing sandbox: when Tensorlake no longer has the sandbox, the host settles Unreachable and `last_error` carries the
advice to delete it (R-BPR6W, CONTRACT/tensorlake-hosts.md; the test `a_deleted_sandbox_is_unreachable_with_the_remedy`
in crates/farhelm-helm/src/manager.rs). `phase::remedy` returns None for every Unreachable cause except a missing local
supervisor (crates/gui/farhelm-gui/src/hosts/identity/phase.rs:689-693), so the explanation is still the sentence above,
over smaller diagnostics saying to delete the host. The sessions went with the sandbox and it will not reconnect.
R-08DR0 asks the card for the helm's remedy; here it appears only in the diagnostics, contradicted by the explanation.

The claim also cannot be verified for a session last seen running, since the machine may have rebooted or be off. The
module docs of the same file say a cached status "is no evidence of anything live". `shows_row` (unavailable.rs:105-107)
is just `row.stale`, so exited, interrupted, failed and `terminal_missing` rows all take this card.

The suspended and suspending wordings ("This session will continue when it resumes") have the same blind spot for ended
sessions on an ordinary host.

The suspended text is at unavailable.rs:264-266 and the changing text at 279-284.

Route for the ended case: have a session that exited on a remote host, then lose the host's network or turn it off. The
helm marks the row stale and the open session shows this card.

Test gap: crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs asserts the sentence only for a session last seen
Running (a_session_opened_unreachable_shows_the_card_and_mounts_no_terminal) and through a helper without a row
(the_cards_words_name_the_cause_the_remedy_and_the_evidence). The golden's exited session is on a version-skew host,
which has a remedy, so no picture shows the contradiction.

No test covers `Deleting` in unavailable_tests.rs; crates/gui/farhelm-gui/src/session_pane/environment_tests.rs covers
the session-owned case.

How to verify: extend `a_session_opened_unreachable_shows_the_card_and_mounts_no_terminal` with an exited row and read
EXPLANATION_ID and BAND_STATUS_ID.

Possible cover: R-08DR0 (CONTRACT/session-view.md) requires cause, remedy, diagnostics and the last-known status; it
does not prescribe or accept this sentence.

Confidence: confirmed from source; not executed.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds a case in which Farhelm
already knows that the session is gone. A user removes a container on its host, with `podman rm` or
`podman system prune`, and opens its session. The card says that the session is still running there and that Farhelm
will reconnect automatically. The small print under it says that the container was deleted outside Farhelm.

`Podman::status` answers `EnvironmentStatus::Missing` with that sentence
(`crates/farhelm-helm/src/environment/podman.rs:1681`), and the Tensorlake provider has an equivalent
(`crates/farhelm-helm/src/tensorlake/hosts.rs:115-120`). `environment_gate` (`crates/farhelm-helm/src/manager.rs`, lines
4432-4447) turns a missing environment into the same refusal as one that is changing or unknown. The host therefore
reads as unreachable and is retried forever, and the card uses its general sentence
(`crates/gui/farhelm-gui/src/session_pane/unavailable.rs`, lines 305-310).

The planned wording removes the claim that the session is running, but it still says "Farhelm keeps trying to reconnect"
for an environment that cannot come back. The plan leaves the missing-sandbox advice in the small print as a planner's
decision, so whoever does that work should decide this case knowingly. A fuller fix carries the missing environment as
its own state, says "This container was deleted outside Farhelm, so this session can't be reopened", and points to
Delete. Confidence: confirmed from source, not reproduced. Suggested bucket: `other`, because the correct line is on the
card too.
