# Direct-agent view never renders tunnel read or close failure notices

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

In a remote directly integrated agent session, if reading open tunnels fails or closing a tunnel fails and the tunnel
popover closes, no error notice is shown below the top row — the failure is silently hidden.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### DirectAgentView never renders tunnels::notice_line, hiding tunnel read and close failures

Reviewer record `g20/f8` (finding); location: crates/gui/farhelm-gui/src/direct_agent/view.rs:2738-2748,2940-2967
(commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: high (tunnel read and close failures
are silently invisible whenever the tunnel list popover is not open, violating R-14Z7Z and R-0GZCQ) **Confidence**:
confirmed **TLDR**: In a remote direct-agent session, if reading open tunnels fails or closing a tunnel fails and the
tunnel list closes, no error notice is shown below the top row — the failure is silently hidden. **Details**:
`DirectAgentView` owns the session's `tunnels: Entity<Tunnels>` (`view.rs:512`), shares it with shell tabs via
`terminal::set`, and exposes `tunnel_pill()` to the session top row (`view.rs:753-760`).
`CONTRACT/open-url-and-tunnels.md` R-14Z7Z requires: "Tunnel read and close failures show in a dismissible notice below
the top row, even with no pill; refreshing the list does not dismiss a close failure." In
`terminal/attached.rs:2195,2204-2215`, `AttachedTerminal::render` calls
`tunnels::notice_line(&self.tunnels, window, cx)` and stacks it at the top of the pane below the top row.
`DirectAgentView::render` (`view.rs:2738-2748,2940-2967`) only renders `self.links.message(cx)` and NEVER calls
`tunnels::notice_line`, so any `read_error` (such as a failed `GET /api/sessions/{id}/tunnels` on open or loopback
hover) or tunnel close failure after closing the tunnel list popover is never shown to the user while viewing the Agent
tab. This violates `CONTRACT/open-url-and-tunnels.md` R-14Z7Z, `CONTRACT/global.md` R-0GZCQ, and
`direct_agent/CONTRACT.md` R-CZFGC. **How to verify**: Search `crates/gui/farhelm-gui/src/direct_agent/view.rs` for
`notice_line` (0 matches) and compare with `crates/gui/farhelm-gui/src/terminal/attached.rs:2195,2204-2215`. **Fix**:
Call `tunnels::notice_line(&self.tunnels, window, cx)` in `DirectAgentView::render` (when `!self.inert`) and stack it
with `link_message` at the top of the transcript container (outside the transcript's mouse/selection handlers, like
`attached.rs:2204-2215`). **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f8` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 18
