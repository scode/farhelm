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

### Landing

#### What else landed

Two other plans landed in the same round, right after this one: failed-restart-cleanup-record (the supervisor's cleanup
record after a failed Restart) and terminal-test-polling (a shared polling helper in the terminal host tests). Since
this PR's base, main had also gained the terminal host test fix (#5727) and the desktop's login shell PATH startup error
(#5728). None of them touches the prompt editor of directly integrated agents such as Antigravity, and the landing's
cross-plan review found no interaction. The only conflict was in TODO.md, where this plan and main each removed a
different entry; both removals were kept.

#### The landing's spec review

It ran, because the round held three plans and main had gained code since the PR's base. It was clean: the change edits
no rule, and the reviewer traced every way out of prompt history (send, Ctrl+C, editing, pasting, `/clear`, commands
that change an agent setting, and the arrow keys) against the old code. In every case, the typed draft, the history, any
slash-menu choice the draft carried, and the notice that a prompt came back end up as before. It noted for the record
that one new code comment points to neighbouring spec rules rather than the exact ones it describes (cosmetic; a
possible one-line tidy-up), and that the five new windowless tests could be added to the list of tests that enforce
their rules. Neither affects behavior.

#### Fixes the landing made

None. The cross-plan review agreed that the refactor keeps behavior the same and that its size matches what the plan
asked for. It noted that one new test (`interrupt_keeps_shown_then_displaced`) attaches a slash-menu choice to the
recalled history entry, which real use never does, so it can tell two identical `/clear` entries apart. It still checks
the order correctly.

It also confirmed that an open highest-priority review item stays in the queue, untouched by this plan: if the agent's
own `/clear` is picked in the slash menu while the menu is hidden for lack of room, going up into prompt history and
back forgets the pick, and Enter then runs Farhelm's own `/clear` and discards the prompts queued for the agent. This
refactor neither fixes nor worsens it.

Nothing in the executor's report was made untrue.

#### Checks

Checks run now, once for the whole round, on the three plans stacked together on the latest main in queue order
(prompt-history-exit, then failed-restart-cleanup-record, then terminal-test-polling), which is the tree that landed:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on the changed Markdown
  files, `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` (one unrelated warning about an
  old citation in the triage archive) and `python -B scripts/check-test-sleeps.py` (319 delays inspected, none lacking a
  rationale).
- On the test worker (arm64 Linux):
  `cargo clippy -p farhelm-gui -p farhelm-supervisor -p farhelm --all-targets -- -D warnings`, clean. Then, through the
  recorder, each executor's own selection again on the combined tree:
  - `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'` (49e11964-326b-48fc-8c5f-2c007bcac764, 470
    passed);
  - `cargo nextest run -p farhelm-supervisor --lib -E 'test(host_restart::)'` (b4c7b27e-2bed-4273-8bb8-44f7fe9c9b57, 14
    passed, no runtime skips);
  - `cargo nextest run -p farhelm --test terminal_host_spawn --test terminal_host_client --test terminal_host_stop`
    (3d350e1f-fd2f-44f4-8f53-65479d173d55, 31 passed, none skipped).

  In the first two, the tests reported as skipped are only those outside the selection, not tests that skipped
  themselves at runtime.

Reused: the executors' diff whitespace checks, since the rebase left each plan's own diff unchanged. Their test, Clippy
and formatting runs are superseded by the reruns above on the landed tree.

Skipped: other crates' tests and the end-to-end suites, since each plan is confined to the code its selection covers;
and macOS, which an unattended landing cannot reach.
