# Replace with chosen on one session can open a waiting launch that deletes a different session

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user tries to replace session A, moves on, and the attempt is refused behind a notice. Later they choose 'Replace
with…' on session B. The dialog that opens is A's, titled only 'Replace session', and nothing says which session it will
remove. If the user edits it for B and presses Enter, a new session starts and A is deleted, while B stays.

## Details

Bucket: `highest`. Ordinary controls lead to deleting a session other than the one just chosen, and the confirming
button never names the session it deletes. Reviewers suggested other, because the user had once asked to replace that
session and the dialog shows its name in the Name field; taken higher because the consent shown does not cover which
session is removed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-search-2/f7`, `gui-list-nav-1/f5`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-G2CDR accepts this for New and Clone only ('While the notice is unopened, New and Clone
are not refused: each brings back the waiting launcher'). Its reason, 'a fresh draft would replace the waiting launch
before the user has seen its error', would fit here too, but New and Clone name no session to delete.

Location: `crates/gui/farhelm-gui/src/launcher/entry.rs:271`

open_replace_with (entry.rs:267-273) and open_restart_with (entry.rs:300-306) call launch::open_waiting before they look
at the session they were given, and return true if a launcher came back. open_waiting (launch.rs:1282-1300) takes
whatever launcher the slot holds as Waiting::User. It is not told which session or mode was asked for. The returned
draft keeps its own Mode::ReplaceWith { source }, and that source is what the request replaces. Routes to the call: the
row menu's Replace with… (session_list/menu.rs:1165-1173), the session header's Replace with… and Restart with…
(session_pane/header.rs:352-361), and the session card (session_pane/card.rs:488-500). Each acts on a named session.

What the returned dialog shows: the title is the fixed "Replace session" (view/search.rs:89). The main action's name
gives the agent, host and folder, not the session (view.rs:2126-2176). The live-source warning describes the program and
tabs, also without the session's name (session_list/replace.rs:137-150). The clues are the Name field, which is seeded
from A, the held folder, and the earlier refusal line ("Not launched. …"). Two sessions in one folder on one host differ
only by the Name field. Focus starts in the command field (view.rs:1083-1087), where Enter on an empty box presses the
main action.

Why it is wrong: R-VXX1F says Replace with opens the form "pre-filled with the source's host, existing directory, title
and launch". R-G2CDR makes the exception for New and Clone only: "New and Clone are not refused: each brings back the
waiting launcher". Neither New nor Clone deletes anything, but the launcher they bring back can be a Replace with too.
The function docs (entry.rs:257-258, 294-295) state the behavior for Replace with and Restart with as intended, but no
rule does. Checked for one: launcher/CONTRACT.md has no rules of its own ("No rules yet."), launcher/launch/CONTRACT.md
has none about a waiting launcher, and session_pane/CONTRACT.md only lists R-G2CDR as implemented. R-1ZYR9 and R-JEQ5E
return the launcher through its notice; R-680DB (templates/INTERNALS.md) is about a launcher prepared out of sight. The
module docs of entry.rs (19-23) justify bringing the launcher back for New alone, and open_clone's docs (209-211) for
Clone. No test of either mode with a launch waiting was found:
clone_brings_back_a_refused_launch_waiting_behind_its_notice (entry_tests.rs:629) and
new_waits_for_a_pending_launch_and_then_brings_back_its_refusal cover New and Clone.

How to verify: with sessions a and b listed, submit Replace with of a, press a key so the user has moved on, refuse it,
then open Replace with of b. The launcher's draft mode has source a.

What a fix looks like: for a session-specific entry, bring back the waiting launcher only when its mode and source match
the request. Otherwise say that an earlier launch is waiting and open nothing, or name the source session in the
dialog's title. Whichever is chosen, extend R-G2CDR to say it.

Confidence: confirmed from source; not run.

Possible cover: R-G2CDR covers New and Clone only.

The notice does not have to be on screen. The route needs only a launcher held as Waiting::User. open_waiting looks at
the slot and never at the notices, and the notice's Dismiss (main_view.rs:634) does not touch the slot. So this is
reachable with the notice still up or after it was dismissed, until the waiting launcher is brought back or the helm
connection resets. Making Dismiss drop the waiting launcher closes the dismissed route only.

More on what the returned dialog shows: the press sends Request::Replace for A (view.rs:1621-1633). The button's help
says 'Start this session, then delete the old one and its state' (view.rs:3287-3289), and its accessible name gives
agent, host and folder. If A has nothing alive there is no source warning at all. An untitled A does not even show in
the Name field.

What still protects A: the press carries the guard matching what was shown (R-2PHC8), so a live A is not ended without
its warning. launch::settle holds a refused or YOLO-questioned Replace with this way (launch.rs:843-890, 1212-1240).

What would lower the bucket: a judgment that the Name field and the earlier refusal line tell the user enough about
which session is meant.
