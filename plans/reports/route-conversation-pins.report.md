## What this was about

Farhelm records which running agent may identify the conversation to resume on Restart. A reviewer changing how the
supervisor saves that information could miss four rules because they were listed only with the code that accepts
reports.

## Things you should know

The rules now appear when reviewing either side. They explain why older sessions start without a recorded reporter, how
the conversation and reporter change together and why aborting Restart does not restore Muse's old reporter. The summary
now distinguishes the version being checked from the replacement version supplied by the caller. This changes neither
the database nor how Restart behaves.

## Open questions and possible follow-ups

None.

## PRs

- [#7073](https://github.com/scode/farhelm/pull/7073/changes) puts the four rules in the supervisor store contract.

## Checks

Under `crates/farhelm-supervisor/src`, I checked `scripts/spec-for` on `store.rs` and its `--index` on `service/core.rs`
and `service/core/vendor/positional.rs` separately. The store gets all four summaries and seven related product rules.
Both callers get all four rule IDs. I compared the moved rules with the originals, checked the database writes and
migration against them and verified one definition per rule.

`scripts/spec-for check`, `scripts/check-agents-md.py`, `scripts/todo-picker.py check`, `git diff --check` and
`dprint check` on the changed files passed. The spec checker reported existing warnings. I reused no checks and skipped
runtime tests because only Markdown changed.

## Review gate

Opus identified outdated pointers in the documentation. I corrected them. Both independent spec reviewers found the
final revision clean. No user-facing wording changed, so the wording review did not apply.

### Landing

The four rules about which agent may report a conversation now show up when someone reviews how the supervisor stores
it. Farhelm itself behaves the same.

This landed together with seven other plans. One of them moves the rules for accepting those reports (#7072). Both
rewrote the same introduction, in the notes on checks for particular agents. I joined the two so it points to both new
places. The TODO list was the only other conflict. Each rule is still defined in one place. Main had also gained the
container note and permission help changes in the session launcher (#7064, #7068) and a refresh of the docs site
(#7050), none of which interact with it. I made no other changes.

Two independent reviewers covered it in full, because of the joined introduction. Both were clean. An independent
reviewer also compared all eight plans with each other and with what main had gained, and found no conflict in behavior.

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
