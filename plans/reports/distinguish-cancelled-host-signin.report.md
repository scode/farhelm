### What this was about

If you pressed Update and then cancelled an SSH question, Farhelm could report that the update failed even though it
hadn't started. The same applied to Re-run and Uninstall. Cancelling now ends the wait quietly when Farhelm can tell SSH
stopped without connecting, before confirmation or the start of the change. You can try again immediately.

### Things you should know

Pressing Cancel alone isn't enough. If SSH exits on its own at the same time, if a setup connection might still exist,
or if the question expires, Farhelm still reports the problem. It also reports a cancellation after you confirm or the
change starts. An earlier warning stays visible and an available Update keeps its badge.

When a manual action shares an automatic check, cancelling ends the manual wait without a second failure message. The
automatic attempt still counts so the next background check won't immediately ask again. If a host address editor shares
that sign-in, the editor keeps the typed address and explains why the save stopped.

### Open questions and possible follow-ups

No decision needed. The feedback item about automatic updates stays open for the question's purpose, the warning after
cancellation and the message on expiry. Those concern automatic checks that no manual action joined. This plan
deliberately keeps their reporting and retry rules.

### PRs

- [#7070 End cancelled host sign-ins quietly before changes start](https://github.com/scode/farhelm/pull/7070/changes)

### Checks run, reused and skipped

- All 815 selected tests passed on the tree published as 3548ead9 (run 6d60c624-1b85-4561-9e33-ea61a0424735). SSH
  stand-ins exercised questions, browser checks, expiry and uncertainty. Provisioning, channel and window tests covered
  shared updates, address edits, the three actions with Hosts open and closed, reset and failure after confirmation. The
  recorder ran
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'SSH relay, host planning and GUI, protocol' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --lib -E 'test(ssh_setup_preflight) | test(sign_in) | test(provisioning::tests::new_address::) | test(hosts::) | test(ui_channel::tests::)'`.
  The filter excluded 9,743 tests. No selected test reported a runtime skip.
- A compile-only warmup at ab5bbac9 (no recorder ID) and run 2430a74a-721e-4990-93bb-f45bc4789b28 stopped with exit 143
  before any tests ran. The cause remains unknown. One invocation used a build option the recorder refused. The passing
  run used one compiler job.
- Rust formatting, Markdown formatting, diff checks, instructions, TODO and changelog checks passed. All 335 test delays
  had a rationale. The spec checker found zero errors and 371 warnings. The three mentioning touched paths concern
  process cleanup, older release history and an unrelated Linux TODO. None applies to the changed rules.
- No earlier runtime results reused. Skipped live host changes because the tests control the SSH process and can check
  the cancellation and failure cases without changing an installation.

### Review gate

Opus reviewed the PR at high effort. Added coverage for Add host, preserved the address editor's callback and corrected
the release note. Kept the deterministic check of competing SSH exit statuses because racing a real process could bypass
the cleanup decision under test. The spec review found that a competing signal could be missing from the local failure
details. Farhelm now keeps the observed exit status even if signalling the process group failed. Both reviewers of the
correction cleared it in delta review. The sessions retry rule could be mistaken for the setup rule. I left a note for
the next docs refresh because that is when the published guide is edited. No user-facing wording changed in the app, so
the wording review didn't apply.

### Landing

Cancelling an SSH question before Update, Re-run or Uninstall starts no longer reports a failure, as long as Farhelm can
tell that SSH stopped.

This landed together with seven other plans. Two of them touch the same area. The change to launch warnings in Hosts
(#7071) edits the same product rule, so I joined the two texts in the rebase. After the first test run below I also gave
the part about cancelling its own paragraph. That is the correction to this change the checks mention, and no wording
changed. The change that gives automatic host checks their own places (#7074) uses the same sign-in code. A reviewer
read the two together. A cancelled sign-in holds no place of either kind and still counts as the automatic attempt. Main
had also gained the container note and permission help changes in the session launcher (#7064, #7068), the screenshot
comparison tool (#7065) and a refresh of the docs site (#7050), which don't interact with this. I made no other changes.

The helm now sends the window a new kind of answer for a cancelled sign-in. That needs no version change, because the
window always talks to the helm inside the same copy of the app.

Two independent reviewers covered it in full, because of the joined rule text and because it concerns signing in. Both
were clean. An independent reviewer also compared all eight plans with each other and with what main had gained, and
found no conflict in behavior.

The feedback item the executor left open, about automatic checks that no manual action joined, still stands for the
reason in its report.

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
