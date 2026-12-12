## What this was about

Restart/Replace could erase a session and its scrollback just as the first conversation report made Resume possible. A
sandbox reconnecting before the screen redrew could also put a session back into a batch that showed it excluded. You
wanted the batch to keep its exclusions and skip a replacement if Farhelm couldn't verify it was still appropriate.

There were two other ways to stop work you hadn't agreed to stop. Delete and Replace could close a new shell tab when
the screen showed none. And Stop, Delete or Replace on a directly integrated agent showing Error could kill a newer run,
even one that had already failed with the same message. You wanted to keep the ability to stop the failed process you
saw. All four fixes apply even when confirmations are skipped.

## Things you should know

- The supervisor checks pending conversation reports before a marked replacement. A changed offer or an uncertain result
  leaves that row out with a reason. You can still choose Replace on an individual resumable session.
- A marked session excluded on screen stays marked with the original reason. If its sandbox reconnects, you can include
  it with a new click. A sandbox that suspends before the click also keeps its session out of that batch. If deletion
  starts while it's suspended, the message explains the deletion so you don't try to resume it.
- A warning that covers all tabs still covers a tab opened later. When the screen showed none, a recorded terminal host
  that Farhelm can't read can keep blocking Delete or Replace, even after a supervisor restart. The host might belong to
  a tab.
- An Error can outlive the process. When the supervisor can't identify the run, the action stays blocked. A fresh
  listing can help after an upgrade or a lost connection. It can't resolve a host that belongs to a different session or
  a later launch. A failed start whose host has disappeared can require a fresh action after a supervisor restart.
- Replace refuses a stale failed run before starting a new session when it can already see the mismatch. If the source
  changes during creation and removal fails, both sessions stay and the message identifies both.
- Deleting one session in a connected environment checks its failed run before deciding whether it was the last session.
  The separate warning for deleting a whole environment still covers everything in it.
- For release testing, the supervisor protocol moves from 101 to 104. Older remote hosts need updating.

## Open questions and possible follow-ups

A recovery action for a failed session whose run can never be identified would need its own decision about what it may
end. This plan keeps the approved refusal.

If Replace creates a session but can't remove the original, the existing error message gives the two session IDs without
their host prefixes. The action itself stays on the original host. Adding the prefixes would make it easier to tell the
sessions apart when different hosts use the same ID.

## Pull requests

