# Choosing a model in OpenCode 2.x

## What this was about

OpenCode 2.5.1 rejected the interactive `--model` flag and exited as soon as you started a session with a model
selected. New launches now supply just the qualified model through `OPENCODE_CONFIG_CONTENT`. Choosing `grok-4.6`, for
example, supplies `opencode/grok-4.6`. Farhelm keeps the spelling you typed. It changes no vendor files or saved
conversations. OpenCode's children can inherit the setting.

## Things you should know

**Leave Model blank if your login shell or wrapper sets `OPENCODE_CONFIG_CONTENT`.** OpenCode runs with automatic
approval. Replacing that setting could drop explicit denials. As agreed at planning, if you choose a model and the
variable is present on the session host, even empty, the session exits before OpenCode runs. The terminal names the
variable without showing its value. Only unset it if those settings apply elsewhere.

**Try New or Clone in the app first if you want to keep the original.** Replace with builds a fresh command but can
delete the original as soon as Farhelm creates the new session, even if the check then stops OpenCode. Plain Replace,
`farhelm agent clone` and `farhelm spawn --inherit-agent` copy the saved command. Older commands can still fail on
OpenCode 2.x. New and Clone in the app both build fresh commands. Templates, `farhelm agent create` and a spawn without
inheritance build fresh commands. Farhelm's own model option is unchanged.

With an explicit model, a wrapper needs to forward the whole command, which now starts with a shell. Once that shell
runs, a missing OpenCode leaves the session Exited with a diagnostic. With Model blank and no wrapper, a missing
executable still gives Error. The OpenCode docs page explains these cases.

The actions menu, quick switcher help and Rename use the saved agent choice for explicit-model sessions, including older
ones. Without that adjustment they could show `sh` or the wrapper name instead of OpenCode.

## Open questions and possible follow-ups

No decision is pending. A wrapped launch with Model blank can still show the wrapper's name. The existing counts in the
model catalog rules also disagree over older models. This fix preserves the blank-model path and all catalog entries.

## PRs

- [#5302](https://github.com/scode/farhelm/pull/5302/changes) lets OpenCode 2.x start with a chosen model while
  preserving existing inline settings.

## Checks run, reused and skipped

All 173 selected Linux tests passed on `2ae565a7` after the rebase over Cursor retirement and the ACP queue and
cancellation changes. The recorded nextest runs used four slots and no retries. The retained output scan found no
runtime skips.

- `cargo nextest run -p farhelm-helm --lib`, 49 launcher tests (`f27fbb13-68eb-4510-a0a4-1aad1008b783`). These check
  model spellings, refusals, literal arguments and named starts.
- `cargo nextest run -p farhelm --test e2e`, 121 structured launch, wrapper, offline drift and saved Cursor tests
  (`8a9673e4-b1de-4e4d-9f41-8ec057c75e7e`). A fake executable checked what the real launcher supplied, including
  prompts, wrapper quoting, empty and nonempty conflicts, invocation counts and missing programs. Cursor retirement
  changed the shared test setup. I checked that the old Cursor command still ran there.
- `cargo nextest run -p farhelm-gui --lib`, three session menu tests (`761889f8-4a7a-4cd8-a02e-3ab73a09d3d0`), including
  the OpenCode label with and without a wrapper.

`cargo clippy` on all targets of the helm, CLI and GUI crates with `--no-deps` completed on the same revision. The
helm's existing unused `save_ntfy_config` method was the only warning. With warnings denied it had stopped both the helm
and end-to-end checks. Before the Cursor rebase, strict Clippy passed for the GUI and for the end-to-end target with
`--no-deps`.

I reused those results for `98e0de37`. The final rebase over the ACP attachment limit only changed the context around
the TODO deletion. The added and removed lines are identical. The upstream changes to attachments don't affect these
launch commands or menu labels.

On the final revision, the 41-page site build and link validation passed, as did Rust formatting, dprint on included
Markdown, whitespace, test-delay rationale, changelog format and spec checks. The spec checker reported 313 warnings and
zero errors.

I skipped unrelated suites and visual checks because neither layout nor drawing changed. No live agent runs or upgrades
were authorized. The process tests establish what reaches OpenCode. They cannot establish which model OpenCode displays
or uses in a saved conversation.

## Review gate

Opus 5.5 at high effort approved the fix after the label and release wording changes and checked the Cursor rebase. All
three PR spec reviewers and all three whole-stack reviewers passed the change. The reviews confirmed that the five
product changes match the approved wording. The catalog count and blank-model label issues above predate this fix.

### Landing

#### What landed with it

This plan was the round's only one. Since the plan's PR was built, main gained one change: a TODO entry recording the
landing monitor's call on the Grok Build 2.x Restart rules (#5303). It touches nothing this plan relies on, and the
rebase applied without conflicts, leaving the plan's change byte for byte as reviewed.

The Grok Build plan, unblocked and back in the queue, lists four of the product rules this plan rewords (the direct-exec
rule, the literal selector rule, and the two agent-integration rules on vendor configuration and visible failures) as
rules it must keep. Its executor will meet the new wording and the changed OpenCode launch code when it rebases; nothing
contradicts its plan today.

#### Fixes made at landing

None.

#### Review

The three spec-compliance reviewers each checked the change against a third of the rules it touches and found it clean:

- The five product rule changes match the wording you approved at planning, word for word.
- The plan also rewrote two desktop rule summaries you did not approve separately: the quick switcher's row (hover help
  names the agent and gives the status details and last activity time) and the rename editor's layout (the line under
  the title names the agent, host, directory and status). Both now say what each rule's detail already said, so their
  meaning did not change. They back the fix that names an OpenCode session with a chosen model "OpenCode" in the actions
  menu, the quick switcher and Rename, where it would otherwise show `sh`.

