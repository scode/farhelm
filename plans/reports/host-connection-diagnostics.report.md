# Show why a host connection failed

## What this was about

Tailscale reported success but printed a complaint about another GUI instance instead of status data. Even after two
clicks Farhelm showed only a JSON error. Clicking the warning row or Details now opens Hosts at that host's last
failure. Copy takes the displayed text. With global Details off, only that host's error opens. The switch and session
filter keep their settings.

## Things you should know

- During a retry you can still read the previous error. A new failure replaces it. Success, a change of target or
  removal clears it. After the helm restarts, it can remember that sign-in needs an explicit retry without knowing why.
- As approved, SSH's own error can appear locally even after a password or code prompt. **Check the text before sharing
  it.** SSH or a wrapper can echo sensitive text. Farhelm does not save answers to search output for them. The new
  evidence stays out of logs, storage and agent replies. The unavailable session card omits the command arguments, which
  could disclose the destination behind an alias.
- A successful command can still explain a refusal. For example, Hosts says when a Tailscale node advertises no SSH keys
  or Podman lacks rootless mode. It omits structured status data and manager environment output. If the overall
  connection times out during a Podman command, the running command can be known before its output is available. A
  status answer alone doesn't establish that SSH ran.

## Open questions and possible follow-ups

No decision needed. SSH configuration filtering can suppress ambiguous text. An unfamiliar wrapper can also print
sensitive settings as ordinary prose. A concrete example of either would be worth adding to the fixtures.

## PRs

