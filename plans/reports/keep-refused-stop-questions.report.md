### What this was about

A confirmation could disappear when Farhelm couldn't start Stop, Suspend or Stop and suspend. If the session had
scrolled out of view or a filter hid it, the only explanation could disappear with it. The question in the middle of the
window now stays open and explains what prevented the request.

### Things you should know

The user can cancel immediately. Retrying takes a fresh press after the explanation appears and keeps the original
session and safeguards. This also applies to the extra Stop and suspend choice for containers and to Suspend after a
partial failure. Once Farhelm sends the request, the question closes. Any later failure appears on the session so the
same confirmation cannot repeat work.

Stop now checks the original host even when the row is hidden. It explains if deletion is underway or needs another try
in Hosts, even when another operation also has the session busy. Questions beside a row or header button still close on
confirmation. When Stop asks and what it warns about are unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#7066 Keep Stop and Suspend dialogs open on a refused start](https://github.com/scode/farhelm/pull/7066/changes)

### Checks run, reused and skipped

All 446 selected GUI tests passed on the final tree in recorded Linux run `446a4d4e-8881-4178-a933-4c82c4724d8e`. The
selection covered prompts, session actions, headers and bulk actions with
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/session_list::environment_tests|session_pane::header_tests|session_pane::environment_tests|session_list::bulk_tests|session_list::bulk_environment_tests|session_list::lifecycle_tests|prompt_tests::/)'`.
The same selection first failed to build in `a8867988-7b1e-4dc2-a0b0-daad796b1e00`. Adding an explicit argument type
fixed it. A later run (`fd42c60d-f1e8-4f8c-9d48-6b54acf8360d`) exposed a test that expected both session messages to
store the action prefix the same way. The corrected assertion passed alone
(`cargo nextest run -p farhelm-gui --lib invalid_stop_routes_leave_a_reason`, run
`1d131869-97c7-4cae-90d6-85e4dfa8cd82`) and in the final run.

Formatting, diff, agent instructions, changelog and test-delay checks passed. The spec checker found no errors and 371
warnings across the repository. No earlier test results were needed. Skipped the full suite and screenshot refresh
because the change concerns GUI dispatch and refusal handling and leaves the screenshot scenes unchanged.

### Review outcome

Opus high prompted additional coverage for disabled answers during deletion and requests that cannot be sent. Scope
review found no unnecessary mechanisms. The full spec review found no behavior issues. Two comments were corrected and
verified locally. Antigravity's Gemini 4 Neon High review caught repeated action names in two failure messages. Both
were shortened and checked locally with the updated tests.

### Landing

The Stop and Suspend dialogs in the middle of the window now stay open and explain why when Farhelm can't send the
request.

This landed together with seven other plans. None of the others affects these dialogs. Main had also gained the
container note and permission help changes in the session launcher (#7064, #7068), the screenshot comparison tool
(#7065) and a refresh of the docs site (#7050), none of which interact with it. Only the TODO list conflicted in the
rebase.

I made one correction. An earlier unreleased fix already had a changelog entry saying a refused Stop dialog stays open,
so I folded this work's entry into that one instead of leaving two. The code landed as delivered.

One independent reviewer covered it in full, and the review was clean. I checked the changelog edit myself. An
independent reviewer also compared all eight plans with each other and with what main had gained, and found no conflict
in behavior.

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
