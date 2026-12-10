# Direct-agent Restart reply reports zero open tabs, bypassing Delete's open-tab confirmation

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

Right after restarting a directly integrated agent session that has open shell tabs, the Restart reply tells the helm
and desktop app that the session has zero open tabs (along with stale terminal-missing, activity, and notification
state). Until the next full session-list refresh, the open shell tabs disappear from the tab strip and deleting the
session either skips the mandatory open-tab confirmation (when Skip session confirmations is on) or omits the open tabs
from the Delete dialog — closing live shell tabs without informed consent.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### restart_direct_session reply uses stale entry.info instead of entry_info, dropping live open tabs (breaking Delete tab confirmation) and terminal_missing/activity/notifications

Reviewer record `g16/f4` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1933-1986
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest (upgraded from `other` in
Turn 3 after `g19` #94 confirmed the helm caches `RestartSession`'s returned `SessionInfo` verbatim — including
`tabs: []` and `terminal_missing: false` — and pushes it straight to the GUI; per `review_feedback_queue/AGENTS.md`
"Priority buckets", a destructive confirmation that omits open tabs or skips R-PAD9D's mandatory open-tab confirmation
destroys live shell-tab processes/work beyond what the user agreed to) **Confidence**: confirmed **TLDR**: Right after
restarting a directly integrated agent session that has open shell tabs, Farhelm's Restart reply tells the helm and GUI
that the session has zero open tabs (and hardcodes `terminal_missing = false` with stale activity/notifications). Until
the next full session-list refresh, the open shell tabs disappear from the tab strip, and deleting the session either
skips the mandatory open-tab confirmation (when "Skip session confirmations" is on) or omits the open tabs from the
confirmation dialog — destroying live shell tabs without the user's informed consent. **Details**:

- Revision note (Turn 3): upgraded bucket from `other` to `highest` based on `g19` #94 confirming helm/GUI cache
  `RestartSession`'s reply verbatim and `handlers.rs:3136-3153` confirming `ControlMsg::DeleteSession` has no
  `refuse_if_tabs_open` guard when the GUI sends an unconditional Delete for a running session.
- In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1933-1986`, `restart_direct_session` builds its reply
  by cloning `entry.info` (the static creation-time `SessionInfo`, whose `tabs` is always `Vec::new()`), updating only
  `invocation`, `agent_kind`, `launch`, `status = Unknown`, `annotation = None`, `restart_offer`, and
  `terminal_missing = false`, inserting `published` into `self.sessions`, ending the old host, and returning
  `self.with_checkout_metadata(info).await`.
- Concrete failure route (`highest` destructive-consent route):
  1. A directly integrated agent session has one or more live open shell tabs (which survive Restart per R-RS0C3 /
     R-46B1R).
  2. The user restarts the session. `restart_direct_session` replies with
     `SessionInfo { tabs: [], terminal_missing: false, .. }`.
  3. Per `g19` #94, the helm caches that `SessionInfo` verbatim and pushes it to the GUI (and GUI reads
     `terminal_missing` directly from the Restart reply).
  4. Before the next `ListSessions` refresh completes, the GUI shows 0 open tabs on the row. If the user triggers Delete
     on the session:
     - With "Skip session confirmations" enabled: R-PAD9D (`CONTRACT/sessions-delete.md`) requires single Delete on a
       session with open tabs to _always_ ask, judged from the row as drawn; seeing `tabs: []`, the GUI sends an
       unconfirmed unconditional `DeleteSession` (`only_if_nothing_alive: false, only_if_agent_ended: false`),
       immediately killing all open shell tabs and their user processes without asking.
     - With confirmations enabled: the Delete confirmation omits the open shell tabs, so Delete destroys live shell-tab
       work beyond what the confirmation disclosed.
  5. In addition, `terminal_missing` is hardcoded `false` (violating R-NMG3V when `publishable_direct` returned `None`
     or the new host died during old-host cleanup, hiding the recovery card),
     `last_activity_at`/`last_work_started_at`/`notifications` are stale from `entry.info`, and unlike `restart_reply`
     (`service/core.rs:13895-13903`), a `with_checkout_metadata` failure does not inform the caller that the restart
     already succeeded.
- How to verify: open a shell tab on a direct-agent session, restart the agent, and inspect `SessionInfo.tabs` on the
  Restart reply (it is `[]`).
- Fix: build the reply from `super::status::entry_info(&published)` and re-sample `terminal_missing` from
  `self.sessions` via `entry_terminal_missing` after `end_agent_host` and `with_checkout_metadata` (matching
  `restart_reply` at `service/core.rs:13893-13913`), preserving the "restart already succeeded" context if
  `with_checkout_metadata` fails. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g16/f4` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 19
