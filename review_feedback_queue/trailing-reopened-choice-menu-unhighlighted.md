# Reopening the choice menu over a withdrawn Tab-completed choice-named agent command leaves nothing highlighted

Reviewed commit: 8f45b9af6dbc82956784727764875c8f817c4d1d

## TLDR

When you Tab-complete an agent command whose name looks like a Farhelm setting choice (such as `/model p` or
`/model pro`), the agent then withdraws that command, and you edit after it so Farhelm's choice menu opens, the menu
opens with no choice highlighted at all. Pressing Tab moves focus out of the editor instead of completing a choice, and
pressing Enter on a non-exact filter (like `/model p `) refuses the command instead of selecting the matching choice the
menu is showing.

## Details

Bucket: `high` (uncertain `high`/`other`; recorded in the higher bucket per the unattended trailing-review rule). What
the bucket rests on: breaks highlighting, Tab completion, and Enter on non-exact filters in the reopened choice-menu
recovery flow added by `#5649`. What would move it to `other`: if withdrawing a choice-named agent command mid-draft is
considered rare enough not to count as material UX degradation.

From the trailing review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `composer_changed` unconditionally assigns `completed.row_id()` to `highlighted` even when a `Query::Choices` menu opens

Reviewer record `slash-menu-guards-and-focus/l2` (finding, log line 7); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3338-3342` (at tip `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `8f45b9af6dbc82956784727764875c8f817c4d1d` (still present at
  `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `high` (borderline `high`/`other`)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `#5649` (`8f45b9af`), once the agent withdraws a Tab-completed agent command named like a choice query (such as
`model pro` or `model p`), `Completed::keeps_menu_closed` (`slash.rs:1126-1129`) returns `false` because
`self.run(draft, meta)` is `None`, while `self.intact(draft)` remains `true` (`slash.rs:1107-1119`), so
`self.slash.completed` stays populated.

When the user edits after the name (such as typing a space or pressing Backspace over Tab's space),
`DirectAgentView::composer_changed` (`view.rs:3323-3348`) calls `self.follow_slash(true, window, cx)`, opening the
`Query::Choices` menu listing Farhelm's matching choices. Immediately afterward, lines `3338-3342` execute
unconditionally for any open menu:

```rust
if self.slash.is_open(window, cx)
    && let Some(completed) = &self.slash.completed
{
    self.slash.highlighted = Some(completed.row_id());
}
```

`completed.row_id()` returns `direct-agent-slash-command-<name>` (an `Entry::Agent` row ID), which never matches any
`Entry::Choice` row (`direct-agent-slash-choice-<id>`) in a `Query::Choices` menu. In `DirectAgentView::slash_shown`
(`view.rs:3447-3452`), `self.slash.highlighted` is `Some(agent_row_id)`, so `entries.iter().position(...)` returns
`None` instead of falling back to `default_highlight`.

Consequences:

1. The opened choice menu has no highlighted row (`shown.selected() == None`), violating `R-51AQN` / `R-QHC43`.
2. Plain Tab enters `complete_slash` (`view.rs:3832`), sees `shown.selected() == None`, returns `false`, and moves focus
   out of the editor instead of completing a choice.
3. For any choice-like agent command whose filter is a prefix/substring rather than an exact choice ID (for example,
   agent command `model p` beside choice `pro`, or `model ` beside choices `flash` and `pro`), Enter sees
   `selected == None`, falls through to `slash::typed` (`view.rs:2582`), and fails with `NoChoice` ("This agent offers
   no model called p") or a `Fill` no-op instead of selecting the listed choice.
4. `a_withdrawn_agent_command_named_like_a_choice_lets_the_menu_show_the_choice` (`tests.rs:13880`) missed this because
   it used an exact choice ID (`model pro` matching `pro`, which `slash::typed` accepts with `selected == None`) and
   never asserted `h.highlighted()`.

How to verify: in `a_withdrawn_agent_command_named_like_a_choice_lets_the_menu_show_the_choice`, assert
`h.highlighted()` right after `h.type_in(" ")` (it is `None` instead of `Some(Entry::Choice { id: "pro", .. })`), or
test with agent command `model p` beside choice `pro` and press Tab or Enter after withdrawal + space.

Fix: in `composer_changed` (`view.rs:3338-3342`), only assign `self.slash.highlighted = Some(completed.row_id())` when
the draft's query is `Query::Commands` (not `Query::Choices`), because an agent command row only exists in a command
menu. Add assertions on `h.highlighted()` and Tab/prefix-filter Enter behavior to the test.

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-guards-and-focus/l2` (finding), group `slash-menu-guards-and-focus`, findings log line 7
