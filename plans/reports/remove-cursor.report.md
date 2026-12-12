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

### Landing

#### What landed with it

This plan landed first in a round of three. The other two change the directly integrated Antigravity (ACP) agent:
`/clear` now discards prompts still waiting to be sent (`acp-clear-queue`, #5298), and Escape and Ctrl+C can interrupt a
turn right after a prompt is sent (`acp-early-cancel`, #5299). Since this plan's PR was last rebased by its executor,
main gained only plan bookkeeping and one TODO entry. An independent cross-plan review and the landing spec reviews
found no interaction: this plan touches no direct-agent code and no rule the two ACP plans rely on. The ACP plans also
edit the session-list docs page and the shared spec history file, in separate paragraphs and entries.

#### Fixes made at landing

Rule text, one code comment and spec history, from the spec-compliance review. Nothing changes what Farhelm does:

- The launch rule that decides which templates can be marked ⚡ or launched directly (R-M72RW) still said only the
  choice on the template's active tab (Agent or Command) counts. The plan made a saved Cursor choice fail that check on
  either tab, even when a template applied after it would replace that choice. The plan wrote this into the Cursor rule
  (R-WQSFF) but left R-M72RW's summary unchanged. That summary now says so, the plan's Cursor template test is listed as
  enforcing it, and the launch module's spec history records the change.
- A code comment that restated the product rule about clearing an existing ⚡ mark now cites that rule (R-W7W3F)
  instead.

#### Review

Three spec-compliance reviewers each checked the change against a third of the rules it touches. Apart from the two
fixes above, which a reviewer re-checked after they were made, every finding is for the record only, and every
product-rule edit matches the wording you approved. Two you may want to look at:

- The plan also rewords the session-list rule for bulk Restart and Replace (R-CH7N8), which was not on the list of rule
  changes you approved at planning. It now says bulk Restart and Replace use plain Replace only where it is offered.
  That leaves out Cursor sessions, which get only Replace with…, and the batch never chooses that for you. The approved
  rules about plain Replace already decide this, and the reviewer reads the edit as a restatement, not a change of
  meaning. Say if you read it differently.
- Unlisted edits to five other rules (R-QJK5S, R-MT5QX, R-QWZHF, R-W7W3F, R-CA47T) reword them, or move into their
  summaries what their details or the code already did. None changes behavior.

#### Possible follow-ups

The report's open questions stand: the frozen Overview illustration still names Cursor, and one upgrade rule's summary
is broader than its detail about which conversations can be recovered. A reviewer also suggested an end-to-end helm test
that sends a sandbox create with a Cursor launch and checks it is refused with nothing registered (R-HGDWZ); the plan's
tests check the launch validation that refusal relies on, not the full request.

#### Checks

The round's three plans were checked together at `7dd82ff8`, the tip of the stack that holds all three, before the fixes
made at landing. Those fixes differ by plan. The Cursor plan's fixes change only rule text, a code comment and spec
history. The `/clear` plan's fixes change only rule text and spec history. The early-interrupt plan's fixes change rule
text and a doc comment, and add one supervisor test. The checks listed below as run at the final tip cover them; no
other check needed repeating.

Run on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine, at the stack's tip before the landing fixes:

- the Rust workspace tests except the desktop app crate, through the recorder
  (`cargo nextest run --workspace --exclude farhelm-desktop`): run 66e94a39-2587-4bcb-8a59-e153e9d183b9, 9849 passed;
  nextest skipped 162 more without running them, the repository's ignored and opt-in tests. The one runtime skip is the
  login-zsh protocol test, since the worker has no zsh. A first attempt (run 3de08a61-af44-459f-9271-6cfc3418e44e) never
  reached a test: the worker's compiler was killed while building the desktop GUI crate's tests, most likely for lack of
  memory. The rerun built the test binaries first with two parallel jobs, then ran the same selection;
- the desktop app's end-to-end smoke (`scripts/gui-e2e-smoke.py`, through the recorder): run
  56feba35-6049-402d-ae99-cbf9f8200114, 48 steps passed and the clipboard paste step skipped, as it always does on
  headless Linux;
- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`, with warnings not treated as errors: passed, with
  one warning, an unused notification settings method in the helm that main already has.

Run on the worker at the final tip, for the early-interrupt plan's added test: the supervisor's direct-agent unit tests,
through the recorder (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/)'`): run
04cfd228-99a7-4dfc-a632-e36377387b4a, 110 passed, the new test among them; and
`cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`: passed.

Run locally: the desktop app's screenshot goldens (`python3 scripts/check-gui-goldens.py`, through the recorder), at the
tip before the landing fixes, which change no drawing code: run cc52578d-708f-4fc4-bcb9-999986819f63, passed; and the
docs website build (`bun run build`), which the fixes do not touch: passed. At the final tip:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on every Markdown, MDX,
JSON and TOML file the round touches, `python3 releasing/check-changelog.py format`, the test-sleep check
(`python -B scripts/check-test-sleeps.py`), and the self-tests of the launch-program harness, the drift runner and the
screenshot batch (`scripts/test-gui-agent.py`, `scripts/test-run-harness-drift.py`,
`scripts/test-gui-screenshot-batch.py`), since Cursor's removal touches what they list: passed.
`python3 scripts/check-agents-md.py` reports 0 errors and one warning, a stale heading citation in the triage archive
that main already has; main's errors were stale citations that the Cursor plan fixed.

Reused: the runs before the landing fixes, listed above, at the final tip. The fixes change no code those runs
exercised, apart from the one supervisor test, which ran again at the final tip. The plans' own reports list their
earlier runs; the round's runs above repeat or supersede them, except the Cursor plan's Linux app lifecycle run, which
this round did not repeat.

Skipped: the desktop app crate's tests, since no plan changes that crate; the Linux app lifecycle run, since the Cursor
plan's report already covers its restart behavior there, the rebase changed nothing on that path, and neither ACP plan
touches the app's startup; and every live agent run, since live runs spend vendor turns and are opt-in.
