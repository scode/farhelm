### What this was about

With Skip session confirmations on, a late Rename reply could briefly let Delete or Replace stop an agent without
asking. Farhelm had learned it could no longer tell whether the agent was running. The older reply made that loss of
status look temporary again. You chose to preserve the warning while still accepting the new title.

### Things you should know

Farhelm now keeps that warning when a single session update has no fresh status information. This works for both saved
session lists and hosts whose lists live only in memory. A fresh listing can still clear the warning, including after a
supervisor restart. A Restart reply can therefore leave Farhelm asking for confirmation until the next refresh, which it
requests immediately.

The same evidence helps Farhelm recognize when Quit or Replace could discard the only local copy of an unconfirmed first
message. No new question or preference was added.

### Open questions and possible follow-ups

No product decision remains. Strict Clippy still fails on two unrelated issues. The protocol crate has a large enum
variant and an existing Podman test calls `.err().expect()`. I left those files alone because neither affects session
status.

### PRs

- [#7274 — Preserve lost session status across late rename replies](https://github.com/scode/farhelm/pull/7274/changes)

### Checks run, reused and skipped

On Linux, three new tests failed on the original merge at `a4d41eef` (run 58bf3ca3-5f67-45fd-a319-0b67fec1547e). All 13
targeted tests passed at `e37eec83` (run d94b9a9b-f93e-41b5-8822-5360197cf9b0), including both caches, a fresh listing
and reconnect. The recorder ran
`cargo nextest run --locked -p farhelm-helm --lib -E 'test(session_cache::) | test(an_authoritative_unknown) | test(provisional_refresh) | test(an_identity_less_refresh) | test(an_in_memory_reply) | test(a_late_rename_preserves)'`.
I reused that result because later edits changed only comments, a review dependency and the archived PR link.

Formatting, test delay checks, changelog format, instruction checks and spec checks passed. The latter two reported two
unrelated citation warnings and 365 spec warnings. I checked the appended archive entry separately to avoid reformatting
frozen history. After strict Clippy failed, `cargo clippy -p farhelm-helm --all-targets --no-deps -- -W warnings`
completed at `831c0adf` without diagnostics in changed files. I skipped unrelated suites because the only executable
change is the shared cache merge.

### Review gate

Opus High found two misleading comments, both corrected. The full spec review confirmed the behavior. I corrected nearby
comments and added the already reviewed first-message recovery rule to the session list's review dependencies, then
verified those changes locally. I skipped the in-app wording review because no in-app text changed.

### Landing

A late reply to Rename that says nothing about the agent's status no longer hides that Farhelm has lost track of whether
the agent is running. Delete and Replace keep asking. One case remains, described below.

This landed in the same round as replace-readonly-prompt-box, quit-tunnel-warning-timer, trash-delete-all-snapshot,
cross-project-sandbox-name and reboot-during-chat-catch-up. None of them reads or changes that status.
replace-readonly-prompt-box relies on it to decide whether Replace could lose your only copy of a first message, and the
steadier status helps there. Since the work began, main had also gained clarified documentation, safer uninstall advice,
a template editor fix and last round's five plans. The documentation now also describes what happens when a supervisor
restarts twice, and it agrees with this change.

Two independent reviewers checked the whole change again because it is about confirming actions that stop work. Another
reviewer compared it with the other plans and everything main had gained, and found no conflict. None of them found
anything that had to be fixed. I made one sentence in the specification clearer, without changing what it says.

They noted one limit. A late Rename reply that says something definite, such as Idle, can still clear the warning until
the next refresh, which can take about 30 seconds. In that time, with Skip session confirmations on, Delete or Replace
may not ask. If the agent is in fact working, that could stop it without a question. I left this alone because the plan
covers only replies that say nothing about the status. Ignoring a definite status in a late reply would be a different
rule, and needs your decision.

**Run at landing.** I ran the tests and the lint on all six plans together, on Linux cloud machines because the test
worker couldn't be reached.

- All 7,768 unit tests of the desktop app passed (`ebb6f04d-38df-4a05-8251-e5531f6ab1d0`). Another 28 aren't part of a
  normal run and were left out. This ran before I fixed the Enter key in replace-readonly-prompt-box and made small
  comment, test and wording corrections in some of the other plans. After those changes I ran the 2,483 tests for chat,
  dictation, hosts and Trash again, and they passed (`470a9c10-bee9-4958-a3e5-0cf8d8b20685`).
- I added one test and extended another for replace-readonly-prompt-box. Both failed as they should when I took out the
  behavior they check (`cf3004fd-32f8-43d3-9290-b445908345cd`).
- The full screenshot comparison matched, also before the corrections, none of which changes what is drawn
  (`37deb710-26d3-4ced-8c09-e27e7fb789d3`).
- All 2,916 helm unit tests passed, with 2 left out of a normal run (`c48481b8-021a-4fd3-a8ec-001da5401b71`). The
  corrections changed only one sentence of documentation there.
- The 98 checks of the script that drives the app for testing passed on the final version
  (`02ee6ec3-e73e-41f3-82bb-f7b0c9440a15`).
- The lint passed for the desktop app and the helm on the final version. I allowed three kinds of warning that main
  already had, because fixing them means changing code these plans don't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed on the final version.
  The Markdown formatter complains only about older entries in the archive of triage outcomes, which must stay as they
  are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E '<chat, session, hosts and Trash tests>'
python3 scripts/check-gui-goldens.py
cargo nextest run --locked -p farhelm-helm --lib
python3 -B scripts/test-gui-agent.py
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing. The executor's tests ran again as part of the helm's unit tests.

**Skipped.** I ran nothing on a Mac. This change is in the helm and has no Mac-specific part.
