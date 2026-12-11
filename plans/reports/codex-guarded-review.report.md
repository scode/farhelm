# Guarded Codex sessions

## What this was about

Choosing Guarded could still leave you answering every Codex approval request. Farhelm selected the workspace sandbox
and asked Codex to seek approval when needed, but left the choice of reviewer to Codex.

As agreed, Farhelm now asks Codex to review eligible actions for you when it builds a new Guarded command, including
when Guarded is the default. It makes the same request on the command it saves to resume the conversation. The workspace
sandbox and on-request approval policy stay in place.

## Things you should know

This overrides a personal preference for manual review. Automatic reviews can use extra model calls. Codex can still
refuse or ask you, and managed policy can restrict which reviewers are available. Farhelm leaves your settings files
alone. If the installed Codex rejects the option, Farhelm reports the failure without retrying with weaker permissions.
Farhelm's own approval prompts and workspace trust decisions are separate and unchanged.

Running sessions keep going. Plain Restart and Replace keep their saved commands. Hover over the shield and check
**Launched with** to see the command saved for that session. The help above it describes new launches. To use the new
flags and keep your conversation, select Guarded in **Restart with…** and enter the conversation ID under **More
options**. Editing the launch there also gets the current flags. **Replace with…** starts fresh by default. Clone in the
app builds a new command from the choices in the launcher.

An agent cloning an older session or spawning with `--inherit-agent` copies the saved permission arguments. On a host
that asks before YOLO launches, the helm refuses that copy if either command differs from the current one, even when the
saved choice says Guarded. The agent can request a new Guarded session instead. A retry of an interrupted create can
likewise be refused if the command has changed.

The Codex page, the Agents permission table and the instructions available to agents explain the change.

## Open questions and possible follow-ups

Codex CLI 0.177.1 accepts the agreed `-c approvals_reviewer="auto_review"` setting, but its help marks `-c` deprecated.
If Codex retires it, check both start and resume before switching. The help describes the dedicated `--approve-for-me`
option as applying only to the initial conversation in ordinary Codex sessions.

## PRs

- [#5293](https://github.com/scode/farhelm/pull/5293/changes) asks Codex to review eligible actions in Guarded mode.

## Checks run, reused and skipped

- All 120 selected tests passed in the recorded `cargo nextest run` at `3b40b71e`
  (`24ab209e-b988-4e4a-b442-acad6580afe2`). They cover the start and resume commands, trust and effort together,
  rejection of either stale command, hover and accessible help for new and old commands, approval cards, the agent
  manual and supervisor arguments. None skipped at runtime.
- With an empty temporary configuration, Codex CLI 0.177.1 accepted the reviewer setting alongside an effort choice on
  start and resume. Both reached the check for a terminal on standard input. An invalid reviewer failed during
  configuration instead. These checks cover argument parsing only.
- `bun run build` checked the Agents and Codex pages and internal links. `cargo fmt --all -- --check`, `dprint check` on
  the edited Markdown and `git diff --check` passed. `python3 -B scripts/spec-for check` reported 382 warnings and no
  errors.
- `python3 scripts/check-agents-md.py` failed on eight existing references to missing headings in two review feedback
  files. It produced identical diagnostics on the unchanged base, including one archive warning. No references in this
  change failed.
- I reused the changelog format check and the test delay check from `94de4330`. The fragment stayed the same and the
  only subsequent test edit was a change to a comment.
- I skipped live Codex turns and upgrades as agreed. No live approval decision or managed policy was tested. The focused
  tests cover command composition and displayed text. Drawing, installation and session storage are unchanged, so I
  skipped screenshot comparisons and the full workspace and installation suites.

## Review outcome

The independent Opus 5.5 review passed after clarifying who might still have to answer and how to keep a conversation.
The PR spec review passed after correcting descriptions of Clone, agent requests and workspace trust, a missing
dependency and a test comment. Those corrections preserve existing behavior.

Both reviewers of the full stack found it consistent with the approved behavior. No unresolved findings.
