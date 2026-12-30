# Direct-agent Copy table button gives no copy confirmation

Reviewed commit: 963a016e75e38de4c91df1b05dd4f034091fcb1d

## TLDR

Clicking **Copy table** on a table in a chat agent's reply copies the table to the clipboard without showing or
announcing any confirmation, unlike every other Copy button in the app, which now confirms in place with "✓ Copied".

## Details

Commit `963a016e75e38de4c91df1b05dd4f034091fcb1d` (#7310) added in-place "✓ Copied" confirmation to the shared
`copy_button` helper in `crates/gui/farhelm-gui/src/components/button.rs:1077-1097` and
`crates/gui/farhelm-gui/src/components/copy_button.rs:31-39` (`R-5AS7H`), covering all 10 `copy_button` call sites
alongside `CopyField` and `copy_button_then`.

The chat transcript's **Copy table** button at `crates/gui/farhelm-gui/src/direct_agent/view.rs:10588-10606` builds a
plain `Button::new` whose `on_click` handler calls `view.copy_table(table, cx)`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:10932-10949`). That handler writes the clipboard directly via
`components::write_clipboard` without updating any `CopyFeedback` or reserving width for `"✓ Copied"`. Because it builds
the TSV lazily from `self.cache` and guards on `!self.inert && self.links.is_drawn()`, it bypassed `copy_button` and was
missed by #7310.

To verify: open a directly integrated agent session containing a completed table and click **Copy table**; the clipboard
receives the TSV rows while the button label and accessible name stay "Copy table".

Fix: either add a lazy-copy confirmation helper on `Button` / `CopyFeedback` (reserving `"✓ Copied"` width and
triggering confirmation when `copy_table` succeeds, keyed by table id/generation) or store per-table `CopyFeedback` in
`DirectAgentView` and switch the button label and accessible name to `COPIED` with `reserve_label(COPIED)` for
`CopyField`'s confirmation window.

- **Suggested bucket**: `other` (UX consistency / missing copy confirmation on one button; no data loss or severe
  degradation).
- **Confidence**: confirmed (source inspection at `714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b`).
- **Possible cover**: none (`R-5AS7H` in `crates/gui/farhelm-gui/src/components/CONTRACT.md` specifies `copy_button`
  without an accepted omission for Copy table; `R-NZ6AQ` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
  covers table copy contents only).
- **Provenance**: trailing code review (`9fd21953..714c95a7`, `desktop-chrome-controls/l2`).
