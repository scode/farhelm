## What this was about

Grok Build and the Antigravity terminal app keep calling their Farhelm hooks after uninstall. You chose to keep the
files because another installation might share them, and to make the commands succeed quietly when the program they name
is gone.

## Things you should know

An updated supervisor refreshes the files before starting each agent if hook setup is enabled. On a remote host,
updating the desktop alone won't do it. Until the files are refreshed, older commands can still fail after uninstall. If
you already uninstalled, you can remove the files manually if no other installation needs them. Uninstall still lists
the files it finds. Remote uninstall can miss a custom Grok folder, and local uninstall only sees a custom folder if the
shell points to it.

If the named program is missing or no longer executable, Grok gets no output and Antigravity gets an empty JSON object
and a newline. Errors from a program that actually runs still pass through.

## Open questions and possible follow-ups

The separate Goose report remains in the feedback queue. It concerns resuming conversations, outside this decision about
two agents' startup hooks.

## PRs

- [#6929](https://github.com/scode/farhelm/pull/6929/changes) keeps the two agents' hooks quiet after uninstall.

## Checks run, reused and skipped

- Checked
  [Grok Build's command rules](https://github.com/xai-org/grok-build/blob/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8/crates/codegen/xai-grok-pager/docs/custom-hooks.md)
  and [Antigravity's hook handler](https://antigravity.google/docs/hooks/?tab=cli). Grok uses `sh -c` for commands with
  shell syntax and Antigravity uses `sh` on Linux and macOS. The guard therefore works independently of the login shell.
  Versions checked were Grok Build 2.0.15 (public 1.0.106) and Antigravity 1.6.4.
- The Linux recorder ran `cargo nextest run --locked` for the supervisor, helm and Farhelm binary with filters for hook
  setup, process identity and uninstall. All 111 selected tests passed in `6dbb643d-5a84-4b97-bb1b-a7d535065ac4`. Reused
  those results from `d876a1d2` because the Rust code and tests are unchanged. Temporary programs verified arguments,
  input, output, exit status and process identity, including paths with spaces and quotes. Tests also checked an absent
  program, lost execute permission, a custom Grok folder, refreshing older files, keeping manual hooks and the local and
  remote uninstall notices.
- Rust formatting, test delay and instruction checks, changelog format, Markdown formatting and `git diff --check`
  passed. The spec checker initially rejected an oversized contract. After shortening the summary it passed with 383
  warnings. All three hook source files now route reviewers to the rules for identifying the agent.
- Skipped live vendor sessions and real uninstall to keep user settings intact. Tested the Mac layout with a stand-in
  forwarder on Linux because the worker runs Linux. Skipped the full suite because the change only affects the generated
  commands, which the focused tests execute directly.

## Review gate

Opus High reviewed the change. I corrected the contract size, evidence and wording. The three-part spec review found one
timing ambiguity in the decision history. I corrected it locally and reran the spec check. No user-facing app or CLI
wording changed, so the wording review did not apply.
