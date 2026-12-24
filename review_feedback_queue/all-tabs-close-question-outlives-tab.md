# A tab-close question asked from the all-tabs list stays open after its tab has gone

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user presses the close button beside a tab in the all-tabs list and is asked "Close Terminal 3?". If that shell
exits before they answer, the question stays, while the tabs renumber so that another shell may now be Terminal 3.
Confirming closes neither, and nothing says so.

## Details

Bucket: `other`. A stale question and a silent no-op. Tab ids are never reused, so no other shell can be closed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-terminal-set-1/f2`, `gui-terminal-set-2/f2`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: `R-NX2GG` accepts using a stale control when the helm refuses what is no longer valid, and
gives a question left open as an example. There the user gets the helm's refusal; here the refusal is not shown. It does
not override `R-GQ2XD` and `R-2805S`, which say this question closes.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:755`

ask_to_close (crates/gui/farhelm-gui/src/terminal/set.rs:719-776) gives the question Subject::of(set) at line 755: the
whole TerminalSet entity, released only when the session's terminals go. Subject::of closes a layer only on release
(crates/gui/farhelm-gui/src/layers.rs:548-553). For the strip's own close button the anchor is drawn inside that tab,
and an anchored question closes when its anchor goes. AllTabsMenu::close_tab (set.rs, below line 2730) passes the
all-tabs button's anchor, which stays drawn while the remaining tabs overflow; with no anchor drawn, ask_to_close asks a
centered question, which has no anchor to lose. So nothing closes the question when the tab goes. R-GQ2XD
(prompt/CONTRACT.md): 'An anchored question closes when the user presses outside it, which nothing can veto, when its
subject is gone, and when its anchor ... goes'; its example treats the tab as the subject. R-SH3DN and R-2805S say the
same for layers in general. On confirm, TerminalSet::close_tab sends a DELETE for the unlisted id. The supervisor
answers NotFound for a tab it no longer has (service/core.rs, close_tab docs, from 15575), which the helm maps to 404
(crates/farhelm-helm/src/sessions.rs, close_tab docs). TerminalSet::render draws refusals only for listed tabs, so that
404 is not shown. The request acts on the frozen id and tab ids are never reused, so no other tab is closed.

Route: enough shell tabs to overflow the strip, all-tabs button, a row's close button, then the shell exits (R-X6VMT)
before the user answers.

Tests: closing_from_the_all_tabs_list_asks_under_the_all_tabs_button (terminal/set/tests.rs:2558) and
a_close_question_without_its_anchor_opens_in_the_middle_of_the_window (2826) both confirm while the tab is still listed;
neither removes it while the question is open.

Fix: use Subject::when(set, ...) that reports gone once the tab id is no longer listed, and test it with the all-tabs
anchor and with no anchor.

Confidence: confirmed by source, not executed.

More detail: `AllTabsMenu::close_tab` is at `set.rs:3061-3073`, `TerminalSet::close_tab` at 2835 does not check that the
tab is listed, and refusals are drawn for listed tabs only (2886-2908). Tab ids are random UUIDs
(`crates/farhelm-supervisor/src/service/core/host_tabs.rs:460`), which confirms that no other shell can be closed.
`a_close_question_closes_its_own_tab_after_the_strip_renumbers` (`terminal/set/tests.rs:3827`) removes a different tab,
so it does not cover this. A GUI test could open twenty tabs, open the list, press Terminal 3's close button, push the
row without that tab, and expect no question. The set notifies when its tabs change (`follow_tabs`), so a subject that
watches the set would close the question in time.
