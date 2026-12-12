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
