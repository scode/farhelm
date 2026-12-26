# Configuration export and import

## What this was about

Quitting during a transfer could leave private copies of your configuration on disk, including saved credentials. A
failed Retry could also let an import go ahead after Farhelm had detected a conflict with this machine's identity. And
an export could fail below the bottom of the Settings window without you ever seeing the error.

## Things you should know

- Ordinary Quit removes active working copies and refuses new ones. A crash or force-quit can still leave one behind.
  Farhelm does no cleanup sweep at startup.
- If this machine reports a changed or duplicate identity, Farhelm refuses imports until the host connects again or you
  adopt its new identity. Removing the other host alone won't do it. Otherwise an SSH host in the file could be this
  machine and keep permissions intended for another host.
- Restarting Farhelm forgets the conflict. After the first successful connection, an ordinary outage still allows
  imports. An identity reported on a different protocol version doesn't start a refusal or clear an existing one.
- Export and Import each show progress and results under their own button. If an export fails out of view, even behind
  an approval dialog, **Export & import** gets a mark. Close and Escape show the failure before closing. Starting
  another export replaces it. Importing leaves it alone. Failed import checks don't prevent closing.
- Save and Discard still apply to the listed edits when Settings stays open for an unseen failure. If you move on while
  Save runs, Settings leaves you where you are. The next Close shows the failure. If Discard has to wait for an export
  and that export fails, you keep your drafts as before.

## Open questions and possible follow-ups

The transfer page already tells Settings directly when a pending close can resume. That conflicts with the GUI rule that
a child should send an event instead (R-0M22M). The new visibility updates use events. I left the older callback alone
because changing the order of close notifications needs a separate check of which failures the dialog remembers. The
docs refresh note covers the change to Retry. This plan leaves the public docs to that refresh.

## PRs

