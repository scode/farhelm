# Direct-agent transcript link scanning and disclosures have five hover, refusal, and performance bugs

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

Five bugs in direct-agent transcript links: link detection scans arbitrarily long lines without bounding URL matching or
UTF-16 counting; a refused remote loopback disclosure can reopen; late file-download/copy status updates are hidden
behind a click refusal; disclosure refusal behavior diverges from terminals (clamped-over-pointer and approval-card
layering); and scrolling or tail-following leaves disclosures pinned over scrolled-past rows.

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

### TranscriptLinks::place_disclosure reopens a refused remote loopback disclosure

Reviewer record `g20/f1` (finding); location: crates/gui/farhelm-gui/src/direct_agent/links.rs:334-366 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: After a click on a remote loopback link in a direct-agent transcript is refused because its destination
display was clipped or covered, the display immediately pops back open instead of staying suppressed until the pointer
moves to another link. **Details**: In `crates/gui/farhelm-gui/src/direct_agent/links.rs` lines 339-349
(`TranscriptLinks::place_disclosure`), `wanted` is computed as:

- `LinkTarget::File(link)` guarded by `self.file_ready(link, cx)` (which checks `self.refused.is_none()` at line 305)
- `LinkTarget::Web(url)` calling `self.hint(url, cx)` WITHOUT checking `self.refused.is_none()`. When
  `TranscriptLinks::released` (lines 714-720) refuses a click on a remote loopback web link, it sets
  `self.refused = Some((press.row, press.link))` and calls `cx.notify()`. Despite the field contract on `self.refused`
  (line 198: "The link a refusal was for: it gets no display and no new check until the pointer reaches another link")
  and the terminal counterpart in `crates/gui/farhelm-gui/src/terminal/attached.rs:2941-2943` (which filters `wanted` by
  `!self.refusal_waits_for_hover` for both file and web links), `place_disclosure` immediately computes
  `wanted = Some(...)` on the next draw because `self.press` was taken, sees the old disclosure layer closed by the
  press (`current == false`), and opens a brand new disclosure popover over the refused link. **How to verify**: Inspect
  `links.rs:339-366` and `links.rs:714-720`, or add a test that triggers a refused click on a remote loopback link and
  renders a frame while the pointer stays on the link — a new disclosure layer opens immediately. **Fix**: Filter
  `self.hover.as_ref()` by `self.refused.is_none()` before matching on `hover.target` in `place_disclosure`.
  **possible_cover**: none **proposed_drop**: none

Narrowed: the record's second half, that the open display ignored hint changes because `current` compared only the link,
was fixed when the transcript gained the Cmd-click tunnel (`place_disclosure` now compares the hint too, test
`an_open_display_takes_the_new_hint_when_the_tunnels_are_read_again`).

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

## Follow-up through f677bd92

A second click can open a previously refused tunnel. The larger tunnel preview can cover its own link and a card can
hide the reason a click was refused.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### An oversized ACP tunnel hover can hide the link and swallow the click

Reviewer `link/l15`, log line 67, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:568-582`

TLDR: In a short window a long remote link’s new tunnel hover can sit over the link. Clicking there does nothing and
gives no advice on making the destination readable.

Details: crates/gui/farhelm-gui/src/direct_agent/links.rs:483-494 opens a floating disclosure. Lines 568-582 keep it
open over a stationary pointer, and layers.rs:2477-2504 occludes the row. It never reaches
direct_agent/view.rs:2006-2025 to show the refusal. terminal/attached.rs:2267-2279,2995-3014 explicitly handles this
placement by withholding its panel so the link itself receives and refuses the press.

R-5V0FF (CONTRACT/terminal-links.md:72-73,291-295) calls for holdback, and direct_agent/CONTRACT.md R-99F5K:134-142
requires the terminal explanation. direct_agent/tests.rs:3019-3068 only changes the captured bounds, bypassing actual
occlusion. Reuse the terminal's holdback for the web hover and check a panel the layer manager has to place across its
own pointer.

Bucket other, confirmed source behavior for intersecting bounds, no unwanted open demonstrated.

possible_cover: direct_agent/INTERNALS.md R-NFHM0:248-251 explicitly keeps the hover rather than repeatedly closing and
reopening it, in the paragraph about file displays. That does not address the terminal’s holdback workaround or clearly
exempt tunnel displays. proposed_drop: false. Shared old behavior for shorter pre-tunnel ACP displays, expanded text
makes more placements affected.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 the trigger requires BOTH dimensions. At pointer (x,y) in a Mac content area
W by H, the anchor is at x+12 and y−4 to y+12 (direct_agent/links.rs:61-65,407-428). When the wrapped panel is wider
than W−x and taller than both y and H−y, it cannot flip above and is clamped over that pointer
(layers.rs:2788-2798,2815-2819). terminal/disclosure.rs:152-171,345-391 caps width at W−8 with wrapped target and hint,
no corresponding height cap. This can occur with a wide multiline address and the pointer near mid-height in a short
window. The floating wrapper blocks input (layers.rs:935-944,2571-2598), so the transcript row listener at
direct_agent/view.rs:2589-2609 never gets that press. The failure is missing guidance, not opening an unreadable link.

R-NFHM0 at direct_agent/INTERNALS.md:437-443 explicitly describes self-covering file displays.

R-5V0FF is in the program hyperlink section at CONTRACT/terminal-links.md:66-75,291-295. Treat this as a parity
discrepancy for ACP web offers under R-99F5K, not an independent claim about required file-display behavior. No specific
font/window combination measured. Mac minimum is 720 × 560 (bootstrap.rs:58,186), so the terminal unit fixture at
terminal/attached/tests.rs:5437-5477 using 520 × 300 is evidence of intended behavior only. At the actual minimum the
vertical condition at mid-height needs over 280 px, not the whole window height. A wrapped target inside the 4096-byte
cap and its hint can require that much room.

Confidence confirmed on the geometric conditional, likely on occurrence with actual text metrics.
direct_agent/tests.rs:3653-3674 at tip displaces the recorded bounds only.

### An approval card can hide the ACP link refusal it caused

Reviewer `link/l16`, log line 63, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:2742-2759,2955-2969`

