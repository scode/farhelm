# Refused tunnel open overwrites a busy refusal from a concurrent close or Cmd-click

Reviewed commit: 964ad34b67a4b7fc6bf009d23e792cd2e5ff79ba

## TLDR

If you Cmd-click to open a localhost tunnel and, while it is still waiting on the helm, you click Close, Close all, or
Cmd-click another link, Farhelm tells you another tunnel action is still waiting; if the first open then fails, its
error overwrites and silently drops that busy refusal from the notice.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Refused tunnel open overwrites a busy refusal from a concurrent close or Cmd-click

Reviewer record `tunnels-notices-and-consent/l3` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/terminal/tunnels.rs:610`.

Reviewed commit: 964ad34b67a4b7fc6bf009d23e792cd2e5ff79ba (reviewed at tip eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: If you Cmd-click to open a
localhost tunnel and, while it is still waiting on the helm, you click Close, Close all, or Cmd-click another link,
Farhelm tells you another tunnel action is still waiting; if the first open then fails, its error overwrites and
silently drops that busy refusal from the notice. Details: Commit 964ad34b (#5561) fixed the symmetric case for closes
by adding Tunnels::end_close (crates/gui/farhelm-gui/src/terminal/tunnels.rs:708-711), which appends existing kept
failures after the close batch's lines so a busy refusal said while a close ran is never overwritten when the close
finishes (tested by close_all_keeps_its_failures_and_a_busy_refusal_said_while_it_ran). However, Tunnels::settled
(crates/gui/farhelm-gui/src/terminal/tunnels.rs:610-617) still does:

if let Outcome::Refused(refusal) = outcome { self.set_failures(vec![Failure::Said(refusal.words)], cx); }

Concrete shipped routes:

1. With an existing open tunnel on a remote session and consent enabled, Cmd-click a loopback link -> Tunnels::open ->
   send_open starts POST /api/sessions/{id}/tunnels/open on OpKey::tunnels(&self.session). While it is in flight, open
   the tunnel pill and click Close or Close all -> Tunnels::close -> close_next gets
   Err(NotStarted::Busy(Work::TunnelOpen)) and calls end_close(vec![Failure::Close { listener, reason: BUSY }], cx)
   (tunnels.rs:696). When the earlier open then settles with Outcome::Refused, Tunnels::settled (tunnels.rs:612)
   overwrites Kept::failures with only [Failure::Said(refusal.words)], dropping the close's busy refusal.
2. While an open is in flight, Cmd-click a second loopback link -> Tunnels::open -> send_open -> start gets
   Err(NotStarted::Busy) and calls self.say(BUSY) (tunnels.rs:604). If the first open succeeds, Kept::failures still
   keeps the busy refusal, but if the first open is refused, Tunnels::settled (tunnels.rs:612) overwrites and drops it.
   Why it is wrong: Violates R-14Z7Z and R-97RYH for the exact same reason #5561 fixed end_close, and leaves R-G4KWT
   asymmetric (an open that succeeds keeps the concurrent busy refusal while an open that fails wipes it). Note: this
   conclusion is supported by source analysis; no test was executed. Caveats: The user still sees the first open's
   refusal; only the concurrent busy refusal line is lost. How to verify: In
   crates/gui/farhelm-gui/src/terminal/attached/tests.rs, start an open on a session with an existing tunnel (or
   without), click Close/Close all or Cmd-click a second link while the open is unanswered to produce the busy notice,
   then reply 409 to the open and assert both lines remain in h.tunnel_notice(). Fix: In Tunnels::settled
   (crates/gui/farhelm-gui/src/terminal/tunnels.rs:611-613), preserve any failure recorded in SessionTunnels while the
   open ran, ordering the open's refusal first (matching end_close): construct
   `let mut failures = vec![Failure::Said(refusal.words)]; failures.extend(self.failures(cx).iter().cloned()); self.set_failures(failures, cx);`,
   and update R-G4KWT in crates/gui/farhelm-gui/src/terminal/INTERNALS.md to cover refusals said while an open ran as
   well.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `tunnels-notices-and-consent/l3` (finding), group `tunnels-notices-and-consent`, findings log line 8
