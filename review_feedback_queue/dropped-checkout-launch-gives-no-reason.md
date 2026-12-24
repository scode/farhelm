# A checkout launch dropped during the folder lookup leaves or reopens New without saying why

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm looks up a managed checkout's folder before starting a quick launch, a launch that woke its host, or a launch
answered with 'Start guarded session instead'. If the host's connection or the checkout's name changes during that
lookup, the launch is dropped. New opens, or stays open, with no 'Not launched.' message, so the user cannot tell that
nothing is on its way.

## Details

Bucket: `other`. The draft is kept, no session starts, and Launch works again. Only the reason is missing.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-env-1/l8`, `gui-launcher-launch-2/f4`, `gui-launcher-env-1/f1`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-3AJV4 supports dropping the launch, not the missing reason. No queue item covers it.

Location: `crates/gui/farhelm-gui/src/launcher/view/checkout.rs:474`

Two routes end silently: a launch held out of sight, and one answered with the guarded option while the form is shown.

#### Launches held out of sight

Supported by source, not run. The preview key holds the host's connection incarnation and exists only while the host is
connected (checkout.rs:275-284, 352-376). When the outstanding preview answers, settle_waiting_launch
(checkout.rs:451-517, called from send_preview's reply at 638) compares the current key with the armed one and, on a
difference other than a numbered rename, yields (false, None) at 474-475: no start and no words, whatever the reply
said. reveal_prepared (launch.rs:346-364) then shows New, or offers the generic 'launch not started' notice if the user
has moved on. With no note, no refused launch and `pressed` false, the alert is not drawn (view.rs, the `alert` match
around 3125-3158).

Sequences:

- Quick launch on a connected host: either a drop or a reconnect while the preview is out. Nothing watches the host
  here, so both are silent.

- After a wake: only a replaced connection. A drop the window sees fails the wake first, with words ('The host became
  unavailable before the session could launch', launcher/launch/wake.rs:321-325; reject calls wake_refused, which
  disarms the launch). A Ready wake accepts any Connected state without comparing the connection, and one update can
  carry both the drop and the reconnect: the helm's feed is a watch counter, not a queue, and each push re-reads the
  collections as they are now and diffs them against what was last sent
  (crates/farhelm-helm/src/ui_channel.rs:1093-1103). finish_command also sends the changed host before the preview's
  reply, so the window already holds the new incarnation when the reply is judged.

Dropping the launch is right (R-3AJV4); the missing reason is the defect. CONTRACT/session-creation.md R-Q8HQG: 'every
refused draft, helm or wake-preparation launch shows a bordered warning alert', which its detail extends to quick
launches. CONTRACT/checkouts.md R-QHP63: when a preview failure ends a wake preparation, 'the launcher reopens with a
refusal alert giving the preview's reason'. CONTRACT/templates-quick-launch.md R-12PKE: 'The revealed New shows the same
draft with its error or confirmation'.

Test gap: a_woken_checkout_with_a_taken_typed_name_returns_to_the_form and a_quick_launch_whose_preview_fails_is_shown
cover a failed preview on an unchanged connection only.

Verify: follow the (false, None) arm to reveal_prepared; nothing sets a note.

Fix: for a launch held out of sight, give the superseded arm a sentence, such as that the host's connection changed and
the folder shown is new.

Confidence: confirmed by source.

Possible cover: settle_waiting_launch's doc comment says 'A superseded preview comes back for a new choice', which
describes the return and does not mention the missing reason.

The helm can publish a drop and reconnect as one change (crates/farhelm-helm/src/manager.rs:6619). A quick launch whose
preview is refused on the same connection also gets no alert, but its words show on the Folder line
(a_quick_launch_whose_preview_fails_is_shown), so that part is not counted as a defect. If the user had moved on, the
notice does say that nothing launched.

#### The guarded answer while the form is shown

Supported by source, not run. The fix above does not cover this route, because here the launcher is not held out of
sight. One fix can settle both.

The guarded answer (launcher/view/yolo_question.rs, ask_pending_yolo) changes the permission, which changes the preview
key, so on a managed checkout it always waits for a new preview (checkout.rs submit_or_wait_for_preview).
settle_waiting_launch then has two silent ends for a shown launcher:

- The key changed (checkout.rs:474-475): (false, None). This covers a numbered name that moved on, a reconnect and a
  newer configuration revision. The name field or Folder line changes, but nothing says the launch was dropped.

- The preview failed (checkout.rs:480-486): a refusal is built only when after_wake is true. The Folder line shows the
  host's error, but there is no alert beside Launch.

The alert is drawn only for `pressed` with a draft refusal, for refused words, or for a WakeRefusal note
(launcher/view.rs, the `alert` match in render). yolo_asked cleared `pressed` and `refused`, and the guarded answer sets
none of the three.

Rules: CONTRACT/session-creation.md R-Q8HQG ('every refused draft, helm or wake-preparation launch shows a bordered
warning alert beside the action'); CONTRACT/global.md R-0GZCQ ('Every failed operation surfaces a concrete, actionable
error'). Dropping the launch itself is right (R-3AJV4).

Test gap: a_guarded_wait_does_not_follow_a_taken_base_name and
another_preview_cancels_the_guarded_answers_waiting_launch assert only that no create is sent, not what the user is
told.

Verify: follow both arms with held_out_of_sight and after_wake false; no note, refused or pressed is set.

Fix: when a shown launcher's armed launch is dropped, set a refusal note giving the reason and asking for another
Launch.

Confidence: confirmed by source for the missing alert; that R-Q8HQG's 'refused' includes a launch the launcher drops
itself is the reviewer's reading.

Possible cover: settle_waiting_launch's doc comment says that when the form stays shown 'the user can see the name
change and press again'. It is a code comment about the name case only, not a rule.
