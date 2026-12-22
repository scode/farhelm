# Turn header shows green Ready when a permission request is pending with no active turn

Reviewed commit: 742fa27886742f1dc9940d636fc645e45f3ad00a

## TLDR

When a directly integrated agent has a pending permission request while no turn is open (for example, a request raised
between turns or restored from a checkpoint), the pinned header at the top of the conversation shows a green `● Ready`
instead of `◆ waiting for your answer`, contradicting the sidebar (`Waiting`), the pinned approval bar, and the fact
that new prompts are held until the request is answered.

## Details

Bucket: `other` (UI/status-header contradiction on an uncommon between-turn or restored permission state; the pinned ask
bar stays intact with its full action and 400 ms guard, so there is no security or data-loss impact).

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `header_state` and `shows_ready_cue` gate `Operation::Waiting` on an open turn

Reviewer record `direct-agent-turn-layout/l11` (finding, log line 23); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:5811-5873`.

- Reviewed commit: `742fa27886742f1dc9940d636fc645e45f3ad00a`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: `#5893` also wrote "Only for a ready agent with a running turn, show the operation on one line..." in
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`) and "For a ready agent with an open turn..." in
  `CONTRACT/direct-agents.md` (`R-P2FZ3`), overlooking between-turn permission requests; fixing this should align both
  the view and those two spec sentences with `R-0STE1` and `acp.rs:3103`.

The supervisor explicitly supports pending permission requests while `phase == Ready` and `turn == None`
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:3542-3815` accepts `session/request_permission` without requiring an
active turn; `acp.rs:3103-3111` notes that a request can wait between turns or after checkpoint restore, holding new
prompts per `CONTRACT/harness-antigravity.md`, `R-7SXR6`). In that state `runtime.rs:2213` reports `waiting: true`
(`SessionStatus::Waiting`), `acp.rs:3108` holds submitted prompts, and `DirectAgentView::ask_bar` pins the approval bar
above the composer.

In `crates/gui/farhelm-gui/src/direct_agent/view.rs:5811-5847`, however, `DirectAgentView::header_state` consults
`self.transcript.operation()` (which prioritizes `Operation::Waiting` when `self.ask().is_some()`, `transcript.rs:1039`)
only inside `if let Some(turn) = self.transcript.turn()`. When `turn` is `None` and `self.transcript.ask().is_some()`,
`header_state` falls through to line 5847 and returns `HeaderLine::state(HEADER_READY, Tone::Added)` (`● Ready` in
green). Likewise, `shows_ready_cue()` (`view.rs:5864-5873`) does not check `self.transcript.ask().is_none()`, so a ready
agent with no prior turn and a pending permission request also draws `● Agent ready` below the transcript. This
contradicts `CONTRACT/direct-agents.md` `R-0STE1` ("`● Ready` in green whenever it takes prompts and no turn is
running").

How to verify: Feed a `DirectAgentSnapshot` with `phase: DirectAgentPhase::Ready`, `turn: None`, and a pending
permission request to `DirectAgentView` (or deliver `PermissionRequested` after `TurnFinished`), and inspect
`TURN_HEADER_ID` (it renders `● Ready` in `Tone::Added`).

Fix: In `DirectAgentView::header_state`, check `self.transcript.ask().is_some()` for a ready, non-exited agent before
falling back to `HEADER_READY` (rendering `◆ waiting for your answer` in `Tone::Warning` with `running: None` when no
turn is open), exclude pending asks from `shows_ready_cue()`, and align `R-P2FZ3` / `R-F20D9` wording.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-turn-layout/l11` (finding), group `direct-agent-turn-layout`, findings log line 23
