### What this was about

A missing program could produce a raw system error or send someone looking in the Codex settings folder. A checkout
could look frozen while it waited for the same repository's cache, then bury the cause of a failure. When Farhelm missed
a conversation, Replace could look like the only way forward. When Trash got stuck, users could have to guess which file
failed and where the folder had moved.

### Things you should know

Triage chose to explain these six problems where they happen and keep the existing safeguards. Launch errors now point
to what to check on the host. Shell aliases do not supply executables. A waiting line appears during cache contention.
If a fetch and the subsequent rebuild both fail, the message distinguishes the two causes. Lock order and timeouts are
unchanged.

When Farhelm missed the conversation, Restart with… can still work for an agent with a saved resume command or a direct
integration that supports resuming. The old Grok agent is excluded. Enter the conversation ID or session file in the
Restart menu. Replace removes the previous Farhelm session and its output and starts fresh. Recovery then depends on
whether the agent kept its own conversation and can reopen it. Farhelm still refuses an unverified automatic restart.
Trash shows the failing entry when known and lets users copy the folder path. During removal it prefers the hidden
folder, then the original, then the recorded path if neither can be verified. That last path can be stale. It gives no
new permission to delete. Mounts and replacements remain protected.

### Open questions and possible follow-ups

- A separate, pre-existing message while Farhelm retries reading a conversation report can suggest Restart with… for a
  custom agent even when its configuration cannot resume by name. Nothing is stopped. I recommend checking the actual
  command before offering that advice in a focused follow-up. This temporary read failure falls outside the
  missing-conversation changes.
- The user experience effort still has work in review and in the queue. The completed TODO is gone. These fixes show
  that the existing evidence can support specific recovery advice without changing how launches or deletion work. I
  recommend continuing the planned work and adding only the custom-agent check above at the next review. There are no
  unplanned effort TODOs, and broader changes to restart policy would need separate evidence.

### The PRs

- [#7322](https://github.com/scode/farhelm/pull/7322/changes) explains launch failures, checkout waits and checkout
  failures.
- [#7331](https://github.com/scode/farhelm/pull/7331/changes) points users to Restart with… when Farhelm missed the
  conversation.
- [#7337](https://github.com/scode/farhelm/pull/7337/changes) identifies the failing entry and provides the current
  Trash folder path for copying.

### Checks run, reused and skipped

Linux development runs used `python3 scripts/record-test-run.py` with `cargo nextest run --locked`, four slots and zero
retries. No runtime skips were reported in the final selections.

- Launch and checkout at cc143dd9 passed 286 tests (4ec42a4d-eeda-47a6-a9b8-972b3f56c951). Selected supervisor and app
  library and e2e modules for launch, spare take and build, repository cache, session hold, structured launches, launch
  sentinel, lifecycle, command shell and GitHub checkouts. An earlier stale validation label in the hostile URL test
  failed (bd7ee8b3-73f5-475d-bea8-7e35a007d740). The corrected refusal test passed alone and in the selection.
- Restart, capture, notifications, session list deletion, cards and headers across protocol, supervisor and GUI at
  41bbcdbe passed 655 of 657 (f633a021-46b9-4c84-ba4e-bb64a44b0b59). Two assertions still expected the old sentence
  break and lowercase letter. Both passed at f40c05d1 (14a292d0-cc8a-4f39-a8b1-c3718ea40b44). Reused the 655 individual
  results because only those two tests and image hashes changed. Inspected all four updated interrupted and
  missing-terminal cards in light and dark after a full `scripts/check-gui-goldens.py --update`
  (e8277b9a-97a7-440d-a6cc-9de0563f20d0). Text and controls fit.
- Trash removal, dialog and notification tests at 3900e7db passed 160 cases (f7617110-3d5d-4d5f-8d8e-c9a63974e43f).
  Early test and render attempts stopped at a GUI compile error (24a8ae1a-891a-493d-a372-d445f463c8f2 and
  13793efe-1171-4ee6-876d-ed3acce0eace). Corrected the layout call. A host restart cleared local pre-restart evidence.
  Recovered the full render at 20d92295 (37c77069-e1a7-4707-aa67-65302b931ffd), all 892 hashes unchanged, and reran
  Trash checks. Later Trash edits changed only supervisor messages and assertions outside the scenes. Later PRs left
  earlier tested behavior intact.
- Final tree passed formatting, whitespace, test sleep, changelog, agent instruction, TODO and spec checks (364 existing
  spec warnings). Strict all-target Clippy remained blocked by existing large enums and a teardown assertion.
  Warning-mode checks found no new issues. I skipped another full workspace run because the targeted checks exercise the
  affected launch, recovery and removal paths and there were no changes to wire formats or deployment.

### Review gate

Fresh Opus High reviews for each PR led to corrections in cache failure attribution, restart advice and coverage, Trash
layout and log escaping. Four independent spec review parts covered 82adbd7c..1fb39296. Reviewed, then corrected locally
through 10678052. Checked cache causes, cleanup wording, path widths, rule summaries and citations against the reviewed
rules. No approval gaps. One Gemini 4 Neon High wording review across the stack yielded 15 findings. Applied the wording
changes while keeping the required launch output pointer and preserving shared cache diagnostics. Verified the final
changes locally.
