# A held Cancel browsing press can discard the draft across a supervisor reconnect

Reviewed commit: e038d5218e76a37878124ad76a54b721d54a125c

## TLDR

Releasing Cancel browsing can discard an unsent prompt and the rest of the setup.

## Details

Reviewers differed on priority. This entry keeps the higher assessment (high). The narrower assessment below applies if
the additional consequence cannot occur.

Review launch-2/f2 at e038d5218e76a37878124ad76a54b721d54a125c

Under crates/gui/farhelm-gui/src, launcher/view/browse.rs:254-261 and launcher/browse_tests.rs:568-588 show reconnect
clears browsing. launcher/view.rs:4430-4456,4488-4493 keeps the same launcher-close in a fixed frame.
components/dialog.rs:189-193 preserves identity. vendor/gpui/src/elements/div.rs:3130-3156,3274-3309 delivers the held
press to the current listener on hovered release. layers.rs:2051-2066 and launcher/view.rs:267-283 now close the whole
launcher when no other pane is open. Trace a single press across redraw, distinct from the second click at
browse_tests.rs:886-903. Bind the dismissal step through release and reject changes.

Suggested bucket: high, rare silent loss of a potentially long unsent draft. Confidence: confirmed by source.

Possible coverage: launch-13 l1, same issue.

### Related report from launch-12/l2

Pressing Close on search results and hitting Escape before releasing the mouse can throw away the whole launcher draft,
even though both actions targeted the results.

Review launch-12/l2 at ea7d7137a229989ba97119ce363fbb1a601b6267

Source only. In crates/gui/farhelm-gui/src/launcher/view.rs:4421–4467 the button is labelled Close search results, keeps
focus on press, and captures only the layer ID. In the wide pane, Escape clears results via lines 267–270 and
view/search.rs:731–742. With no panel or browser, mouse-up over the same button calls layers.rs:2051–2069 and the hook
at view.rs:260–284 now closes the launcher. components/dialog.rs:189–194 and components/button.rs:1242 retain the same
element ID. GPUI 0.3.0 src/elements/div.rs:3062–3088,3212–3242 keeps pending mouse-down in element state and dispatches
on release while hovered. The later-click guard at button.rs:1530–1543 concerns a different press. R-N11WK and R-2J825
require preserving the draft. Check the held press in templates/save_tests.rs:1381–1393 with an intervening Escape. Bind
the press to the displayed dismissal step and refuse it if that step is gone.

Suggested bucket: other, rare overlap losing unsaved form input. Confidence: confirmed by source for a stationary
header.

Possible coverage: R-2J825 accepts misplaced focus but excludes destructive actions.

Synthesis extension: launch-13's Cancel browsing is the same shared header fault. e038d5218 added that step.
launcher/view/browse.rs:141–152,254–277 drops the browser when the host incarnation changes, even without another user
input. The header at launcher/view.rs:4430–4459 retains its ID. If the pointer remains over it, release now discards the
form through the same hook. Guard every dismissal step, including the browse identity. Coordinate as one issue with
launch-13. Static l4 remains true only for the label and classification at a single draw.

### Related report from launch-13/l1

Reconnecting while Cancel browsing is held can discard the entire launcher draft on release

Review launch-13/l1 at e038d5218e76a37878124ad76a54b721d54a125c

Synthesis confirms dispatch even after presentation. Choose the wide launcher without other panels, where
launcher/view.rs:4488-4493 fixes the height and components/dialog.rs:712-730 pins the header. In
vendor/gpui/src/window.rs:8645-8656 the prior frame supplies the state. elements/div.rs:2349-2364 clears a press for
active drag, absent on a stationary ordinary click. Lines 3280-3308 call the current listener on hovered release. The
focus coordinator tracks the original down (focus.rs:429-439,1522-1538) but does not suppress the event itself. Close
never asks it. This requires the same dialog and hitbox, e.g. a supervisor reconnect, not a helm reset. No timing
assumption about early input is needed. In crates/gui/farhelm-gui/src/launcher/view.rs:4430-4456 Cancel browsing
captures only the layer. A reconnect clears the browser at launcher/view/browse.rs:254-261 (see
launcher/browse_tests.rs:568), leaving the same enabled launcher-close button (components/dialog.rs:189-193). GPUI
retains the press in element state across frames (vendor/gpui/src/elements/div.rs:3130-3154,3280-3296). If still
hovered, release invokes layers.rs:2051-2066 and the live hook in launcher/view.rs:267-283 now returns Close with no
other panel open. This loses edits including a typed initial prompt. components/button.rs:1530-1542 filters only
subsequent clicks, as tested separately at launcher/browse_tests.rs:886-903. Verify by tracing a single held press
across that reconnect. Bind Close to the displayed dismissal step and reject changed steps through presentation and live
checks (R-G9KB0, R-6V6DF).

Suggested bucket: high because a rare ordinary reconnect can silently discard a long draft. No submitted work is lost.
Confidence: confirmed by source

Possible coverage: none
