### What this was about

After a Mac reboot, Farhelm could start without access to tools on the login shell's PATH. Retrying a host connection
kept using that same PATH. The old notice showed the lookup had failed but couldn't tell us whether it timed out.

You chose a longer wait and a startup error. On Mac and Linux the desktop now gives the login shell 30 seconds. If
Farhelm can't run the lookup, gets no usable PATH or times out, it explains what happened and what to check, then exits
before starting the helm or a supervisor. Reopen Farhelm to try again.

### Things you should know

A broken shell startup file can now keep the app from opening. Existing sessions keep running. The limit covers the
shell, not the entire launch. The Mac shows an alert and logs the error. Linux writes it to standard error. Neither
includes shell output or PATH values. A successful desktop launch resolves old warnings and leaves them in history until
cleared. Session shells still start with the original PATH, or the usual default if it was absent.

### Open questions and possible follow-ups

No decision needed. The session list guide still describes five-second PATH warnings and needs a refresh. The separate
host connection diagnostics plan covers unexpected output from Tailscale.

### PRs

- [#5728](https://github.com/scode/farhelm/pull/5728/changes) explains login shell failures at desktop startup.

### Checks run, reused and skipped

- Recorded Linux nextest runs 21af0942-c95a-4b49-b7e6-94d811e129cb and c8df48b0-29a3-48d1-8a5a-cf294b4b6dad each passed
  219 tests. The second repeated the selection with the final wording. Desktop library and helm and GUI notice tests
  covered both sides of the deadline, process group cleanup, refusal before startup, PATH handoff, relaunch, migration,
  resolution, clearing and feedback. Both ran
  `cargo nextest run -p farhelm-desktop -p farhelm-helm -p farhelm-gui --lib` with
  `-E 'package(farhelm-desktop) | test(notices::) | test(desktop_login_path)'`.
- Rustfmt, dprint on changed Markdown, whitespace, changelog format, test delays, agent instructions and spec checks
  passed. The instruction checker flagged an unrelated archive citation. The spec checker reported 494 warnings and no
  errors.
- No earlier results reused. Skipped unrelated suites and screenshot comparisons because no golden scene shows this
  notice. The Linux run checked Mac alert arguments but couldn't exercise the native alert.

### Review gate

Opus 5.5 high found no blocker. We corrected result-file error reporting, strengthened deadline and error tests and
clarified session PATH documentation. Both spec reviewers covered the single PR and whole plan. Reviewed, then corrected
locally to clarify that closing a panel with nothing unread sends no read request. The wording review led to two edits
explaining the OS error and timeout.

### Landing

#### What else landed

Nothing that interacts with this plan. Since this PR's base, main gained one unrelated test fix for the terminal host
(#5727, which also closed that test's flake record and its TODO entries) and queue bookkeeping. This was the round's
only plan. Of the plans still in flight, only one has an open PR, and it touches the direct-agent view, not startup or
notices. The host connection diagnostics plan, not yet delivered, relies on two rules this PR rewords: how a Mac finds
the Tailscale app when no `tailscale` command is installed, and what the old PATH warning says. Neither rewording
changes what that plan depends on.

#### The landing's spec review

It ran, because main had gained a code change (#5727) since the PR's base. Two reviewers split the rules. One found
nothing to fix. The other, which also covers the change as a whole, found one thing: the explanation at the top of the
notices panel's code still said every close of the panel sends one read request. The PR had rewritten that rule to say a
close with nothing unread sends no read request, which is what the code already did. Both reviewers confirmed that the
spec edits match the text you approved, that the startup refusal happens before anything touches a supervisor, so
running sessions are unaffected, and that the error shown contains no shell output, PATH values or file paths.

#### Fixes the landing made

One, to a code comment only: the panel's explanation now says a close sends at most one read request, and only when the
list it last drew had unread notices. This was fixed without another full review, because it follows from the rule and
code the reviewers already checked and changes no behavior. A fresh spec check of the changed file and the rules it
touches found nothing new.

The landing's cross-plan review (a fresh reviewer that reads the diffs before anything merges) found nothing else to
fix. It confirmed that every launch that reaches the helm now has a working PATH, so an existing user's old "login shell
PATH" warning is marked read and resolved on their first launch after upgrading. The warning then stays in history with
the new "On an earlier launch" wording until cleared. It also confirmed that relaunching to update still hands on the
PATH the app was started with.

It recorded a few points for you, none needing action now:

- On a Mac, a slow or stuck shell startup now leaves the app with no window for up to 30 seconds before the alert. The
  plan chose the 30-second limit and did not call for any on-screen sign of progress during the wait. On Linux, every
  launch, including a second one started while the first is still waiting, now waits up to 30 seconds for a slow shell,
  where it used to give up after five and continue.
- This is a behavior change, not only a fix: someone whose shell startup files exit with an error, or leave PATH empty,
  used to get a working app and now gets the startup error. The changelog fragment says so but is filed as "fixed";
  release curation may prefer "changed".
- The comment describing the old warning type in the shared protocol code still reads as if a desktop could raise it
  today. That holds only for warnings already saved from earlier launches; nothing new raises one, and only the comment
  is out of date.

Nothing in the executor's report was made untrue. Its open item stands: the session list guide on the docs site still
describes five-second PATH warnings and needs a docs refresh.

#### Checks

Checks run now, on the rebased PR. The landing's comment fix came after the runtime checks below; it changes only a
comment, so they still cover the tree that landed.

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check` (rerun after the comment fix),
  `dprint check` on the changed Markdown files, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` (one unrelated warning about an old
  citation in the triage archive) and `python -B scripts/check-test-sleeps.py` (322 delays inspected, none lacking a
  rationale). After the comment fix, `python3 -B scripts/spec-for check --warnings` on the changed file found no new
  warning.
- On the test worker (arm64 Linux):
  `cargo clippy -p farhelm-desktop -p farhelm-helm -p farhelm-gui --all-targets -- -D warnings` and
  `cargo clippy -p farhelm-desktop --all-targets --features agent -- -D warnings`, both clean. The executor's report
  lists no Clippy run. Through the recorder, the executor's own selection again,
  `cargo nextest run -p farhelm-desktop -p farhelm-helm -p farhelm-gui --lib` with
  `-E 'package(farhelm-desktop) | test(notices::) | test(desktop_login_path)'` (97ebe725-e27c-4418-a080-1f4c012b4e3e,
  219 passed; nextest's skipped count is only the tests the filter excludes).
- Locally (Linux, headless): `python3 -B scripts/test-gui-agent.py` (97 tests passed), and one staged launch of the real
  app through `scripts/gui-agent.py start --sessions 0`, then `stop`. The app came up with its window under the
  harness's staged login shell. This checks that the new startup refusal does not stop the GUI test harness, which
  screenshots, the demo video and the docs shots rely on. The executor's checks were library tests only.

Reused: the executor's two nextest runs listed in the report, made on the PR before the rebase. The rebase changed
nothing in the PR's code, and main gained only an unrelated test fix and bookkeeping, so they still apply.

Skipped: the end-to-end suites and other crates' tests, since the change is confined to desktop startup and the helm's
and GUI's handling of one notice; and a run on a Mac, which an unattended landing cannot do, so the Mac alert itself has
still not been seen.
