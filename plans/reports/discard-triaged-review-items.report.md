### What this was about

The trailing code review files each finding it makes in the review feedback queue, and the queue only shrinks when an
outcome is carried out. On the 2026-12-12 triage you marked 23 of those findings `discard` ("not worth engineering time
at this time"), each with the triage page's per-item reasoning recorded in its triage outcome. They stayed in the queue
until someone removed them. You also approved, when this plan was set up on 2026-12-13, doing all 23 in one grouped
bookkeeping PR instead of one PR per outcome.

The 23 findings were all narrow or internal. Grouped by area:

- Agent harness edge cases: an Antigravity (TUI) initial prompt combined with a bare `--` in Custom permission flags; a
  Claude Code status-detection case for a screen prefix no real Claude Code screen shows; cloning a pre-retirement
  Cursor session's Custom permission flags into an agent-less template; end-to-end fixtures for retired Cursor sessions
  that do not match what older helms saved; a docs caveat for Antigravity (ACP) sessions saved before mid-turn prompts
  existed.
- Agent sessions that run over the agent protocol (ACP), mostly around `/clear`, settings and slash commands: a stale
  viewer racing a `/clear`; the settings shown, and the value assumed, when an agent leaves out its option list or the
  current value; setting lists longer than 64 entries after `/clear`; six cases, in one finding, of contrived setting
  identities in the slash menu; a message over 4 MiB whose tail happens to parse as a message; a cancelled turn with
  more than 256 tool calls open at once; a final reply without a trailing newline right after lost output; saved session
  checkpoints that only a hand-edited file could make inconsistent; an upload finishing in the same frame as a slash
  command is chosen; and the caret scrolling out of view after completing a very long slash command name.
- Settings: Close pressed while a Tensorlake key save is still running and another key draft is unsaved, and a second
  Close inheriting the first one's refusal while two slow operations overlap.
- The launcher's template rows: no cap or fixed text width with very many templates (no slowdown measured).
- Internal tooling and comments: a crash window in the agent records tool that could hide a re-created log file, a log
  comment that cites a removed note, a protocol comment about when session history replay ends that the agent view no
  longer follows, and a stale code comment about how the agent's mode is kept after `/clear`.

The PR deletes the 23 feedback files, removes their lines from the queue's index, and moves their 23 triage outcomes to
the end of the triage outcomes archive with their execution recorded as done (discarded per triage), pointing at the PR.
Nothing else changes: no code, test, spec, docs page or changelog fragment.

### Things you should know

- The 23 archive entries were appended in the order they had in the triage outcomes file, and the older archive entries
  were not touched. A script checked that the archive only grew at its end, that every queued feedback file still has
  exactly one index line (219 remain), and that nothing in the repository refers to the removed items apart from the
  plan file and the archive entries this PR added.

### Open questions and possible follow-ups

None.

### The PRs

- #5405: deletes the 23 discarded review feedback items and archives their triage outcomes.

### Checks

Run now, on the PR's final commit:

- A throwaway verification script kept outside the repository: index and files on disk match one to one, the archive is
  append-only, and the 23 moved entries appear in the order they had in the triage outcomes file. Passed.
- `dprint check` on the queue index and the triage outcomes file: clean. On the archive, the only differences dprint
  reports are in old, frozen entries far above the appended region; the appended region is clean.
- `python3 -B scripts/spec-for check`: 0 errors (238 warnings, all pre-existing).
- `python3 scripts/check-agents-md.py`: 0 errors (6 warnings, all pre-existing).
- A search of the repository for the 23 removed item names: no references remain outside the plan file and the archive
  entries this PR added.

Reused: none.

Skipped: every Rust, JavaScript, desktop, installer and provisioning test. The change is Markdown bookkeeping only and
cannot affect code, generated artifacts or executable examples. No changelog fragment, since the PR is a `chore` with no
user-facing effect.

### Review gate

The plan's review gate (one fresh-context reviewer at high effort, general review charter) found no problems. It
suggested using one PR link form for all 23 execution records, which the PR does.

The whole-stack spec-compliance review was clean. The PR edits no spec file and makes no rule false. No spec text cites
any of the removed items, and every finding was record only: the two rules the plan had to honor (keep the PR to queue
and ledger bookkeeping, and do nothing beyond what the triage outcomes decided) both hold. The one departure from the
written process, grouping the outcomes into one PR instead of one each, is covered by your planning approval.

### Landing

#### What landed with it

This plan was the only one in its round. Since the stack was based, main gained only plan bookkeeping, so nothing could
interact with it. The stack rebased without conflicts, and #5405 merged.

#### Fixes made at landing

None. Nothing in the executor's report was made untrue by the landing.

#### Review

The spec-compliance reviewer found the change compliant, with nothing to fix. It also checked the bookkeeping the
landing relies on, mechanically, comparing the stack's base with its rebased tip:

- The 23 removed feedback items are exactly the 23 the plan lists. Each was a discard outcome from your 2026-12-12
  triage, scheduled to this plan.
- The review queue's index lost exactly those 23 entries. The 219 items left match the 219 index entries one to one.
- The 23 triage outcomes moved to the end of the outcome archive unchanged except for their Execution field, which now
  records the discard and this PR. The remaining 219 outcomes and the older archive entries are untouched.
- Nothing in the code, the specs, the docs or the instructions refers to a removed item.

Landing all 23 in one PR rather than one PR each follows your planning decision of 2026-12-13.

#### Possible follow-ups

None from the landing. As the reviewer noted, a discard leaves the problems those findings described where they were.
Four alleged a departure from a product rule:

- the initial prompt landing after a bare `--` in Antigravity's custom flags;
- unconfirmed settings shown as current after `/clear`;
- the launcher's template rows not using a computed text width;
- the mid-turn wait rule and docs not naming the exception for sessions restored from older checkpoints.

They are now recorded only in the archive, so a later review may raise them again.

#### Checks

The checks ran at the rebased tip (`52719d28`); the merged commit differs from it only in `plans/`. The change only
edits and removes Markdown that nothing generates or executes, so only the checks that read those files ran.

- `python3 -B scripts/spec-for check`: 0 errors and 238 warnings, the same warning count as main has without this plan.
- `python3 scripts/check-agents-md.py`: 0 errors, with only the 6 warnings main already has.
- `dprint check` on the three changed Markdown files: `TRIAGE_OUTCOMES.md` and `review_feedback_queue/INDEX.md` pass.
  `TRIAGE_OUTCOMES_ARCHIVE.md` fails only on older entries that were already unformatted on main; the 23 entries this
  plan appended are formatted.

Skipped: every Rust, JavaScript, desktop, installer and provisioning test, since a Markdown-only change cannot affect
them. Hosted CI runs only on demand and was not run.
