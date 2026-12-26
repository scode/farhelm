### What this was about

The recipe editor said restarting Claude Code or Codex would apply an endpoint edit. On an existing sandbox or
container, even a new session could still use the old endpoint and token. Both hints now tell you to reconnect using
Retry in the host menu before starting or restarting the session. This includes removing an endpoint.

### Things you should know

As agreed in triage, saving the recipe still leaves delivery until the next connection. Running processes keep their
original settings. Ordinary SSH host settings have a separate delivery path and their help is unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#6872](https://github.com/scode/farhelm/pull/6872/changes) corrects the two hints in the recipe editor.

### Checks run, reused and skipped

- All 120 recipe tests passed before and after the wording review changes, including both rendered hints. Linux x86-64,
  four slots, no retries, `cargo nextest run --locked -p farhelm-gui -E 'test(/settings::recipe/)'`,
  07437e53-b501-4685-bfdd-1444c57572e6, 3a8b2ae8-4afe-4dd8-9d3e-256da68867c2 and 028241d8-0a89-4f50-aa24-5a1c5feb3efc.
- `python3 scripts/check-gui-goldens.py --scene '*recipe-editor*'` reported four expected differences
  (88293b7f-3b3e-4c5b-a9fd-ac1eda586ebd). Both full `--update` runs rendered 820 pictures
  (8af1724c-e21f-4d20-b8ea-2f719ec08418 and a68747b7-8e65-4f4b-8c78-5bf80bd57983). Only the middle and end of the recipe
  editor shifted in both themes. Inspected and updated those four references.
- GUI Clippy, Rust formatting, test delay, instruction, spec structure and changelog checks passed with existing
  warnings. The archive fails dprint on older entries. The new entry, index and active ledger passed separately.
- Reused Clippy from 38630e4c for unchanged logic after text, test literal and reference edits. The final tests and
  screenshots cover b070cc4f, with only screenshot hashes updated afterwards. Skipped live connections and vendor calls
  because credential delivery did not change.

### Review gate

Opus High caught that waiting could leave a healthy host on the old endpoint indefinitely and that the advice only
applies to existing environments. Both hints now name Retry and qualify which environments need it. Gemini 4 Neon High
recommended naming Hosts and explaining which sessions use the setting even on a new recipe. Both suggestions are in the
PR. Spec review deferred to landing (#6855).
