# A second Cmd-click on a localhost link leaves an error on screen after the page has opened

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Mac you Cmd-click a remote session's localhost link. Nothing in Farhelm shows that it is opening, so you click
again. A red message, "Another tunnel action is already in progress", appears over the top of the terminal. The page
then opens as you wanted, but the message stays, also after you switch to another session and back, until you dismiss it
or start another tunnel action. It reads as if the open had failed.

## Details

`Tunnels::start` in `crates/gui/farhelm-gui/src/terminal/tunnels.rs` adds the busy line when the session's tunnel key is
taken (line 659). `settled` (line 665) replaces the kept failures only when the helm refused, so a successful open
leaves the busy line in place, and the list read that follows clears only its own error. The failures are kept per
session outside its views (R-G4KWT), so leaving the session does not clear them either. No code draws a pending state
for an open.

The test `a_second_open_while_one_is_in_flight_says_so` (`crates/gui/farhelm-gui/src/terminal/attached/tests.rs:7026`)
checks the message, and stops before the first open is answered. Answering that open with success and then checking that
the notice is empty would show the defect.

In a program that uses the mouse, a Cmd double-click can take the same route, because each release counts as a click
(`double-click-opens-link-twice.md`).

A fix: say nothing when the repeated click names the link already being opened, or drop the busy line when the action it
waited for succeeds. Showing that an open is under way would remove the reason for the second click. A busy line said
during a Close all run has to survive that run, as `end_close` documents.

Confidence: confirmed from source. How often a second click lands in time depends on how long the browser takes to
accept the address, which was not measured.

Suggested bucket: `other`. The user can dismiss the message.

Possible cover: R-14Z7Z and R-G4KWT keep an action's failure until it is dismissed or the next open or close starts.
Neither covers a busy line whose awaited open then succeeded. `stale-tunnel-busy-line-hides-refusal.md` is the same
wording on an approval card, which has its own state and its own fix in the plan `approval-cards-tell-everything.md`.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
