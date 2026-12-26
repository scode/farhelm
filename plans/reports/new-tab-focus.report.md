## What this was about

After choosing New terminal, you could start typing a command while the agent still had the keyboard. Even the first
letter could approve a permission request. You chose to select the opening tab immediately and explain that it can't
accept typing yet. You also chose to keep a failed open on screen until dismissal or a switch.

## Things you should know

The button and shortcut now give the opening tab the keyboard as soon as Farhelm accepts the request. Wait for the shell
before typing. Early keys, including Tab completion and Enter, are discarded. You need to type them again.

If opening fails, Dismiss returns to the previous tab. You can also switch tabs. A late success or failure leaves you
where you switched. If the host reports success but the tab hasn't appeared, you can dismiss the wait. The shell may
have already exited. Dismiss doesn't stop a shell that shows up later.

A temporary host outage covers the opening tab. The separate recovery card for a missing agent still replaces the whole
pane when no shell is listed.

## Open questions and possible follow-ups

None.

## PRs

- [#6913](https://github.com/scode/farhelm/pull/6913/changes) gives a new terminal tab the keyboard immediately.

## Checks run, reused and skipped

- A Linux test build caught a borrow error in the strip before any tests ran (`cb8f1c37-4321-4c79-8bcc-14ea72c28cdf`).
  The strip now copies the label before laying out the controls.
- The Linux recorder ran `cargo nextest run --locked -p farhelm-gui --lib` for terminal tabs, attached terminals, focus
  and the session header. All 634 selected tests passed in `4ab3b7de-be3d-4274-bdf5-21b8d32b8b67`. They cover both
  orders of the reply and session update, a pending permission request in chat, slow startup, failure, switching away, a
  missing tab, recovery and an unavailable host.
- Rust formatting, test delay checks, agent instructions and spec checks (386 warnings, no errors) passed. Reused
  changelog format and selected Markdown formatting from `683799c1` because only Rust and the separately checked archive
  link changed. Checked the archive link and ran `git diff --check`.
- Skipped the full suite and live agents. Simulated streams show which keys reach each program. No host or protocol code
  changed. The Linux run didn't exercise native macOS keyboard handling.

## Review gate

Opus High flagged Tab completion, a missing tab after success, host recovery, layout and remembered choices. I addressed
those and the scope review's findings on shared focus handling, the recovery card and the All tabs selection. Gemini 4
Neon High suggested shorter text and different hover help for a failed open. Both fixes passed the checks. Spec review
deferred to landing (#6855).
