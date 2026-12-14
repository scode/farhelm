# Parked direct-agent surfaces stop being pruned after any active-session store update

Reviewed commit: 930ba5d5143570a97a3b431d0746759f27aba642

## TLDR

Once you switch away from a direct-agent session and any ordinary status update arrives for the newly selected session,
Farhelm stops pruning parked background views when those other sessions are deleted, retired, or enter recovery, leaking
background streams and delaying cut-off upload notices (borderline `high`/`other`).

## Details

Bucket: `high`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Parked direct-agent surfaces are not pruned when deleted, retired, or entering recovery after any store push on the active session

Reviewer record `queued-prompts/f1` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/session_pane/card.rs:361`.

Revision (Turn 2): expanded impact analysis from source verification (no change to suggested bucket `high`). Reviewed
commit: 930ba5d5143570a97a3b431d0746759f27aba642 Suggested bucket: high (could be `other` if leaked background
streams/leases, background tunnel/tab activity, and delayed cut-off upload notices are judged minor; `high` because any
normal store push on the active session triggers the bug on every subsequent delete/retire/interruption of a parked
session, violating R-S4T8H, R-CZFGC, and R-75PZX) Confidence: confirmed proposed_drop: none possible_cover: none
Caveats: `bind_run` (08eca3bd564a3171fe29d6ccd6769a0d15f648bb) prevents a stale parked surface from sending old queued
prompts into a replacement run if the session is restarted while parked, so this does not misdeliver prompts. Source
verification in Turn 2 also confirmed that an unpruned parked surface does NOT retry HTTP uploads (uploads never retry,
R-EKDXV), does NOT leak notices into the active session's inline area, does NOT hold focus (undrawn view), and does NOT
block other sessions' operations (`AttachmentLease` is per-session and supervisor Restart/Delete detach viewers without
waiting). Once the user changes selection, empties the fleet (triggering `Follow::empty`), or the active session's own
recovery/stale/retired state changes, `SessionPane::sync` runs and prunes the parked set. TLDR: When you submit a prompt
in a directly integrated agent session and switch to another session, Farhelm keeps the first session's streams parked
in the background. If that parked session is later deleted, retired, or interrupted while you keep working in the other
session, Farhelm usually fails to drop the parked streams — they stay attached or keep retrying in the background behind
a recovery card, background tunnel refreshes and shell-tab attachments continue for that session, cut-off upload notices
wait until you switch sessions, and the text-size shortcut still acts as if that session's terminal were open. Details:
`SessionPane::prune_parked` (`crates/gui/farhelm-gui/src/session_pane.rs:710-724`) is called only inside
`SessionPane::sync` (`session_pane.rs:537`). `SessionPane` deliberately does not observe the session store directly
(`session_pane.rs:478-494`); instead it relies on `card::Follow`
(`crates/gui/farhelm-gui/src/session_pane/card.rs:338-378`) to trigger `sync` on relevant store changes. However,
`card::Follow::check` (`card.rs:361-377`) computes `now` exclusively for `local_state::selected(cx)` (the currently open
session) plus `empty_fleet(cx)`, and calls `cx.notify()` only when `now != self.last || empty != self.empty`. When
session A is parked and the user switches to session B, the first ordinary store push (for example, any activity update
in session B or elsewhere in the fleet) updates `Follow::last` to session B. Any later store push that deletes session A
(`listing_proves_gone`), retires it (`retired::is`), or puts it into its recovery card (`card::shows`: `Interrupted` or
`terminal_missing`) leaves session B's tuple and `empty_fleet` unchanged, so `Follow::check` does not notify,
`SessionPane::sync` never runs, and `prune_parked` is never called. Violates R-CZFGC, R-75PZX, and R-S4T8H. Turn 2
source verification identified four concrete side effects while the unpruned parked set stays alive: (1) its
direct-agent and shell-tab streams remain attached or reconnecting behind a deleted/retired/recovery session; (2)
`DirectAgentView::follow_store` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:812,2813-2833`) keeps observing every
store push and refreshing stale tunnels, and `TerminalSet::follow_tabs`
(`crates/gui/farhelm-gui/src/terminal/set.rs:1458-1525`) keeps shell tabs attached and attaches newly listed shell tabs
for a session that should be behind a recovery card; (3) `Attachments` stays alive, delaying `Drop` and thus delaying
`Notice::InterruptedUpload` promotion via `Carried`/`post_window_uploads`
(`crates/gui/farhelm-gui/src/terminal/attachments.rs:421-467`, R-DYVZK) until a later `sync`; (4) `DirectAgentView::new`
(`view.rs:827`) enrolls the surface in `text_size::Terminals`, so `text_size::any_terminal_open(cx)`
(`crates/gui/farhelm-gui/src/terminal/text_size.rs:140-147`) stays `true` even if the active session is on a card with
no open terminal, letting the text-size shortcut (`crates/gui/farhelm-gui/src/main_view.rs:392-401`) write
`PUT /api/preferences` (R-WQ1JJ). The two new tests `a_parked_surface_goes_when_its_session_does` and
`a_parked_surface_goes_when_its_session_shows_the_recovery_card` (`crates/gui/farhelm-gui/src/terminal/set/tests.rs`)
passed only by coincidence because no store push occurred between clicking `session-row-b` and pushing A's
removal/interruption, so `Follow::last` was still stale on A and notified once on the A->B mismatch. Additionally,
`SessionPane::park` (`session_pane.rs:670-676`) runs after `prune_parked` and checks `retired::is` and
`listing_proves_gone` but omits `card::shows(&key, cx)`, so a simultaneous recovery-card transition and selection change
can park a set behind its recovery card. How to verify: In `a_parked_surface_goes_when_its_session_does` or
`a_parked_surface_goes_when_its_session_shows_the_recovery_card`, push any benign store update (e.g., updating session
B's `last_activity_at`) after clicking `session-row-b` and before deleting/interrupting session A; observe that session
A's stream remains `FakePhase::Attached` and `view.upgrade()` stays `Some`. Fix: Have `SessionPane` also observe the
current store while `!parked.is_empty()` (or have `card::Follow` track parked keys' gone/retired/card states alongside
`selected`), and add `|| card::shows(&key, cx)` to the early-return guard in `SessionPane::park`
(`session_pane.rs:670-676`).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `queued-prompts/f1` (finding), group `queued-prompts`, findings log line 8
