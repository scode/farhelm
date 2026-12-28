### What this was about

Before a setup, Update or Uninstall starts, Farhelm checks the host. Automatic updates could take all four places for
those checks, leaving an action you started on another host waiting long enough to time out.

### Things you should know

All four places stay available for manual checks. Background scans and checks that resume after SSH sign-in share four
places of their own. This keeps the previous maximum for automatic checks and lets a signed-in host make progress while
the scan checks another host. Up to eight checks can now run across the fleet.

A fifth check waits for one of its own kind. Work on the same host still has to take turns. The limits on running the
updates themselves stay the same. Automatic updates normally run one host at a time. A successful SSH sign-in still lets
an update start beside an ongoing one, even when SSH succeeded without a prompt.

### Open questions and possible follow-ups

Strict Clippy still fails on the size of a direct agent message and an error assertion in a Podman test. Both are in
unchanged code outside host check scheduling, so I left them for separate work.

### PRs

- [#7074](https://github.com/scode/farhelm/pull/7074/changes) Keep manual host checks available during automatic
  updates.

### Checks run, reused and skipped

All 40 selected tests passed at `b9a18ef2` (`6e16392c-b02e-41a0-9f64-727a38ecf638`). They covered both limits, releasing
a place after a failed check, keeping it through cleanup when a caller disappears, and both kinds of successful sign-in.
Only a comment and the release note changed afterward.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Provisioning automatic checks, sign-in and run limits' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^provisioning::tests::.*automatic/)'
```

Formatting, whitespace, test delay, instruction and changelog checks passed. The spec checker reported 371 warnings and
no errors. The ordinary helm lint finished with no warning in changed files. It reported the existing Podman warning and
workspace manifest warnings. The strict runs failed as described above. One interrupted collection and one interrupted
sync supplied no passing evidence.

```sh
cargo clippy --locked -p farhelm-helm --lib -- -D warnings
cargo clippy --locked -p farhelm-helm --lib --tests --no-deps -- -D warnings
cargo clippy --locked -p farhelm-helm --lib --tests --no-deps -- -D warnings -W clippy::err_expect
cargo clippy --locked -p farhelm-helm --lib --tests --no-deps
```

I skipped live host updates and unrelated suites. The change affects scheduling inside the helm, and the tests hold
individual checks open to make the waiting order observable.

### Review gate

Opus High found a stale comment and unclear release wording. I corrected both. The test entry points remain test-only so
ordinary callers cannot bypass cleanup. No in-app text changed, so I skipped the wording review. The whole-stack spec
review was clean at `91ff65d2`.

### Landing

Automatic updates no longer take the places that host checks you start yourself need.

This landed together with seven other plans. One of them, the change that ends cancelled SSH sign-ins quietly (#7070),
uses the same sign-in code and test stand-in for SSH. Both had added behavior to that stand-in, which was the only
conflict besides the TODO list, and I kept both. A cancelled sign-in holds no place of either kind. Main had also gained
the container note and permission help changes in the session launcher (#7064, #7068), the screenshot comparison tool
(#7065) and a refresh of the docs site (#7050), none of which interact with it. I made no other changes.

One independent reviewer covered it in full, reading it together with the sign-in change, and it was clean. An
independent reviewer also compared all eight plans with each other and with what main had gained, and found no conflict
in behavior.

The executor's follow-up about two older lint failures still stands, for the reason in its report.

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
