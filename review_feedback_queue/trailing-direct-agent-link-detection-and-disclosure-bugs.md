# Direct-agent transcript link scanning and disclosures have five hover, refusal, and performance bugs

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

Five bugs in direct-agent transcript links: link detection scans arbitrarily long lines without bounding URL matching or
UTF-16 counting; a refused remote loopback disclosure can reopen and ignores hint changes; late file-download/copy
status updates are hidden behind a click refusal; disclosure refusal behavior diverges from terminals
(clamped-over-pointer and approval-card layering); and scrolling or tail-following leaves disclosures pinned over
scrolled-past rows.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### text_links scans arbitrarily long transcript lines without bounding web-URL recognition or UTF-16 length counting

Reviewer record `g19/f2` (finding); location: crates/gui/farhelm-grid-model/src/paths.rs:161-179 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other (UI performance degradation on
long single-line replies/tool output; not security or data loss) **Confidence**: confirmed (established directly from
source; corroborated by `g21`) **TLDR**: On a directly integrated agent's transcript, a very long single line (such as
minified JSON/JS or a long unsplit output line) causes the app to regex-scan and URL-parse the entire line on every
redraw and every streaming delta instead of bounding linkification like the terminal does. **Details**:

- In `crates/gui/farhelm-grid-model/src/paths.rs:161-167`, `text_links(text)` guards `path_tokens(text)` with
  `if text.encode_utf16().count() > MAX_TEXT_UNITS` (8192), but calls `crate::links::text_web_ranges(text)`
  (`crates/gui/farhelm-grid-model/src/links.rs:143-148`) unconditionally on the full string.
- Unlike `GridModel::row_links` (which restricts `URLS.find_iter` to `url_window`'s ±2048 UTF-16 unit window around one
  row in `links.rs:530-577`), `text_links` has no cell rows and imposes no length bound on `text_web_ranges`. Every
  regex match also calls `host_prefixed` (`Url::parse`, two `to_lowercase()` allocations, and `format!`).
- Additionally, `text.encode_utf16().count() > MAX_TEXT_UNITS` walks the entire string instead of short-circuiting with
  `.take(MAX_TEXT_UNITS + 1).count() > MAX_TEXT_UNITS`.
