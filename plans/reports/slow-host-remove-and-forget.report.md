### What this was about

After 20 seconds an SSH host could keep saying it was being removed even after removal failed. Forget this host could
show a timeout in the question while the work continued. The decision was to close the questions at that point and show
the outcome in Hosts for both actions.

### Things you should know

A refusal within 20 seconds stays in the question. If the helm says work continues, the host row shows progress until
the host disappears or the reason for failure arrives. When Hosts is closed, a window notice names the host and opens
its row on request. Dismissing progress doesn't silence a later failure. An unrelated command can leave a separate
message on the same row.

Only the latest Remove or confirmed Forget on that host can report back. A retry supersedes the earlier attempt even if
the host is busy. Reconnecting restores the helm's current result. Restarting the helm can lose that message. Nothing
changes which containers or sessions Forget can discard.

### Open questions and possible follow-ups

- At the next docs refresh, clarify Retry in the Tensorlake sandbox and Manage hosts guides. When Farhelm already knows
  the sandbox has sealed itself for deletion, a failed deletion can show Retry. Without a known seal, a failed
  whole-sandbox Delete restores ordinary rows and gives the reason in the reply or, if late, the bell. The guides
  overstate when Retry appears. This plan leaves guide edits to the docs flow.
- An existing notice issue remains outside slow removal. If a launch prevents Remove from starting, its message can keep
  a later Retry error banner up after a settings save clears the Retry error. Separating those two ordinary messages
  would change notice handling beyond this plan.

### PRs

