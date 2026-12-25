# Codex menus that need an answer read idle

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Codex sometimes puts a numbered menu in place of its input box and does nothing until the user picks. It does so after a
plan ("Implement this plan?"), at startup when the chosen model is about to be retired, and when a rate limit is near.
Farhelm takes the menu for the empty input box and shows the session as Idle. A user who went to another session gets no
red mark, no bell and no phone alert, although Settings says that questions in Codex are covered. After a launch with a
first message, that message has not even run.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `high`. The signal that tells users which session needs them fails in ordinary use of a first-class
agent.

`CodexReader::read` (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`, about 1141-1190) reads Waiting only
from an "Action Required" title or from the footers "esc to cancel", "enter to submit answer", "enter to submit all" and
"enter continue", or a queued question. None of the menus has one. `codex_has_composer` (1261) then accepts the last `›`
row with only indented rows below it, which is the shape of a menu's highlighted option, and the result is a definite
Idle.

The plan menu: Codex's `tui/src/chatwidget/plan_implementation.rs` offers "Yes, implement this plan", "Yes, clear
context and implement" and "No, stay in Plan mode" with the standard hint "Press enter to confirm or esc to go back".
Its list view marks the selected row with `›`. The hook that puts "Action Required" in the title defaults to false, and
no override was found in the list view.

The other two: `crates/farhelm/tests/e2e/real_agent_capture/drift/model_selection.rs:171-178` and 429-430 hold the
retirement notice ("1. try new model", "2. use existing model", "enter/esc confirm"). `conversation_rotation.rs` in the
same directory, about 1724, holds "approaching rate limits" with "enter confirm · esc back".

A further effect: Enter in such a menu counts as the first prompt, because `note_first_input`
(`crates/farhelm-supervisor/src/service/capture.rs:222`) skips an Enter only when the screen reads Waiting. If the user
then takes over a minute, Farhelm warns that Codex should have reported its conversation.
`plans/queue/status-follows-the-agent.md`, PR 5, removes that warning by starting its clock at recognized work.

Verify by feeding the three screens to the reader in a unit test, then with real captures.

Fix: read a numbered menu that replaces the input box and ends in a confirm hint as Waiting, except menus the user
opened, which should keep the previous status as the model picker does. Do not let a numbered menu pass for the input
box. Add captured fixtures.

Confidence: likely, from Farhelm's and Codex's source. Unverified: that Codex sets no "Action Required" title some other
way on these screens, and the exact indentation. Possible cover: R-HSP22 accepts wrong status in general. R-X67KB says
that a screen Codex draws in ordinary use and that is read wrongly is a defect. Related:
`codex-retirement-notice-read-as-composer.md` is about the maintainer's live checks typing into one of these menus.
