# The rail's Expand/Collapse control can save the opposite of what its label says

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the host rail changes width just before a press on Expand or Collapse is handled, for example because an earlier
choice could not be saved, the press does the reverse of what the button said and saves that. One more press corrects
it.

## Details

Bucket: `other`. A wrong rail width that one more press corrects, within a narrow window.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-4/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The reviewer proposed a drop under these two rules, and both match the trigger and the
consequence. Neither detail section says why it is accepted, and R-DT3YT carries no matching exception, so the finding
is kept. Triage may well close it as accepted. (CONTRACT/helm-connection.md R-5NHH8 and R-NX2GG)

Location: `crates/gui/farhelm-gui/src/session_list/host_rail/expansion.rs:113`

foot() names the control from the frame's `expanded` (`crates/gui/farhelm-gui/src/session_list/host_rail.rs:1072-1085`),
but its `on_click` calls `toggle_rail` with no value (`host_rail.rs:1084`), and `Expansion::toggle` computes
`let expanded = !self.shown(cx)` when the handler runs (`host_rail/expansion.rs:113`). That value becomes the PUT
/api/preferences body. R-DT3YT (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) says a control that sends a request
directly carries the drawn command-determining state.

Route: press Expand, which shows at once while its save is out; the helm refuses that save, so `QueuedPreference::shown`
falls back to the stored collapsed value (`crates/gui/farhelm-gui/src/session_list/queued_preference.rs:77-83`); a press
on the still-drawn Collapse handled after that saves `host_rail_open` true.

Other writers, from a search of every use of `host_rail_open` and of PreferencePatch under crates/: the only other one
is the configuration import (`crates/farhelm-helm/src/store/config_bundle.rs:450` and :3296). Its change is pushed
before its reply (R-6XCCZ), while Settings is still open over the rail (module docs of
`crates/gui/farhelm-gui/src/settings/transfer.rs`). A second client of the same helm displaces this window, which goes
inert (R-JF0J0, R-D7EJM), and a choice made in an inert window does nothing.

From source, not observed running.

Verify: change the stored preference without redrawing, dispatch the click, and check the PUT body.

Fix: capture the wanted value in foot()'s handler and pass it to Expansion. Tradeoff to decide: two presses before a
redraw would then both ask for the same state, where today the second undoes the first.

Reviewer's suggested bucket: other; the harm is a wrong rail width that one more press corrects, within a narrow timing
window.

Confidence: confirmed for the live read; the timing is inferred from source.

Possible cover: R-5NHH8 and R-NX2GG (`CONTRACT/helm-connection.md`), which R-G9KB0 names as exceptions to acting on the
frame shown.

Texts of the possible cover. R-5NHH8 summary: 'An action taken in the sub-second window before the screen updates, or in
a dialog hidden behind another, may be carried out as delivered (accepted).' Its detail: 'Accepted: confirmed by the
maintainer on 2026-10-10.' R-NX2GG summary: 'A control the screen still shows after its target changed may be used, as
long as the helm refuses what is no longer valid or the result is trivially undone (accepted).' The reviewer proposed to
drop the finding on that basis. Against the drop: neither detail section gives a reason, and R-DT3YT carries no matching
exception.
