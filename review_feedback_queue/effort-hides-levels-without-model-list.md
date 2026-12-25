# Without the model list, Effort offers only Default and does not say why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens New, picks Claude Code or Codex and wants a higher reasoning effort. If the model list has not arrived,
the Effort row holds a single button, Default. Nothing beside it says that the other levels are still loading, so the
agent looks as if it had none. Usually this lasts an instant. While another host is slow to answer it can last many
seconds, and after a failed read it stays until the user presses Retry on a line that speaks only of models.

## Details

`displayed_efforts` (`crates/gui/farhelm-gui/src/launcher/view/choices.rs:202-208`) passes
`self.catalog.as_deref().unwrap_or_default()` to `compatible_efforts` (`crates/farhelm-proto/src/launcher.rs:112-135`),
which takes the levels from the catalog. A missing catalog is therefore the same as an agent without levels, and
`effort_row` (`choices.rs:497-550`) draws Default alone. The catalog is read in order with other requests
(`crates/gui/farhelm-gui/src/operations.rs:820-827`), so an unanswered request to a slow host can hold it for up to 20
seconds. After a failure the line above the fields reads "Couldn't load model list".

To verify, draw the launcher with an agent chosen and no catalog. A fix shows "Loading…" beside Effort while the list is
out, and after a failure says that the levels come with the model list.

Confidence: confirmed from source. Suggested bucket: `other`: it is usually short, and the result is a session at the
default effort.

Related items: `effort-word-names-session-while-models-load.md` is the same missing list seen from the search box, and
`model-search-says-no-match-after-failed-list` from this review is about the Model field. No rule found accepts the bare
Default.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
