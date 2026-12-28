# Reject command edits to agent templates

## What this was about

An agent could turn an older template that named only an agent into a command template by adding a start or resume
command. The same thing could happen if it first added an agent to a folder template. Farhelm now checks what the saved
choices mean before applying any clears. It refuses the switch before asking for approval and leaves the template alone.

## Things you should know

When the settings imply an agent launch and there is no command to lose, Farhelm tells the caller to delete and recreate
the template to add a command. Deletion clears quick launch and number key shortcuts. Farhelm doesn't delete anything
automatically. The usual approvals still apply.

The listing hides command text, so Farhelm still directs the user to edit templates with commands in Templates. A folder
or host alone leaves both options open. Adding an agent type to a command can still declare which agent it runs. Older
command templates with stray agent settings can still be repaired.

## Open questions and possible follow-ups

None.

## PRs

- [#7100](https://github.com/scode/farhelm/pull/7100/changes) Check saved template choices before allowing a command.

## Checks run, reused and skipped

- The recorder ran
  `cargo nextest run --locked -p farhelm-helm -p farhelm --lib --bins -E 'test(template) | test(agent_instructions::)'`
  on x86_64 Linux with four slots and no retries. All 105 selected tests passed without runtime skips at `36998d2c5f6b`
  (`513bd01e-51e5-4cba-827b-e9b59c904445`) and again after the review corrections at `a5b73efd61b7`
  (`a7735a30-6d29-4a82-8f14-35c4adccfb98`). They cover both edit orders, clears, refusal before approval, unchanged
  storage and the advice in the agent instructions.
- `rustfmt --check`, `dprint check`, `git diff --check`, `python3 scripts/check-agents-md.py` and
  `python3 releasing/check-changelog.py format` passed. `python3 -B scripts/spec-for check` reported 370 warnings and no
  errors. The test-delay checker timed out twice on Python 3.14. With the same pinned parsers on Python 3.12,
  `python -B scripts/check-test-sleeps.py` checked 335 delays and found none missing a rationale.
- After editing the wording I reran the same 105 tests at `fd9b2060e147`. All passed with no runtime skips
  (`9544f9fa-e1c7-47c7-a8bf-218de5780b3a`). I repeated the Rust formatting, whitespace, delay and spec checks. The
  Markdown, instruction-file and changelog checks from `a5b73efd61b7` still apply because only Rust strings and the
  matching assertions changed.
- I skipped the full workspace suite and GUI checks because this changes agent edit validation and advice. Template
  application, storage and rendering are unchanged.

## Review outcome

Opus found that a newly created template could get different advice from an older one with identical settings. I aligned
the advice and made the creation test check the specific remedy. Both reviewers found the whole stack consistent with
the spec at `a5b73efd61b7`. The final wording review suggested naming both commands, spelling out the two launch options
and clarifying the shortcut warning. I made those corrections and verified them locally at `fd9b2060e147`. The advice
still depends on Farhelm confirming that neither command is set. The wording changed no behavior or rule coverage.
