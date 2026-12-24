# The quick switcher's Quick launch row starts whichever template is marked at the press, not the one it names

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The last row of the quick switcher names the template it will start. If an agent, the command line or another window
moves the quick-launch mark just before the press lands, Farhelm starts a session from the other template, although the
user pressed a row naming the first.

## Details

Bucket: `other`. A session can start from a template the user did not pick, possibly on another host or without
approvals, but only when another writer moves the mark within about a frame or during the click, which R-5NHH8 largely
accepts.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-nav-3/f7`, `gui-templates-2/c4`, `gui-templates-3/f4`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: A reviewer proposed a drop under R-5NHH8. Its detail says only 'Accepted: confirmed by the
maintainer on 2026-10-10.' and gives no reason, so the finding is kept. R-XRNS6 also lets a click act before a frame
shows a background update, outside a few listed cases. R-TD05W says the row 'is the chord's dispatch' and does not
mention the name the row shows. Triage may well close it as accepted. (CONTRACT/helm-connection.md R-5NHH8 and R-XRNS6;
crates/gui/farhelm-gui/src/templates/CONTRACT.md R-TD05W)

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1048`

The row draws the marked name (`template_rows::quick_launch_row_target`,
`crates/gui/farhelm-gui/src/templates/rows.rs:171-177`). Its click handler carries nothing
(`quick_switcher.rs:1048-1050`), and `pick_quick_launch` (:786-788) runs `quick_launch_from_switcher`, which dispatches
`Reference::Mark` (`rows.rs:184-186`); `dispatch.rs:506` resolves that from the bindings the store holds then. The
template rows beside it carry the drawn name.

Window: a pointer press is dispatched against the last rendered frame with no draw first
(`vendor/gpui/src/window.rs:7169-7180`, unlike the key path at :7249-7252), so a mark pushed since that frame is used
unseen, as is one that arrives between button down and release. For Enter, GPUI draws first, so only a drawn, not yet
presented frame is exposed.

Who moves the mark: the Templates editor in another client, or an agent's approved template create/edit (R-6Q7WN).

Rule: R-G9KB0 (`CONTRACT/helm-connection.md`), 'a pointer or keyboard action uses the target ... of the frame the user
was shown'; R-DT3YT says the same for a control's handlers. A started session is not 'trivially undone' (R-NX2GG).

Verify by reading the handler: no name reaches the dispatch.
`rows_tests.rs::the_quick_launch_row_names_the_mark_and_launches_or_opens_templates` checks label and launch with one
unchanged mark, so it cannot catch this.

Fix: capture the drawn mark in the handler and refuse, or keep the switcher open, when the current mark differs.

Reviewer's suggested bucket: other. The window is about a frame or the length of a click, and the mark rarely moves.

Confidence: confirmed by source; not executed.

Possible cover: R-TD05W (`crates/gui/farhelm-gui/src/templates/CONTRACT.md`) says the row 'is the ⚡ chord's dispatch',
and R-NRZS2 says the shortcut reads the mark fresh on each use. Neither gives a reason for a row that displays a name,
and R-TD05W's 'resolved afresh' sentence is about Cmd+J names. The main cover is R-5NHH8
(`CONTRACT/helm-connection.md`), named by R-G9KB0 as one of its accepted gaps: 'An action taken in the sub-second window
before the screen updates, or in a dialog hidden behind another, may be carried out as delivered (accepted).' Its detail
reads 'Accepted: confirmed by the maintainer on 2026-10-10.' and gives no further reason.

A wrong launch takes over the other template's choices, its YOLO choice and its host included. R-DT3YT
(`prompt/CONTRACT.md:178-182`) says that handlers of a control that sends a request directly carry what was drawn.
R-NRZS2 (`CONTRACT/templates-quick-launch.md`) reads: 'The shortcut reads the mark and templates fresh on each use, so
agent or command-line changes take effect at once.' That gives a reason for the chord, which shows no name, and the
chord is not affected by this finding.

Another fix is to carry the drawn name and dispatch it as `Reference::Name` with the switcher origin, or to state in
R-TD05W that the fresh mark wins and why.
