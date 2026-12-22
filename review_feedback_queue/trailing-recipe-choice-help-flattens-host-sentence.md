# Add host recipe-choice tooltip flattens HostSentence to plain String

Reviewed commit: f69dc6008c53e45914a6985bd166a3d41b6687d4

## TLDR

Hover help on recipe choices in Add host (Tensorlake sandbox) converts a `HostSentence` to a plain string before passing
it to `HoverHelp::tooltip`, stripping left-to-right direction isolation around the recipe name instead of drawing it
through the host-text element.

## Details

Bucket: `other` (contract/isolation violation on tooltip rendering; valid recipe names are currently restricted to
`[a-z][a-z0-9-]*` by `farhelm_proto::recipes::check_recipe_name` and `accessible_name()` still escapes control and BiDi
characters, so there is no established security route today, though planned free-form recipe display labels would widen
the exposure).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `tensorlake_add::recipe_choice_help` flattens `HostSentence` via `.accessible_name()`

Reviewer record `sandbox-create-flows/l1` (finding, log line 7); location:
`crates/gui/farhelm-gui/src/environment_ui.rs:216-222` and `crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:598`.

- Reviewed commit: `f69dc6008c53e45914a6985bd166a3d41b6687d4`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source analysis only. The pre-existing sibling unavailable branch at `hosts/add/tensorlake.rs:592` also uses
  `HoverHelp::tooltip(recipe.name.clone())`.

Commit `f69dc600` added `tensorlake_add::recipe_choice_help` (`environment_ui.rs:216-222`):

```rust
pub(crate) fn recipe_choice_help(recipe: &str) -> String {
    HostSentence::new("add-recipe-choice")
        .text("Create the sandbox from the recipe ")
        .host(&HostText::from_host(recipe))
        .accessible_name()
        .to_string()
}
```

and passed its result to `HoverHelp::tooltip(...)` in `hosts/add/tensorlake.rs:598`.

`HostSentence::accessible_name()` (`host_text.rs:19-33,796-816`) deliberately omits the `U+2066`/`U+2069` (LRI/PDI)
direction-isolation markers that are added only when drawing (`drawn_with_links()`), and `components/mod.rs:169-203`
requires hover help naming a host value to use `HoverHelp::sentence(HostSentence)` rather than flattening into
`HoverHelp::tooltip`. This violates `R-95RYK`, `R-V21EK`, and `R-N9C6S` in
`crates/gui/farhelm-gui/src/components/CONTRACT.md`.

Fix: Return `HostSentence` from `tensorlake_add::recipe_choice_help` and pass
`HoverHelp::sentence(tensorlake_add::recipe_choice_help(&recipe.name))` to `SelectOption::new`
(`components/select.rs:84` already accepts `HoverHelp`).

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `sandbox-create-flows/l1` (finding), group `sandbox-create-flows`, findings log line 7
