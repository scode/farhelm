# When the running Mac app's helm dies, the alert says the app 'cannot start'

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the part of the app that manages sessions crashes while the user is working, the whole window disappears at once and
a Mac alert headed 'farhelm-desktop cannot start' appears. The app had started and was running. The heading sends the
user after a startup problem, and nothing says that their sessions keep running or that they can simply open the app
again.

## Details

Bucket: `other`. A wrong title after a crash; the app exits as specified and the alert's body says its helm stopped.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-2/l5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-CK10S ('the app says so on its existing startup-refusal surface') chooses this surface,
and R-K4T2F asks that 'the app says its helm stopped and exits'. They accept the surface and the exit, not a title
saying the app cannot start. A code comment at the call says an alert after the window has vanished is the right
outcome.

Location: `crates/farhelm-desktop/src/lib.rs:1824`.

The farhelm-embedded-helm-monitor thread (`crates/farhelm-desktop/src/lib.rs`, about 746-772) joins the helm thread for
the life of the app and calls `refuse_and_exit` on any end that was not requested. `refuse_and_exit` (1791) prints the
message, on a Mac starts osascript and logger, and exits with status 1. `native_refusal_commands` (1824) hardcodes the
title 'farhelm-desktop cannot start', which fits only the pre-window refusals it was written for. The body is 'embedded
helm stopped: `<error>`', 'embedded helm stopped unexpectedly' or 'embedded helm panicked after readiness', an internal
name. The monitor also omits the 'farhelm-desktop: ' prefix that the bootstrap and window failures add (220, 266) and
R-8A7GJ describes for the stderr line. On Linux only that stderr line appears, but no Linux build of the app is released
yet (`scripts/install.sh:710-721`), so the user-facing case is the Mac.

Route: `serve_with_ready` (`crates/farhelm-helm/src/lib.rs`, the `tokio::select`! before the shutdown calls) ends after
readiness only on a requested stop, a serving error, or a panic in the futures it polls directly (accept loop,
checkout-config watcher, announcement watcher, idle auto-suspend). No panic strategy is set in the workspace manifests,
so such a panic unwinds to the monitor. No specific defect that causes one is known.

The direct exit also skips the quit handler (`lib.rs`, `on_quit`): partial downloads' staging directories stay in
Downloads, and a window-frame change still pending is lost. `downloads.rs` says crashes cannot run that cleanup, and the
leftover second-launch socket is handled at the next start.

`ChannelHandle::helm_ended`: no shipped code calls it, so `ChannelState::HelmEnded` and MainView's 'The helm stopped.'
screen are never reached, although `channel.rs:18` says the embedder reports it. That is not the harm: calling it just
before the exit would show the screen for an instant at most. But R-K4T2F cites the test `helm_ended_is_final` as
enforcement, and that test exercises only the unused path, so nothing tests what the app really does.

Verify by reading the three functions.

Fix: give the monitor its own title and words (for example 'Farhelm stopped unexpectedly. Your sessions are still
running; open Farhelm again.'), and test the arguments as the startup refusals are. Then either remove HelmEnded or
report it and let the user quit from that screen.

Confidence: confirmed from source; not executed.

Possible cover: R-CK10S ('the app says so on its existing startup-refusal surface') chooses this surface, and R-K4T2F
asks that 'the app says its helm stopped and exits'. They accept the surface and the exit, not a title saying the app
cannot start. A code comment at the call says an alert after the window has vanished is the right outcome.
