# Permission ask bar starts and spends its 400 ms guard while covered, inactive, or hidden

Reviewed commit: 9ed65118144478782529b254b20827880d7e9f7c

## TLDR

The direct-agent permission bar starts its 400 ms anti-accidental-click timer while hidden behind a reconnect card,
inert veil, modal dialog, inactive window, or another tab or session, so an Allow key or click can fire immediately the
instant the prompt becomes visible.

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Permission ask bar starts and spends its 400 ms guard while covered, inactive, or hidden on another tab/session

Reviewer record `perm-ui-input/l1` (finding, log line 12); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3261`.

Turn 3 synthesis revision of l1: added Scenario 5 (tab_hidden / SessionPane::park leaving rendered_ask armed so an
in-progress <400 ms guard finishes elapsing while off-screen and returning admits input before the returned-to frame is
even presented) and noted shared root cause with perm-replay-restart/f2 in possible_cover.

Reviewed commit: 9ed65118144478782529b254b20827880d7e9f7c (still present at ed4d8a9e425a8ac22f1a643d9286606d8dddab8b)
Suggested bucket: highest Confidence: confirmed proposed_drop: none possible_cover: Shares Scenarios 1-2 root cause with
perm-replay-restart/f2 (same ask_bar/went_live/set_inert guard bypass in view.rs); deduplicate at recording time while
retaining Scenarios 3-5 (focus-taking layers, inactive window, and tab_hidden/park off-screen guard expiry). Caveats:
Scenario 1 (reconnect catch-up) requires a frame render and >= 400 ms between Snapshot and ReplayComplete/ReplayIdle
(channel.rs sets replay_idle = 5 s, and batches > 64 events or network latency separate Snapshot from ReplayComplete).
Scenario 2 (inert surface) requires a permission request to arrive or change while the unavailable card and inert scrim
cover the pane and clear >= 400 ms later. Scenario 3 (focus-taking layer) requires a permission request to arrive or
change while a modal dialog, menu, or anchored confirmation (layers::focus_layer_open) is open for >= 400 ms. Scenario 4
(inactive window) requires a permission request to arrive or change while the Farhelm OS window is unfocused
(!window.is_window_active()) for >= 400 ms. Scenario 5 (tab_hidden / SessionPane::park) applies when an ask remains
waiting unchanged across switching to a shell tab or parking the session out of view: if the user switched away within <
400 ms of the ask appearing (or returns later), the guard finishes elapsing off-screen and ask_ready() is immediately
true on return before the returned-to frame is presented (whereas a request that arrives or changes while already hidden
is cleared by release_rendered_ask() and does get a fresh guard on return). In all five cases, both keyboard shortcuts
and Button clicks (option_clicked -> answer_rendered -> ask_ready) bypass the guard. TLDR: The 400 ms
anti-accidental-approval guard on direct-agent permission requests can silently expire while the request is hidden,
disabled, or out of focus behind the reconnect overlay, the host-unavailable scrim, a modal dialog or menu/popover, an
unfocused Farhelm window, or another tab/parked session. As soon as the overlay clears or you return to the tab — even
before the uncovered frame is presented — a single keystroke or click can immediately approve the permission request
with zero guard delay. Details: In crates/gui/farhelm-gui/src/direct_agent/view.rs (at
9ed65118144478782529b254b20827880d7e9f7c: ask_bar lines 3206-3235, render line 4266, set_inert line 955, went_live line
1467, ask_ready line 1971; at HEAD ed4d8a9e425a8ac22f1a643d9286606d8dddab8b: ask_bar lines 3261-3290, render line 4321,
tab_hidden lines 953-956, set_inert lines 962-982, went_live lines 1503-1532, ask_ready lines 2026-2044, option_clicked
lines 1979-2005), DirectAgentView::render unconditionally calls self.ask_bar(window, cx), and ask_bar unconditionally
constructs RenderedAsk and registers crate::prompt::when_shown(window, ...) whenever self.transcript.ask() is Some and
rendered_ask differs in connection or request. Unlike prompt::ActionFrame::capture(data, offer, window)
(crates/gui/farhelm-gui/src/prompt.rs:1240-1258), which includes availability/offer in its reuse key so a frame drawn
while unavailable cannot be reused once ready, ask_bar omits availability (usable = self.is_live() && !self.inert &&
!answering), layer occlusion (!layers::focus_layer_open(window, cx)), and window activation (window.is_window_active()),
and neither went_live(), set_inert(false), tab_hidden(), nor SessionPane::park clears rendered_ask.

Concrete routes violating R-N40W8, R-K1HWE, and R-TS3VJ (affecting both keyboard shortcuts and Button clicks via
option_clicked -> answer_rendered -> ask_ready):

1. Reconnect catch-up (!self.is_live()): DirectAgentView::output(Snapshot) increments self.connection (HEAD
   view.rs:1374) and populates self.transcript.ask(), while self.live remains false and self.recovery keeps
   chrome::reconnect_card (view.rs:4429) over the pane until ReplayComplete or ReplayIdle (5 s watchdog in
   crates/farhelm-helm-client/src/channel.rs:81). A render during catch-up executes ask_bar(), binds RenderedAsk to the
   new connection, and fires when_shown while buttons are disabled (!usable) and the reconnect card covers the pane.
   went_live() sets self.live = true and clears self.recovery without invalidating rendered_ask, so ask_ready()
   immediately returns true (0 ms guard, before the live frame is presented).
2. Inert surface (self.inert == true): While the unavailable card covers the pane (session_pane.rs:620), DirectAgentView
   keeps rendering under chrome::inert_scrim (view.rs:4430, .occlude()) with no composer. A request arriving or changing
   while inert creates RenderedAsk and spends its 400 ms guard behind the unavailable card/scrim; set_inert(false)
   leaves rendered_ask intact.
3. Open focus-taking layer (layers::focus_layer_open(window, cx)): While a modal dialog, menu popover, or anchored
   confirmation is open (layers.rs:52, 1870), stream output notifies DirectAgentView, which re-renders behind the layer,
   executes ask_bar(), and fires when_shown. Dismissing the layer >= 400 ms later returns focus to the editor (R-DK175 /
   R-40VYY) with ask_ready() already true and 0 ms guard.
4. Inactive OS window (!window.is_window_active()): While the Farhelm window is unfocused/behind another app, stream
   updates still notify and render DirectAgentView, firing when_shown and expiring the 400 ms guard before the user
   switches back.
5. Hidden shell tab or parked session (tab_hidden() at view.rs:953-956, SessionPane::park at session_pane.rs:661-695):
   Neither clears self.rendered_ask. If a request appears and the user switches away within < 400 ms (or returns later
   to an unchanged request), shown_at keeps counting down while off-screen and ask_ready() immediately returns true upon
   switching back, before the returned-to Agent tab frame is even presented.

How to verify: Source inspection of view.rs:ask_bar, went_live, set_inert, tab_hidden, ask_ready, option_clicked,
render, session_pane.rs:park, and prompt.rs:ActionFrame::capture; or a GPUI test covering any of the five transitions.

Fix: Gate RenderedAsk arming/when_shown on the ask bar actually being usable, uncovered, and in an active window
(self.is_live() && !self.inert && !layers::focus_layer_open(window, cx) && window.is_window_active()): clear
self.rendered_ask (or reset shown_at) whenever any condition is false, in went_live(), set_inert(false), tab_hidden(),
when parking/unmounting the surface, and on window deactivation/activation, so when the ask bar next renders live,
visible, uncovered, and active, a fresh when_shown callback starts the 400 ms guard from that frame's presentation.

### Corroborating record: Ask bar 400 ms guard starts behind reconnect_card/inert_scrim on Snapshot and is not reset by went_live() or set_inert(false)

Reviewer record `perm-replay-restart/f2` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:1336,1374,1503-1532,3261-3290`.

