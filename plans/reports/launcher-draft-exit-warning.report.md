### What this was about

You could type a first message in New session, launch and switch away, then restart to update while the host was
refusing the launch. The only copy could disappear without warning. Quit, closing the main window and Restart to update
now ask before discarding edited first messages. The warning includes New session, Clone and Replace with, even if the
field is hidden or you dismissed a launch notice.

### Things you should know

One question covers both existing sessions and the launcher. It starts on Cancel, tells you how many first messages are
at risk and how to find them, and never quotes them. Cancel leaves the app open.

For example, “Discard unfinished messages and restart?” can say “The session launcher holds 1 first message.” and
“Farhelm is still waiting for the launch result. Cancel to wait for it.” **Discard and quit** confirms Quit or window
close. **Discard and restart** confirms the update. Either can lose the local copy. If the app exits while still waiting
for a host to wake, it never sends that launch. An already submitted launch can still succeed.

After Cancel, copy or edit Initial prompt in the session launcher. If hidden, choose a supported agent on the Agent tab.
For a refusal, use Open launcher on the notice. If you dismissed it, reopen New session or repeat Clone or Replace with…
on the original session after any pending launch finishes. If Farhelm kept a submitted copy because it couldn't identify
the session, use Copy first message in New session once any pending launch finishes. Check the session list before
resending.

I found that closing the window through the operating system could let a late refusal move focus from Cancel into the
launcher. Farhelm now treats that close as user input. A refusal leaves Cancel focused, and a successful New leaves the
current session selected. If the launcher is waiting for a result, cancel to wait. Confirming exits immediately. As
agreed, you may see the warning just before a successful launch. If the result changes the warning while you're reading,
the new warning must appear before a fresh press can confirm it.

Untouched template text, Undo back to it, blank text and a form you deliberately closed don't trigger a warning on their
own. A retained submission still counts. Its unchanged form doesn't add a second message. Editing the form does. Two
separate forms with the same text count separately.

### Open questions and possible follow-ups

One optional test would click Restart to update in the actual menu and have the host refuse immediately. The restart
test already covers a changed warning after pressing Tab. The real menu click itself counts as input, so I concentrated
the extra tests on the native close that missed that input.

The separate change to which existing sessions need a warning can land in either order. Both update the same exit rule.
Keep the launcher count alongside the session checks.

### The PRs

- [#7157](https://github.com/scode/farhelm/pull/7157/changes) protects edited first messages in the exit warning.

### Checks run, reused and skipped

On Linux the baseline passed 1,287 tests (`bcc83693-2d80-44ca-9c52-93ed77336e42`). The first integrated run
(`099d7c80-8a7d-49bd-9f09-1fedfe8ed18c`) was interrupted during evidence collection, so I did not count it as a pass.
Eight focused tests of launch recovery, wake and exits then passed (`e887a359-e958-4f54-b966-72a60e3c62aa`), followed by
all 1,294 selected tests on `98aeb1c0`, the tree at `30d29a14` (run `f3ecca05-c61c-431c-bbde-62ef37abd99e`). These
exercise real field edits, recovery after a refused launch, more than one draft, delayed replies and each exit with a
simulated updater.

I reproduced the focus jump in run `ba503f9c-c5cb-4870-b3ba-dd6046234909`. Both new tests passed after the fix
(`ab2945bc-4aaa-4f96-a44a-87d782d82007`). I then added focus and operations tests to the selection below. All 1,414
selected tests passed on `d24e6708`, the same tree as `cf8b06d0` (run `4395a112-4d36-4a44-a68c-a9faa4844afc`).

I reran this selection after the wording review. All 1,414 passed on the final tree (`49f68fd2`, identical to
`208db5c1`, run `fa4455ef-8b1e-40bb-9ac7-2ab297f534b3`). No earlier result substitutes for a final check.

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Launcher drafts, desktop exits, prompt and layers' --concurrency '4 nextest slots, 0 retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(launcher::|desktop::|layers_tests::|prompt_tests::|drafts::|focus_tests::|operations_tests::)/)'`

Rust and Markdown formatting, whitespace, changelog, instructions, TODO, delay explanations and spec checks passed. The
spec checker reported 369 warnings. No screenshot scene shows this exit question. I skipped unrelated suites and a live
restart because the simulated window and updater let us verify exactly when quitting and restarting would occur.

### Review gate

Independent review caught a misleading suggestion that quitting while a host wakes could still start a session, recovery
advice that required opening New session before it was available, an outdated comment and missing retry coverage. I
corrected the wording and comment and added tests for wake and repeated submissions.

The full spec review found the focus problem above and two misleading comments. I fixed all three. Both reviewers of the
changes found no further issues at `cf8b06d0`.

I applied all four wording findings and verified the corrections locally. The warning now names the Agent tab, Open
launcher and New session, clarifies when to use Copy first message and shortens the explanation of a pending launch.
