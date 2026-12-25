# Replacing a token or sending a test alert holds up every other Settings change

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Replace a saved token while one of its hosts is slow, then go to Appearance and pick Dark. Dark is marked as chosen and
the window stays light. Pick again, or flip a switch on another page, and Farhelm says "Not saved: another change was
already saving. Try again." Nothing connects this to the token on the page the user left. Pages that load their values
stay unread, and a launch or rename waits too. After up to 20 seconds the first change applies by itself and the refused
ones were never made. Sending a test alert to a slow ntfy server does the same for up to 5 seconds.

## Details

The helm runs one ordered command at a time per window (`crates/farhelm-helm/src/ui_channel.rs`, `run`). ntfy's Send
test uses `operations::send` (`crates/gui/farhelm-gui/src/settings/ntfy.rs:944-945`), which is always ordered
(`crates/gui/farhelm-gui/src/operations.rs:742-751`). A credential save is `Work::Save`
(`crates/gui/farhelm-gui/src/settings/credentials/editor.rs:220-227`), which is ordered too
(`crates/gui/farhelm-gui/src/operations.rs:266`). Settings' reads (`crates/gui/farhelm-gui/src/operations.rs:820-827`)
and preference saves use the same lane.

The replacement's reply is bounded at 20 seconds (`R-VGMBW`), Send test at 5 (`crates/farhelm-helm/src/ntfy.rs:42`). A
second preference change meets the first one's key and gets `Refused::WORDS`
(`crates/gui/farhelm-gui/src/settings/refused.rs:37`). A switch with a save waiting has no busy look of its own, as the
comment at `crates/gui/farhelm-gui/src/settings/refused.rs:54-56` says.

A fix sends Send test unordered, since nothing later depends on it (`R-YYTPX`), answers a credential replacement once it
is stored or moves it out of the shared order, and shows a waiting change as saving.

Verify with the fake helm: hold the reply to a credential replacement, choose a theme, then another, and look at the
page.

Confidence: confirmed from source for the ordering and the bounds. What the screen shows meanwhile was read from the
code.

Suggested bucket: `other`. It needs a slow host or alert server, lasts seconds and loses nothing.

Possible cover: the same stall for the Tensorlake key's Test and the leftover lists is already queued in
`slow-host-check-stalls-other-actions.md` and planned in `plans/queue/host-commands-do-not-wait.md` (PR 9), which leaves
"the saves in Settings" ordered and does not mention ntfy. The Near term entry "A slow host still delays ordered desktop
actions" in `TODO.md` calls credential replacement "the next candidate", but it is not in `Planned`. `R-17MA0` and
`R-FECK4` specify the order and the bounded wait without accepting this delay.

This came from the whole-product user-experience review. It was read in source, not run.
