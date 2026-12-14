# Background re-adoption's 1-second failed retry locks the desktop app out of deleting a wedged 0-tab session

Reviewed commit: 09e33b77ce0d6223e95b51a95810c531dcdc192e

## TLDR

If a session with no open shell tabs has a terminal host that stops responding, you can delete or replace it from the
desktop app only during the first second; after one second, a failed background reconnect retry marks it as a
placeholder and causes every subsequent desktop Delete or Replace to refuse indefinitely.

## Details

Bucket: `high`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Background re-adoption's first failed retry (after 1s) locks the desktop app out of deleting or replacing a wedged 0-tab adopted session (and R-NNGTQ/R-6EKEX were edited in 09e33b77ce to match placeholder: true)

Reviewer record `tab-protect/f2` (finding, log line 4); location:
`crates/farhelm-supervisor/src/service/core/host_handover.rs:1703`.

Reviewed commit: 09e33b77ce0d6223e95b51a95810c531dcdc192e Suggested bucket: high (materially degrades UX: permanently
prevents desktop-app Delete/Replace recovery of any stuck/unresponsive 0-tab session starting 1 second after its
terminal host stops answering) Confidence: confirmed Proposed drop: none Possible cover:
crates/farhelm-supervisor/src/hosts/CONTRACT.md R-NNGTQ (lines 852-854: 'A pin retained after a failed retry alone
cannot identify the current peer'), crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md R-6EKEX (lines
139-141: 'For a main placeholder after reload or a failed retry, that Delete must settle its socket (R-DMQQK). A live
tab there or an unreadable host still refuses, even if the placeholder kept a process identity'), and
crates/farhelm-supervisor/src/service/sweep/CONTRACT.md R-1P2ZG (lines 339-341). However, those sentences were added in
09e33b77ce itself to match `unavailable_again` setting `placeholder: true`, R-1P2ZG only cites 'a main placeholder after
a supervisor restart' (omitting post-retry adopted hosts), and none of those rules state why a 1-second background retry
should revoke recovery of an already-adopted agent host. TLDR: If a session with no open shell tabs has a terminal host
that stops responding (for example, hangs or is paused), the user can only delete or replace it from the desktop app
during the first second. After one second, an automatic background reconnect attempt fails and causes every subsequent
Delete or Replace from the desktop app to refuse indefinitely, leaving the session stuck until deleted from the command
line. Details:

- Root cause & trigger route (verified in source at `09e33b77ce` and tip `fca597bc`):
  1. For any session whose status is `Unknown` and whose `tabs` list is empty, `DeleteGuard::for_session`
     (`crates/farhelm-proto/src/lib.rs:3412-3420`) always selects `DeleteGuard::NoTabs` (`refuse_if_tabs_open=true`).
     The desktop app provides no way to send `Unconditional` Delete on a 0-tab session.
  2. `09e33b77ce` deliberately added `can_defer_main_probe`
     (`crates/farhelm-supervisor/src/service/teardown.rs:127-133`) and `R-NNGTQ` paragraph 3 so that a `NoTabs` Delete
     can still recover an unreadable adopted main terminal whose host process identity was pinned at adoption (while its
     runtime has `is_placeholder() == false` and `adopted_process().is_some()`).
  3. However, when a host becomes unavailable for any passing reason (`Busy`, `Connect(Timeout|Closed|NotAccepting|Io)`,
     `Request`, `Unstable`, `EmulatorLost` — `crates/farhelm-supervisor/src/hosts/terminal.rs:612-625`), the liveness
     notifier wakes re-adoption immediately (`R-V5YFE`) and the first retry runs after 1 second (`R-WQRM7`).
  4. When that retry fails against the still-stuck host, `Supervisor::install_readopted`
     (`crates/farhelm-supervisor/src/service/core/host_handover.rs:1703-1711`) replaces `entry.terminal` with
     `old.unavailable_again(reason, peer)`, which sets `placeholder: true` (`hosts/terminal.rs:2080`).
  5. On the user's next Delete/Replace click (`DeleteGuard::NoTabs`), `Supervisor::session_hosts`
     (`crates/farhelm-supervisor/src/service/session_hosts.rs:245-249`) sees `agent.is_placeholder() == true`, sets
     `held = None`, and settles the agent's launch record. Because the host is still unresponsive,
     `settle_launch_record` + `classify` produces `RecordedHost::Unreadable`. `still_alive_for_delete`
     (`crates/farhelm-supervisor/src/service/core.rs:14437-14439`) calls `hosts.untold()` and refuses Delete.
- Why the spec rationale in R-NNGTQ/R-6EKEX does not hold for an already-adopted agent host: an adopted runtime already
  verified at adoption that its random socket holds `HostRole::Agent` (`R-PJ6RK`, `R-HR1TV`), not a tab. A failed
  reconnect retry cannot turn that agent host into a shell tab. Treating it as a startup placeholder defeats `R-NNGTQ`'s
  recovery path after 1 second and creates an undocumented gap vs `R-1P2ZG` (which mentions only 'a main placeholder
  after a supervisor restart').
- Fix direction: Separate 'never adopted at startup' (`startup_placeholder`) from 'adopted runtime whose retry failed'
  (or keep `placeholder: false` in `unavailable_again`), so `can_defer_main_probe`, `session_hosts`, and
  `SessionHosts::end` continue to use the adopted runtime's pinned `adopted_process` and `pinned_child_root` across
  failed retries, and update R-NNGTQ/R-6EKEX accordingly.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `tab-protect/f2` (finding), group `tab-protect`, findings log line 4
