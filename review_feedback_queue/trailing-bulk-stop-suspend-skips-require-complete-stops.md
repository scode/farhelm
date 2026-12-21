# Bulk Stop and suspend skips require_complete_stops on press and quiet after_activity dispatch

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81

## TLDR

When you mark multiple sessions on the same sandbox or container (for example under the Running filter) and press Stop
and suspend, if one of those sessions finishes running and leaves the filtered list between render and press or while
Farhelm checks host activity, Farhelm silently drops it from the Stop list, stops only the remaining marked session(s),
and suspends the environment—leaving the dropped marked session and its open terminal tabs unstopped and frozen, still
marked, with no warning or row explanation.

## Details

Bucket: `high` (borderline `high`/`other`; no unconsented destruction occurs because the dropped target is frozen rather
than stopped and a still-Running dropped target triggers the activity warning, but an Idle marked target with open tabs
is silently left unstopped and frozen contrary to `R-KS7NC`; triage may lower to `other`). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Bulk Stop and suspend skips require_complete_stops on press and quiet after_activity dispatch, silently turning a filtered-out marked target into an unstopped frozen bystander

Reviewer record `bulk-env-gui/l2` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:437-439`.

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81 Suggested bucket: high (could be other; no unconsented
destruction occurs since the dropped target is frozen rather than stopped, and a still-Running dropped target triggers
the activity warning) Confidence: confirmed proposed_drop: none possible_cover: none

TLDR: When you mark multiple sessions on the same sandbox or container (for example under the Running filter) and press
Stop and suspend, if one of those sessions finishes running and leaves the filtered list between render and press or
while Farhelm checks host activity, Farhelm silently drops it from the Stop list, stops only the remaining marked
session(s), and suspends the environment—leaving the dropped marked session and any of its open terminal tabs unstopped
and frozen, still marked, with no warning or row explanation.

Details:

- `CONTRACT/session-list.md` `R-KS7NC` requires: "Each action takes all eligible marked sessions on a host together or
  none of them." For Confirm after a modal, `send_environments`
  (`crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:576-578`) enforces this by calling
  `action.require_complete_stops(&drawn)` after `checked` and `still_shown`, withholding the host with
  `SELECTION_CHANGED` if any Stop target on that host disappeared (`filtering_a_stop_target_withholds_its_host`).
- However, `require_complete_stops` is never called on the press path (`bulk_environment`, lines 437-439) or on the
  `after_activity` path (lines 514-544):
  1. In `bulk_environment` (`lines 437-439`), `drawn.checked(...)` and `self.still_shown(&mut action, ...)` remove any
     row that disappeared from `meta.order` (for example, a session under the Running status filter that just became
     Idle). That already-shrunk `action` is stored in `Checking { action, ... }` without checking
     `require_complete_stops(drawn)`.
  2. In `after_activity` (`lines 515-543`), `drawn.checked(...)` and `self.still_shown(&mut action, ...)` again remove
     any newly hidden/gone row from `action.rows`. Because `still_shown` removes the row instead of marking
     `eligibility = Err(...)`, `action.rows.iter().any(|row| row.eligibility.is_err() || ...)` no longer sees the
     dropped row (nor its open tabs!). If the dropped session is now Idle (not Running), `activity[&group.id].asks(...)`
     is also `false`, so `asks` is `false`.
  3. `after_activity` then calls `self.send_environments(action, cx)` (`line 542`), passing the already-shrunk `action`
     as `drawn`. Inside `send_environments`, `action.require_complete_stops(&drawn)` compares `action` against itself
     and detects nothing.
- As a result, Farhelm silently dispatches `POST /api/hosts/{id}/stop-and-suspend` for only a strict subset of the
  marked sessions on that host and freezes the dropped marked session unstopped (even if it had open terminal tabs and
  confirmations were enabled), without prompting or leaving any row explanation.
- Note on the second part of the original lead: calling `still_shown` inside `send_environments` after modal
  confirmation is intentional and matches `R-G7ACS` ("On Confirm drop only hidden, unmarked or host-excluded targets...
  Withhold a host losing a Stop at Confirm").
- Verification: Mark `a` (Running, 0 tabs) and `b` (Running, 1 tab) on Host 2 under the Running filter (confirmations
  off or on). Press Stop and suspend; while `GET /api/sessions?host=2` is pending, push a filtered session list
  containing only `a` (because `b` transitioned to Idle), then answer the activity read with
  `[a (Running), b (Idle, 1 tab)]`. Observe no prompt opens and `POST /api/hosts/2/stop-and-suspend` is sent for `[a]`
  only, leaving `b` unstopped and marked with no outcome line.
- Fix: Call `action.require_complete_stops(drawn)` after `still_shown` in both `bulk_environment` (before launching
  activity reads) and `after_activity` (before computing `asks` / calling `send_environments`), and ensure a host whose
  Stop set shrank is withheld with `SELECTION_CHANGED` (or, if intended to prompt when a session is explicitly unmarked
  during the read as in `a_removed_stop_target_becomes_a_bystander`, distinguish unmarking from filter-hiding /
  authoritative disappearance so filter-hidden marked targets always withhold the host rather than silently
  partial-stopping it).

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `bulk-env-gui/l2` (finding), group `bulk-env-gui`, findings log line 8
