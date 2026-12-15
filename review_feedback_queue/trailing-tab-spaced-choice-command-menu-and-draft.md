# Tab-completing or editing a spaced /model or /effort agent command leaves Farhelm's choice menu open unhighlighted and saves a stale lost pick

Reviewed commit: aae899340cb8bab5dfe4ffe3ea903be532a35b2b

## TLDR

When an agent advertises a command whose name starts with `model ` or `effort ` (such as `model ` or `model pro`) and
also advertises matching model/effort choices, Tab-completing that agent command leaves Farhelm's model/effort choice
menu open over the editor with nothing highlighted instead of closing it. Pressing Enter still sends the agent command,
while Up/Down are hijacked by the stray choice menu (and drop the Tab completion). When no choice matches (such as
`model x`), Tab saves the completed row as a kept menu pick before closing the menu, leaving a stale lost pick if the
view is recreated.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Partial overlap / `possible_cover`: The `complete_slash` menu-staying-open case for a spaced `/model` or `/effort` agent
command overlaps existing `trailing-slash-tab-setting.md` (planned in `plans/queue/direct-agent-slash-menu-origin.md` PR
16). Recorded for the uncovered remainder: `complete_slash` calling `self.keep_draft(cx)` before
`self.follow_slash(false, window, cx)` (`view.rs:2867-2868`, saving a stale `PromptDraft.pick` from commit `609f0cbc` on
a menu Tab closes) and `composer_changed` (`view.rs:2532-2542`) reopening an unhighlighted `Query::Choices` menu when
editing a recalled spaced command.

### Tab-completing or editing a spaced /model or /effort agent command leaves Farhelm's choice menu open unhighlighted and saves a stale lost pick

Reviewer record `slash-command-submission/f2` (finding, log line 3); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2865-2869`.

Reviewed commit: aae899340cb8bab5dfe4ffe3ea903be532a35b2b, 8c595999f90278e8895593d748608662a7dd3e05 (verified at
eb65f30ac97ace103892d916d4adaabb1ef9858b) Suggested bucket: other Confidence: confirmed proposed_drop: none
possible_cover: none TLDR: When an agent advertises a command whose name starts with `model ` or `effort ` (such as
`model ` or `model pro`) and also advertises matching model/effort choices, Tab-completing that agent command leaves
Farhelm's model/effort choice menu open over the editor with nothing highlighted instead of closing it. Pressing Enter
still sends the agent command, while Up/Down are hijacked by the stray choice menu (and drop the Tab completion). When
no choice matches (such as `model x`), Tab saves the completed row as a kept menu pick before closing the menu, leaving
a stale lost pick if the view is recreated. Details: Two related defects in `DirectAgentView`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs`) stem from `slash::Completed::tail`
(`crates/gui/farhelm-gui/src/direct_agent/slash.rs:687-694`) carving out agent commands whose own name already matches
`Query::Choices` (`if choices(draft) && !choices(&self.spelled)`), while `slash_shown`, `follow_slash`, and
`complete_slash` do not:

1. In `complete_slash` (`view.rs:2851-2869`), Tab on `Entry::Agent { name: "model pro" }` or
   `Entry::Agent { name: "model " }` sets the editor text to `"/model pro "` or `"/model  "`, sets
   `self.slash.highlighted = Some("direct-agent-slash-command-model pro")`, sets
   `self.slash.completed = Some(Completed { .. })`, and calls `self.follow_slash(false, window, cx)`. Inside
   `follow_slash` (`view.rs:2677-2681`), `self.slash_shown(cx)` (`view.rs:2625-2642`) runs `slash::query(&text)`, which
   returns `Some(Query::Choices { command: Builtin::Model, filter })`. Because the agent advertises matching choices
   (for `"model "`, filter `""` matches every model choice), `entries` is non-empty, `wanted` is `true`, and
   `follow_slash` leaves the menu open showing Farhelm's choice rows — with `shown.highlighted == None` because
   `self.slash.highlighted` holds an agent command row ID (`-command-...`) that cannot match any `-choice-...` row. The
   same happens in `composer_changed` (`view.rs:2532-2542`) when an edit leaves a recalled `/model pro` prompt intact
   (e.g., typing space then Backspace). This contradicts `view.rs:2855-2857` (any non-builtin agent command's completion
   closes the menu) and leaves Up/Down hijacked by a stray choice menu (where moving with arrows clears a Tab
   `Completed` record at `view.rs:2346-2350`).
2. In `complete_slash` (`view.rs:2867-2868`), `self.keep_draft(cx)` is called _before_
   `self.follow_slash(false, window, cx)` (contrast `run_slash`'s `Run::Fill` at `view.rs:2760-2762`, which calls
   `follow_slash` first). For `Entry::Agent { name: "model x" }` when no choice matches `"x"`, `keep_draft` calls
   `kept_pick("/model x ", cx)` (`view.rs:2584-2590`), where `slash::query("/model x ")` is
   `Some(Query::Choices { .. })` and `self.slash.opened()` is still `true`, so `PromptDraft.pick` is saved as
   `Some("direct-agent-slash-command-model x")` right before `follow_slash` closes the menu without re-saving the draft.
   Switching sessions and back then restores a spurious `Slash::lost` (`view.rs:3870-3873`) for a menu that Tab itself
   closed.

How to verify: In `direct_agent/tests.rs`, extend `an_agent_command_named_like_a_choice_keeps_what_tab_completed` with
(a) `command("model pro", None)` (or `command("model ", None)`) alongside choice `pro` and assert `!h.menu_open()` after
Tab, and (b) `command("model x", None)` with `flash`/`pro`, remount after Tab, and check `view.lost_pick(cx)`.

Fix direction: Call `self.follow_slash(false, window, cx)` before `self.keep_draft(cx)` in `complete_slash`, and have
`slash_shown` return `None` (no choice menu) when an intact `self.slash.completed` already owns a `Query::Choices` draft
(`completed.intact(&text)` and `matches!(query, Query::Choices { .. })`).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-command-submission/f2` (finding), group `slash-command-submission`, findings log line 3