- [#6780](https://github.com/scode/farhelm/pull/6780/changes) removes working copies on Quit.
- [#6793](https://github.com/scode/farhelm/pull/6793/changes) keeps the import refusal through failed retries.
- [#6804](https://github.com/scode/farhelm/pull/6804/changes) keeps export failures in view.

## Checks run, reused and skipped

The runtime checks used the recorder on x86-64 Ubuntu. Nextest ran with four slots and no retries.

- Reused `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/config_bundle|config_routes/)'` (61 passed,
  `8328cb1c-b0fe-4b54-b9cf-4ab52cf9597b`) and the desktop `desktop_quit|desktop_loopback` selection (2 passed,
  `17b69121-dc2e-4c25-a44c-37eadb40b59c`) from `b2fb58fa`. Quit and scratch cleanup stayed the same.
- Reused the helm selection `config_routes|^manager::|record_first_contact|retry_after_failed_setup` at `ce5f1d26` (181
  passed, `eda32a20-4976-4771-bc7e-5570c77d5197`). It covers the changed import routes, including a conflict after the
  first connection recorded an identity but setup failed. The later host message edit is covered below.
- Two earlier runs of the same Settings selection failed. In `129f349d-716c-41c3-919c-b1f851000eea`, a new test assumed
  an error fit with a warning above it. I separated the visible and clipped cases. In
  `4a858c74-e252-4596-a6aa-1d6584bf35fd`, returning focus after Cancel clipped 35 pixels off a long import refusal.
  After I corrected the scroll, the focused test passed (`a577c2af-1b58-4e07-a0dd-b3d287173edd`), then all 488 Settings
  tests passed (`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^settings::/)'`,
  `7d5f846e-0d15-4d54-b08f-4cb9ff31a01e`).
- The full screenshot comparison passed at `ce1548ac` (`python3 scripts/check-gui-goldens.py --jobs 16`,
  `cada5e91-a560-4a15-9c96-6f7d251abc94`). The later wording changes affect a failure tooltip and a host error absent
  from the reference scenes.
- After the wording changes the combined build exited with status 143 before testing
  (`7b90fc76-ccae-4be0-a83c-7b59c6cb1cf8`, cause unknown). Separate nextest runs passed on the final tree. The helm
  selection `^manager::|config_routes` passed 177 tests (`ff44058d-17a1-42dc-a318-54081138df2c`) and the Settings
  selection passed 488 (`82a8cb40-f7de-439c-b3f5-2610a40cc08c`).
- Rust and Markdown formatting, changelog format, instruction links, spec structure and test sleep checks passed. I
  skipped the full workspace and installer suites. The targeted tests cover the desktop quit handler, the helm's import
  decisions and the Settings interactions. Installation didn't change.

## Review gate

Each PR had an independent Opus High review. The repairs included checking the recorded identity on a retry after
incomplete setup and measuring long results that don't fit beside their buttons.

The whole stack passed spec review after a delta review verified the corrections to comments about when an import locks
live state. The digest check still precedes all locks. Reading the version can take the temporary folder lock.

Gemini 4 Neon High confirmed the Save and Discard help. I applied both wording suggestions. The failure tooltip now
works even if the page is already open, and the message about a changed host uses the button's name, Take over. I
verified those edits locally against the rules. They change no behavior.

### Landing

#### What else landed

Five plans landed together in this round, this one second. The others are:

- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808)
- `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806)
- `template-validation-and-stacking` (#6801, #6807 and #6810)
- `atomic-template-rename` (#6805 and #6809)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `keep-typed-messages` (#6763, #6766, #6769, #6770, #6771 and #6773), the move of many review findings into the user
  experience effort (#6796), and a note about an unreliable test (#6799).
- `host-setup-update-and-uninstall-follow-ups` (#6778, #6779, #6789, #6790, #6791 and #6792),
  `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).

Two of those changed the same code or rules as this plan. Main now names the check for a duplicate host when that check
stops a take-over (#6781), and makes the same check when a host that another Farhelm manages reports a changed identity
(#6789). This plan reads the recorded identity again just before each connection. The landing joined the two by hand, as
described below. The container plan of this round makes an import disable some container templates, and the rules on
imports now hold both.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the five plans against each other and against what main gained. They found one bug. Nothing needs a
decision from you.

The landing did these things:

- **Pressing Export configuration… could make you lose an error you hadn't seen** (#6804). If an export had failed out
  of view and you pressed the button again but cancelled the file panel, the error and its mark were gone, and Settings
  closed without showing it. Now the old result stays until a new export really starts. A new test covers it. It fails
  without the fix.
- The code that connects to this machine had conflicting changes (#6793). Before a take-over starts it checks for a
  duplicate, as main did, and now also for a changed identity. It compares again just before every connection. If the
  identity changed after you approved **Take over**, Farhelm refuses, says so and asks you to press **Retry**. All tests
  of that code ran again after the rebase.
- The rule on the identity sent to a host now also names the test that covers this side of it (#6793).
- The review finding on export results that this plan closes had moved into the user experience effort, so it is removed
  there (#6804). In TODO.md only this plan's own entries are gone.

Three fresh reviewers then checked the fixes of all five plans together. Two found nothing to fix. The third found one
sentence of a rule that no longer matched its details, in the file transfer plan. It was corrected after that, and
nobody reviewed that last correction.

#### What changed in the report

- "Starting another export replaces it" wasn't quite true: pressing the button and cancelling did too. It is true now.
- An import that goes ahead by mistake could now also keep container templates enabled, not only permissions. The
  refusal covers both.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The transfer page tells Settings directly, not through an event, when a waiting close can go on. The rules ask for an
  event. It was so before, and changing it could change which failures Settings remembers. Nothing tracks it.
- The docs page on export and import needs the change to **Retry**. A note for the docs writer has it.

The reviewers noticed one more thing that I left alone. Pressing **Import configuration…** and cancelling the file panel
still removes the result of the last import, a failure included, and Settings doesn't hold it for you. It was so before,
and the plan protects only failed exports. Nothing tracks it.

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