TLDR: When a card overlaps a remote link’s hover, Cmd-click correctly opens nothing, but the explanation can be hidden
underneath that same card.

Details: crates/gui/farhelm-gui/src/direct_agent/links.rs:645-655,757-763,510-521 records a covered disclosure and
returns an inline status. direct_agent/view.rs:2742-2759,2955-2969 places that status near the top of the transcript
under all layers. approvals/region.rs:116-136 places an expanded card from the top of the terminal area plus a small
margin, over the transcript. A link outside its edge whose panel reaches under it can be clicked. The later card covers
the center of the inline line (layers.rs:2348-2359,2541), particularly in a narrow pane. The terminal addresses this by
temporarily raising the explanation (terminal/attached.rs:3151-3196, layers/CONTRACT.md:506-514 R-FV5SS).

R-99F5K (direct_agent/CONTRACT.md:140-142) promises a refusal with the terminal explanation, R-KJ5VF expects parity.
Share the raised slot and placeholder, lowering it when the hover reopens.

Check a genuinely overlapping approval card and visual ordering, not just the presence of an accessible label. Other,
likely, exact extent depends on window geometry.

possible_cover: terminal-specific slot text, but no acceptance of an unreadable explanation for ACP. proposed_drop:
false. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: With a single expanded card, no band/banner or pending tab
failures and ordinary turn header, session_pane.rs:990-1000 anchors the card to the terminal area.
approvals/region.rs:58,124-139,480-488,507-543 uses top +12 and centers a width min(660,pane width−24).
approvals/card.rs:42,160-199 paints a solid background over the header, origin, body and answers.
direct_agent/view.rs:394,2689-2705,3514-3526,3758-3778 insets the refusal 12 px each side and places it 4 px below the
single-line turn header. In a pane ≤684 px wide the horizontal bounds coincide. The message is capped at 54 px
(terminal/disclosure.rs:215-224). A card extending beyond that header plus 58 px covers the refusal text. A click below
the card on an offered link before its panel paints also suffices (direct_agent/links.rs:645-655,757-763), without
requiring any coincidental panel/card overlap. For a painted panel a link left of a centered card in a wider pane can
put its panel under the card. The deferred region sits above both page and ordinary popovers
(layers.rs:2431-2442,2628-2642). The terminal's test terminal/attached/tests.rs:4785-4829 explicitly checks ordering.
This is a conditional presentation failure, not a failure to block the click.

Confidence likely for complete obscuration, confirmed for lower paint order. A measured ACP frame would establish exact
coverage with a given font and card.

### A refused transcript link immediately reopens its tunnel panel under a stationary pointer

Reviewer `link/l25`, log line 79, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:345-378,757-763`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f, checked at f677bd92fbe8e8a2e05117c293808c31e9ce5f61

TLDR: After a click is refused because the destination is covered, a second click at the same spot can open it once the
cover goes away. In the terminal the refusal stands until the user moves the pointer.

Details: direct_agent/links.rs:615-629 marks the display pressed. A press outside the floating panel closes it
(layers.rs:2587-2598 at tip). A covered click stores refused (757-763), but the guard at 308-310,320-327 applies only to
file links. With the hover still on the link and the button now up, lines 345-401 replace the closed panel even if the
same link is refused, and 640-655,757-771 can then admit a fresh click if the coverage has cleared. Compare
terminal/attached.rs:2647-2654,2919-2936,2483-2502. The terminal explicitly suppresses redisplay and hence an immediate
repeat open until the pointer reaches a new cell.

R-KJ5VF (CONTRACT/global.md:49-50) requires parity for the same operation unless the GUI strictly requires a difference.
direct_agent/links.rs:199-200 also promises no new display for that refused link. Hold back the web panel until a fresh
hover, and check a repeat click after the cover leaves with the pointer stationary.

Bucket other, source-confirmed behavior difference, no bypass of the second click's visibility check or established
security effect. Caveat: a particular overlap with the inline refusal depends on geometry and is not needed for this
discrepancy.

possible_cover: R-99F5K (direct_agent/CONTRACT.md:205-217 at tip) requires visibility but does not expressly address
stationary retries. No explicit exception to parity. proposed_drop: false.
