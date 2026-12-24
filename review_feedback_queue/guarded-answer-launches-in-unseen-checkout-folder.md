# 'Start guarded session instead' can launch into a different checkout folder than the one shown

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user launches a new managed checkout in YOLO mode, sees that it will go in, say, bar-1, and is asked to confirm. If
another session takes bar-1 while the question is open, choosing 'Start guarded session instead' starts the session in
bar-2 at once. The user never saw that folder. Both YOLO answers stop and ask for another launch in the same situation.

## Details

Bucket: `other`. The session starts in a new, empty clone with another number, and nothing is overwritten or lost. The
user is not told the folder changed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-env-1/l6`, `gui-launcher-launch-2/f6`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-F8ZQN says the guarded answer starts the same launch guarded; it does not accept a
changed folder. No queue item covers this.

Location: `crates/gui/farhelm-gui/src/launcher/view/checkout.rs:479`,
`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:305`

Supported by source, not run. crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:307-319: the guarded answer
calls choose_permissions(Guarded), which changes the agent part of the preview key, then
submit_or_wait_for_preview(None, ...). checkout.rs:402-434 arms the launch with that new key and records no expected
folder. settle_waiting_launch (checkout.rs:451-517) starts on any `Some(Ok(_))` for the armed key (line 479); an unnamed
checkout keeps title '' in the key, so a preview that moved from bar-1 to bar-2 is still the armed key's answer. submit
then builds the create from that preview.

The other two answers are protected. The one-time YOLO answer carries the refused request's path, compared in submit
(view.rs:1731-1741, 'The checkout folder changed. Launch again to confirm the folder shown here.'). The permanent answer
passes no path, but is spent only while the launch the question showed, folder included, is still the launch a press
would send (yolo_question.rs, launcher_owner's `current` against shown_yolo_launch). Only the guarded answer checks
nothing about the folder.

The supervisor does not catch it: it recomputes the free name and compares it with the preview sent (service/core.rs
validate_destination), and the preview sent is the new one.

A named or numbered checkout does not have this problem: a taken name fails or renames, and a visible armed launch is
dropped (a_guarded_wait_does_not_follow_a_taken_base_name).

Rules: CONTRACT/launch-agent-options.md R-F8ZQN ('In the session launcher, the guarded answer starts the same launch
guarded'); CONTRACT/checkouts.md R-2FHV4 ('Before Launch is available, the composer shows the exact host and path of a
managed checkout'; the listed exceptions do not include the guarded answer); the intent of R-3AJV4 ('never
auto-submitting or picking another directory'); launch/CONTRACT.md R-JKVMN ('A connected checkout retry uses the first
request's directory'). settle_waiting_launch's own doc comment (440-442) gives an unseen folder as the reason to drop
the launch.

Route: New, Managed checkout, pick a repository, leave the name empty, YOLO permission, Launch on a host that asks
before YOLO; another create of the same repository on that host (another agent or the command line) takes the number;
click 'Start guarded session instead'.

Test gap: checkout_tests.rs:2081 the_guarded_answer_waits_for_the_new_preview_then_launches_once answers the second
preview with the same path only. The two tests that change the path to bar-2 (changed_checkout_requires_a_fresh_press)
press only the one-time YOLO answer.

Verify: read the guarded test with a second preview of /work/bar-2 in mind; nothing on the route compares it.

Fix: carry the refused request's checkout path (already kept as ask.checkout_path) into Armed for a shown launcher and,
when the ready preview differs, leave the launcher up with the existing 'folder changed' note.

Confidence: confirmed by source.

Possible cover: none known. The guarded test's comment says the old launcher submitted once after the new preview, but
it does not address a changed folder.

The new preview gets the lowest free number (R-784JA). The path check in Launcher::submit runs only through the YOLO
consent's checkout, which the guarded answer does not send (yolo_question.rs:298-320); the question's own
ask.checkout_path is available there and unused.
