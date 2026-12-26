# Context beside the prompt

## What this was about

Antigravity could report how full the context window was, but Farhelm discarded the reading. You asked to keep the gauge
visible even below the warning levels. Antigravity (Farhelm) now shows the last reported percentage beside the prompt,
with eight segments where they fit. Hovering shows the exact token counts.

## Things you should know

- The percentage turns amber at 75% and red at 90%. Both colors and counts can go back down. Neither color predicts when
  the agent will compact the conversation.
- Settings, shortcuts and the queue keep their space. The segments disappear first, then the percentage. Screen readers
  can still read the counts. Help stays fixed while open and gives way to requests and forms.
- Restart, a conversation or model switch, and lost output need a fresh reading. An unsuccessful clear keeps the old
  one. The reading can be absent if the agent advertises more settings or commands than fit in a live update.

## Open questions and possible follow-ups

No decision needed. This update reports window usage and capacity. It gives no input and output totals or confirmed
compaction threshold, so Farhelm leaves those out. The Codex and Claude previews are outside this plan. Their counts and
thresholds need separate verification.

## Pull requests

- [#6749](https://github.com/scode/farhelm/pull/6749/changes) shows Antigravity context usage beside the prompt.

## Checks run, reused and skipped

On Ubuntu x86-64, the recorded run `13f245cf-c6f0-465b-afa5-c49ae28bae01` passed all 1,690 selected tests on the PR tree
at `b9ea7cae`. No runtime skips. I ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor -p farhelm-proto --lib -E 'test(direct_agent::) | test(layers::) | test(components::)'`
to cover updates, old readers, reconnects, size limits and the shared hover behavior. I compared the gauge dimensions,
thresholds and rendered fit tests against the approved mock.

An early build caught missing fields in test fixtures. The first recorded build (`cb83c1c0-635b-4c1b-b26d-433d90b2a5e2`)
caught two incorrect test helper calls. Run `a2b2fa63-2d77-4295-8a23-cd636ca5030a` failed because a form button could
show its own help under the pointer. The corrected test distinguishes that help from the context reading and passed
alone (`bc856777-8c4d-456c-a1d9-5928107aae0e`). The broader selection passed (`17193f68-3b27-414b-842a-4a3d7b17d879`)
before I added the first-frame regression test.

Rust and Markdown formatting, whitespace, spec structure and test delay checks passed. An earlier delay check timed out
and passed on rerun. I reused the instruction link and changelog format checks from `38e21f52` because no later edit
changed the file moves, headings or fragment. The full workspace and live agent runs were unnecessary. Synthetic reports
exercise the boundary values and resets directly, and the plan excludes live turns.

## Review gate

Opus High found no blocking issue. I kept the reading when it fits alongside the full history and added missing test
references. The spec review found that help could disappear even when it fit, then caught a one-frame overlap when the
reading disappeared as a request arrived. Both fixes went through independent delta review. Both reviewers verified the
final changes against the specs. Gemini 4 Neon High found no wording issues.

### Landing

#### What else landed

Six plans landed together in this round, this one first. The others are `form-multiline-defaults` (line breaks in
suggested answers, #6745); `provisioning-tests-need-binary` (the tests that install a host, #6750);
`dim-blocked-question-actions` (the dimmed buttons of a question form, #6748); `file-link-refusal-advice` (the advice
after a refused click on a file, #6747); `failed-agent-delete-replace-words` (the words of Delete and Replace after a
failure, #6746).

Since this plan was started, main had gained the plans of the round before this one (#6721 to #6723, #6729 to #6733,
#6735 to #6738 and #6742), a few plans from before that (#6698 to #6703 and #6720), a script that lets agents compare
the reference pictures on a rented machine (#6753), the product council's opinions (#6755), and changes to TODOs, plans,
rules' texts and the planning tools (#6744, #6751, #6754, #6756, #6757, #6759 and #6760). It had also gained #6712 to
#6719. One plan of the last round, `stop-first-then-clear` (#6721 to #6723), changed the same code: Escape can now make
Farhelm stop waiting for a setting change that the agent never confirmed, and the host can refuse `/clear`. Both plans
had edited the same rules, tests and code, so I joined those places by hand and kept what each side says. A refused
`/clear` keeps the reading. Of the other plans in this round, `dim-blocked-question-actions` changes the question form,
which the hover text of the reading must not cover. That still works.

#### The landing's review

Three reviewers checked this plan against the written rules and read its code and tests for bugs. One more read all six
plans against each other and against what main gained. They found one real problem and one sentence that had become
untrue. Nothing needed a decision from you.

- **A reading of the wrong model could stay.** Say you switch the model, the agent never confirms it, and you press
  Escape so that Farhelm stops waiting. The agent may have switched all the same, but the old model's percentage stayed
  until the agent reported its usage again. This comes from the meeting with `stop-first-then-clear`, so the executor
  could not have seen it. The reading now goes away in that case and comes back with the agent's next report. If you
  give up on a change of effort or permission mode, it stays. I changed the code and two rules and added a test. Only
  one reviewer asked for this. The other three saw the case too and called it acceptable. I went with the stricter one,
  because lost output, which leaves the same doubt, already removes the reading.
- An internal note on when the chat view lays out its rows again had become untrue. I corrected it.

Two fresh reviewers then read these corrections and found nothing.

#### What changed in the report

- **"Restart, a conversation or model switch, and lost output need a fresh reading"** now also covers a model switch
  that you gave up on, as described above.
- **"An unsuccessful clear keeps the old one"** is true of a refused `/clear`, a failed one, and one given up before the
  new conversation opened. If you give up while the new conversation is already being set up, there is no reading until
  the agent reports again.
- The test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.

#### Leftovers

None from the landing. The executor's report names two limits, and both are unchanged. The reading can be missing if the
agent advertises more settings and commands than fit, because the plan gives those the space first. The previews of
Codex and Claude have no reading, because they were outside this plan and their numbers need checking first.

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
