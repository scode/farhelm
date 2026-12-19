# Split-body page_pane collapses its scrollable body viewport to 0 px in short windows during whole-card scroll

Reviewed commit: 49ba9d6db376c5947d4feef1f73eb8899466668d

## TLDR

When a window is forced shorter than the minimum window size so Host settings (or Settings) falls back to whole-card
scrolling (`R-FDMZZ` / `R-GN61V`), the section's scrollable body collapses to 0 px underneath its fixed 58 px heading
band, leaving its controls invisible and unreachable even after scrolling the card.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Split-body page_pane collapses its scrollable body viewport to 0px in a short window when DialogFrame falls back to whole-card scroll

Reviewer record `host-settings-sidebar/l4` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/settings/frame.rs:242`.

- Reviewed commit:
  `49ba9d6db376c5947d4feef1f73eb8899466668d (and 27bc0c52380cb4f05a264056c4a142ffaeffef0d; still present at 9236782a9d43bff28bef935e336314d2cd6887aa)`
- Suggested bucket: other (only reachable below `MIN_WINDOW_SIZE` 720x560, e.g. tiling WM ignoring min-size hints,
  though it directly breaks the short-window whole-card-scroll fallback newly promised in R-FDMZZ).
- Confidence: confirmed (established directly from layout code in `components/dialog.rs:58,514-540`,
  `settings/frame.rs:235-270,509-519`, and `hosts/settings.rs:1428-1489`).
- `proposed_drop`: none
- `possible_cover`: none

- In #5689 and #5692, `HostSettingsDialog` switched from an ordinary scrolling `DialogFrame` body to
  `.fixed_height(px(600.)).split_body()` (`crates/gui/farhelm-gui/src/hosts/settings.rs:1487-1489`) using the newly
  shared `settings::frame::page_pane` (`crates/gui/farhelm-gui/src/settings/frame.rs:235-270`), and #5692 updated
  R-FDMZZ (`CONTRACT/hosts-connection.md:119-121,546-547`) to promise: "and a window too short for the frame scrolls the
  whole card (R-GN61V)."
- In `DialogFrame::render` (`crates/gui/farhelm-gui/src/components/dialog.rs:514-540`), the `split_body` wrapper
  (`host-settings-panes`) receives `.flex_shrink_1().flex_grow(1.).min_h(px(BODY_MIN_HEIGHT))` where
  `BODY_MIN_HEIGHT = 36.` (`dialog.rs:58`) — designed as a three-line floor for a non-split scrolling body
  (`components/tests/dialog.rs:73-105`).
- Inside `host-settings-panes`, `frame::page_pane` (`settings/frame.rs:242-269`) stacks `heading` (`heading_band`,
  `settings/frame.rs:509-519`, which has `.flex_none()`, `pt(14.) + pb(12.)` plus a `32.` tile = `58px` tall) above
  `viewport` (`host-settings-body`, which has `.flex_1().min_h_0().overflow_y_scroll()`).
- Because `BODY_MIN_HEIGHT` (`36px`) is smaller than `heading_band` (`58px`) and `viewport` has `min_h_0()` with no
  minimum floor of its own, whenever the window height leaves less than `58px` for `host-settings-panes` (e.g., a short
  viewport under ~240px, or under ~310px when Credential outcome notices are shown — the exact short-window regime where
  `DialogFrame`'s whole-card scroll triggers), `host-settings-panes` shrinks down to `36px` while `heading_band` takes
  `58px`, collapsing `host-settings-body` to `0px` height (same applies to `SettingsDialog`, which shares
  `split_body()` + `page_pane`).
- Note on reachability: `R-A373P` sets `MIN_WINDOW_SIZE = 720 x 560` (`bootstrap.rs:58`), where `host-settings-body`
  still has >= ~160px even with maximum notices, so this only manifests when a window manager or test forces a height
  shorter than the minimum window size — which is however the exact scenario `R-FDMZZ` and `R-GN61V` claim to handle via
  whole-card scrolling.
- How to verify: Add a GPUI test (parallel to
  `components/tests/dialog.rs::a_frame_too_tall_for_the_window_scrolls_as_a_whole`) resizing the window to `(720, 200)`
  with `HostSettingsDialog` open and inspecting `bounds(cx, "host-settings-body").size.height` — it collapses to `0px`
  instead of keeping the `36px` three-line floor.
- Fix: Give `page_pane`'s `viewport` (or `DialogFrame::split_body`'s outer panes wrapper, e.g. via a caller-supplied
  body min-height or `.min_h(px(36.))` on `viewport` plus `min_h` on `page_pane`/`panes` so `panes` cannot shrink below
  `heading + 36px`) a floor so the scrollable content keeps its three-line floor when the whole card scrolls.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-settings-sidebar/l4` (finding), group `host-settings-sidebar`, findings log line 10
