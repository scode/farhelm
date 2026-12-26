## What this was about

An Antigravity (Farhelm) question could look ready to submit while it ignored the click. Submit (or Submit answers),
Decline and Cancel question now dim when unavailable and brighten on their own after the 0.4-second pause, provided
nothing else blocks them. The pause starts when you can see the form in the active window.

## Things you should know

As requested, the keyboard hint disappears while those actions are unavailable. When an approval dialog is waiting, the
form says “Answer the approval above first” in that space, in hover help and after each button's spoken name. Validation
errors stay visible and the buttons stay put. You can keep editing and changing steps. While sending or disconnected,
editing is locked and the approval advice stays hidden. Minimize still works.

If you change steps before the form appears, the tab strip follows the current step.

## Open questions and possible follow-ups

None.

## PRs

- [#6748](https://github.com/scode/farhelm/pull/6748/changes) dims unavailable question actions and explains waiting
  approvals.

## Checks run, reused and skipped

- Passed 964 tests with `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::/)'` on Linux
  (f7df5b42-8a91-45d1-83da-05ee3b67f6a3), including the redraw without input, keyboard hints, approval advice and
  editing while blocked. The earlier candidate passed 963 (7976c2a5-0f07-4d80-9847-98d131388baf).
- `python3 scripts/check-gui-goldens.py --scene 'direct-agent*'` matched the reference images
  (886ab8d6-4e04-4849-9675-6084923b538e, repeated on the final candidate as 70b6e713-e55d-4e89-9df2-07db0408c690). The
  selector uses the actual hyphenated scene names. No images changed, so no full catalog update was needed.
- GUI Clippy on all targets with warnings denied, GUI lint checks, Rust and Markdown formatting, spec and changelog
  checks and the test-delay check passed. The delay check timed out under load on its first run and passed on retry.
- No prior checks reused. Skipped unrelated suites because the change is confined to the desktop question form,
  permission bar and their screenshots.

## Review gate

Opus high found a possible stale tab scroll, a redundant screenshot helper, stale comments and gaps in the editing
tests. All four were addressed. Both spec reviewers found the single PR and whole stack clean at 26c3dd3c. Gemini 4 Neon
high found no user-facing wording issues.

### Landing

#### What else landed

Six plans landed together in this round, this one fourth. The others are `direct-agent-usage` (the context reading
beside the prompt, #6749); `form-multiline-defaults` (line breaks in suggested answers, #6745);
`provisioning-tests-need-binary` (the tests that install a host, #6750); `file-link-refusal-advice` (the advice after a
refused click on a file, #6747); `failed-agent-delete-replace-words` (the words of Delete and Replace after a failure,
#6746).

Since this plan was started, main had gained the plans of the round before this one (#6721 to #6723, #6729 to #6733,
#6735 to #6738 and #6742), a few plans from before that (#6698 to #6703 and #6720), a script that lets agents compare
the reference pictures on a rented machine (#6753), the product council's opinions (#6755), and changes to TODOs, plans,
rules' texts and the planning tools (#6751, #6754, #6756, #6757, #6759 and #6760). It had also gained #6719. One plan of
the last round, `stop-first-then-clear` (#6722), changed what Escape does in the same view, and both had edited the rule
about answering while an approval waits. I joined the two by hand: the buttons that answer are held back and dimmed, but
**Stop turn** and Escape's stop of a running turn still work. Another plan of this round, `direct-agent-usage`, watches
where the form is so that its hover text doesn't cover it. That still works too.

#### The landing's review

Two reviewers checked this plan against the written rules and read its code and tests for bugs. One more read all six
plans against each other and against what main gained. They found no bug and nothing that needs a decision from you.

I corrected one oversight: the review feedback queue still listed the very problem that this plan fixes, that a form's
buttons do nothing while an approval waits and nothing says why. I removed the entry, and checked that nothing of it is
left to do.

#### What changed in the report

- The test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.

#### Leftovers

One, which I left: while an approval waits, a screen reader can read "Answer the approval above first" twice on each of
the three buttons, once at the end of the button's name and once as its description. The buttons of a permission request
have done the same since before this plan. No rule forbids it, and you had asked for the words in both places. A fix
would belong in the button that the whole app shares, which is more than this plan was about. Nothing tracks it.

#### Checks

Checks run now, on the six plans of this round together. What lands is the content of commit 05176fbd. Merging gives the
commits new ids. The large runs are from an earlier state of the round, 6c593973. After those the landing changed the
host's side of the chat sessions in one place, how one helper of the install tests is built, the release note about
question forms, texts of rules, and the review feedback queue. The unit tests of the two programs this touches, the
supervisor and the helm, then ran again on c98dad53, which has the code that lands. I did not repeat the larger runs.
After that came only the release note, and what main had gained in the meantime: follow-up TODOs from your reviews
(#6757), small corrections in rules (#6759), a principle for the product council (#6760) and two delivered reports, for
plans that are not in this round. None of it is code, so I repeated only the checks of the texts.

On the test worker (Linux on arm64):

- On c98dad53: all unit tests of the supervisor, `cargo nextest run --locked -p farhelm-supervisor --lib`; 2543 passed,
  12 are ignored by design (run 78cdfc90-17c3-4406-857c-0eb6b1b2904a). All unit tests of the helm, built on their own,
  `cargo nextest run --locked -p farhelm-helm --lib`; 2638 passed, 2 are ignored by design (run
  2fc5df3f-c7af-4516-9e22-636c6c2b044c). `cargo clippy --locked --all-targets -- -D warnings` passed, and so did the
  same for the helm alone.
- On 6c593973: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6330 passed, 19 are
  ignored by design (run 97c67d81-d7a2-4163-933c-2fd12b798cbc). The workspace's clippy passed there too.
- On 6c593973: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  38f49fb2-1391-48c1-ac07-2dea309afa46). Every step of the second passed (run 40e58f05-398c-44ed-9f50-56d70cdb554f).

On two rented cloud machines (Linux on x86_64), both on 6c593973:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7687 passed, 180 are
  ignored by design (run df39af35-7bd2-464c-b0ad-185a85b7bdd4). The five tests that `provisioning-tests-need-binary`
  moved are among them and really ran, over SSH too. So is the test that builds a real container image. One of those
  that passed checked nothing, because it needs zsh and the machine had none.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  019fe2d6-56c4-4815-bd97-86cc0168d474).

On the development machine:

- On 6c593973: `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98
  passed (run dc3a6f5b-4b18-4d34-9213-2ec8eb8de931). `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-crate-layering.py`, and `shellcheck` and `bash -n` on the changed script passed.
- On a19a70a0, which lacks only what main gained last, these passed: `python3 -B scripts/spec-for check` (0 errors, also
  at each of the round's six commits), `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The first and the fifth also passed on
  05176fbd.
- `dprint check` (Markdown formatting) on the changed files names only one file, which main already had unformatted.

Reused: the executor's run of the install tests on CentOS, `scripts/test-provision-centos.sh` (run
5b7fa64a-7f54-4f94-9b9c-ccb54d18dade). Main has changed neither the script nor the code that installs a host since.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
