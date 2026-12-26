## What this was about

Renaming a template used to save a second copy, move the quick-launch mark and number key, then delete the original. If
a step failed, closing the editor or saving under a third name could leave both copies. The helm now saves the draft,
moves the shortcuts and removes the old name in one transaction. If the helm refuses, the editor shows the reason and
keeps the draft ready for another Save. It never retries on its own.

## Things you should know

- A disconnect can leave you unsure whether the rename finished. Check the template list after reconnecting. Either the
  entire rename committed or nothing changed.
- As agreed in planning, a rename can replace edits an agent made to the original while the editor was open. It refuses
  to replace a different template at the destination. If the original was already gone from the list when you pressed
  Save, the editor checks the new name and does an ordinary save. Another writer can still take the name between that
  check and the save, and the save can overwrite their template. The maintainer kept this behavior for ordinary saves so
  you can still save the draft after the original disappears. Checking for concurrent changes on ordinary saves was
  outside this plan. If the original disappears during a rename, the helm refuses it.
- You can rename old templates whose names contain spaces or slashes. A number key moving to the new name frees any
  stale key left there. Other shortcuts stay put.

## Open questions and possible follow-ups

No decision needed. Duplicates left by older versions still need manual cleanup. The plan covered new renames and there
is no reliable way to tell which old copy you intended to keep.

## The PRs

