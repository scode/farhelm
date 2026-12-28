### What this was about

After adopting a replacement host, you could still see commands meant for the old machine in Hosts. A failed setup or
Update kept its own copy even after Adopt cleared the saved warning.

### Things you should know

Adopt now removes that advice and keeps the step history and the reason for failure. A newer run that started while
Adopt was in progress keeps its messages.

Update can install Farhelm on a replacement that was silent at first. The last connection attempt can then fail because
the replacement reports a new identity. If you adopt that identity, Hosts keeps the advice from that run. It may be the
only place to see how to keep sessions running after logout.

### Open questions and possible follow-ups

No decision needed. If the run ended before it could identify the machine, Adopt clears the advice. That can hide a
still-useful command after a timeout. Farhelm cannot tell where that command belongs, and the plan calls for removing
potentially stale commands without another connection attempt.

### The PRs

- [#7091](https://github.com/scode/farhelm/pull/7091/changes) clears obsolete setup and Update advice on adoption.

### Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(/adopt_|ending_the_failed_uninstall_pause|provisioning_warnings_survive_reopen|attach_/)'`
  passed all 27 selected tests on `f1cc1c6d` (same tree as `a329e6d5`) (`852e6dd4-bf46-4057-b1f0-cb418267af62`). This
  includes a connection that missed the pinned Tailscale peer, delayed cleanup, repeated cleanup and the failed
  Uninstall pause. The same command without `|attach_` passed 11 tests before the identity fix (`41b0460b`,
  `7d705fac-5015-4383-af9a-5cb2afe1b45a`). The full selection also passed 27 tests before the extra peer case
  (`e4759890`, `f539b47d-88d0-42cb-a35c-52b39998f3a0`).
- Reused those final tests, Rust formatting, test delay, instruction, TODO and changelog checks because only the spec
  summary changed afterward. Markdown formatting and whitespace checks passed. The spec checker found no errors. Skipped
  live installations and unrelated suites because the simulated fleet exercises the connection refusal and Adopt handler
  without changing a machine.

### Review gate

Opus high identified the replacement's own warning. A separate scope review confirmed the case, and the second Opus
review found no blocking issues. I added the peer check to the test and clarified the unknown identity case. The
whole-plan spec review led to one local correction to align the summary with the detailed rule. No in-app wording
changed, so no wording review ran.

### Landing

Adopting a replacement host now clears the setup and Update advice that was meant for the old machine.

This landed together with #7090 (keeping the typing line in view) and #7092 (when Farhelm offers to forget a container
host). #7092 changes other code in the same part of the helm. An independent reviewer traced what happens when you adopt
and forget the same host at about the same time, and found no conflict: whichever comes first finishes, and the other
finds nothing left to clear or act on. Since this work was built, main had gained only the v0.48.1 release notes and
planning text. The only conflict was in the TODO list, where I kept every other entry.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One more
independent reviewer read all of it here, together with the rules for its main behavior, and found nothing to fix.

The two cases in the report still hold. If the last connection of a Setup or Update was refused because the machine
reported the identity you then adopt, the advice from that run stays. The executor added this after a review, because
the advice is about the replacement and may be the only copy. I left it for that reason. If the run ended before it
could tell which machine it was talking to, Adopt clears the advice, even when it might still have been useful. I left
that because the plan calls for removing advice that may be out of date, and Farhelm can't tell where it belongs.

This landing adds no follow-ups about the change itself. The only other things I left are three older style warnings,
described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface and the helm with all three plans in
place. All 10,145 that ran passed (`82d47ebd-35e8-433d-b1eb-0c2067b191fc`). I then corrected the advice #7092 gives when
a container host's login shell exits without running Farhelm's command (its own report has the details). After that I
ran the helm's tests again on the final code, and all 2,893 passed (`a46151e9-2ca3-4b1d-a963-ca59b8221fcb`). The
correction doesn't touch the desktop interface, so its results still count. The first run skipped 21 tests that are
marked to be run separately, mostly benchmarks. Two of them need a real Mac.

The Rust linter passed for the desktop interface and the helm, and again for the helm after the correction. I allowed
three style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a roundabout
error check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they
are unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the reference screenshots because no screenshot shows text being composed and the other two plans don't change
what is drawn. I skipped the supervisor and protocol tests because no plan changes their code. I skipped the end-to-end
and installer tests because the unit tests cover the changed parts with stand-ins for SSH and the hosts. I used no live
hosts and ran nothing on a Mac because this round's test machine is a Linux machine with simulated hosts.

The spec check reported no errors and 370 warnings, all older. The formatting, whitespace, changelog, TODO and test
delay checks passed. While I was checking, main gained the final v0.48.1 release notes and a planning change (#7099).
Both are text only, so the test and linter results still count. Apart from those, main now matches the tree I tested.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib
cargo nextest run --locked -p farhelm-helm --lib
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
