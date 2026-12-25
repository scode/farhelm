# In a terminal, a second click on a refused file link shows nothing

Reviewed commit: affc0f2aa40ec2f016bef5e6e69967426ef97296

## TLDR

In a terminal session, the user clicks a file link whose preview is partly covered or cut off, and Farhelm explains why
it won't download. If they click again without moving the pointer, the explanation disappears and nothing happens, so
the link looks broken. Moving the pointer a little brings it back to life.

## Details

Bucket: `other`. Nothing is transferred or lost, and moving the pointer recovers it. The same problem in chat sessions
was `other` too.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered. The same problem in chat sessions was
`trailing-direct-agent-second-click-refused-file-silent.md`, which is fixed (its entry is in
`TRIAGE_OUTCOMES_ARCHIVE.md`). That outcome named only the chat's code. The plan `link-preview-refusal-advice` changes
refused web links and leaves file links as they are. No accepted gap, TODO.md entry or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:2890` (`link_released`)

When `FileLinks::clicked` refuses the first click, `link_released` calls `refuse` (2974). That shows the explanation and
holds the preview back until the pointer reaches another cell (`refusal_waits_for_hover`). It doesn't set
`held_back_file`, which only a preview drawn over its own pointer sets (2549). The next frame drops the preview
(`place_disclosure`, 3276).

The second press takes the explanation away, as every press does. It then finds neither a held-back file nor a preview
(4205-4215), so the release returns early with nothing to say (2928).

Two neighbors behave better. A file preview held back because it covered its own pointer explains itself again on a
click, and so does a refused web link.

What the rules say: R-FAJVX (`CONTRACT/file-links.md`) wants a click refused with an explanation when the preview was
painted but is clipped or covered. For web links, R-7RPY1 (`CONTRACT/terminal-links.md`) includes the repeat click. For
chat sessions R-NFHM0 does so for files as well. No rule was found that says it for files in a terminal.

Verify: extend `a_click_whose_file_details_are_not_fully_visible_is_refused` (`terminal/files/tests.rs`) with a second
click at the same place, and expect the same words.

Fix: when a file click is refused, set `held_back_file` for that link beside the call to `refuse`, and keep the first
refusal's reason so the repeat shows the same words. The chat does this now (`direct_agent/links.rs`), and
`FileLinks::clicked` already returns the reason. `held_back_file` also ends the hold when output replaces the link,
which should be right here too, but needs a look.

Confidence: confirmed from source; not executed.

Possible cover: R-M5XPE says a click before the preview is presented does nothing. On the second click no preview is
open, so a strict reading allows the silence. The rule is about a preview that hasn't appeared yet, not one that Farhelm
put away after refusing.
