### What this was about

While entering a credential, you could Tab to Cancel, visit an approval request and press Escape. Focus went back to
Cancel. One Enter erased the name or token you had just typed. The same thing could happen if the request went away on
its own.

You chose to protect writing even if cancelling takes another Tab. When Farhelm skips a control that would discard an
edit, it now returns to a field or a neutral part of the editor where Enter neither submits nor discards. If another
approval is waiting, it still comes first.

### Things you should know

A harmless Cancel stays available. You can still deliberately choose any exit, including closing Rename without a new
confirmation. If leaving would ask first, that exit stays eligible. This also protects drafts while setting up a host,
including when a refused operation could bring back your SSH destination or sandbox name. Leaving an approval over an
SSH question neither sends nor reveals a masked answer.

A field can be risky too. Enter in Rename would save, and Enter in the launcher could start a session. In those cases a
focus ring shows where the keyboard came back without adding a stop to the usual Tab order.

In New session, the top Close button now follows Escape. One click closes the command results first, the next closes
Save as template without saving its name, and only the next closes the launcher and loses the first message. Footer
Cancel still discards the whole setup. Both exits still wait for a pending template save or host settings write.

Review found two easy ways to lose text. Choosing a shell can erase a model ID that still needs an agent. In Templates,
adding a comment to Custom flags can leave the saved arguments unchanged. Farhelm skips the controls that would lose
this writing on return from an approval. Templates still asks before leaving only for changes Save can store.

### Open questions and possible follow-ups

No product decision remains. Stop turn still works as before. It leaves a typed answer editable until the agent
withdraws the question, so it falls outside the decision about controls that immediately erase writing.

One optional test would clear a prefilled value in Restart with and check that Enter after an approval does not restore
it. I left that case out because the suite already exercises Restart with on Reset, and separately checks an automatic
clear and retyping both model and effort.

### PRs

