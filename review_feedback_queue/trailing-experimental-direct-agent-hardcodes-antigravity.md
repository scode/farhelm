# Shared experimental direct-agent UI hardcodes "Antigravity (ACP)" behind harness-agnostic predicates

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

Both the terminal Agent tab tooltip and the experimental notice at the top of a directly integrated agent's transcript
now hardcode "Antigravity (ACP)" inside shared code gated only by `is_experimental`. While harmless while Antigravity
(ACP) is the only experimental direct agent, any future experimental harness will be mislabeled as Antigravity (ACP).

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Terminal Agent tab tooltip hardcodes 'Antigravity (ACP)' for any experimental harness

Reviewer record `copy-sessions-terminal-and-smoke/f3` (finding, log line 3); location:
`crates/gui/farhelm-gui/src/terminal/set.rs:751`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (code-rule / future-harness correctness bug; no current user-visible error while Antigravity
  (ACP) is the only experimental harness).
- Confidence: confirmed.
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/terminal/set.rs:748-754` (`main_tab_words`), commit
`6add9ae0fa3031f713300ec3e064f2615a818e5d` replaced the harness-agnostic tooltip
`"Agent: show the session's experimental, directly integrated agent"` with
`"Show the session's Antigravity (ACP) view (experimental)"` inside the
`else if crate::direct_agent::is_experimental(key, cx)` branch. `is_experimental` reads `LaunchHarness::is_experimental`
(not Antigravity specifically), and shared GUI code must not hardcode a specific harness name behind a harness-agnostic
capability predicate (`INTERNALS.md` R-48XTJ, `CONTRACT/direct-agents.md` R-X7A0R,
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` R-MVNCQ). Any future experimental harness — direct-agent or
otherwise — would be falsely labeled "Antigravity (ACP)" on its Agent tab tooltip.

- Verification: Read `crates/gui/farhelm-gui/src/terminal/set.rs:736-757`, `INTERNALS.md` R-48XTJ,
  `CONTRACT/direct-agents.md` R-X7A0R, and `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` R-MVNCQ.
- Fix: Restore harness-agnostic wording (e.g., `"Show the session's experimental agent view"`) or obtain the agent's
  display name dynamically from the session row's `LaunchHarness`/`AgentKind`.

### EXPERIMENTAL_NOTICE hardcodes 'Antigravity (ACP)' in shared direct-agent surface code, violating R-MVNCQ

Reviewer record `direct-agent-and-trash-focus/l1` (finding, log line 3); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:363`.

- Reviewed commit:
  `6add9ae0fa3031f713300ec3e064f2615a818e5d (also present at pinned tip 9236782a9d43bff28bef935e336314d2cd6887aa)`
- Suggested bucket: other (no current user-visible breakage because Antigravity (ACP) is the only experimental direct
  agent today, but it violates R-MVNCQ and will mislabel any future experimental direct-agent harness).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

Commit 6add9ae0fa3031f713300ec3e064f2615a818e5d (#5669) changed `EXPERIMENTAL_NOTICE` at
`crates/gui/farhelm-gui/src/direct_agent/view.rs:363-364` from: "Experimental: Farhelm drives this agent through its
protocol instead of showing its own terminal, and the integration may still change." to: "Experimental: Farhelm renders
this Antigravity (ACP) session directly instead of in a terminal. Behavior may still change."

This constant is rendered unconditionally whenever `self.experimental` (derived from `LaunchHarness::is_experimental`)
is true at `crates/gui/farhelm-gui/src/direct_agent/view.rs:6102-6111`.

This violates `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, `R-MVNCQ`: "whether the surface shows the
experimental notice and `· exp` is read from the session's pushed row through `LaunchHarness::is_experimental`, the one
place an integration is marked experimental. No code here names a harness." It also conflicts with the harness-agnostic
principle in `CONTRACT/direct-agents.md`, `R-X7A0R` ("what is experimental comes from the agent type alone (R-48XTJ)")
and `INTERNALS.md`, `R-48XTJ`.

How to verify: Inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:363-364` and `:6102-6111` alongside
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-MVNCQ`).

Fix: Rewrite `EXPERIMENTAL_NOTICE` in plain, harness-agnostic language (e.g. "Experimental: Farhelm renders this agent
session directly instead of in a terminal. Behavior may still change.") — or if the notice is intentionally meant to
name the harness, source the display name from the session's `LaunchHarness` via the exhaustive harness map and
reconcile `R-MVNCQ`.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-sessions-terminal-and-smoke/f3` (finding), group `copy-sessions-terminal-and-smoke`, findings log line 3
- `direct-agent-and-trash-focus/l1` (finding), group `direct-agent-and-trash-focus`, findings log line 3
