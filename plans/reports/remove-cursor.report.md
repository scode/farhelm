# Retire Cursor for new sessions

## What this was about

Cursor is now part of Grok Build. You asked to remove the separate Cursor agent type while keeping the sessions and
choices people already had. Starting a saved command under another agent's integration could give it the wrong
permissions or hooks. Farhelm leaves the original launch alone and asks you to choose what to run next.

## Things you should know

- Existing sessions keep their terminals, history, activity and permission warnings. As before, an upgrade that also
  crosses the move away from tmux ends the old terminals. Save anything you need before stopping Cursor. Farhelm can't
  resume its conversations.
- **Clone** opens the saved launch for editing and keeps the original. **Replace with…** opens it on the same host and
  destination, then deletes the original, its shell tabs and terminal history once the replacement starts. Choose
  another agent or switch to **Command**. The missing-terminal card offers **Replace with…**. Plain Replace (including
  bulk), Restart and Restart with are unavailable. Earlier experimental containerized sessions still offer only
  **Delete**.
- To keep running your own `cursor-agent` command, turn off Resume if set, choose **None** for **Agent type** and remove
  `{farhelm_args}` if present. Check the YOLO answer. Farhelm never rewrites the command. The custom ID `cursor` stays
  reserved.
- Cursor setups disappear from recent choices. Templates and shortcuts stay, but a template that still selects or
  declares Cursor can't be applied or saved. You can clear its quick-launch mark in Templates. Even a shortcut-only
  `agent template edit` saves the whole template, so it needs the choice fixed first. Only the dialog can remove a saved
  declaration. Deleting an incompatible template is permanent.
- Scripts using `--agent cursor`, `agent clone` of a Cursor session or `spawn --inherit-agent` from one get a refusal
  with a remedy from an updated helm. An eligible retry of a previously accepted managed checkout keeps its original
  program and prompt. Older helms can still offer Cursor.
- For sessions created before Farhelm recorded launch choices, the app now disables plain Replace wherever it appears.
  The helm already refused that operation. **Replace with…** lets you finish setting up the old command. A legacy
  session that can resume still gets Restart, including when marked together with other sessions.

The old Cursor link now opens **Existing Cursor sessions**. The other updated pages are **Supported agents**, **Custom
commands**, **Agent hook injection**, **Start a session**, **Stop, restart, and resume**, **Read the session list**,
**Approve what agents do**, **Launch templates** and **New terminals**.

## Open questions and possible follow-ups

The frozen Overview illustration still says “Codex, Claude Code, Cursor, Pi and others”. The proposed replacement is
“Codex, Claude Code, Pi and others”.

One existing upgrade rule could be clearer. Its summary says the conversation is recoverable, while the detail limits
that to sessions Farhelm can resume. Cursor has never had conversation tracking.

## Pull requests