One record-only finding needs no action: an explicit model now needs `/bin/sh` on the session's host, while the product
rules name only Bash as a requirement. Every supported host has `/bin/sh`, so this is a gap in the rules' wording, not a
practical one; a host without it would show the session as Error, naming the program, as for any missing program.

#### Possible follow-ups

- Optional: the rules on how a failed launch shows (Error for a missing program, Exited once something started) could
  point to the new OpenCode rule, which states its exception (the model guard, which stops the launch when
  `OPENCODE_CONFIG_CONTENT` is already set).
- Optional: no test is cited for the two rewritten desktop rules; citing the new menu test that checks the agent's name
  would make that naming checked.
- The report's open questions stand: a wrapped launch with Model blank can still show the wrapper's name, and the counts
  of suggested OpenCode models in the model catalog rules still disagree with the catalog.

#### Checks

The plan's PR was checked at its rebased tip (`5e3f5873`). The head that merged (`93ebf3c2`, squashed into main as
`9285d165`) differs from it only in queue bookkeeping under `plans/`. The landing changed nothing in the plan's code.

Run on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine:

- `cargo clippy -p farhelm-helm -p farhelm -p farhelm-gui --all-targets` and `cargo clippy -p farhelm --bins`: passed.
  They ran without denying warnings, because main already carries one: the helm's unused `save_ntfy_config` method, the
  only warning;
- the helm's launch-command tests, through the recorder
  (`cargo nextest run -p farhelm-helm --lib -E 'test(/launches::/)'`): run 9f83c965-6fef-41a0-9826-608c6bceb7e5, 49
  passed. They cover model spellings, literal arguments, named starts, and the place after a wrapper of the OpenCode
  model guard (the check that stops the launch when `OPENCODE_CONFIG_CONTENT` is already set);
- the end-to-end structured-launch tests and the offline checks of the real-agent drift tests, through the recorder
  (`cargo nextest run -p farhelm --test e2e` with
  `-E 'test(/^structured_launches::/) | test(/^real_agent_capture::drift::/)'`): run
  cc50e839-1ae5-4809-99de-d582322539fd, 114 passed. They start OpenCode stand-ins through the real launcher and check
  what reaches them: with and without a model and a wrapper, an empty and a set `OPENCODE_CONFIG_CONTENT`, prompts, and
  a missing program;
- the desktop app's session list tests, through the recorder
  (`cargo nextest run -p farhelm-gui --lib -E 'test(/session_list::/)'`): run cbbb56c8-60b3-41f8-9987-7412e1e65610, 596
  passed, including the new menu tests for OpenCode's name with and without a wrapper.

No test printed a runtime `SKIPPED`.

Run locally at the same tip: the docs website build (`bun install --frozen-lockfile` and `bun run build`), since the
plan rewrites the OpenCode docs page: passed; `python3 -B scripts/spec-for check`: 0 errors;
`cargo fmt --all -- --check`, `dprint check` on every changed Markdown, MDX, JSON and TOML file,
`python3 releasing/check-changelog.py format` and the test-sleep check (`python -B scripts/check-test-sleeps.py`):
passed; `python3 scripts/check-agents-md.py`, since the plan edits a page the agent instructions cite: 0 errors and the
one warning main already has.

Reused: nothing from the plan's own report. Its runs were made before the plan's last rebases. The runs above cover its
launcher selection and a wider desktop selection (the whole session list rather than its three menu tests). The
end-to-end selection is narrower than the report's 121 tests: it leaves out the agent-wrapper tests, none of which
involve OpenCode or changed in this plan, and the saved Cursor command test the report ran after the Cursor rebase.

Skipped: the rest of the Rust workspace tests, since the plan changes only how the helm builds an OpenCode launch and
how the desktop names the session; the screenshot goldens and the desktop app's end-to-end smoke, since no drawing or
layout changed; and live agent runs, which spend vendor turns and are opt-in, so nothing here shows which model a real
OpenCode 2.x picks up.
