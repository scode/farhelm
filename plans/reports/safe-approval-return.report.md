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