- [#5734](https://github.com/scode/farhelm/pull/5734/changes) keeps the last connection error through retries.
- [#5735](https://github.com/scode/farhelm/pull/5735/changes) opens the chosen failure in one click and copies what's
  shown.

## Checks run, reused and skipped

- At `aba2a7ab`, recorded `cargo nextest run -p farhelm-helm -p farhelm-proto --lib` filtered to connection management,
  SSH, sign-in, command diagnostics, transport, Podman, askpass and connection failure tests. All 264 passed
  (`387c8528-11e9-4bd3-9094-273a1a4d0884`). Two earlier attempts (`0dbf1cf7-5710-4e6d-8aac-bf2134a071a1`,
  `5e1b2246-1775-4e6e-b952-9fba2fceab29`) exposed a new fixture waiting for a prompt after configuration inspection
  failed. The corrected case passed alone (`5f3a3b66-b2f4-4201-aaff-58ff914a3c9a`) and in the final selection.
- Reused the 85 passing tests from recorded `cargo nextest run -p farhelm-gui --lib` covering Hosts, attention and
  unavailable sessions (`637daa37-e198-409e-9972-aacf01b2a711`). The GUI compiled with the changes at `84ed1ca4`. Later
  edits changed only GUI comments and helm diagnostic text outside the shared fixture. The helm checks that fixture
  against a fake Tailscale command and the GUI checks both clicks, scrolling and clipboard contents.
- Formatting, diff, spec, instruction, changelog and test-delay checks passed. Existing spec warnings and an archived
  heading reference remain. Skipped the full suite and CI because the selected tests cover the changed paths. Used fake
  commands to avoid real networks and credentials.

## Review outcome

Opus 5.5 high reviewed both PRs separately. Corrections included keeping command arguments off the session card. The
whole-stack spec review found that successful status checks could lose the reason for refusal. The fixes passed a fresh
delta review. Gemini 4 Neon high reviewed the combined wording. Five findings were addressed and verified locally,
including removing double quoting and using host wording for shared status checks.

### Landing

#### What else landed

This was the only plan in its round. Since the plan's base, main gained other work in the desktop app and the
supervisor: the desktop now refuses to start, and says why, when its login shell lookup fails (#5728); several changes
to how the desktop agent pane keeps, sends and recovers prompts (#5729, #5733, #5742, #5751); checks of the cleanup
after a failed restart (#5732, #5743); and terminal-host test changes (#5727, #5730, #5731, #5741, #5750). It also
gained documentation, effort and queue bookkeeping, and while the stack merged, new TODO entries (#5756) and a change to
the planning instructions (#5755).

The landing's cross-plan review and its own reading found no interaction with this plan. The closest neighbor is the
login shell change, which also retired the old "login PATH unavailable" notice. It leaves how the helm finds the
Tailscale program unchanged; this plan changes only how a failure of that program is reported, and adds no notice.

The rebase had two conflicts. Main had reworded this plan's own TODO entry, and the plan removes that entry, so the
entry is gone. Both main and the plan had added dependencies to the desktop app's spec manifest, and both sets were
kept. Otherwise the rebase left the plan's changes exactly as the executor delivered and tested them.

#### The landing's spec review

It ran, because main had gained code since the plan's base, with three reviewers each taking part of the rules this
change touches. The three rule changes you approved for this plan use the approved wording exactly: SSH's own error text
can appear in Hosts even after a sign-in question (R-9AFPY, R-9242Z), and the new rule for what Hosts shows about a
failed local command (R-H3RQE). Nothing main gained changes a rule this plan relies on.

The review found three things to fix, which the landing fixed (next section). One reviewer also suggested moving the new
helm file that formats command failures under the helm's connection code. The landing kept it where it is, because
several parts of the helm use it and the governing rule already covers every change to it.

The reviewers also noted optional items; none of them blocks the landing:

- The Hosts docs page doesn't yet mention the one-click error or Copy. The docs pages that say sign-in answers are never
  stored or logged stay true, but they don't say that SSH's own echo of an answer can now appear in Hosts and in Copy. A
  later docs refresh may want both.
- The two new rules, keeping the last failure and what Hosts shows about a failed command (R-FNM4N, R-H3RQE), aren't yet
  linked to the tests that already exercise them, so the spec check counts them as review-only. Linking them is a small
  optional cleanup.
- Already true before this plan: when SSH's own error names the real destination behind a host's alias, the
  unavailable-session card shows it, though the alias rule says that destination should appear only in host details
  (R-SD8RV). This plan narrowed the leak by leaving Farhelm's own command line off the card, but SSH's own text can
  still name the destination. A possible follow-up is to filter or shorten SSH's text on the card.

#### Fixes the landing made

- The new rule about keeping the last failure (R-FNM4N) said the failure stays until the connection succeeds, a new
  failure replaces it or the target changes. The code also replaces it when the host settles in another state with its
  own explanation (a refusal, version skew, Suspended or Stopped), and clears it while Farhelm suspends or resumes the
  host or switches its Tailscale mode, and when you accept a reinstalled host's new identity. That is what the plan's
  outline asked for, so the rule now says so.
- Shared helm code decided whether a failed connection had started SSH by comparing against the local Podman route by
  name. The repository's code rules forbid that in shared code, because a new route would silently count as SSH. A
  method that names every route now decides it, with the same answers as before.
- Four new code comments restated the rule that connection evidence stays out of agent replies and logs without citing
  it. They now cite the rule IDs.

The landing didn't send these fixes back for another review. Each follows from the plan and code the reviewers had
already checked, the spec check still reports no errors and no new warnings, and none of the fixes touches a rule the
reviewers hadn't already covered.

This also corrects the report's first bullet under "Things you should know": besides success, a change of target and
removal, the cases above also replace or clear the kept error.

#### Checks

Checks run now, on the plan's stack rebased onto the latest main with the landing's fixes, which is the tree that
landed: `python3 -B scripts/spec-for check` (0 errors),
`cargo fmt -p farhelm-helm -p farhelm-proto -p farhelm-gui -p farhelm-desktop -- --check`, `dprint check` on the changed
Markdown, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` (no unexplained delays) and
`git diff --check` on the stack's changes. All passed.

On an arm64 Linux test machine, all passing:

- Before the landing's fixes: `cargo clippy --all-targets -- -D warnings`,
  `cargo clippy -p farhelm-desktop --all-targets -- -D warnings`, and the recorder run of
  `cargo nextest run -p farhelm-helm -p farhelm-proto --lib` (run 185bf1b3-74c2-4da3-9c65-6c80be4d05d7, 2580 passed;
  three tests skipped because they are off by default: two need a real Mac and one regenerates fixtures).
- After the fixes: `cargo clippy -p farhelm-helm --all-targets -- -D warnings`, the recorder run of
  `cargo nextest run -p farhelm-helm --lib` (run f9bfaa5a-fcb1-4e9b-9ab1-14b62bc5d1b5, 2209 passed, the same two Mac
  tests skipped), and the recorder run of the GUI tests for Hosts, the session pane and the session list (the parts of
  the GUI the plan changed and the attention list that opens Hosts),
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^hosts::/) | test(/^session_pane::/) | test(/^session_list::/)'`
  (run e5d29144-d936-441e-9c09-6ed496693d91, 1211 passed). The fixes changed only helm code and spec text, so the proto
  and desktop results from before them still apply.

After the merge, the landing confirmed that main matches the tested tree apart from the queue's own files and the TODO
entries added while the stack merged.

Reused: nothing from the executor's test runs. Main had gained helm and GUI code since they ran, so the landing ran the
affected suites again.

Skipped: the full workspace suite and the end-to-end suites, and real Tailscale, SSH and Podman connections. The plan's
tests use fake commands for those, nothing main gained touches the host connection path, and the helm and GUI library
runs above cover what the plan and the landing's fixes changed.