- [#5297](https://github.com/scode/farhelm/pull/5297/changes) retires Cursor for new sessions.

## Checks run, reused and skipped

These checks ran on Linux. I reused the runs based on `f124b380` for stored data, CLI behavior, staging and the app
lifecycle. The first rebase brought in Codex Guarded review and ACP prompt alignment. I kept the Guarded flags and trust
checks alongside the Cursor refusals and retested launch and recovery. The second rebase brought in OpenCode's private
server and the Claude background wait fix. Neither changes how Farhelm stores a launch, parses agent requests or
restarts the app. I checked the shared launch tests and guides again.

- Targeted `cargo nextest run` selections covered launch and stored data in `farhelm-proto` (82,
  `8452d566-9ff3-474d-bab5-d78d260b5a95`), supervisor status and checkout identity (134,
  `905c52cb-a8f1-4064-b8a4-acf492f24f0f`), helm refusals, templates, cached sessions and retry (146,
  `c59e7a91-2111-4e0d-8f81-d59b7d0dcf23`), and GUI launch, recovery and template controls (2,247,
  `18f02a3d-8451-4ecf-917b-93c88cc0138f`).
- The same runner passed 184 CLI and integration tests (`58ca0302-94a3-4947-82ce-85c50ec8935c`), including adoption of
  saved Cursor sessions and refusal of new ones. Focused helm runs covered the template refusal and the final wording of
  its remedy (`1331c858-20f7-4d04-941a-5a32395ee851`, `a1476d1d-bb2a-4ebb-8ed0-169b610128f3`).
- `gui-e2e-smoke.py` passed 48 steps (`d4f5aead-fce6-49b7-ad7d-f237ed67e0c3`). Headless Mutter skips the clipboard step.
  `gui-lifecycle.py --no-build` passed all 12 steps using the same binaries (`3b3b3d0c-b358-46fe-a428-c624198b72e3`).
  These cover ordinary operation and app restarts with stand-ins.
- On `05874f91`, `cargo nextest run` passed 366 GUI tests (`d64f2e22-69e5-4355-b296-2bd62e911350`) and 69 helm tests
  (`ed214f2a-d18e-474d-98fe-d76749195f75`), including the legacy Replace controls and shortcut help. The later rebase
  left both the GUI and the helm's launch checks unchanged.
- `test-gui-agent.py` (96, `e9337fa1-a117-4f6e-a0e1-dd8b4da9cea6`) and `test-run-harness-drift.py` (31,
  `e5f58022-bedb-4559-8173-cfa8fbde1616`) checked staging and the live test roster with stand-ins.
- On `1f9945c7`, all 148 selected tests passed in `cargo nextest run -p farhelm -p farhelm-supervisor --lib --test e2e`
  (`85ac8b4b-bc04-4af1-8a80-83ae4ebf199b`). These checked launch arguments, session adoption, agent status and the drift
  tests' own checks. OpenCode gets `--standalone` and the older Cursor launch still gets its exact arguments without it.
  All 31 drift runner tests passed again (`4135c432-e323-42f8-9930-08338f10d104`). `agent-tui.py self-test` passed with
  a shell stand-in (`bdf4d338-b4d9-4d66-9a49-ab1c536e2d8f`).
- `check-gui-goldens.py --update` (`23e266ed-e396-4b74-b9ac-dec1fbb0bb14`) rendered the full set. I reviewed the
  launcher, welcome and Settings differences and published the new test references. The empty settings example uses
  Goose. `test-gui-screenshot-batch.py` caught two existing experimental launcher scenes missing from the list
  (`fea3aa53-c3a4-43ea-92ba-1da72231daa4`). The first reproduction used a partially updated list
  (`33432c99-dfa4-4b51-84e8-ecba1788c7e5`). The original inputs confirmed both omissions
  (`bbb64307-bf8e-4c09-af34-7f9593a294ba`). After registering both, all 47 passed
  (`421c1839-f97b-4d17-b249-6b4809967f52`).
- After the first rebase, `check-gui-goldens.py` matched the session, template and launcher pictures
  (`b2c0df6d-6281-4a6e-9cf0-e8dfc5702104`). The drawing code hasn't changed since `6def9952`.
- Strict Clippy failed on `save_ntfy_config`, an unused notification helper unchanged from main. The first run was
  interrupted. A complete `cargo clippy --all-targets` run at `da5ba27b` reported only that warning. The later rebase
  changed no production Rust in this PR.
- The website built all 41 pages. Rust formatting, the test delay check, changelog format, spec and instruction checks
  and dprint on changed files passed. Repo-wide dprint failed on the unchanged, frozen triage archive. The instruction
  checker also flagged an old heading citation there.
- I skipped real vendor runs and upgrades as requested. The compatibility tests use historical data with current
  binaries. No installer, provisioning or full workspace run. This changes launch choices and admission without changing
  installation, the wire format or storage layout.

## Review outcome

An independent Opus 5.5 reviewer at high effort checked the PR. I addressed the findings, including the repair
instructions for saved commands, shortcut help and a duplicated section of spec history introduced during rebase. The
separate spec reviews caught the plain Replace offer for legacy sessions and missing links to rules for discovery,
approvals, shortcuts and copies. I corrected those and clarified which invalid requests the supervisor rejects before
forwarding a spawn to the helm.

All three reviewers of the rebased PR and whole stack at `1f9945c7` found no unresolved violation or missing approval.
The remaining wording issue about conversation recovery is listed above.
