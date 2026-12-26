## What this was about

Claude Code 2.1.358 silently used only the last `--settings` in the live check during planning. In one order Claude read
a file the user's deny rule should have protected. In the other, Farhelm lost the conversation it needed for Restart.

You chose to keep the user's settings. When a custom command declared as Claude or an older saved Claude session already
passes the flag where Farhelm can see it, Farhelm leaves out its tracking hooks. The command still runs. A session
notification explains why Restart can't resume that conversation and how to use Claude's own settings files to get
tracking back.

## Things you should know

- The check covers start and resume commands using `{farhelm_args}`. It sees literal `--settings` and `--settings=…`
  before the first bare `--`. In a saved agent launch it skips the separate wrapper prefix first. New Claude Custom
  permission flags still refuse the option. Plain Restart and Replace, `farhelm agent clone` and
  `farhelm spawn --inherit-agent` keep older settings. Running sessions and the oldest sessions saved before Farhelm
  distinguished launch types are unchanged.
- **A custom command can still lose deny rules.** In `env -- claude --settings strict.json {farhelm_args}`, the first
  `--` ends inspection. Farhelm can add its flag last and Claude can ignore `strict.json`. Variables and wrapper scripts
  can hide the flag too. Reversing the order can cost conversation tracking instead. Use Claude's settings files if you
  need both.
- Farhelm gives the skip notice even if you didn't supply a resume command. It suppresses it when tracking is disabled
  or the launch already has a saved conversation. If Farhelm expects a report and gets none, the Claude warning now
  mentions both the placeholder and the flag.
- The Command tab and template editor explain the risk when you select Claude. Farhelm still uses your “Runs in YOLO
  mode” answer to label the session. I updated the existing unreleased changelog fragment. You requested no separate
  release note.

## Open questions and possible follow-ups

- Detecting flags inside wrappers or beyond the first delimiter would require interpreting arbitrary commands. The
  agreed check deliberately stops there. I recommend keeping that limit and using Claude's settings files.
- The next docs refresh should qualify the hook guide's promise that the placeholder gets hooks and the agents
  overview's statement that Farhelm never inspects commands. Code plans leave those pages to docs work. I updated the
  mapping in `website/CONTRACT.md` and the guidance in `website/docs-notes.d/claude-settings-flag-refused.md`.

## The PRs

