# A window closed maximized reopens maximized even when its remembered size no longer fits

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Farhelm was closed while maximized and its remembered ordinary frame no longer fits, the next launch opens maximized.
The product spec's summary says the maximized state comes back only when the saved rectangle fits, and otherwise the
window opens at a safe centered size.

## Details

Bucket: `other`. The window stays usable.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-3/f1`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-PQG7D's detail doesn't say what happens to the maximized state on the fallback, and its
summary rules it out. R-19MF7's gap covers reopening on the primary display, not this.

Location: `crates/farhelm-desktop/src/window_state.rs:347`

What the rule says: `CONTRACT/desktop-chrome-and-ui.md` R-PQG7D has two texts. The summary makes the maximized state
conditional: 'restores its last ordinary window rectangle and maximized state only when it fits a connected display;
otherwise it opens at a safe centered size.' That does not allow opening maximized. The detail says the app remembers
the rectangle 'and whether it was maximized', restores 'that rectangle' only when it fits, and 'otherwise it opens at a
safe size centered on a current display'. It never says what happens to the maximized state on the fallback; the older
root spec had the same wording (`spec-lore/frozen/SPEC.md:4365-4367`). Read plainly, a zoomed window is not at the safe
size. No rule accepts the present behavior; R-4DY53 keeps the maximized state only with 'a usable saved size', on
Wayland. The rule's own named test says such a frame takes the fallback 'and open unmaximized'.

`FrameKeeper::placement` (`crates/farhelm-desktop/src/window_state.rs:340-355`) takes the frame from `restore_frame`,
which substitutes `safe_fallback` for a Valid record whose rectangle does not fit (`window_state.rs:79-83`), then takes
`maximized` from the same record regardless. `bounds_of` (`crates/gui/farhelm-gui/src/desktop.rs:426-433`) opens
`WindowBounds::Maximized` over the fallback rectangle; on macOS the vendored GPUI zooms it before showing, with the
fallback as the frame Zoom returns to.

Routes: a monitor unplugged or resolution lowered; or, on macOS with every display still connected, a window sized
larger than the primary display while on a secondary one and then zoomed there, because only the primary display is
considered at launch (R-19MF7, `facts()` in `desktop.rs`).

Test gap: `the_placement_restores_a_fitting_frame_and_falls_back_otherwise` (`window_state.rs:875-903`) saves the
off-display frame with maximized=false, so it passes whatever placement does with the flag. Its only maximized fallback
record is version 2, which takes the Invalid branch.

Fix: decide the flag from whether the saved rectangle was actually used, and make the test save `true`. If maximizing on
a fallback is preferred (it is harmless and arguably what the user had), change R-PQG7D's summary and the docstring
instead, and state it in the detail.

Confidence: the mismatch with the summary and the test's docstring is confirmed from source; not observed in a running
app.

Possible cover: none known; R-19MF7's gap covers reopening on the primary display, not the maximized state.