Reviewed commit: 79e63d6baeffb8b64e2692803a795bce2bb094af Suggested bucket: highest (consent/approval guard bypass on a
security boundary: a permission request presented behind chrome::reconnect_card or chrome::inert_scrim can be approved
immediately by a keypress or click at the moment the overlay clears, before the user has had 400 ms — or even one
visible frame — to read the uncovered ask bar; note that the route is established in shipped code, and if triage
considers the overlay's semi-transparent scrim partially readable or treats the timing window as degrading UX rather
than bypassing consent, it could move to high, so surfacing as highest per review_feedback_queue/AGENTS.md) Confidence:
confirmed proposed_drop: none possible_cover: overlaps with cross-group lead perm-ui-input/l1 (same root cause in
DirectAgentView::ask_bar, here traced through 79e63d6b's release_rendered_ask and Snapshot/ReplayComplete/ReplayIdle
catch-up lifecycle) Caveats: When Snapshot and ReplayComplete arrive in the same deliver() batch with no frame drawn in
between, self.connection += 1 keeps ask_ready() false until the first uncovered draw, and when ReplayIdle fires before
Snapshot, output() bumps self.connection and calls went_live() together so the guard also waits for the uncovered draw.
The bug triggers whenever at least one frame renders between Snapshot (or a replay PermissionRequested) and
ReplayComplete/ReplayIdle (e.g. multi-batch catch-up or the 5-second ReplayIdle timeout in
crates/farhelm-helm-client/src/channel.rs:81), or whenever a request arrives/changes while self.inert is true. TLDR:
While a direct-agent pane is covered by the Reconnecting card or the host-unavailable scrim, a waiting permission
prompt's 400 ms accidental-approval guard already runs and expires behind the overlay. The instant the connection goes
live and the card disappears, a stray Enter, y, a, n, or digit can approve the request before the user has even seen it
uncovered. Details: In crates/gui/farhelm-gui/src/direct_agent/view.rs:

