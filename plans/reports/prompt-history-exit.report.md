## What this was about

Recalling an earlier prompt in an Antigravity (ACP) session sets aside the draft you were typing. Several fixes had been
needed because each way out of history had to remember what to save and when to remove the notice that a prompt came
back. This change puts those decisions together. I found no drift that called for a behavior change.

## Things you should know

Down past the newest prompt restores the draft, as does either arrow if the history disappears. Editing a recalled
prompt keeps the edit and saves the displaced text once in history. Ctrl+C saves the shown text first, so Up reaches the
displaced draft first among those two. A recalled prompt that reads `/clear` keeps its identity so Enter cannot silently
turn it into Farhelm's command.

A paste over an escaped command name can end a walk even when the text looks unchanged. The notice then goes away unless
an attachment still belongs to the returned prompt. Outside history, replacing all the text in one edit can still leave
the notice visible, as previously agreed.

## Open questions and possible follow-ups

An exit that calls the shared operation can no longer forget to save the draft or retire the notice separately. The view
still has to call it after changing the editor and attachments. I would stop moving editor state here. Undo, menu
choices and paste timing depend on the editor.

I recommend checking notice handling when the agent exits next. An existing review item describes a notice saying the
prompt is back in the editor after the editor has disappeared. A regression test there would show whether that path can
share the same decision while keeping counts of other returned prompts visible. This PR leaves it alone.

## PRs

- [#5729](https://github.com/scode/farhelm/pull/5729/changes) keeps draft saving and notice updates together when
  leaving prompt history.

## Checks run, reused and skipped

- Recorded `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'` with four slots and no retries. All 470
  selected tests passed on the final change, including five windowless tests and the existing GUI cases for undo, paste,
  attachments and history. Run `ad20c52f-4d63-4207-8282-a35e8beca0f0`. An earlier 469-test pass
  (`6bfa9b88-518e-4cf7-af67-95d513d63e73`) preceded review fixes and was superseded.
- GUI formatting, all-target GUI Clippy with warnings denied, the test sleep checker and diff whitespace check passed.
  No reused checks. Skipped unrelated workspace and screenshot suites because the change is local to the prompt editor
  and leaves drawing unchanged.

## Review gate

Opus 5.5 at high effort found no behavior regression. I expanded tests for Ctrl+C and edits outside history, clarified
the ordering constraints and moved the empty-draft check into the shared operation. The whole-stack spec review was
clean at `8e7f16c1b430`. Skipped the wording review because no user-facing text changed.