- [#7161](https://github.com/scode/farhelm/pull/7161/changes) protects focus in questions, SSH sign-in, Rename, feedback
  and agent answers.
- [#7162](https://github.com/scode/farhelm/pull/7162/changes) protects edits in Settings, Host settings and Add host.
- [#7163](https://github.com/scode/farhelm/pull/7163/changes) protects launcher and template edits and makes Close
  follow Escape.

### Checks run, reused and skipped

The baseline passed 4,408 tests (`202f1870-8aa5-4e3e-8c10-ad1f820c79aa`). I ran focused checks after each draft.

- Shared controls and editors passed 965 tests (`087628ea-9499-4e41-9d1d-afeb14b19e4a`) and then 986 with additional
  coverage (`cbda9526-eec6-4c4e-8fc4-73a16fc701e0`).
- Settings and host checks passed 1,711 tests before and after the checkout folder correction
  (`7308bfcd-e795-4275-b1ce-a897beefd7ee`, `7d013c3d-0180-46ff-8865-c049c6f0fcdf`).
- The launcher build stopped before tests because the template editor needed a mutable window to register focus
  (`67ab3159-6a75-4312-9bad-065b239e4315`). I fixed that and all 2,220 selected tests passed
  (`bf3a620b-eb22-49d5-9efe-be6cb4490fa4`).
- The combined selection passed 4,595 tests before the spec corrections (`925629c9-d85f-41b2-acfc-447c1d0eb79e`).

I reran the selection as the reviewers found additional cases. All 4,597 tests passed at `a16e7320`
(`47e0fbde-0a98-450e-a730-7086ed021e7e`). The two cases for Templates and shared models passed separately
(`c2fba5b2-08f4-4570-abb6-5d317994200d`). All 4,598 selected Linux tests passed on `8dffbe73`, the same tree as
`9f40793f` (run `ce5b87c5-7218-4173-acff-a34408818888`). The tests use actual key dispatch and pointer events, including
a frame between press and release, and check that the edit survives and no unwanted request goes out.

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Approval focus, dialogs and editors' --concurrency '4 nextest slots, 0 retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(layers_tests::|approvals::|focus_tests::|prompt_tests::|components::tests::|settings::|hosts::|launcher::|templates::|session_list::|feedback|sign_in|direct_agent::tests::questions::|session_pane::tests::)/)'`

I compared screenshots to check that the return targets did not change the layout.

`env FARHELM_GOLDENS_DIR=<references> python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16`

All eight screenshot comparison jobs passed (`da914eaa-81d4-43b8-a0ce-e5f386c9f99a`). I reran the selection above with
`-E 'test(/^launcher::/)'` on `456397d7`, identical to `5e3b0d7b`. All 1,074 passed
(`5a7a4525-6f71-4bc8-8189-19f01f3f59ec`).

After the wording changes I reran the combined selection and the screenshot comparison. All 4,599 selected tests and all
eight screenshot jobs passed on `4c790e8c`, identical to `2ed38cd3` (runs `2e73fb9a-68c6-4777-b4bd-66e1082acc40` and
`d501ea59-a018-4a9b-b291-9038bdf564f7`). No previous result substitutes for these final runs.

Rust and Markdown formatting, whitespace, changelog, instruction, TODO, delay rationale and spec checks passed. The spec
checker reported 366 warnings.

Strict Clippy failed on an existing large enum in the protocol library. GUI-only strict Clippy found another large enum
in agent links and an unnecessary clone in an action note test. I left those alone because none of the three files
changed here. I skipped unrelated runtime suites and live agent sessions because these changes affect local keyboard and
pointer handling. GUI-only Clippy with warnings allowed completed at `a16e7320` with the same two code warnings and
manifest warnings.

### Review gate

Independent review of each draft caught additional exits, including Decline on a typed answer, Use default on an edited
checkout folder and Undo after a permission change. I fixed those cases. The full spec review and follow-up reviews
caught the model and template cases above, including Close with Add field open and switching custom agents. If you type
the same model ID for a different registration after switching cleared it, Farhelm treats it as new writing. A switch
that keeps the ID remains eligible. The last focused spec review verified the corrections at `5e3b0d7b`. I applied both
wording recommendations and verified them locally. The launcher’s Close button now tells screen reader users which step
it will take. The tooltip distinguishes closing search results from clearing the highlight.

### Landing

After you leave an approval request, one Enter can no longer throw away what you were writing. I fixed one more case of
that here, in the launcher's folder list.

This was the only plan in the round. Since it was built, main had gained the plans behind #7146 to #7160 and planning
text. An independent reviewer compared the plan with all of that and found no conflict. The only conflict in the text
was in the TODO list, where I removed only this plan's entry.

I fixed three problems:

- In New session, Browse lists folders you can choose instead of the one in the Folder field. Pressing one replaces what
  you typed right away. If focus was on Parent or a listed folder when you visited an approval request, it came back
  there, and Enter overwrote your path. It now returns to the neutral place at the top of the launcher instead. "Use"
  for the folder you already typed changes nothing, so focus can still return to it.
- In Add host, the check of a new host can ask for a password or another sign-in answer. If you had been on Cancel and
  just come back from an approval request, focus was on the host icon at the top of the dialog, where Enter does
  nothing. The question could then move it to a nearby control such as Close. Focus now stays until you move it, so you
  have to Tab or click to the answer.
- When one dialog holds an editor inside another, focus could return to the outer editor's neutral place instead of the
  inner one's. It now prefers the inner one. We know of no screen today where this went wrong.

I added tests for the first two, and extended an existing test for the third. I also corrected the written rule about
where focus returns. It left out the editor's neutral place, and following it to the letter could have put focus on
Save. The rule about closing things in the launcher's command results now mentions the Close button too.

The executor had already had the whole change reviewed against the rules. Three independent reviewers together read all
of it again here, because it changes the launcher's shared draft handling. They found the folder list and the rule, and
noticed the other two. Two fresh reviewers then checked my fixes. One found nothing to fix. The other asked for one more
check in the Add host test, which I added and ran myself, and I corrected a few comments.

One small gap remains with the session list shortcut that landed just before this (#7160). If you have typed an answer
to an agent's question and focus is on a button that would erase it, such as Skip or Decline, visiting an approval
request brings you back to the frame around the question instead. Command+B on Mac, or Ctrl+Shift+B on Linux, does
nothing there until you move to the answer. If you were in the answer field, you return to it and the shortcut works.
Nothing you wrote is lost. I left it because the shortcut belongs to the other plan and it isn't clear that it should
work from there. It has no TODO entry.

The two things the executor left are unchanged. Stop turn keeps a typed answer until the agent withdraws the question,
as before. The optional test for clearing a prefilled value in Restart with is still not written, because nearby cases
are already tested. Neither has a TODO entry.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface and the terminal grid. With the rebased
PRs all 7,574 that ran passed (`20fe18fa-2000-48b9-9e94-fdcfd0bed0a3`), and with my fixes in place all 7,576 passed
(`72f6c139-edbc-41e8-a84d-7fc02218d192`). Each run skipped 19 tests that are marked to be run separately, mostly
benchmarks and helpers that other tests start.

After that I only added the check to the Add host test, corrected comments and listed one more test in a rule. The 186
tests for Add host, dialogs and the folder list then passed on the final code (`16ff266d-7ab2-4117-9560-4ad3758b4d82`).

Before those last edits I also ran the 2,317 tests for focus, dialogs, questions, hosts and the launcher on an x86-64
Linux machine, and all passed (`99ae05b8-d976-456c-a8dd-024505d79617`). On the final code I took out each of the three
fixes in turn, and a test failed each time (`77da5b2c-35bf-4607-80c3-64e5e9a645a0`).

The reference screenshots matched before my fixes (`2eb2fb26-3f7b-40fb-871f-0842c83377e2`) and with them in place
(`d4fc5c3f-0d26-4bd9-8f96-5ba44af23cbb`).

The Rust linter passed for the whole project on the final code. I allowed three style warnings that were already on
main: a type with one much larger case (`large_enum_variant`), a roundabout error check in a test (`err_expect`) and a
needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this work. They have no
TODO entry, so they need one if you want them fixed. The linter also printed a few older warnings about unused
dependencies and package details, which don't make it fail.

I skipped the helm, supervisor, command line, end-to-end and installer tests because this plan changes only the desktop
interface. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 366 warnings, all older. The formatting, whitespace, changelog, TODO, instruction
and test delay checks passed. While I was testing, main gained nothing but planning text.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(hosts::add::) | test(layers_tests::) | test(browse_tests::)'
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(layers_tests::) | test(focus) | test(hosts::) | test(launcher::) | test(prompt)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
