# The YOLO question offers to start a session when the user pressed Restart or Replace

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens "Restart with…" or "Replace with…", picks YOLO and presses the main button. If the host asks before YOLO
launches, a question appears whose answers are "Start guarded session instead", "Start, and don't ask again on this
host" and "Start YOLO session anyway". Nothing says that the answer restarts or replaces the session the user came from,
so they have to guess whether they will end up with a second session.

## Details

`ask_pending_yolo` (`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:299-306`) builds the guarded answer with
fixed words and help ("Start this session in guarded mode instead") for every launcher mode. `question`
(`yolo_question.rs:611-655`) fixes the title "Confirm YOLO launch" and the other two answers. The main button's word
comes from `Launcher::verb` (`crates/gui/farhelm-gui/src/launcher/view.rs:2110`): Restart, Stop and restart, or Replace.

Plain Replace already does this properly for one answer: `GuardedAction::replace` (`yolo_question.rs:423`) says "Replace
as guarded instead". The two YOLO answers stay "Start" even there. A separate line in the launcher still warns when a
working agent will be stopped or a session replaced, which limits the confusion.

To verify, read `question` and compare it with `verb`. A fix passes the action's verb into the question and uses it in
the answers and their help. It fits well with the queued fix for the refusals.

Possible cover: `trailing-yolo-refusal-hardcodes-press-launch-again.md` covers the two refusals that say "press Launch
again", and its triage outcome names only those messages. R-V6G9Y and R-F8ZQN fix the order and the presence of the
answers, not their words.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