- [#6761](https://github.com/scode/farhelm/pull/6761/changes) preserves visible Claude settings and explains the loss of
  tracking.
- [#6764](https://github.com/scode/farhelm/pull/6764/changes) warns about the clash in the session launcher and template
  editor.

## Checks run, reused and skipped

Both selections ran on x86_64 Ubuntu 24.04 through
`python3 scripts/record-test-run.py --runner nextest --kind development` with four slots and zero retries. The final
working copy `701f39b8` matches the stack tip `b8542180` byte for byte. No runtime skips reported.

- `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/claude|hook|farhelm_args|settings|service::notifications::|agent_kind::|wrapper/)'`
  covered launch, wrapper, restart and notice behavior. All 291 passed before review fixes at `968e952e`
  (283c760f-efe9-436d-bab8-96333eefc847), at `f3454b31` (5cd9b603-5fac-406d-94cd-85d2c56646c2) and after the wording
  changes (a2594fae-fb69-4a08-aaab-542e5aa9db50).
- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/harness::|launcher::|templates::|command_hint|settings_flag/)'`
  covered both editors, agent changes and accessible labels. All 1,389 passed at `3cef6513`
  (a9461438-d06c-45db-9f8f-30ef788bde94) and after the wording changes (4025d150-3244-4aff-ba5f-da9e15fa53b9).
- Rustfmt, dprint on affected Markdown, spec checks and the test-delay check passed. The spec checker reported the same
  379 warnings as the base. Reused
  `cargo clippy --locked -p farhelm-supervisor -p farhelm-gui --all-targets -- -D warnings`, changelog format and
  instruction checks from `a1686cc6` (11 existing instruction warnings). Only summary prose, displayed strings and
  matching test strings changed afterwards.
- Skipped the full suite and screenshot comparisons. The affected decisions and both editors have targeted coverage and
  no golden scene identified renders the Claude command hint. The plan already verified both flag orders live, so I
  didn't run more Claude sessions for that check.

## Review gate

Opus High reviewed each PR. I added stored resume coverage and clarified guidance and the wrapper limitation. The first
PR's spec review led to a local correction about wrapper prefixes. The second reviewed clean at `a1686cc6`. The whole
stack was reviewed there, then corrected locally to make two summaries require the same Claude advice as their detailed
rules. Gemini 4 Neon High reviewed all in-app wording. I clarified the editor hint and both Claude notices, keeping
other agents' messages unchanged. No new rules came into scope.

### Landing

#### What else landed

Three plans landed together in this round, this one first. The others are `question-box-scroll-cursor` (keeping the
typing line in view, #6765); `bulk-delete-fixed-warnings` (the fixed warnings above a bulk Delete or Stop, #6758 and
#6762).

Since this plan was started, main had gained #6738, a rule about Mac disk names, and the rest of round 605 (#6721 to
#6723, #6729 to #6733 and #6742), all of round 606 (#6745 to #6750), the product council's opinions (#6755) and a change
to its principles (#6760), and changes to TODOs, plans, rules' texts and the planning tools (#6751, #6756, #6757 and
#6759). None of that changes how a terminal session is started, or the two editors where you write a custom command.
`question-box-scroll-cursor` also makes the text boxes in those editors follow what you type. The only conflict was in
the list of your decisions (`spec-lore/HISTORY.md`), where I kept both sides.

#### The landing's review

Three reviewers checked this plan against the written rules and read its code and tests for bugs. One more read all
three plans against each other and against what main gained. They found nothing wrong and nothing that needs a decision
from you. The rules you approved on the planning page landed with the same meaning, in slightly different words.

I made one small addition: the note for the next docs refresh now also names the hook guide, which promises custom
commands the same hooks without exception. It is text only, so nobody reviewed it again. I left out the reviewers'
optional suggestions for the wording of a few rules and comments. Several say that Farhelm never reads a custom command.
Where they talk about Codex, that is still true. One, about YOLO, gives this as the reason why Farhelm can't check your
answer. That is too broad now, but Farhelm still doesn't judge YOLO from the command. Changing them would have changed
no behavior.

#### What changed in the report

- The test results in the report are from before the landing's rebase. The results below are from after it.
- The commits it names have new ids.
- The PRs are no longer drafts.

#### Leftovers

The executor's report names two, and both stay: a flag hidden in a wrapper or after the first `--` isn't noticed, which
was agreed at planning, and two docs pages need an update, which code plans leave to the docs work. The reviewers noted
two more. I left both, because Farhelm already does the same when it can't set up its conversation tracking for Pi or
OMP, and changing the words is a product choice. Nothing tracks them.

- Without the hooks, Claude also doesn't get Farhelm's short introduction to the `farhelm agent` commands, nor the
  request to notify you when it is blocked. The notice mentions only that Restart can't resume the conversation.
- While such a session runs, the explanation on its Restart button still says that Restart normally becomes available a
  few seconds after the start. The notice says, correctly, that it can't resume this conversation.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit a4fae664. Merging gives
the commits new ids. The slow runs are from 9a298550, which differs from it in two texts only: a comment in a test and a
note for the docs refresh. So I did not repeat them. While they ran, main also gained a change to how the script for the
CentOS install tests builds its binary (#6768). None of these plans touches that script or its description, so I ran
nothing again.

On the test worker (Linux on arm64), on 9a298550:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6344 passed, 19 are ignored by
  design (run 08e8de48-8c23-493e-9f8f-5a797db51742).
- The workspace's lints, `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings`; passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 198e6f4c-ae89-43f8-bd19-e57e23b8101d). Every
  step of the second passed (run d31ee01c-3d74-4df3-99e3-9fdc1a318aef).

On two rented cloud machines (Linux on x86_64), on 9a298550:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7692 passed, 180 are
  ignored by design (run 14d933b2-dcdc-413a-9e3d-4ab2fa3a4b7a). One of those that passed checked nothing, because it
  needs zsh and the machine had none.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  1792a81b-015b-429b-9717-35eff33bcd85). None of them shows the bulk question or the new hint about Claude's settings.
  The unit tests check those.

On the development machine:

- On 9a298550: `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98
  passed (run 3c214b86-ab33-4899-95d4-8a4dc0c06331). `python3 -B scripts/check-gui-lints.py` and
  `python3 scripts/check-crate-layering.py` passed.
- On a4fae664, these passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's five commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter, and
  `dprint check` (Markdown formatting) on the changed files.

Reused: the check with a real Claude, from the planning of `claude-settings-flag-clash`, that it uses only the last
`--settings` in either order. Nothing here changes what Claude does.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
