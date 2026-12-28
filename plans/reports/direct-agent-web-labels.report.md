### What this was about

To open a remote picker from a Codex reply you had to expand the line, find the address and Cmd-click it. In both Codex
and Antigravity chats you can now hover over the label, check the destination and Cmd-click the label itself in the Mac
app. Hovering never visits the page, which matters for single-use links.

### Things you should know

A plain click after the preview appears opens the address on your computer. For a remote session's localhost link, the
Mac app names the host and port and offers a tunnel where possible. Once the preview appears, Cmd-click alone uses that
route and asks for consent if needed. A refused tunnel never falls back to your Mac. Linux still opens localhost on your
own machine without a remote-host warning.

Before the preview appears, a plain click and a Cmd-click both reveal just that occurrence’s address. Neither opens a
browser or starts a tunnel, even after the preview appears. Changing Cmd in a way that switches routes cancels the
click, even if you switch back. Selecting text and copying a table still copies what you see.

Right-click or Mac Control-click shows the destination and available commands. Copy link copies the full browser
address. If the full destination won't fit in the menu, only Copy link and a warning remain. If those don't fit, no
action is available. A menu waiting for the host check stays copy-only. Reopen it to see the available routes. An early
Enter acts once on the choice you made as soon as the menu appears. Dismissing the menu by clicking another link leaves
that link alone.

### Open questions and possible follow-ups

I recommend stopping here for links. Both chat integrations now share the terminal’s destination checks. The issues we
uncovered came from moving text and input arriving before the preview, both covered by rendered tests. For the broader
effort, take one step before planning more. Try a remote picker in everyday Mac use, including with VoiceOver. The Linux
tests exercise Mac routing and accessible names but cannot tell us how the spoken warning feels. The Antigravity guide
still describes the old gesture. The plan reserves that correction for the next docs refresh.

### The PRs

- [#7122](https://github.com/scode/farhelm/pull/7122/changes) lets you inspect and open a link from its label or reveal
  a single address.
- [#7125](https://github.com/scode/farhelm/pull/7125/changes) adds the link menu and explicit Copy link.

### Checks run, reused and skipped

All runtime runs used the test recorder and locked nextest on Linux with four slots and no retries.

- The initial 100 chat checks passed on `3c0d9543`. On `c9942713`, 1,263 of 1,266 GUI tests passed. Two assertions
  counted invisible direction markers and one fixture failed to pin a table heading. After correction all 26 focused
  cases passed on `83159586`, then all 1,269 selected chat, host-text and tunnel tests passed on `67d5c9db`, before
  later review fixes.
- On `3830b810`, 14 of 15 menu tests passed. A press on the same row could leave the menu up and reach the link
  underneath. After fixing dismissal and distinguishing partly visible prose from clipped table cells, all 18 focused
  cases passed on `dc5c4e8b`. With the final outside-press handling, `farhelm-gui --lib` passed all 1,484 selected chat,
  layer, menu, disclosure, tunnel and host-text tests on `b84f96af`, the same tree as `f85d654e`
  (`5f421fe2-d914-4951-b81d-7a73fd51d28b`). These include compact replies at normal and narrow widths, scrolling, early
  keys, focus return and clipboard ordering.
- After review corrections the same GUI selection passed on `8bc0441c` (1,484), `b5029353` (1,487), `df4d919a` (1,490),
  `a0e4069d` (1,493), `4ef26bce` (1,495) and `2161f593` (1,496). All 1,497 passed on `a7d6f96a`, the tree at `b66379ee`
  (run `b9b57c44-3763-4aa8-af74-8156d61aa198`). This includes the case where a file save ends just as the chat changes.
- Reran all 1,497 selected GUI tests after the wording changes. They passed on `a63e1f43` (run
  `7bcdec2d-a20b-4aa0-a9ce-485dce0ac14b`). I reused that result and the split sleep check for `00de9618` because only
  rustfmt line wrapping changed afterward.
- Reused all 149 grid-model tests on `c9942713` and 33 helm tunnel tests on `0a369b3f`. Those crates were unchanged
  afterward. The tests compare warning evidence and check one rewritten open at a fake native browser. No real picker or
  vendor session was needed.
- Formatting, whitespace, instructions, changelog, TODO and spec checks passed. The spec checker reported 370 warnings.
  Review found none requiring action on these changes. The warnings on relevant files concerned examples,
  cross-references and ordinary wording. The approved Mac wording exceeded the tunnel chapter's size limit by 421 bytes,
  so the chapter records a size allowance. The sleep checker hit its 64 MiB source limit. I verified the Rust file
  inventory and ran the unchanged checker on two subsets, including the shared module where needed. All 335 delays had
  explanations. Skipped unrelated suites and release screenshots because this changes chat link interaction.

### Review gate

Independent Opus reviews caught missing gesture tests, outside presses reaching the reply, and menus closing too early
on partly visible text. Those cases now have regression tests. The whole stack went through spec review and the fixes
through independent delta reviews. The last review was clean at `b66379ee`. Corrections included keeping a refusal
visible through repeated clicks, closing a withdrawn preview, and stopping a drag from copying text that changed before
repaint. Correcting another reply leaves a valid menu choice or selection intact. A file result still appears in the
visible chat. The wording review led to three changes, verified locally. Copy link and Tunnel and open have clearer
help. The menu labels the click instructions “Clicking the link in chat” so the full warning stays visible without
suggesting that modifiers change a menu choice.