- [#6945](https://github.com/scode/farhelm/pull/6945/changes) reports how slow SSH Remove and confirmed Forget end.

### Checks run, reused and skipped

Linux nextest runs used four slots and no retries. The counts below are per selection and overlap.

- `cargo nextest run --locked -p farhelm-helm -E 'test(/forget_host|remov|late_.*(delete|failure)|ui_channel|http_contract|config_bundle/)'`
  passed 243 tests on 5c496e21 (df44399d-870f-440a-b918-033a92506cc5). This covers disconnects, locks and late results.
  The earlier draft passed 242 (703d07cf-4f64-406b-8a15-f56525c79075). The same command with
  `-E 'test(user_environment_delete::)'` passed all 16 on 63611cec, including sealed and unsealed deletion
  (61ac1a60-6c66-481d-8023-361cdcfb7bdd).
- `cargo nextest run --locked -p farhelm-gui -p farhelm-desktop -E 'test(/hosts::|main_view_tests::|operations_tests::|notices::|local_host::|removal|remove_host/)'`
  passed 547 tests on 63611cec (729672b1-1392-4045-b832-d7b5b93d7084), after 546 on the first draft
  (2dbcd795-e2f1-499a-ba5c-5bfc7a04ec77). `cargo nextest run --locked -p farhelm-proto -E 'test(ui_channel::)'` passed
  19 on both the first draft (235d81b4-66c3-4d45-b4cf-0ebb8736fa41) and 63611cec (27499411-98f1-4831-bc46-6949097e8aa5).
  The wire format hasn't changed since.
- `python3 scripts/check-gui-goldens.py --jobs 16` passed all eight jobs on 63611cec
  (5b7e8766-18a9-4c00-aa4f-bf8eab686620). No existing scene renders the later changed advice or overlaps the notices. I
  reused the broader runs above and reran the affected tests.
- `cargo nextest run --locked -p farhelm-helm -E 'test(forget_host::)'` passed 19 on f17c8880
  (0897beeb-b951-4c55-9485-04a1055b809e) after correcting late advice.
  `cargo nextest run --locked -p farhelm-gui -E 'test(hosts::notice_tests::)'` passed 13 on 5c1e84f5
  (838fc8ce-7a1e-4cd4-9a1e-d22d5878e49e), including both orders of overlapping notices.
- After the wording changes, `cargo nextest run --locked -p farhelm-helm -E 'test(/forget_host::|late_ssh_removal/)'`
  passed 21 on 6b231fe0 (aae86a5a-f65b-41cc-b22a-7bc96680a832). Only rustfmt braces and wrapping changed afterward. The
  wording changes left the earlier runs' logic and rendering intact.
- `cargo clippy --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto -p farhelm-desktop --all-targets -- -D warnings`
  passed on 63611cec. Reruns for the two changed crates passed, helm on f17c8880 and GUI on 5c1e84f5. Formatting,
  whitespace, instruction, test delay, changelog and spec checks passed with existing spec warnings. No live provider
  runs. Controlled delays and fake hosts let us test the exact deadline and both reply orders.

### Review gate

Opus High found that other work could hide a late failure and that reconnecting could mislabel Forget. Both are fixed.
The whole plan was reviewed, then verified via delta review after corrections to the specs, late advice and notice
lifetime. Gemini 4 Neon High found four wording issues. I clarified the unknown outcome, the advice for an unavailable
machine and what changed after the question opened, and capitalized the standalone errors. I verified these copy changes
locally.

### Landing

#### What else landed

Three plans landed together in this round, this one third. The others are `uninstall-retained-keys` and
`attachment-lifetime`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- Two rounds ago: `late-action-bell-notifications` (#6887, #6889 and #6892), `ready-checkout-and-cache-follow-ups`
  (#6860, #6862, #6878 and #6900), `delete-jobs` (#6896), `confirm-trash-row` (#6897), `confirm-old-template` (#6898),
  `confirm-tensorlake-key` (#6899), `import-losses` (#6901), `confirm-adopt` (#6906), `confirm-takeover` (#6902),
  `forget-host` (#6903), `uninstall-local-loss` (#6904), `voice-send` (#6905), `claude-endpoint` (#6907),
  `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin` (#6911), `linux-survivors` (#6910),
  `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).
- The round before this one: `sandbox-advice` (#6922), `visible-yolo` (#6923), `template-mode-help` (#6927),
  `shared-job-lifetime` (#6925), `confirm-batch-replace` (#6937), `visible-template-undo` (#6947), `temporary-input`
  (#6948), `mac-tab-away` (#6946), `busy-template-keys` (#6924), `resize-history` (#6926), `hold-yolo-to-checkout`
  (#6930), `invisible-chars-and-undo` (#6936), `ssh-signin-service-wait` (#6933), `hooks-quiet-after-uninstall` (#6929),
  `startup-duplicate-and-version-recovery` (#6939), `mac-moved-app-and-retry-schedule` (#6932 and #6938),
  `mac-release-test-evidence` (#6934, #6935 and #6941), `recipe-delete-keeps-snapshots` (#6940),
  `chat-restart-missing-folder-test` (#6942), `mac-dictation-activation-modifiers` (#6944) and
  `delete-empty-tensorlake-without-key` (#6943).

Several of these touch the same code. `late-action-bell-notifications` taught the app to clear the message of a session
action once the result arrives. The landing joined that by hand with this plan's messages for Remove and Forget, and the
reviewer of the whole round checked the result. `forget-host` changed what Remove says it forgets, and
`delete-empty-tensorlake-without-key` changed what happens to a sandbox entry without a key. Both still work as they
did.

#### The landing's review

The executor had already checked this plan against the written rules. The landing checked it again in full after the
rebase, because it had joined code by hand. Three reviewers shared the written rules between them, and read the code and
tests for bugs. One more read the three plans of the round against each other and against what main gained. They found
no bug that needs a fix and nothing that needs a decision from you. The landing changed only written rules:

- Main had gained a list of the messages that can stay after a command has answered. It now includes the one for a slow
  Remove or Forget (R-B403W).
- The rule on which signals only Farhelm itself may send now names the new "removal continues" signal and its test
  (R-YFS7C).
- The list of parts the app's shared state depends on was missing one entry.

Two more reviewers, who hadn't seen the first reviews, then read all the landing's fixes in this round and found nothing
to correct.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The report reuses some results because what they cover hadn't changed. Main has since changed the messages between the
  app and the helm, and some reference pictures. Those checks ran again.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The guides on Tensorlake sandboxes and on managing hosts say that Retry appears in more cases than it does. The
  executor left them because only a docs refresh may edit them. No note tracks it.
- If starting a session keeps Remove from running, the message about it can keep an old Retry error on screen after that
  error is gone. The executor left it because it is older than this plan and fixing it means changing how these messages
  work in general. Nothing tracks it.

From the landing's review:

- When a Remove or Forget fails late and you have already read why, the window notice about it appears again if Hosts is
  closed and the app reconnects to the helm, for example after the computer sleeps. It stops when you try again, when
  the host is gone or when the helm restarts. All three reviewers noticed. Failed setups, updates and uninstalls already
  behave the same way, so the landing left it. Nothing tracks it.
- If you choose Remove again while the first one is still running, Farhelm refuses the second. A later failure of the
  first is then only in the log. All three reviewers noted this. The plan asks for it, the report mentions it and a test
  checks it, so the landing left it.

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
