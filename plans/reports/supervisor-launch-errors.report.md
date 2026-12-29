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

### Landing

The Git update on main made fetches quiet. I kept that behavior alongside the new failure messages. I fixed a test that
still searched a plain string after failures gained structured details. If the checkout moved but Git could not start,
Farhelm now says so. If Git ran and failed, Farhelm warns that some files may have changed.

A Delete can move a folder and then fail verification. Trash now checks the name after the attempt, including when
Farhelm rolled the move back. A refused Retry reports the location immediately but keeps the cause separate for the
bell. Otherwise even a resolved notification could claim the folder was still there.

The bell also checks the path in the window’s last Retry error against the live Trash listing. It leaves the location
out of saved folder verification errors and recognizes older notices that already include it. Old move failures can
include a truncated path with no reliable separator before the cause. The bell says which operation failed in that case.
It never uses a saved message as the location to copy. New errors introduce the filename separately so even a name that
looks like an old message keeps the actual cause.

I shortened a comment so the test delay checker can read the supervisor source even before the later startup change
moves some tests out of that file.

I ran a full independent spec review in five parts. Independent reviewers checked the later fixes against the affected
rules. The wording review helped clarify what failed. I corrected the final wording locally after checking a case where
a different file occupies the intended destination and the original folder is intact.

This round covers launch and Trash errors, Settings and ntfy, dictation, approval dialogs and startup. I checked the
combined changes against each other and intervening changes on main with an independent reader. The launcher and SSH
changes on main preserve the same failure and retry boundaries. The plans share Settings, the session pane, screenshot
references and the effort index. I kept the entries from each plan and checked the result together. Two fixes to the
spec checker let reports quote a question from a plan whose rule is still in draft. The checker still checks goals and
decisions immediately.

`python3 -B scripts/spec-for check` passed on the rebased stack. The draft terminal rule no longer caused an error. On
the combined tree I checked Rust formatting, test delays and spec warnings. I reused the preceding instruction,
changelog and TODO checks because the later edits only changed Trash diagnostics, their tests and a test reference. I
skipped a full workspace run and on-demand CI because the changes since delivery are covered by the targeted checks
below and the executor checks above.

The SSH test worker was unreachable. On x86-64 Ubuntu 24.04 boats I used the test recorder with
`cargo nextest run --locked -p <crate> --lib -E 'test(/<selection>/)'` with four slots and no retries. These combined
checks passed without runtime skips.

- `farhelm-supervisor` at 2986c70c, `^launch::|spare_take|checkout|trash`, 259 passed
  (5659f5b9-e615-46ba-8b44-953958dba06d). I reused the unchanged launch coverage and checked the later checkout changes
  at e85015f7 with `spare_take|checkout_trash|trash_remover|fast_forward|ready_checkout`, 68 passed
  (62ad9af7-b741-4aa7-b563-4182c2a998d9). For the last recovery change I ran `trash_remover|checkout_trash` at f5c1e6cc,
  44 passed (4ce5d0e8-6343-49e7-b27d-4aeeb42d9300). I repeated that selection at 4ac9bdc6 after separating relative
  names from older errors, 44 passed (9c58e137-c9c8-4aef-b54b-2f666941850e).
- `farhelm-helm` at 2c81bccf, `ntfy|config_bundle`, 114 passed (b035d068-1611-4312-b6ed-bc0d4eb38b29). No later edit
  changed how the helm checks or saves those settings.
- `farhelm-gui` at e85015f7, `voice|dictat|ntfy|approvals::|operations::|a_keyless_sends_answer`, 449 passed
  (1945f83a-7858-4d35-a368-8680b5f904c7). Later GUI edits only changed Trash notices. I ran `rail_notices::|trash::` at
  4ac9bdc6, 119 passed (de6ca710-4e8e-4a62-b622-1ae05dd47d86).
- After the final wording correction I reran `startup_identity_failure` in `farhelm-supervisor`
  (82c78485-f0a4-4501-bf82-4c30cdddbd9d) and `old_cleanup_reasons` in `farhelm-gui`
  (14af8828-efe3-403b-8baf-a0bce0947914) at 43833b6d. Only line wrapping in those assertions changed afterwards.
- `python3 scripts/check-gui-goldens.py --jobs 16` passed at 38369135 (328da727-dc1f-437e-8dc3-bc7e76d15b30). The last
  changes handle older saved errors and folder verification failures. The notice scene uses a plain permission error,
  which still renders unchanged.

I reused the executor's Restart and conversation tests at 41bbcdbe with the two corrected assertions at f40c05d1. The
landing edits leave that recovery path alone. Strict supervisor Clippy on the earlier combined tree at 34cc3759 stopped
on the existing protocol enum size warning. With dependencies excluded it still flagged an existing large enum and a
teardown test assertion. These are outside the launch and Trash fixes.
