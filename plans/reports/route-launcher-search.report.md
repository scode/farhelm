# Search rules in the session launcher

## What this was about

Someone changing the session launcher could miss four search rules. Looking up the rules for the main view showed an
empty search contract even though the view implements part of each rule.

## Things you should know

The view's reading list now covers where the command field sits, how results fit in wide and narrow windows, what Tab,
Escape and outside clicks dismiss first, and when the form remembers the last template or setup. The wording and both
references to tests for holding Escape are unchanged. This doesn't change how the launcher works.

## Open questions and possible follow-ups

A separate feedback item covers Reset choices in Restart with. It restores the session's settings, while the general
rule describes remembered values. I left that item open because this plan only moves the existing rules and leaves their
meaning intact.

## PRs

- [#7075](https://github.com/scode/farhelm/pull/7075/changes) Show the four search rules when reviewing the launcher
  view.

## Checks run, reused and skipped

- Compared `scripts/spec-for --index` on `launcher/view.rs` alone before and after. The search contract now lists all
  four rules. `scripts/spec-for --summaries` on `launcher/search.rs` still shows all eight, including four private ones.
  I checked history and references and verified each moved summary and detail against the original byte for byte.
- `dprint check` on the four remaining edited files, `git diff --check` and `python3 scripts/check-agents-md.py` passed.
  `python3 -B scripts/spec-for check` reported 371 warnings and no errors.
- No checks reused. I skipped runtime tests because only documentation and the feedback queue changed.

## Review outcome

Opus found no issues. The whole-stack spec review passed at `5e8808cac600`. I skipped user-facing text review because no
in-app wording changed.

### Landing

The four launcher search rules now show up when someone reviews the launcher's main view. The launcher itself behaves
the same.

This landed together with seven other plans. None of the others touches these rules. Main had also gained the container
note and permission help changes in the session launcher (#7064, #7068) and a refresh of the docs site (#7050), none of
which interact with it. Only the TODO list conflicted in the rebase, and this landed as delivered otherwise. I made no
fixes to it.

One independent reviewer covered it in full, and it was clean. An independent reviewer also compared all eight plans
with each other and with what main had gained, and found no conflict in behavior.

The feedback item about Reset choices that the executor left open still stands, for the reason in its report.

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
