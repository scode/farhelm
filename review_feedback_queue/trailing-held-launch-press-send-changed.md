# A held Launch without press can send a changed command on the same agent and destination

Reviewed commit: f38ed41b491f8ce9468fb01177dd7e0cdd9e57fe

## TLDR

Editing a command while holding down Launch without can start the edited command on release without a fresh press.

## Details

Reviewers differed on priority. This entry keeps the higher assessment (high). The narrower assessment below applies if
the additional consequence cannot occur.

Review launch-2/l3 at f38ed41b491f8ce9468fb01177dd7e0cdd9e57fe introduced the partial shown-launch snapshot.
15db8297312c121e6bd384ba058f1096683aa2d7 extends it and routes answers directly to launch. Attribution clarified after
blame.

Under crates/gui/farhelm-gui/src/, launcher/view.rs:1387-1399,1424 and launcher/view/hook_question.rs:471-495 keep an
unanswered question across a command edit with the same declared agent. For two valid commands, view.rs:3617-3619 and
view/hook_question.rs:105-128 give refresh_value equal values. The snapshot at :62-83 omits command text. The held click
thus need not see a new wording revision, unlike a dropped template at view.rs:1463-1466. At
hook_question.rs:664-691,177-197 the answer validates destination and list then launches the live draft via
view.rs:2273-2281,2326. Trace a held answer across a same-agent edit with identical availability. Include a draft
revision in the shown answer and invalidate on edits before redraw. R-45WFZ and R-DT3YT require a fresh press.

Suggested bucket: other, rare unintended launch with no established further consequence. Confidence: confirmed by
source. On macOS a button press leaves the command editor focused (components/button.rs:29-32, focus.rs:2439-2453). A
valid-to-valid single-character edit can leave the button in place. components/mod.rs:559-568 handles clicks, and
prompt.rs:941-958,1735-1744 compares against the unchanged wording revision. launcher/draft.rs:1291-1294 preserves the
existing answer about the command. vendor/gpui/src/elements/div.rs:3130-3156,3274-3309 keeps the pending click across
redraws. The launcher opts into preserving focus at launcher/view.rs:254-256. launcher/request.rs:382-390,654-660 checks
availability and copies the current command text, confirming which command goes out. Source only.

Possible coverage: R-5NHH8 for early input but a held click can span presented frames. R-6DWQA concerns live source
warnings only.

### Related report from launch-10/l4

After Undo brings back a setup question, changing the command during a press on Launch without may run the changed
command without a fresh press.

Review launch-10/l4 at 761c77d177981e63237b3093245108609020aded introduces the restored offer path. The missing command
guard predates this change.

Revises the candidate because there is a distinct path through the newly restored question, not an old press surviving
Undo. In crates/gui/farhelm-gui/src/launcher/escalation_tests.rs:734–778 the non-cancelled case brings back a displaced
Grok offer on Command. The new pick and question at view/hook_question.rs:292–326 protect the restoration itself. Once
shown, a valid same-line command edit calls view.rs:1388–1425 and leaves that question alive at
view/hook_question.rs:471–495. Its shown launch at 62–70,105–126 lacks command text, so ../prompt.rs:1735–1744,941–959
cannot reject the held answer on this change under R-45WFZ and R-DT3YT. view/hook_question.rs:652–692 proceeds to
view.rs:2273–2281,2326 using the live draft. Include command-determining fields in the presentation comparison. Static
trace only. The earlier focus uncertainty is resolved for a stationary pointer and unchanged layout.
vendor/gpui/src/elements/div.rs:3146–3157,3274–3309 keeps the mouse-down in element state and dispatches on hovered
release independently of keyboard focus. Keyboard navigation during the hold does not start a drag (2355–2361).
components/mod.rs:559–570 has no focus condition on mouse clicks. view.rs:3605–3625 holds the form during save only. In
a sufficiently tall launcher Tab can reach the command field without scrolling. A same-width edit to a valid command
preserves both the question and hitbox.

Suggested bucket: high, unintended command dispatch despite the required fresh press. Confidence: confirmed by source
under those conditions, no execution.

Possible coverage: launch-2 l3. Same preexisting root cause exposed through the new Undo path. Combine the records.