- [#5317](https://github.com/scode/farhelm/pull/5317/changes) keeps resumable sessions out of bulk replacement.
- [#5325](https://github.com/scode/farhelm/pull/5325/changes) protects tabs opened after the user saw none.
- [#5330](https://github.com/scode/farhelm/pull/5330/changes) limits actions from Error to the failed run shown.
- [#5334](https://github.com/scode/farhelm/pull/5334/changes) keeps excluded sessions out of Restart/Replace.

## Checks run, reused and skipped

- Recorded Linux `cargo nextest run` selections used four slots and no retries. On `90d78998`, 722 tests covered the
  protocol, conversation capture, marked actions and replacement, including replay and sandbox sealing
  (`ccb34b85-b02c-4870-a7d4-3c89a92e2ee0`). On `4e0d1298`, 27 end-to-end tests covered restart, the first report and
  intentional Replace (`45415dba-6b99-4901-966c-084e1764b37f`).
- On `7e230895`, 1,004 tests covered Delete, Replace, tabs, approval and compatibility
  (`fd43fa50-9a7a-4600-b980-0e964cc8b9cb`). After tightening the checks for unreadable hosts, 192 supervisor and
  end-to-end tests passed on `b5f4f923` (`b1047e44-b6de-4662-84ae-e3f99d8de7e8`).
- On `8c4e6273`, 1,066 tests covered direct agents, Stop, Delete, Replace, bulk actions and protocol compatibility
  (`1ad4e2ed-b93f-4a03-9f7b-2bd13082bb70`). Two checkpoint tests failed in `a6c00d1e-877b-46bc-a695-2bfda94ddbb8`
  because they expected the old diagnostic view. Both now verify that restoring a checkpoint supplies no run identity.
  The saved checkpoint bytes didn't change. An unrelated login-shell test returned early without zsh and was excluded
  from this run.
- One test sent its first prompt before the supervisor could serve an attachment. It failed in
  `ef866f60-73e0-4ff3-9057-456e0bdc9e9b` and once in five isolated attempts (`ecbfd285-0b3f-49c9-9e13-3ecbbdb484c1`).
  After the test waited for attachment readiness, five attempts passed (`b8f98fa1-a4cc-41a4-a354-f6ddc7745095`). All 743
  tests in the revised direct-agent, Stop, Delete and protocol selection passed on `78a9da82`
  (`f183ebfd-12cb-4427-a34e-1dd6dd1edabb`).
- On `6be939eb`, 258 GUI tests passed, including a click before redraw with confirmations on and off, a newly suspended
  sandbox and a deletion starting while suspended (`68c490e9-3a99-490d-9bef-58253e59a974`).
- On `6bed8097`, `python3 -B scripts/gui-e2e-smoke.py` passed 48 steps with the desktop app, helm and supervisor
  together, including ordinary Delete, Stop, Restart and Replace (`f1732b7e-7122-40d1-805d-ebe303941831`). The headless
  Linux compositor doesn't give the app clipboard ownership, so the paste step was skipped.
- On the final rebase, all 879 selected GUI tests passed on `93cf6b57` (`f503b135-a7e0-4c9c-a4aa-6f0a0da4f030`). They
  cover launcher changes from both plans, including the moment a template changes what's shown, and the marked actions.

`python3 scripts/summarize-test-runs.py` found all 26 selected records. Twelve of 15 development commands and ten of 11
repetition commands passed. Besides the checkpoint and attachment failures above, an early build
(`fdb6a7e8-a74d-403b-aa04-61c27f70a483`) failed before nextest could produce a report. I fixed the test that omitted a
new request field. None of the failed commands counts as pass evidence.

I reused the earlier report pickup and host cleanup checks where later changes left those paths alone. The later
selections tested the updated guards and how they work together. Main added triage, plan and TODO edits and release
commentary tooling. Then the visible-control-actions plan landed, changing the launcher, Settings and template editor. I
rebased onto `2c4a1780`, kept main's 18 new archive entries before this plan's four and compared each change with its
original. Main had already declared the same two launcher requirements. I kept its ordering and both sets of launcher
tests. The 879 tests above cover the overlap. I reused the desktop smoke results for the ordinary actions because the
changes to template selection and repair don't affect those steps.

On `855a8fbc`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
`git diff --check`, the changelog and test delay checks, and `dprint check` on changed active Markdown passed. I checked
the new archive entries separately to leave older entries alone. The spec checker reported 294 warnings and no errors.
The agent instructions checker flagged an existing archive reference to a missing heading. Strict
`cargo clippy --all-targets -- -D warnings` flagged an existing unused method for saving notification settings. On
`189b7952` the check passed with `--force-warn dead_code`. Only the GUI code changed afterwards.

On `93cf6b57` I reran the formatting, changelog, test delay and instruction checks, `git diff --check` and
`python3 -B scripts/spec-for check`. All passed with 288 spec warnings and the same archive warning. The earlier Clippy
results cover this plan's unchanged code. I didn't rerun Clippy on the incoming changes.

The targeted tests cover the affected decisions with controlled host states, so I skipped the full workspace suite,
hosted CI and real provider and vendor runs. No drawing, platform-specific, installer or dependency changes called for
pixel comparisons, Mac testing, provisioning or a license scan.

## Review outcome

Each PR passed independent Opus 5.5 review at high effort. The first three also passed individual spec reviews. Review
caught a case where a suspended sandbox that started deleting would still suggest Resume. The batch now explains the
deletion instead. The fourth PR needed no spec change.

All three parts of the whole-stack spec review passed after one clarification. If Delete removes the source after
Replace has created its successor, the supervisor can report that the source is already gone. That counts as success in
a session-owned environment. The old summary made it sound as though the same exception applied on ordinary hosts.

Review also noted the missing host prefixes above and two older spec summaries that omit details about retrying sign-in
after editing connection settings and which actions the marked menu offers. Neither behavior changed.
