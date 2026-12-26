## What this was about

Dismissing a Delete banner could lose the only copy of the path to a checkout left behind. Delete and Replace now save
cleanup notices in Notifications, even when the operation returns immediately or an agent requested it. Dismiss marks
the saved copy read. That includes notices about containers whose stop Farhelm couldn't confirm. Saving and marking are
best effort. Neither failure changes the result of the operation.

## Things you should know

- When an approved agent launch fails and cleanup removes the sandbox or container, Notifications gives the recipe,
  destination and reason if the helm has stopped waiting for the agent. This covers deleting or replacing the asking
  session, losing its host connection and reaching the helm's 30-minute limit. The helm can miss a killed command, an
  earlier timeout at the agent or a disconnect while delivering the answer. Check host progress and logs in those cases.
  A launch crash or helm exit can also leave no notice. If cleanup failed, look in Hosts.
- A session Delete still pending after 20 seconds stays visible on the row, in its menu and at the top of the session,
  including after bulk Delete. As agreed, this matches ordinary session Deletes. The row keeps the 20-second reply even
  if Delete later fails, so it can still say it's running. Check Notifications for the failure reason. The line clears
  when another action starts, the session leaves the list, its host disappears or starts deleting, or the window resets.
- When deleting a whole sandbox or container fails late, check Notifications and delete again if needed. If the helm
  already knew that the machine was sealed against new sessions, Hosts has the reason and Retry instead. Ordinary SSH
  host removal still logs late failures only. Ship late deletion notices (#6834) in the same release as failed agent
  launch notices (#6820). Cutting a release between them would require a separate database upgrade in #6834 to keep
  older helms from trying to read the new notices.
- One failed discard can produce two notices. One records the Delete outcome. The Checkout Trash entry gives the move
  error and offers Retry. A new move failure updates that reason without ringing again.
- The session bell can copy a dropped Claude conversation ID or the first four container IDs named by a Podman warning,
  separated by spaces. Older notices remain text-only. Copy requires a valid conversation ID using ASCII letters,
  digits, hyphens and underscores, or full hexadecimal container IDs. If you scroll the focused button out of view,
  Enter or Space brings it back. Press again to copy.

## Open questions and possible follow-ups

A Retry that fails before trying the move (for example, a database failure) can leave the previous reason on the entry.
I left that case alone because this change covers the move itself. The next docs refresh should correct the session list
and deletion guides on which notices reach the bell and when Hosts offers Retry. Code plans leave those pages to the
docs workflow.

## PRs

- [#6816](https://github.com/scode/farhelm/pull/6816/changes) keeps cleanup notices after Dismiss.
- [#6820](https://github.com/scode/farhelm/pull/6820/changes) reports failed agent launches after the wait ends.
- [#6825](https://github.com/scode/farhelm/pull/6825/changes) keeps slow session Deletes visible.
- [#6834](https://github.com/scode/farhelm/pull/6834/changes) reports late sandbox and container deletion failures.
- [#6837](https://github.com/scode/farhelm/pull/6837/changes) shows the move error in Checkout Trash.
- [#6843](https://github.com/scode/farhelm/pull/6843/changes) copies IDs from the session bell.

## Checks run, reused and skipped

I ran recorded `cargo nextest run --locked` selections on Linux with four slots and no retries. I reused the following
results for unchanged behavior. Later edits to the same paths changed wording, test expectations, comments and spec
routing. The wording checks below cover the changed strings.

- Delete, Replace, Stop and notices passed 771 tests at `0e0d9069` (`380eee2d-1e17-4a90-bc57-21167b6c726e`). An earlier
  run failed to compile a test borrowing the window (`2a90b698-9ec7-430b-ba06-b59a4163dfa9`).
- Agent launches and notices passed 76 at `95759b48` (`91f006f9-b5ae-432e-bd5d-9799bd7d1597`). I exercised the receiver
  going away without waiting 30 minutes for the same path.
- Slow Delete and related GUI tests passed 938 at `a2245a60` (`133137cd-df5a-4596-8316-e29071d4d0d9`), then 61 covering
  Stop refusals at `10f05795` (`e5ddb8af-2976-4e7d-ab73-59293d48e991`).
- Late deletion and related notices passed 540 at `b808a7aa` (`af2408bf-2f78-429b-88c3-73b65431c18b`). Discard, Trash
  and notices passed 64 at `d19a4a96` (`22d37503-e3ea-499d-b6b0-eff4e7a6f1a3`).
- The first combined bell run stopped during compilation (`6265807d-195f-4d75-a422-ce9875b815d9`). I split it and
  reduced build concurrency. A regression test reproduced hidden Enter overwriting the clipboard
  (`d6c77135-90cd-4c04-93bb-c70cb5e545aa`). With the fix at `8fe8bdaa`, 27 GUI tests
  (`537af7aa-02b6-4613-a9a3-3a91371b6d94`), 49 backend tests (`9f4830ab-8119-449f-afb8-bdec1cc22d00`) and the
  failed-stop integration test with real systemd and a Podman stand-in (`b402b8d2-e5a4-4f77-9065-b3517786ad35`) passed.
  The full GUI screenshot comparison passed there too (`38d74bfb-1f51-43a3-a3a5-009d2c9cb394`).
- Clippy caught an unnecessary clone in a launch test. After removal, that test passed at `30bebfb1`
  (`baa87fee-0962-4bbc-8c62-c89ae6fe4ff7`) and `cargo clippy --locked --all-targets -- -D warnings` passed with existing
  manifest warnings, also on the final wording at `e455b2e0`.
- After the wording edits, all 154 selected notification, Delete and Trash tests passed at `e455b2e0`
  (`a6a0a74a-e720-4326-955f-7096e2572417`). I reused the screenshot comparison because those strings don't appear in the
  reference scenes. Formatting, test delays, instruction links, spec, TODO and changelog checks passed with existing
  instruction and spec warnings. I skipped the full workspace suite and real cloud provisioning. The targeted tests
  exercise both sides of the reply deadline and the failure cases with controlled hosts.

## Review gate

Each draft received a separate Opus High review. I addressed the findings, including skipped actions erasing the slow
Delete line. Some code reviewers read only part of the specs. The independent spec reviews covered all assigned rules
and caught a notice identity collision and the hidden Copy issue. The whole-stack review found a missing dependency
between Podman cleanup and notification rules. A fresh delta review verified the correction at `8df1bf10`. Gemini 4 Neon
High reviewed the wording. I addressed all seven findings, keeping the unanswered container request explicit, and
verified the wording corrections locally at `e455b2e0`.

### Landing

#### What else landed

Two plans landed together in this round, this one first. The other is `chat-restart-and-helper-cleanup` (#6830, #6836,
#6838 and #6849). Both add an ID to what the hosts report about a session, but not the same one, and neither changes
what the other does.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `dictation-kept-recording-follow-ups` (#6813, #6819, #6829, #6835 and #6840), `approval-card-focus-and-shortcut`
  (#6815, #6824 and #6833), `sidebar-width-drag-and-read-state` (#6822, #6828, #6832 and #6841) and
  `bulk-action-prompts-and-marks` (#6827, #6831 and #6839).
- `slash-menu-keeps-the-pick` (#6812 and #6821), `returned-prompt-missing-file-row` (#6823), `recent-agent-views`
  (#6818) and `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826).
- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).
- Records of the product council's advice and of your decisions on findings (#6854 and #6855), and a TODO entry (#6858).

`bulk-action-prompts-and-marks` had changed how the session list deletes and replaces sessions, in the same places as
this plan. The landing joined the two in #6816 and #6825. With both in place, Delete on several sessions, Replace, and
sessions whose status is lost for good still keep or clear the line about a slow Delete the way the report says. A
reviewer followed each of these through the code.

#### The landing's review

Five reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the two plans against each other and against what main gained. They found no bug in what the plan
does and nothing that needs a decision from you.

They read a version whose app didn't compile yet, for the reason given in the notes of the other plan, and two tests
didn't compile either. Main had renamed a function that one of this plan's tests calls, and one of main's tests calls a
function to which this plan adds a value. The landing fixed both tests (#6816).

It also corrected an open finding that this plan had shortened (#6834). The finding quoted a message with an internal
number, "host 14 is busy", but main no longer shows the number (#6808). The finding now quotes today's message, "This
host is busy with another operation", and is only about calling a container a host. Two reviewers asked for this
correction. Nobody else reviewed these fixes, but all the checks below include them.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- #6820 and #6834 landed together, so every release cut from now on has both or, if it is cut from an older version,
  neither. The warning about a release between them needs nothing from you.
- The rest still holds.

#### Leftovers

From the report:

- If an agent's approved launch of a sandbox or container fails, you get no notice when the agent's own command was
  killed, when the agent's wait ran out just before the helm's, when the connection dropped while the answer was on its
  way, or when Farhelm quit or the launch crashed. You accepted this at planning, so the plan left it. Only the rules
  record it.
- When a slow Delete fails later, the session can still say that Delete is running, until you start another action. You
  chose this at planning, because an ordinary Delete does the same. Only the rules record it.
- When removing an ordinary SSH host takes long and then fails, the reason is only in the log. You decided at planning
  that this plan covers only sandboxes and containers. Only the rules record it.
- One failed discard can give two notices. You accepted this at planning too.
- If Retry on a trashed checkout fails before it tries to move or delete the folder, because Farhelm's own database
  fails for example, the entry keeps its earlier reason. Retry's own answer does show the new error. The executor left
  it because this plan covers only the move. One reviewer looked at it and saw no reason to change it, but noted that
  the rules say a later failed Retry replaces the reason, without this exception. The landing left that wording too,
  because it describes ordinary use. Nothing tracks it.
- The website's pages on the session list and on Stop, Restart and Resume don't say which notices are now kept in
  Notifications, or when Hosts offers Retry. Only a docs refresh may edit them, so the plan and the landing left them. A
  note for the next refresh covers failures that arrive late, but nothing tracks what this plan added.
- Nobody tried this on a Mac or with a real cloud sandbox. The executor and the landing had only Linux, and the tests
  use stand-ins for the cloud.

The landing leaves nothing else.

#### Checks

Checks run now, on the two plans of this round together, at commit 6370dce8. What lands is the content of that commit.
Merging gives the commits new ids. The reviewers read commit dc0ea7fc. After it, the landing made the three fixes to the
app's code and tests and corrected the finding.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6646 passed, 19 are ignored by
  design (run a6436a95-1c33-428d-8477-22c5e0da3f67).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 50435860-f5f6-48bc-8b1d-9b27880cbd27). Every
  step of the second passed (run 7a903d93-b7f3-43b2-9916-3862fb7b5ba6).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7966 passed, 180 are
  ignored by design (run 7afa7286-c0b4-469e-9a1b-62f411f19f4f). Two of those that passed checked nothing. One needs zsh,
  and the machine had none. The other, about a container that can't be stopped when a chat restarts, wrongly decided
  that the machine couldn't run it, which is a known fault of these tests (`FLAKES.md`). So its group of four ran again,
  `cargo nextest run --locked --workspace --exclude farhelm-gui -E 'test(/^scoped_podman::/)'` (4 passed, run
  e05d9abe-91dc-4d30-b9ca-752918e1dc34). This time that test ran in full, and another of the four skipped itself in the
  same way. That one had run in full the first time.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  cbdec5c4-cb54-46ab-93eb-0e2a5ba749c1).
- The clippy command above passed here too, just before the last change, which edited only the text of the finding.

On the development machine, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the round's 10
commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
24c9fd04-ec75-4784-81bc-6be3c99b91b3), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter. They had
also passed on dc0ea7fc (the 98 tests in run bbc8c4f0-f29e-4b5f-a6f9-04c212a87fd5).

On dc0ea7fc, the app or its tests didn't compile, so these failed before any test ran: the app's unit tests (run
e3f20486-e6fe-48c2-a356-a77f439fa4e5), all other tests (run 4c2624c1-6195-46d9-9d7f-cfec23519284), the reference
pictures (run 294be147-bc20-4a6d-b668-14a24ebc4bdc), the first of the two suites that drive the real app (run
ad84e0e8-7dae-4f00-8752-fa9de3c01724) and clippy. The second of those suites reported a pass there (run
d06ac54b-fc71-4e7a-ba29-9175d29f780c), but the app didn't build from that commit, so that pass doesn't count. The
landing's fixes above are the answer to that.

Reused: nothing. The report's own runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.

While this round was being tested and merged, main also gained four changes that these checks didn't see: changes to the
instructions for agents (#6859 and #6874), plans for 59 of your review decisions (#6863) and a change to the script that
checks the instruction files (#6866). None of them touches a file that either plan changes.