- [#6805](https://github.com/scode/farhelm/pull/6805/changes) adds the helm transaction and tells connected editors
  about it.
- [#6809](https://github.com/scode/farhelm/pull/6809/changes) switches the editor to one request and removes half-saved
  rename tracking.

## Checks run, reused and skipped

On Ubuntu 24.04 x86-64, recorded nextest runs used four slots and no retries. The baseline build stopped with exit 143
during compilation (a8b46d92-7222-494b-ad22-4540588ec3c6, cause unknown). It supplied no test evidence.

- Ran `cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --lib -E 'test(/template|rename/)'`
  for rollback, collisions, shortcut moves, updates to idle clients, editor refusals and related saves. The helm change
  passed 702 tests (e28bf740-2f68-4353-8be0-cce537e46665, c0a561b0). The combined change passed 695
  (8f5e2ac1-f263-4dc5-90fc-4ef3d4a1ece4, 1cf4de68) after replacing the multi-step tests. Reused the latter run and
  Clippy with warnings denied on the same libraries and tests. Only prose and refusal strings and their test fixtures
  changed since.
- Repeated that command with `test(/template_rename|refused_rename/)` for the final messages. All seven passed
  (8c24869f-8985-4290-88d3-7d9fc49bb233). No runtime skips in any completed selection.
- Rustfmt, dprint and diff checks passed. The instruction and spec checks found no errors and reported existing
  warnings. Changelog format and the test delay check passed. These cover the renamed headings, rule citations, release
  fragment and changed tests.
- Skipped screenshot comparisons because no layout or captured scene changed. The real channel and editor tests exercise
  the affected paths, so I skipped unrelated workspace and installation suites.

## Review gate

Opus at high effort found no correctness issues in either PR. I fixed the documentation, test formatting and coverage
references it flagged. Both PRs had spec reviews followed by local corrections. The whole stack reviewed clean at
b3562f67. Gemini 4 Neon at high effort suggested three standalone refusal messages. I applied those wording changes and
verified them locally at 5e4bed01 with no new spec routing. Two unrelated observations concern the scope of agent
discovery documentation and a comment on how invisible characters display. Neither affects the rename or changes how
names are validated, so I left those separate topics alone.

### Landing

#### What else landed

Five plans landed together in this round, this one last. The others are:

- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808)
- `config-transfer-follow-ups` (#6780, #6793 and #6804)
- `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806)
- `template-validation-and-stacking` (#6801, #6807 and #6810)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- the last two changes of `keep-typed-messages` (#6771 and #6773), and a note about an unreliable test (#6799).
- `host-setup-update-and-uninstall-follow-ups` (#6778, #6779, #6789, #6790, #6791 and #6792),
  `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).

This plan and the plan on checking templates changed the same editor. The landing joined them by hand, as described
below. The container plan of this round disables templates whose container host turned out to be another machine, and a
rename can undo that, as described under "What changed in the report".

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the five plans against each other and against what main gained. They found no bug and nothing that
needs a decision from you.

The landing did these things:

- The editor had conflicting changes (#6809). Before a rename it now runs the checks from the other plan and trims the
  model ID, then sends one request. The helm itself checks only the names and the basic form of the template, as it does
  for an ordinary save.
- The rule on overwriting now names a rename beside a save and Undo as a way to bring back a disabled template's host
  (#6809).
- A comment in the editor's code got lost while the two plans were joined, and is back (#6809).
- In TODO.md only this plan's own entry is gone.

Three fresh reviewers then checked the fixes of all five plans together. Two found nothing to fix. The third found one
sentence of a rule that no longer matched its details, in the file transfer plan. It was corrected after that, and
nobody reviewed that last correction.

#### What changed in the report

- A rename can replace more than an agent's edits. If Farhelm disabled a container template because its host turned out
  to be another machine, renaming it in an editor opened earlier brings the old host back. The template can then start
  containers on that other machine without you picking a host again. You accepted the same for a save and for Undo in
  the container plan.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report, left out by the plan itself: two copies of a template that an older version left behind still have to
be cleaned up by hand, because Farhelm can't tell which one you meant to keep. The draft release note says so. The
executor also left alone two small remarks from its reviewers, on the documentation of how agents discover things and on
a code comment about invisible characters. Both are older than this plan and don't affect renaming. Nothing tracks them.

The landing leaves nothing else.

#### Checks

Checks run now, on the five plans of this round together. What lands is the content of commit 894dab9f. Merging gives
the commits new ids. Some of the large runs are from commits a little before it:

- ce57921b is the version the reviewers read. After it, the landing changed when **Export configuration…** clears an
  earlier result, with a new test, restored one comment in the code, and changed rules, a review finding and a list of
  tests.
- bad55d0a has all of that. After it, only the summary of the rule on downloads changed.

On the test worker (Linux on arm64):

- On bad55d0a: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6472 passed, 19 are
  ignored by design (run 332b00fd-6b63-436e-9c5e-344cc0eb43d5).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. Both had also passed on
  ce57921b, with 6471 tests (run 49d8d118-7256-4700-9673-928c25fe63b6).
- On ce57921b: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  239b24f9-71aa-4659-92ac-4122a92894c6). Every step of the second passed (run 7fc93a52-f223-4764-9d0a-ada3dc614548).
  Neither exports a configuration, so the later change doesn't affect them.

On two rented cloud machines (Linux on x86_64):

- On 894dab9f: all tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7928 passed,
  180 are ignored by design (run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that passed checked nothing,
  because it needs zsh and the machine had none. Two earlier attempts ended before any test started. One ran out of
  memory while compiling, and the other had a wrong option.
- On 894dab9f: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  a5fb3598-3590-4fa1-bce2-5a0c350b9dc8). They had also matched on ce57921b (run 5657fe06-489f-4cfd-8f4b-bbd7b169edc8).
- The tests of the export and import page, `cargo nextest run --locked -p farhelm-gui --lib` with a filter, while the
  landing fixed it: 67 passed with the fix (run 7f73a549-6a65-44d0-882b-0164fe7870fd), and the new test failed without
  it, as it should (runs 2996207b-afba-4dd7-901a-1b74d0d46cc1 and e174b114-296b-4b8f-94e6-a372500ce768). In an earlier
  run with the fix, the new test failed because the test itself scrolled too far (run
  c2e28f8d-976e-435e-9d7b-d653741e9993).

On the development machine:

- On 894dab9f, `python3 -B scripts/spec-for check` passed (0 errors).
- On bad55d0a, these passed: `python3 -B scripts/spec-for check` at each of the round's 16 commits,
  `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
  f7ffd507-dc0b-4bcc-86cb-8d4c902fc162), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
  formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Skipped:

- A Mac, a real network drive and a real remote container host. The tests use stand-ins for all of them.
- The project's own on-demand CI. Landing does not require it.