- `DirectAgentView` is intentionally uncached (`R-WZMRH`) and calls `links::linked` -> `text_links` during rendering
  (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1876`) on every visible transcript row. Cross-group confirmation
  from `g21` shows `transcript.rs` does not bound single-line lengths (`MAX_ITEM_BYTES` is 2 MiB, and even larger for
  the newest item) and `RowCache` misses on every streaming delta to a growing unwrapped line, turning a streaming long
  unwrapped line into quadratic O(N^2) regex/UTF-16 scanning across deltas as well as full re-scans on every frame
  (cursor blink, typing, hover, scroll).
- Note also `crates/gui/farhelm-grid-model/CONTRACT.md` `R-1A6GH` states "A logical line over 8192 UTF-16 units ... is
  not linkified", while `R-NGDBY` (added in commit `25e286d63`) only states "a line past the length limit offers no
  paths".
- **How to verify**: Read `crates/gui/farhelm-grid-model/src/paths.rs:161-179`,
  `crates/gui/farhelm-grid-model/src/links.rs:143-148`, and `crates/gui/farhelm-gui/src/direct_agent/view.rs:1869-1906`.
- **Fix**: Short-circuit the UTF-16 count (`text.encode_utf16().take(MAX_TEXT_UNITS + 1).count() > MAX_TEXT_UNITS`),
  skip both `text_web_ranges` and `path_tokens` (or cap `text_web_ranges` consistently with `R-1A6GH`) when a line
  exceeds `MAX_TEXT_UNITS`, and align `R-NGDBY` and
  `tests/paths.rs::a_line_of_plain_text_offers_web_addresses_and_paths_in_order` to assert an over-long line with a web
  URL also returns empty. **possible_cover**: none (R-S4PS3 accepts DoS from a malicious/broken host, not ordinary
  minified files or long single-line tool output from a normal agent) **proposed_drop**: none **Revision note
  (Turn 3)**: Added `g21` cross-group corroboration that `transcript.rs` does not bound single-line lengths and
  `RowCache` misses on every streaming delta to a growing unwrapped line, causing quadratic O(N^2) scanning across
  deltas.

### TranscriptLinks::place_disclosure reopens a refused remote loopback disclosure and ignores hint changes

Reviewer record `g20/f1` (finding); location: crates/gui/farhelm-gui/src/direct_agent/links.rs:334-366 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: After a click on a remote loopback link in a direct-agent transcript is refused because its destination
display was clipped or covered, the display immediately pops back open instead of staying suppressed until the pointer
moves to another link. Also, if the host's display name changes while hovering a remote loopback link, the open display
is not refreshed with the updated hint. **Details**: In `crates/gui/farhelm-gui/src/direct_agent/links.rs` lines 339-349
(`TranscriptLinks::place_disclosure`), `wanted` is computed as:

- `LinkTarget::File(link)` guarded by `self.file_ready(link, cx)` (which checks `self.refused.is_none()` at line 305)
- `LinkTarget::Web(url)` calling `self.hint(url, cx)` WITHOUT checking `self.refused.is_none()`. When
  `TranscriptLinks::released` (lines 714-720) refuses a click on a remote loopback web link, it sets
  `self.refused = Some((press.row, press.link))` and calls `cx.notify()`. Despite the field contract on `self.refused`
  (line 198: "The link a refusal was for: it gets no display and no new check until the pointer reaches another link")
  and the terminal counterpart in `crates/gui/farhelm-gui/src/terminal/attached.rs:2941-2943` (which filters `wanted` by
  `!self.refusal_waits_for_hover` for both file and web links), `place_disclosure` immediately computes
  `wanted = Some(...)` on the next draw because `self.press` was taken, sees the old disclosure layer closed by the
  press (`current == false`), and opens a brand new disclosure popover over the refused link. Additionally, `current` at
  lines 358-365 only compares `wanted.as_ref().map(|(link, _, _)| link) == Some(&shown.link)` and ignores `hint`, unlike
  `attached.rs:2960` which compares `(link, hint)` so a host-name change updates the open disclosure. **How to verify**:
  Inspect `links.rs:339-366` and `links.rs:714-720`, or add a test that triggers a refused click on a remote loopback
  link and renders a frame while the pointer stays on the link — a new disclosure layer opens immediately. **Fix**:
  Filter `self.hover.as_ref()` by `self.refused.is_none()` before matching on `hover.target` in `place_disclosure`, and
  include `hint` in the `current` equality check
  (`wanted.as_ref().map(|(link, _, hint)| (link, hint)) == Some((&shown.link, &shown.hint))`). **possible_cover**: none
  **proposed_drop**: none

### TranscriptLinks does not subscribe to FileLinks StatusShown, hiding late download/copy results behind a click refusal

Reviewer record `g20/f2` (finding); location: crates/gui/farhelm-gui/src/direct_agent/links.rs:219,514-523 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If a file download or contents copy started in a direct-agent session finishes or fails while a refused-click
explanation is showing at the top of the transcript, the download/copy status or failure is hidden behind the stale
refusal message and disappears on the next click. **Details**: In
`crates/gui/farhelm-gui/src/direct_agent/links.rs:219`, `TranscriptLinks::new` only registers
`cx.observe(&files, |_, _, cx| cx.notify())` and never subscribes to `crate::terminal::files::StatusShown` (unlike
`crates/gui/farhelm-gui/src/terminal/attached.rs:619-621,3252-3260`, where `file_status_shown` clears `self.refusal`
whenever `FileLinks` emits `StatusShown`). In `TranscriptLinks::message` (`links.rs:514-523`), `Some(text)` on
`self.refusal` unconditionally shadows `self.files.read(cx).status_line(cx)`. Thus if an in-flight download or clipboard
copy completes or fails after a refused link click set `self.refusal`, the user never sees the completion or failure
(violating `CONTRACT/file-links.md` R-9XT34, R-NY7J3, `CONTRACT/global.md` R-0GZCQ, and `CONTRACT/direct-agents.md`
R-Z6HX9), and the next press clears both `self.refusal` and `files`'s failure status (`links.rs:621-624`). Additionally,
when a web-link refusal is set (`links.rs:714-720`), `self.files` status is not cleared (unlike `attached.rs:2652`).
**How to verify**: Inspect `links.rs:217-235,514-523,714-720` and compare with
`terminal/attached.rs:618-621,2652,3252-3260`. **Fix**: Subscribe to `files::StatusShown` on `self.files` in
`TranscriptLinks::new` and clear `self.refusal` (and `self.refused`) when a new file status is shown; also call
`self.files.update(cx, |files, cx| files.clear_status(cx))` when setting a web-link refusal. **possible_cover**: none
**proposed_drop**: none

### Direct-agent transcript link disclosures diverge from terminal refusal rules (clamped-over-pointer not held back; refusal not raised above approval cards)

Reviewer record `g20/f3` (finding); location: crates/gui/farhelm-gui/src/direct_agent/links.rs:514-523,559-574;
crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:247-249 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: In a small window, a file or remote-loopback hover panel in a direct-agent transcript can sit directly over
the pointer so clicking silently dismisses the panel instead of explaining how to enlarge the window; and when an
approval card covers a disclosure, the refused-click explanation is drawn inside the transcript pane where the approval
card can cover it too. **Details**: `CONTRACT/direct-agents.md` R-Z6HX9 promises: "A file path is checked on the
session's host and disclosed, clicked, refused, saved and copied exactly as a printed path in a terminal is." Two
terminal refusal mechanisms are missing in `direct_agent/links.rs`:

1. **Oversized/clamped disclosure over the pointer**: `CONTRACT/terminal-links.md` R-5V0FF, `CONTRACT/file-links.md`
   R-FAJVX, and `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` R-8CCXS require holding back a link display that the
   layer clamp pushes back over the resting pointer, so a click on the link produces the "not visible" refusal advising
   the user to enlarge the window (implemented in `terminal/attached.rs:3013-3021`). Instead,
   `direct_agent/links.rs:559-574` (`TranscriptLinks::left`) deliberately keeps the hover and disclosure open when
   `panel.bounds.contains(&pointer)`, and `direct_agent/INTERNALS.md` R-NFHM0 (lines 247-249) documents this divergence
   without raising the conflict with the governing product rules (violating `INTERNALS.md` R-STXSN).
2. **Refusal hidden behind approval cards**: `crates/gui/farhelm-gui/src/layers/CONTRACT.md` R-FV5SS and R-2B4KQ raise a
   terminal's refused-click explanation above the approval region via `layers::show_terminal_refusal` (implemented in
   `terminal/attached.rs:3160-3235`), so when an approval card covers a link disclosure (R-M5XPE / R-7RPY1 / R-FAJVX),
   the user can still read why the click was refused. `direct_agent/links.rs:514-523` (`TranscriptLinks::message`) draws
   `self.refusal` only in-pane via `disclosure::message_line`, never raising it above approval cards. **How to verify**:
   Compare `direct_agent/links.rs:514-523,559-574` and `direct_agent/INTERNALS.md:247-249` against
   `terminal/attached.rs:3013-3021,3160-3235`, `CONTRACT/direct-agents.md` R-Z6HX9, `CONTRACT/file-links.md` R-FAJVX,
   `CONTRACT/terminal-links.md` R-5V0FF, and `layers/CONTRACT.md` R-FV5SS. **Fix**: Either match `AttachedTerminal`'s
   held-back-over-pointer detection (`display_covers_pointer`) and raised refusal pill (`layers::show_terminal_refusal`)
   in `TranscriptLinks`, or surface the intentional divergence in the product spec (`CONTRACT/direct-agents.md` R-Z6HX9
   / `CONTRACT/file-links.md` R-FAJVX) with maintainer approval. **possible_cover**: none **proposed_drop**: none

### TranscriptLinks does not re-probe hover on scroll or streaming tail-follow, leaving link disclosures pinned over scrolled-past rows

Reviewer record `g20/f17` (finding); location: crates/gui/farhelm-gui/src/direct_agent/links.rs:254-275;
crates/gui/farhelm-gui/src/direct_agent/view.rs:2756-2798 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If you hover over a file path or remote localhost link in a direct-agent transcript and then scroll with the
mouse wheel (or new streaming output auto-scrolls the transcript past your pointer), the floating hover panel stays
pinned on screen over unrelated lines until you move the pointer. **Details**: In `DirectAgentView::render`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:2756-2798`), the transcript scroller registers `on_mouse_move` and
`on_hover`, but has no `on_scroll` handler and no post-paint hover re-probe (unlike `AttachedTerminal::render` at
`terminal/attached.rs:2155-2158`, which re-probes `window.mouse_position()` after layout/scroll). Meanwhile,
`TranscriptLinks::drawn` (`crates/gui/farhelm-gui/src/direct_agent/links.rs:254-275`) only checks whether
`self.rows[hover.row]` still contains `(hover.link, hover.target)`, NOT whether `rows[hover.row].probe.link_at(pointer)`
still covers the resting pointer. When wheel scrolling or streaming tail-follow (`follow_tail`) moves `hover.row` away
from the pointer (even completely off-screen), `self.hover` remains set and `place_disclosure` keeps the floating
disclosure popover open at the old pointer position over different rows until the pointer next moves. (Note: a click at
the resting pointer does not mis-activate the scrolled-away link because `capture_press` checks
`self.link_at(hover.row, position)` at mouse-down.) **How to verify**: Inspect `links.rs:254-275` and
`view.rs:2733-2798`: nothing clears or re-evaluates `self.hover` when `self.scroll.offset()` changes. **Fix**: Re-probe
`self.links` against the resting pointer position after scroll/paint (or clear `self.hover` when
`self.scroll.offset().y` changes from the offset recorded when the hover started) so a scrolled-away link drops its
underline and disclosure. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g19/f2` (finding, verified), group `g19-gui-helm-client-and-grid-model`, findings log line 10
- `g20/f1` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 2
- `g20/f2` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 3
- `g20/f3` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 4
- `g20/f17` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 31
