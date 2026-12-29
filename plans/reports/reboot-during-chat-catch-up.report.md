### What this was about

If a host rebooted while an agent chat was reconnecting, the interrupted session could offer stale messages to copy or
omit messages the desktop had already seen waiting. The maintainer chose to save the full waiting list in memory as soon
as it arrives, even if the connection drops before the host finishes reporting which messages it saved.

### Things you should know

A new waiting list replaces the old one, even when empty. Once the host finishes reporting which messages it returned,
Farhelm removes those messages by ID. Two messages with identical text can still have different outcomes. The card lets
you copy waiting text without automatically resending it.

### Open questions and possible follow-ups

No decision needed. The desktop still cannot confirm delivery after a host reboot. The list is the last observation in
this desktop session. Keeping it across desktop restarts would require separate storage outside this fix.

### PRs

- [#7272](https://github.com/scode/farhelm/pull/7272/changes) Keeps the interruption card current during reconnect.

### Checks run, reused and skipped

- All 33 GUI tests selected by `reboot_queue` and `direct_agent::tests::undelivered::` passed on Linux, first at
  `e61e4d44` and again after stronger setup checks at `0bac4a2f` (`2724b759-89c0-427b-b2a5-c12d7dc62b2b`). Reused that
  run after adding the PR link to the archive. The tests simulate a disconnect and host reboot. No changes to host
  behavior or storage called for a real reboot or the entire workspace suite.
- Rust formatting, spec, instruction, test-delay, changelog and whitespace checks passed. Checked the new archive entry
  separately with dprint to leave unrelated older formatting alone. Other changed Markdown passed.
- Strict Clippy stopped on an existing large enum in the direct-agent protocol. Ordinary all-target GUI Clippy completed
  with warnings only in unchanged files. Those unrelated warnings remain outside the recovery fix.

### Review gate

Opus reviewed the draft at high effort. I strengthened two test setups and clarified the comments and release note. The
whole-stack spec review found no required changes at `34c56b20`. No in-app wording changed, so the user-facing text
review did not apply.

### Landing

If a host reboots while a chat is reconnecting, the card for the interrupted session now offers the messages Farhelm
last saw waiting there, even if the connection dropped before the host had finished catching up.

This landed in the same round as replace-readonly-prompt-box, quit-tunnel-warning-timer, rename-preserves-status-loss,
trash-delete-all-snapshot and cross-project-sandbox-name. One of them, replace-readonly-prompt-box, compares these
waiting messages with the ones Replace warned about. If a new one turns up before you answer the YOLO question, Farhelm
refuses the answer and you have to press Replace again. Since the work began, main had also gained clarified
documentation, safer uninstall advice, a template editor fix and last round's five plans. None of that affects this plan
either.

An independent reviewer checked the whole change again. Another reviewer compared it with the other plans and everything
main had gained, and found no conflict. Neither found anything to fix, and the code landed as delivered.

The reviewer noted one consequence of your decision that a new list replaces the old one even when it is empty. If the
host sends an empty list and then reboots before saying which messages it returned to you, the card no longer offers the
older text. I left this alone because it is what you chose.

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

**Reused.** Nothing. The executor's tests ran again as part of the desktop app's unit tests.

**Skipped.** I didn't reboot a real host. The tests simulate it, as the report says.
