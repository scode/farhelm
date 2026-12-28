### What this was about

A refused checkout save erased the folder or post-clone command, so a typo could cost a whole script. Settings, Host
settings and the launcher now keep the text and the reason. Editing resumes after a successful reload. If that read
fails, Retry only reads the setting.

### Things you should know

If someone else saved a different value, you can compare it with your draft. Keep my edit lets you save over that value.
It writes nothing by itself. Discard takes the saved value. A further change prompts another comparison. Use default
still clears a host override explicitly. The launcher previews the saved folder while you correct the default, including
on a host with its own folder.

If a reload matches what you typed, there is nothing left to save. Settings still shows a failure you missed before
closing, even if another field failed in the meantime.

### Open questions and possible follow-ups

None.

### PRs

- [#7067](https://github.com/scode/farhelm/pull/7067/changes) keeps refused checkout edits available for correction.

### Checks run, reused and skipped

- On Linux, ran `cargo nextest run --locked -p farhelm-gui --lib` filtered to Settings, Host settings, checkout behavior
  and draft handling. Five tests initially failed on unavailable buttons, a missing close explanation and a clipped test
  control. The focused rerun left one launcher failure. Presenting each frame before the simulated press fixed that
  test. The isolated case passed, then all 788 selected tests passed. After review fixes the expanded runs passed all
  790 and then 791 tests. The final wording rerun passed all 791 at `604f6245` (`ea0ccc29-045f-4337-a241-8405e93b0d3e`).
  The two failed runs were `a3542c32-4e10-4497-a49d-403131ba791b` and `4e75930b-b95c-4e7a-9aea-eb3ef8f82bf8`.
- Ran the spec, agent instruction, changelog, Rust and Markdown formatting and test delay checks. All passed. The spec
  checker reported existing warnings outside the changed rules.
- Reused no test results from other changes. Skipped unrelated suites and screenshot updates because the change concerns
  checkout save interactions and no reference scene depicts the new comparison.

### Review gate

Opus caught problems with failure messages, button availability and test coverage. The whole-plan spec review found a
possible silent change to a folder with a trailing space and a close that could hide a refusal. The first follow-up
found the two-field case. Fixed those issues and verified the final changes by independent delta review. The wording
review clarified the preview, both host default labels and the Keep my edit tooltip. I checked those text-only changes
locally against the reviewed rules.

### Landing

A refused checkout save now keeps the folder or post-clone command you typed, along with the reason.

This landed together with seven other plans. None of the others touches how these settings are saved. Main had also
gained the container note and permission help changes in the session launcher (#7064, #7068), the screenshot comparison
tool (#7065) and a refresh of the docs site (#7050). The rebase had one conflict besides the TODO list: this work and
the container note change (#7064) had each added a rule to the launcher's list of rules it follows. I kept both.

I made two corrections in the PR:

- In the session launcher, pressing Enter on Keep my edit removes that button. Keyboard focus then jumped to the Host
  picker, so the next Enter would have acted on the host. Focus now goes back to the folder you kept. The launcher test
  for a refused folder failed without the correction and passes with it.
- The rules for closing Settings didn't mention one thing the work does. If you close Settings while a refused save is
  reloading, and the saved value turns out to match what you typed, Discard and Save keep Settings open on the error you
  haven't seen yet. The rules now say so (R-NS0X3, R-MBG7X). This doesn't change what the work built.

I also updated the background notes in two unreleased changelog entries that still said the refused text is gone. One of
those entries now says that Checkouts is marked in red only when no unsaved edit is left there.

Two independent reviewers covered the change in full. One was clean and the other found the two problems above. After I
fixed those, two more reviewers checked the corrections and found the behavior right. They found two gaps in the rules'
wording. The rules didn't say that reloading the saved value after a refusal counts as a change, so Discard and Save
leave that edit for you to look at (R-7HPJ6). A rule about open questions still named a failed export as the only reason
Settings stays open after Discard (R-2805S). I corrected both and checked them against the code myself. Another
independent reviewer also compared all eight plans with each other and with what main had gained, and found no conflict
in behavior.

Two older documents still describe the old behavior in part. The brief in the user experience effort about a refused
Settings save showing no reason still says the edit is thrown away. I left it because effort briefs are updated when you
review plans. A queued review item about the launcher's checkout error staying after you switch hosts is partly out of
date, but its main point still stands, so I left it open.

This landing adds no follow-ups about the change itself. The only other things I left are older style and formatting
problems, described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests for the desktop interface, the helm and the protocol with all
eight plans in place. All 10,562 passed (`a445f220-23e0-408b-bf05-20418d75dd0c`). That run came before my corrections to
the checkout change (#7067), the cancelled sign-in change (#7070) and the Stop dialog change (#7066). Afterwards I ran
the desktop interface's tests again and all 7,188 passed (`1f49ed90-a441-4b77-8452-b4dfd3ff95aa`). The helm and protocol
results still count, because no correction touches their code. After the second run I changed only rule and changelog
wording.

While correcting the checkout change I ran the launcher's checkout tests without the correction, to see the new check
fail. It did (`43fa4dcc-dd92-43e8-b907-613b4ed34185`), and the other 112 tests in that run passed.

I compared every reference screenshot of the desktop interface with its accepted picture on a rented Linux machine
(x86_64), also before the corrections. They all matched (`026a7aae-df3b-4e05-8e68-3a9cfca470ea`). The corrections change
where keyboard focus goes after one button, plus rule and changelog text. No screenshot shows that button being pressed,
so the comparison still counts.

The Rust linter passed for those three parts before the corrections and for the desktop interface after them. I allowed
three style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a roundabout
error check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they
are unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the supervisor's tests because the plans change only its documentation, not its code. I also skipped the
end-to-end, installer and Mac tests. The unit tests drive the changed dialogs, settings and host checks with stand-ins
for the helm and SSH, and none of the plans touches the installer or anything specific to the Mac.

The spec check reported no errors and 371 warnings, the same as main before this round. The formatting, whitespace,
changelog, instruction, TODO and test delay checks passed for the changed files. The Markdown formatter also lists six
files that were already unformatted on main: five Mac VM test guides and the archive of triage outcomes. I left them
because this work doesn't touch them, and the archive's records are frozen. Main now matches the tree I checked, apart
from status changes in the plan queue.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::checkout_tests::/)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check --warnings
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check
cargo fmt --all --check
git diff --check <base> <tip>
```
