## What this was about

Uninstalling Farhelm from a remote host keeps its data folder. Someone handing the machine back could miss that it may
still contain a GitHub token or Claude Code and Codex API tokens. You chose to explain how to clear the copies and keep
the existing removal behavior.

## Things you should know

The confirmation and copied plan name both files, `github-token` and `agent-credentials`. To clear the copies first,
cancel and set the three choices to None in Host settings → Credentials while connected. Save and look for “Credentials
saved and sent to this host”. If the choices are already None or the service has gone away during an earlier uninstall
attempt, Save may be unavailable. The plan explains how to check the host folder and remove leftover copies by hand.

The warning appears even if the host currently has no credentials selected. Earlier changes might never have reached it.
After uninstall, hover over the one-line notice to see which files may remain and where. The same information is
available to screen readers. Farhelm does not inspect or display token values.

## Open questions and possible follow-ups

None.

## PRs

- [#6949](https://github.com/scode/farhelm/pull/6949/changes) explains retained credentials before and after Uninstall.

## Checks run, reused and skipped

On Ubuntu x86-64 I ran `cargo nextest run --locked -p farhelm-helm -p farhelm-gui --lib -E` with these filters.

- `test(uninstall) | test(rotation_reaches_a_connected_ssh_host_and_failures_warn_until_fixed)` on de43c708 stopped
  during compilation with exit 143 (run `72f3eaad-7a84-491f-a2fd-eb35b97aa013`). No tests completed.
- Adding `| test(ssh_hosts_receive_only_their_two_state_files_over_the_connection)` on c50d0dd1 passed all 76 tests (run
  `761cfdfd-72dd-456e-8d43-61b4ab5a009b`). These cover the confirmation, copied plan, notice for a configured host and
  separate delivery checks. I used simulated hosts and left live installations untouched.

The full screenshot update with `python3 scripts/check-gui-goldens.py --jobs 16 --update` passed at c50d0dd1 (run
`b7064abb-f422-4de5-be31-f884df52f879`). Only the two confirmation pictures changed. I checked both themes for clipping.
Those results still apply because only the screenshot references and archive link changed afterwards. Unrelated suites
would add little evidence for a wording change.

Spec structure, instruction links, changelog, test delay and changed source formatting checks passed. The full triage
archive fails formatting on older entries. I compared against the formatted base and confirmed the new entry adds no
differences.

## Review gate

Opus High caught the offline retry and missing Save cases. I added the fallback, quoted the delivery confirmation,
improved the test setup and updated the screenshots. Gemini 4 Neon prompted clearer connected-host instructions and a
shorter success message. Spec review deferred to landing (#6855).

### Landing

#### What else landed

Three plans landed together in this round, this one first. The others are `attachment-lifetime` and
`slow-host-remove-and-forget`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- Two rounds ago: `claude-endpoint` (#6907), `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin`
  (#6911), `linux-survivors` (#6910), `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).
- The round before this one: `sandbox-advice` (#6922), `visible-yolo` (#6923), `template-mode-help` (#6927),
  `shared-job-lifetime` (#6925), `confirm-batch-replace` (#6937), `visible-template-undo` (#6947), `temporary-input`
  (#6948), `mac-tab-away` (#6946), `busy-template-keys` (#6924), `resize-history` (#6926), `hold-yolo-to-checkout`
  (#6930), `invisible-chars-and-undo` (#6936), `ssh-signin-service-wait` (#6933), `hooks-quiet-after-uninstall` (#6929),
  `startup-duplicate-and-version-recovery` (#6939), `mac-moved-app-and-retry-schedule` (#6932 and #6938),
  `mac-release-test-evidence` (#6934, #6935 and #6941), `recipe-delete-keeps-snapshots` (#6940),
  `chat-restart-missing-folder-test` (#6942), `mac-dictation-activation-modifiers` (#6944) and
  `delete-empty-tensorlake-without-key` (#6943).

None of these changes the uninstall messages. `hooks-quiet-after-uninstall` makes the hook files left for Grok and
Antigravity do nothing once Farhelm is gone. The uninstall question still names those files, after the text about
credentials. What the messages say this Farhelm forgets came from `uninstall-local-loss` (#6904), which had landed
before this plan was started. That text is still there too.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, and read the code and tests for bugs. One more read the three plans of the round against
each other and against what main gained. They found no bug in the app and nothing that needs a decision from you. The
landing fixed two things:

- The test that drives the real app through an uninstall still waited for the old wording of the notice. It would have
  failed at the next release. It now expects the new wording. The landing ran it without the fix to confirm that, and it
  failed there. With the fix it passes.
- The written rules for the uninstall plan and the notice (R-D9RM5 and R-8E8F5) didn't mention the credential files yet.
  They do now, and the history of the rules records your choice to explain the files rather than remove them.

Two more reviewers, who hadn't seen the first reviews, then read all the landing's fixes in this round and found nothing
to correct.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The report says other tests would add little for a wording change. One of them did depend on the wording, as described
  above.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the landing's review:

- The docs pages on managing hosts and on uninstalling say that the data folder stays, but not that credentials may be
  in it. Both reviewers of this plan raised it. Only a docs refresh may edit those pages, so the landing left them. No
  note tracks it.
- If Farhelm is killed on the host while it writes a credential file on the host, a hidden copy can stay beside it. The
  next save of that credential that reaches the host removes it. Someone who removes the files by hand could miss it,
  because the advice doesn't say that a copy can be hidden. One reviewer noticed. It is rare, and changing the advice
  means new wording in the app, so the landing left it. Nothing tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the three plans of this round together. The first reviewers read commit a57c95f5. The landing then
made its fixes, which gave f8cc238e, the final version. Those fixes change written rules and one line of a test script,
and nothing in Farhelm itself. So the results at a57c95f5 still count. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at a57c95f5; all 6904 passed, 19
  more are ignored by design (run 64cb133f-1043-444f-8643-7b39e999cb8e).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed there too.
- The first of the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke`, at f8cc238e. Of
  49 tests, 48 passed, and the one that pastes is always skipped on Linux (run 814c84ae-f47d-4b24-b445-c11ca46f1748).
- The second, `scripts/test-worker/test-worker.sh gui lifecycle`, at a57c95f5; every step passed (run
  0f166971-6c86-4445-b7c4-57497f1291f9).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at a57c95f5; all 8155
  passed, 182 more are ignored by design (run 44fffd10-0487-49ed-871e-72f91c185f85). One of them,
  `the_protocol_survives_a_login_zsh`, passes without checking anything where zsh is not installed, as here.
- The reference pictures of the app, `scripts/boat/boat-tests.ts goldens`, at a57c95f5; all match, so none had to change
  (run 074f6709-f17b-49ce-891d-d4e587c17c29).

On the development machine these passed at f8cc238e: `python3 -B scripts/spec-for check` at each of the round's three
commits (0 errors and 384 warnings at the last), `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 -B scripts/test-gui-agent.py`, `python3 -B scripts/test-gui-e2e-smoke.py`,
`python -B scripts/check-test-sleeps.py` with the isolated interpreter, and `dprint check` (Markdown formatting) on the
changed files, except the triage archive, which main already had unformatted. `python3 -B scripts/check-gui-lints.py`
and `python3 scripts/check-crate-layering.py` passed at a57c95f5.

An earlier run that failed, and why:

- The first of the two suites that drive the real app, at a57c95f5, before the landing's fix (run
  ebd422a5-f94f-469c-b2dc-1e0955afa3ac). Its uninstall test waited for the old wording of the notice, as the notes of
  `uninstall-retained-keys` explain.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
