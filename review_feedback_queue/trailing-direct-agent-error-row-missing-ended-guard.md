# Stop, Delete, and Replace on a direct-agent Error row send no agent-ended guard

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

Stopping — or, with Skip session confirmations on, Deleting or Replacing — a directly integrated agent session whose row
showed Error sends no agent-ended precondition guard. If the CLI or another agent restarted that session after the row
was drawn, the action kills the newly restarted agent without asking.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Stop/Delete/Replace on a direct-agent Error row sends no agent-ended guard, allowing a race with a newly restarted agent

Reviewer record `g23/f3` (finding); location: crates/gui/farhelm-gui/src/session_list/stop.rs:69 (commit 25e286d63).

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: highest (process-loss destructive consent race; proposed drop as spec-accepted, refined in
  Turn 2)
- **Confidence**: confirmed
- **TLDR**: Stopping (or skipped-confirmation Deleting/Replacing) a directly integrated agent session whose row showed
  Error sends no agent-ended guard, so if the CLI or another agent restarted the session after the row was drawn, that
  newly restarted agent is killed.
- **Details**: In `crates/gui/farhelm-gui/src/session_list/stop.rs:66-87`, `guard(row)` sets
  `refuse_if_agent_running: shows_agent_ended(row)` (`row.info.agent_known_ended()`), and `delete::guard(row)`
  (`crates/gui/farhelm-gui/src/session_list/delete.rs:87-94`) likewise returns `DeleteGuard::Unconditional` for a
  directly integrated agent in `SessionStatus::Error`. Consequently, if a directly integrated agent is in `Error` and
  another client/CLI/agent restarts it between frame draw and supervisor execution, Stop (and skipped-confirmation
  Delete/Replace) kills the restarted agent without refusal, unlike a terminal agent's `Error` row which sets
  `refuse_if_agent_running: true` / `DeleteGuard::NothingAlive`. (Confirmed Delete and Replace do ask and warn
  `"the agent failed and may still be running; deleting/replacing kills it..."`, so those confirmed prompts match
  `DeleteGuard::Unconditional`.)
- **possible_cover**: `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` R-5939G; `CONTRACT/session-status-row.md`
  R-NDD3T; `CONTRACT/destructive-consent.md` R-9BG71, R-CR7XB
- **proposed_drop**: spec-accepted (`could_be_highest: yes`, reported as `finding` with `proposed_drop` for the
  independent drop check). Verbatim detail text checked across all governing rules:
  1. `CONTRACT/session-status-row.md` R-NDD3T (detail, lines 410-411):
     `"- **Error**: the agent process could not be started at all, or, for a directly integrated agent, it started but its protocol session could not be opened or kept (R-N0Z5E); that Error stays after the process ends."`
     Thus a direct-agent `Error` row does not show an ended agent or nothing alive.
  2. `CONTRACT/destructive-consent.md` R-9BG71 (detail, lines 88-93):
     `"- a Delete or Replace whose prompt said nothing was alive (or that asked nothing, because the session showed nothing alive) is refused if the agent or any terminal tab is running; - a Delete or Replace whose prompt warned only about open terminal tabs is refused if the agent is running again; - a Stop whose click showed no tabs is refused if any tab is open; - a Stop whose click showed an ended agent is refused, before stopping anything, if the agent is alive again or cannot be confirmed ended;"`
     Under R-NDD3T, none of these ended-agent / nothing-alive branches apply to a direct-agent `Error` row (same as
     `Unknown` or `Idle`), and under R-CR7XB
     (`"Each skipped action runs on the first click through the ordinary action path, with consent from the state shown by that render"`)
     skipped-confirmation Delete/Replace authorizes ending an agent the row did not show as ended.
  3. `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` R-5939G (detail, lines 385-391):
     `"A directly integrated agent's Error can be a failed protocol session whose agent still runs, idle (R-NDD3T, the supervisor's R-N0Z5E), so its row does not show an ended agent and Stop sends no agent guard; a terminal agent's Error, a program that never ran, still does. Accepted gap: R-9BG71's race for such a row. A Stop from it also ends an agent the command line or another agent restarted after the row was drawn, since the request can name only whether anything runs, not which run the row showed."`
  - **Caveat for drop check**: `R-5939G`'s `Accepted gap` sentence explicitly names `Stop` only, whereas `stop.rs:81-83`
    also notes skipped-confirmation Delete/Replace; for Delete/Replace the drop relies on `R-NDD3T` + `R-9BG71` +
    `R-CR7XB` (treating direct-agent `Error` like `Unknown`/`Idle`, where the row does not show nothing alive).

### Triage notes

Independent drop check `DR-06` returned `DISAGREE`: no product rule in `CONTRACT/` accepts this consent-guard gap,
module rule `R-5939G` cannot waive product rule `R-9BG71` (and `R-5939G`'s accepted-gap text names `Stop` only, omitting
`Delete` and `Replace`), and the matching `TODO.md` note sits under `## Plan follow-ups`, not `## Planned`. Note for
triage precision from `DR-06`: when confirmations are _not_ skipped, Delete and Replace do ask and warn that the agent
failed and may still be running, whereas Stop without tabs and skipped-confirmation Stop/Delete/Replace act unasked with
no agent-ended guard.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g23/f3` (finding, verified), group `g23-gui-launcher-sessions-settings`, findings log line 8