1. Commit 79e63d6b added release_rendered_ask() (lines 1738-1746), called in output() (line 1336) right after
   self.transcript.apply(output), specifically to ensure a new or replaced request gets a fresh RenderedAsk and a fresh
   400 ms ASK_GUARD (R-N40W8, R-K1HWE). For a reattach's Snapshot carrying an identical request, release_rendered_ask()
   intentionally preserves rendered_ask (keeping pick) and relies on output() bumping self.connection += 1 (line 1374)
   so the next ask_bar() draw rebuilds RenderedAsk and restarts the guard for the new connection.
2. However, on a reattach, StreamState::Attached sets self.live = false and self.caught_up = false while keeping
   self.recovery = Some(...) (lines 1536-1555). When Snapshot arrives in a deliver() batch before ReplayComplete or
   ReplayIdle (replay_idle is 5 seconds in crates/farhelm-helm-client/src/channel.rs:81), deliver() calls cx.notify()
   (line 1265) while self.live is still false and chrome::reconnect_card (a full-pane absolute scrim + card at
   chrome.rs:306-322) is painted over prompt_area (view.rs:4426, 4429).
3. DirectAgentView::render unconditionally calls self.ask_bar(window, cx) (line 4321), and ask_bar() (lines 3261-3290)
   creates the new RenderedAsk with connection = self.connection (already bumped at line 1374) and schedules
   crate::prompt::when_shown(window, ...) (lines 3278-3280) regardless of self.is_live() or self.inert. When that
   covered frame presents, shown_at is recorded even though usable is false (line 3297) and reconnect_card covers the
   ask bar.
4. When ReplayComplete or ReplayIdle arrives >= 400 ms later, replay_ended() calls went_live() (lines 1488-1532), which
   sets self.live = true and self.recovery = None (removing reconnect_card) without invalidating rendered_ask or
   resetting shown_at. Because rendered_ask.connection already equals self.connection and shown_at elapsed >= ASK_GUARD,
   ask_ready() (lines 2026-2044) becomes true immediately at went_live() — even before the uncovered frame is drawn or
   presented.
5. The same bypass occurs under self.inert: render() calls ask_bar() behind chrome::inert_scrim (line 4430), arming
   shown_at while inert, and set_inert(false) (lines 962-982) does not reset rendered_ask.

This violates R-N40W8 (CONTRACT/direct-agents.md:145-147: 'The 400 ms guard applies to both keys and clicks. It starts
again when the request is presented on a new connection or a new request, changed action, changed details or changed or
reordered answers appear') and R-K1HWE (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:391-395).

Verification: In crates/gui/farhelm-gui/src/direct_agent/tests.rs, deliver Reconnecting -> Attached -> Snapshot(with
pending permission) -> draw/present frame -> advance clock by 400 ms -> deliver ReplayComplete (or ReplayIdle) ->
immediately press 'y' or Enter without advancing the clock again, and assert no RespondPermission is sent until an
uncovered live frame has been presented and 400 ms have elapsed. Repeat for set_inert(true) -> PermissionRequested ->
draw/present -> advance 400 ms -> set_inert(false) -> immediate 'y'.

Fix: Do not arm RenderedAsk / call prompt::when_shown while the ask bar cannot be interacted with (!self.is_live() ||
self.inert), or clear/reset rendered_ask's shown_at (preserving pick if desired for an identical request) in went_live()
and set_inert(false) — and coordinate with perm-ui-input/l1 for modal dialog coverage as well.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-ui-input/l1` (finding), group `perm-ui-input`, findings log line 12
- `perm-replay-restart/f2` (finding, duplicate), group `perm-replay-restart`, findings log line 8
