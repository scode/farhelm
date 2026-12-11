# Inert direct-agent view leaves the new-lines button focusable under the scrim and keeps link disclosures floating

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

When a direct-agent session's host becomes unreachable and the unavailable card covers the dimmed surface, Tab can still
focus the 'new lines' button hidden under the scrim, key capture stays active, and any hovered file or loopback
disclosure popup stays floating over the unavailable card.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Inert DirectAgentView leaves NEW_LINES_ID pill focusable under the scrim, keeps key context/capture, and does not clear link disclosures or selection

Reviewer record `g20/f9` (finding); location:
crates/gui/farhelm-gui/src/direct_agent/view.rs:656-672,2734-2736,2818-2843,2908-2914 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: high (focus can Tab behind the inert
scrim onto the new-lines pill, and open link disclosures remain floating over the unavailable card) **Confidence**:
confirmed **TLDR**: When a direct-agent session's host becomes unreachable and the unavailable card stands over the
dimmed surface, keyboard Tab can still focus the "↓ N new lines" button hidden beneath the scrim, and any hovered
file/loopback disclosure popup stays floating over the unavailable card. **Details**: Under `CONTRACT/session-view.md`
R-WHJ9X and `direct_agent/CONTRACT.md` R-CZFGC / `direct_agent/INTERNALS.md` R-40VYY, an inert surface draws dimmed and
inert under `chrome::inert_scrim` and holds no focus or interactive controls (compare
`terminal/attached.rs:735-755,2203-2242`). In `DirectAgentView`:

1. `render` (`view.rs:2818-2843`) builds `pill` (`NEW_LINES_ID`, an enabled `Button` tab stop) whenever `new_lines > 0`
   without gating on `!self.inert`, so keyboard Tab can enter the inert surface and land on the button behind
   `chrome::inert_scrim(cx)` (violating R-WHJ9X, R-40VYY, and R-8GH0R).
2. `set_inert(true)` (`view.rs:656-672`) only clears `self.paste = None`; it does not clear `self.selection` or
   `self.links` hover/press/disclosure, and `render` (`view.rs:2734-2736`) unconditionally calls
   `self.links.follow_hover(cx)` and `self.links.place_disclosure(pressing, window, cx)` even while
   `self.inert == true`, leaving any hovered file/loopback disclosure popover open above the scrim and unavailable card.
3. `render` (`view.rs:2908-2911`) unconditionally sets `.key_context(actions::DIRECT_AGENT_CONTEXT)` and
   `.capture_key_down(cx.listener(Self::key_down))` even when `self.inert == true`, whereas `AttachedTerminal::render`
   (`attached.rs:2225-2242`) strips the key context, key listener, and actions while inert. **How to verify**: Compare
   `direct_agent/view.rs:656-672,2734-2736,2818-2843,2908-2914` with `terminal/attached.rs:735-755,2203-2242`. **Fix**:
   Gate `pill` (`!self.inert && new_lines > 0`), `key_context`, `capture_key_down`, `follow_hover`, and
   `place_disclosure` on `!self.inert` (closing any open disclosure when going inert), and clear `self.selection` and
   `self.links` hover/press state in `set_inert(true)`. **possible_cover**: none **proposed_drop**: none

Narrowed: a link press pending when the view goes inert is now dropped, and a press while inert is ignored, since the
transcript's Cmd-click tunnel gave that press a tunnel action (test
`a_cmd_press_pending_when_the_view_goes_inert_opens_nothing`). The hover, the disclosure, the selection, the pill and
the key context remain.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f9` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 19
