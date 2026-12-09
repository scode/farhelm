# The focus-return change (#5208) left spec rules, exceptions, comments and a test behind

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

182bf603e2 changed the rule so that closing a menu, dialog or question returns focus to where it was before it opened
(R-DK175), which after a Mac click is usually the terminal rather than the button clicked. Several things were not
brought along. Two product rules still promise focus on the opener (Welcome's links, a pinned row's menu after a Move).
Two questions still send focus to a fixed control on close (the Templates editor's leave question, the marked bar's bulk
Stop/Delete question), so a Mac user typing in a terminal lands on a button after cancelling; and the header questions'
Escape-to-terminal rule and R-DK175 do not mention each other. Comments in several modules still describe the old
behavior, one cites the wrong rule, and the test cited for the undrawn-control fallback no longer reaches it.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 10
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

### The marked bar's bulk Stop/Delete question still sends focus to the bar's ⋯ on close, against R-DK175 as decided, with R-0Q647 standing as an unstated exception.

Reviewer record `c19/f4` (finding); location: crates/gui/farhelm-gui/src/session_list/bulk.rs:898.

Reviewer's TLDR: On a Mac, a user typing in a terminal marks some sessions, clicks the marked bar's Stop (or Delete),
then cancels the question with Cancel or Escape. Focus lands on the bar's ⋯ button, not back in the terminal. Their next
keystrokes go to the ⋯ instead of the agent. With the keyboard the same close skips the Stop button they were on and
lands on the ⋯. This is the outcome R-DK175 was rewritten in this commit to forbid ("On macOS, closing a session row's
menu opened with a click while typing in a terminal returns focus to that terminal"). The spec now says two
contradictory things, and the governing rule says the other one yields.

SessionList::bar_question_return (crates/gui/farhelm-gui/src/session_list/bulk.rs:898-909) names the ⋯ (or the bar's own
button when no ⋯ is drawn). ask_bulk (bulk.rs:917-930) passes it to Question::returns_to, which sets ReturnTo::Always
(prompt.rs:594-614). return_to sends focus to an Always control whether or not it held focus (focus.rs:1871, 1879). The
docstring states the intent outright: "Named rather than left to the question's opener because on macOS the click on the
bar's button leaves focus where it was (the terminal, say), which is not where the bar's question sends it back." That
is the case R-DK175 settles the other way. CONTRACT/keyboard-focus.md:447-452, R-DK175: "Closing something the user
opened returns focus to where it was before it opened, on every platform, including those where clicking the button that
opened it did not move focus to the button." R-ZQNZD (keyboard-focus.md:131-136): details elsewhere "apply these rules
and do not override them; focus wording elsewhere that disagrees with this part yields to it." R-0Q647
(crates/gui/farhelm-gui/src/prompt/CONTRACT.md:344-351) states the forced return to the bar's menu but gives no reason
and does not claim to be an exception to R-DK175. The brief's acceptance test asks for both. 182bf603e2's message says
"The bulk question keeps returning to the marked bar's menu (R-0Q647)", so keeping it was deliberate. But the commit
added no exception to keyboard-focus.md and no "why" to R-0Q647, so a reader of the rulebook would conclude the code is
wrong, and a reader of R-0Q647 would conclude R-DK175 has unwritten exceptions. Verify by reading bulk.rs:898-930 and
prompt.rs:594-614 against keyboard-focus.md:131-136 and 447-452. Fix: one of two, the maintainer's call. (a) Make
R-0Q647 an explicit, reasoned exception in keyboard-focus.md (R-DK175's detail, or R-ZQNZD), so the rulebook says the
bulk question is the one place focus does not go back where it was, and why. (b) Drop the Always return for the bar's
own Stop/Delete, using ReturnTo::Control(⋯) or the opener, so a macOS click returns focus to the terminal, and reword
R-0Q647. The Confirm path's separate move to the marked count (prompt.rs:607-608) is an answer's own action and is not
affected.

Reviewer's suggested bucket: other. A spec contradiction with a focus misplacement after a cancelled question, no data
or command at risk. Choose high if the triager treats an unresolved conflict with the focus rulebook's just-decided rule
as needing a decision soon.

Confidence: confirmed by source and spec reading. I did not observe the behavior in execution.

proposed_drop: none. The commit message shows the behavior is intended, but the spec does not record the exception the
brief requires for acceptance (R-ZQNZD makes R-0Q647 yield).

possible_cover: none known. Related to c09's area (prompt.rs's ReturnTo::Always, whose fallback c09/f2 says is
unpinned), but a different defect: c09/f2 is about a test, this is about where Always sends focus when the control is
drawn.

### Closing the Templates editor's save-before-leaving question returns focus to the template's name field however the user got there, which R-DK175 ("returns focus to where it was before it opened") does not allow, and no spec text records it as an exception.

Reviewer record `c09/f4` (finding); location: crates/gui/farhelm-gui/src/templates/dialog.rs:589.

Reviewed commit: 182bf603e22a34a2088e0f4ede7818908071b846

Reviewer's TLDR: A user editing a template's model or command field who presses Escape (or clicks Close or another
template) gets the "Save these changes before leaving?" question. Choosing Keep editing, or Escape on the question, puts
the cursor in the Name field, not back in the field the user was typing in. The product spec says closing something
returns focus to where it was before, and nothing in the spec makes this question an exception. Either the code or the
spec needs to change.

templates/dialog.rs:558-589 builds the leave question with Question::returns_to(name), where `name` is the open editor's
name-field handle (editor.name_focus). This commit changed Question::returns_to (prompt.rs:608-615) from
ReturnTo::Control to the new ReturnTo::Always. Its docstring (prompt.rs:594-603) says Always is "For a question about a
control other than the one that asked it", citing only R-0Q647's bulk question. ReturnTo::Always returns to the named
control on every close while it is drawn (focus.rs:1871-1878), whatever held focus when the question opened. So
departures from any editor field other than Name land on Name: Escape in the model field, a click on Close, or a click
on another template row under macOS's click rule (where the click leaves focus in the field). The question is something
the user's press opened, so R-DK175 (CONTRACT/keyboard-focus.md:447-452) applies, and R-ZQNZD
(keyboard-focus.md:131-139) says surface focus details yield to it. The rules that govern this question say nothing
about where its close returns focus: R-W310D (CONTRACT/templates.md:80, 363-371), R-1AB5B
(templates/INTERNALS.md:551-555) and prompt/CONTRACT.md. The tests pin the name-field return only from a start already
in the name field (templates/leave_tests.rs:83-136, 257-287), where Opener and Always agree, so the departure is
untested as well as unstated. The choice may be deliberate. Under Linux's click rule, a click on another template row
focuses that row before the question opens, so plain Opener would put Keep editing on the other row and out of the
editor. That rationale is not written down (the code says only "Its name field identifies that editor even for a new
template"). This finding has the same shape as c19/f4, the bulk question's ⋯ return with R-0Q647 as an unstated
exception, but it is a different question and site. Verify: read templates/dialog.rs:558-600, prompt.rs:594-615 and
focus.rs:1864-1879, then trace Escape from a non-name field. Fix: either state the exception in the spec (for example,
under R-W310D or R-1AB5B: Keep editing returns focus to the editor's name field, with the reason), or return to the
opener, except when the opener left the editor, falling back to the name field then.

Reviewer's suggested bucket: other (keyboard focus placement; no data, credential or process consequence).

Confidence: confirmed (source and spec text; not executed).

proposed_drop: none

possible_cover: none known; related to c19/f4 (same pattern: a ReturnTo::Always question not covered by R-DK175)

### R-DK175 says closing always returns focus to where it was before opening, but R-M8STH sends Escape on a header question to the terminal even when the button held focus; neither names the other

Reviewer record `p07/f4` (finding); location: CONTRACT/keyboard-focus.md:87-88 (R-DK175 summary), :447 (R-DK175 detail),
:74-75 (R-M8STH summary), :399 (R-M8STH detail).

Revision: corrects the location anchors only (R-DK175 summary at line 87, detail at 447; R-M8STH summary at 74, detail
at 399). All other fields of f4 stand as first recorded: Title, Reviewed commit
0707b8918569d7e6cbfe7be26310413179fc1784, TLDR, Details, Suggested bucket other, Confidence confirmed, proposed_drop
none, possible_cover none.

### R-RGF7Y still says the empty pane's Add a remote host and Send feedback links get focus back when their dialog closes, which is no longer true after a macOS click.

Reviewer record `c09/f1` (finding); location: CONTRACT/session-view.md:45.

Reviewed commit: 182bf603e22a34a2088e0f4ede7818908071b846

Reviewer's TLDR: The session-view product part tells readers that closing Add host or Send feedback, opened from the
empty Welcome pane, always puts focus back on the link that opened it. Since this commit, a Mac click on the link does
not focus it, so closing the dialog returns focus to whatever held it before the click (typically Welcome's Start a
session), not to the link. The rule text and the code disagree. The code follows the governing rule (R-DK175); the text
does not.

CONTRACT/session-view.md:45 (Summary) reads "Add a remote host and Send feedback open their dialogs and get focus back
when the dialog closes", with no R-DK175 qualifier. Its detail section (CONTRACT/session-view.md:240-243) cites only
session_pane/tests.rs::welcome_links_open_their_destinations_and_keep_the_users_place (tests.rs:604-655), which reaches
the links with Tab and opens them with Enter. On that path the link holds focus, so the old and new code agree. In the
pane, the links name themselves as the return control: crates/gui/farhelm-gui/src/welcome/content.rs:106-126 uses
`opener.unwrap_or(&self.host)` and `opener.unwrap_or(&self.feedback)`, and hosts/add.rs:371 and feedback.rs:174 pass
that on as ReturnTo::Control. focus::return_to (crates/gui/farhelm-gui/src/focus.rs:1864-1868 at the tip) returns to a
named control only if it was the opener or holds focus now. A macOS click focuses no button (R-WRNKE), so the opener is
what held focus before the click, usually Start a session (the home over an empty fleet, R-R9CNH), and closing returns
focus there. The commit reconciled the other surface rules that state where focus returns (its diff rewords R-JAXZF,
R-Z7T07, R-Y8HCE, R-B54V2, R-Q3A03, R-J7ZH8, R-B3WX3, R-TB8SP, R-CVYYR, R-6Z885 and R-CNFDP) but left R-RGF7Y unchanged.
R-ZQNZD (CONTRACT/keyboard-focus.md:131-139) says surface focus wording that disagrees with this part yields to it, so
the code is right and the text of R-RGF7Y is wrong. R-4DGJ9 (INTERNALS.md:22-23, 144-149) asks for a changed decision's
detailed contracts to be reconciled. Verify: read CONTRACT/session-view.md:45, welcome/content.rs:106-126 and
focus.rs:1864-1868. Fix: reword R-RGF7Y as R-B54V2 does, along the lines of "return focus as R-DK175 says (the link if
it held focus)". Optionally add a macOS click-rule leg to the enforcing test.

Reviewer's suggested bucket: other. This is spec text drift with no data or safety consequence, and the code follows the
governing rule.

Confidence: confirmed (source and spec text; not executed).

proposed_drop: none

possible_cover: none known

### R-HHT6W and the pin-move code still promise focus on the row's menu button after a Move, which a macOS click no longer gives.

Reviewer record `c19/f2` (finding); location: CONTRACT/session-status-row.md:246.

Reviewer's TLDR: On a Mac, a user who clicks a pinned row's ⋯ and then clicks Move up or Move down ends with focus where
it was before the click (the terminal, say), not on the row's ⋯ button. The product spec still says an accepted move
keeps focus on the moved row's menu button, and so do the comments in the code that does the move. A reader of the spec
or the code expects focus on the ⋯ after every move.

R-HHT6W (CONTRACT/session-status-row.md:32 summary, "an accepted move keeps focus on the row's menu button"; detail at
:246-247, "Accepting a move closes the menu and keeps keyboard focus on the moved row's menu button") and the session
list's Move code depend on the row menu returning focus to its button.
crates/gui/farhelm-gui/src/session_list/pins.rs:23-25 (module docs): "Each closes the menu at acceptance, which returns
focus to the row's menu button (R-HHT6W ...)". pins.rs:367-368: "Closing returns focus to this row's menu button, where
R-HHT6W keeps it after a Move". The Move items only call list.close_menu(&key, ...) (pins.rs:369), which returns focus
through the menu's ReturnTo::Control(button) (session_list/menu.rs:512-515). Since 182bf603e2, focus.rs:1864-1868 sends
focus to the button only when it held focus as the menu opened, so after a macOS click (and, as before, after a right
press) the Move leaves focus where it was before the menu opened. The commit edited CONTRACT/session-view.md,
hosts-ui.md and other parts to say "returns focus as R-DK175 says", but not session-status-row.md or pins.rs. R-ZQNZD
(CONTRACT/keyboard-focus.md) makes R-HHT6W subordinate to R-DK175, so the code follows the governing rule, but R-HHT6W's
own text is now false on macOS. The enforcing test
pins_tests.rs::moves_name_the_displayed_neighbor_take_effect_under_the_hold_and_keep_focus runs under the harness's
forced Linux click rule (test_support.rs:70-77), so nothing pins the macOS outcome. Verify by reading focus.rs:1852-1868
together with pins.rs:365-376. Fix: reword R-HHT6W's summary and detail, and pins.rs's comments, to say focus returns to
where it was before the menu opened, which is the ⋯ when the ⋯ held focus (reached with Tab, or clicked on Linux). Do
not change the code.

Reviewer's suggested bucket: other. Spec and comment wording with no behavioral defect; the behavior follows R-DK175.

Confidence: confirmed

proposed_drop: none

possible_cover: none

### After the R-DK175 change, focus_tests.rs::a_dialog_naming_a_control_no_longer_drawn_returns_focus_to_its_opener passes without the not-drawn check it claims to pin, and nothing else pins that check for ReturnTo::Always (the questions that name a control).

Reviewer record `c09/f2` (finding); location: crates/gui/farhelm-gui/src/focus_tests.rs:3742.

Reviewed commit: 182bf603e22a34a2088e0f4ede7818908071b846

Reviewer's TLDR: No user-visible fault today. The safety net is thinner than the code and docs say. Some questions name
a control to return focus to when they close: the bulk Stop and Delete question returns to the marked bar's menu, and
the Templates editor's save-before-leaving question returns to the template's name field. If that control is gone when
the question closes, focus should go back to where it was before the question opened. If a future change sent focus to
the vanished control instead, the user's next keys would go nowhere, and no test would fail, although the code's
comments say one would.

focus::return_to (crates/gui/farhelm-gui/src/focus.rs:1864-1879 at the tip) gained, in this commit, a first arm for
ReturnTo::Control: a named control that neither was the opener nor holds focus now yields (None, None), so the opener
wins before the drawn check runs. The test at focus_tests.rs:3736-3780 was left unchanged. It opens a dialog through
open_naming (focus_tests.rs:3419-3445, which uses ReturnTo::Control), with focus on `elsewhere` and the named control
never focused, then hides the named control and presses Escape, expecting `elsewhere`. Under the new code that outcome
comes from the new first arm whether the named control is drawn or not, so deleting or breaking the drawn check
(focus.rs:1871-1879) leaves this test green. Its docstring still says it guards against "focusing it then would lose
focus on the next frame and send it home". The commit deleted the analogous menu test
(a_menu_naming_a_toggle_no_longer_drawn_returns_focus_to_its_opener) but kept this dialog one. The drawn check still
matters on two routes. The first is Control whose control was the opener and then vanished;
focus_tests.rs::a_menu_naming_a_vanished_toggle_that_was_its_opener_recovers_focus pins that. The second is
ReturnTo::Always, which this commit introduced for Question::returns_to (prompt.rs:594-615). That route returns to the
named control whether or not it held focus, so the drawn check is its only guard. Its production users are
session_list/bulk.rs:928 (the bulk question's ⋯) and templates/dialog.rs:589 (the leave question's name field).
prompt.rs:595-597 documents the fallback, and prompt_tests.rs:1217-1218 says it is "pinned in focus_tests.rs". The only
tests that use Question::returns_to (prompt_tests.rs:1298 and 3446) keep the named control drawn. Verify: trace
focus.rs:1864-1879 against focus_tests.rs:3742-3780. Fix: make that test (or a new one) close an Always-returning layer,
such as a Question built with returns_to, whose named control has stopped drawing, and update its docstring and
prompt_tests.rs:1217-1218 to match.

Reviewer's suggested bucket: other (test-coverage gap; the code is correct today, and a future regression would misplace
keyboard focus, with no data, credential or process consequence).

Confidence: confirmed (source analysis of the match arms and tests; not executed).

proposed_drop: none

possible_cover: none known

### The R-DK175 change updated some comments in rail_notices.rs and welcome.rs but left four that still say closing returns focus to the bell, the link that opened the dialog, or the header caret.

Reviewer record `c09/f3` (finding); location: crates/gui/farhelm-gui/src/rail_notices.rs:24.

Reviewed commit: 182bf603e22a34a2088e0f4ede7818908071b846

Reviewer's TLDR: Product behavior is fine; the code comments are wrong. Someone maintaining the notices panel or the
Welcome pane would read that closing always puts focus back on the bell or the link. Since this commit, that happens
only if the bell or link held focus before the opening, so not after a Mac click. A developer trusting the comments
could "fix" the code back to the old behavior and contradict R-DK175.

182bf603e2 rewrote two comments in rail_notices.rs (module docs lines 38-40 at the tip, and NoticesButton::close) to say
the bell gets focus back only if it held focus (R-DK175). It left the following unchanged: (1)
crates/gui/farhelm-gui/src/rail_notices.rs:24-25, module docs on the panel: "Escape, the bell and Close return focus to
the bell." The panel names the bell with ReturnTo::Control (rail_notices.rs:228), and focus::return_to
(focus.rs:1864-1868) returns there only if the bell was the opener or holds focus. After a macOS click on the bell,
focus returns to what held it before the click. No rule names the bell as an unconditional return target. R-DK175
(CONTRACT/keyboard-focus.md:447-452) governs, and R-J7ZH8 (notifications-notices.md:98-99) applies it to the panel's
Open Trash: "the rail bell if it held focus". (2) rail_notices.rs:908-909, the docstring of feedback_notice_entry:
"return focus to the bell when the feedback dialog closes." R-B3WX3 (notifications-notices.md:117-119) now says "returns
focus as R-DK175 says when closed (the bell if it held focus)". (3) crates/gui/farhelm-gui/src/welcome/content.rs:43:
"The host and feedback dialogs each return to the link that opened them." The links name themselves as ReturnTo::Control
(content.rs:106-126), so after a macOS click focus returns to what held it before. This comment matches the stale
R-RGF7Y text in f1; this finding concerns the code comment. (4) crates/gui/farhelm-gui/src/session_pane/header.rs:28-30
and 35-36, module docs: the caret menu "names the caret as where closing returns focus; Escape or Tab closes it there",
and "The launcher returns focus to what held it when it opened: Clone, or the caret, since a chosen menu item closes the
menu first." The same commit rewrote every other caret comment in header.rs (the CaretMenu, caret_choice,
close_caret_menu and tab_out docs, and the comment at :1356-1357) to say the caret gets focus back only if it held focus
(R-TB8SP, R-DK175). After a macOS click on the caret or on Clone, neither holds focus, so the menu, and then the
launcher opened from it or from Clone, return focus to what held it before the click (usually the terminal), not to
Clone or the caret. The commit's own fix to welcome.rs:39-41 and to the CaretMenu docs shows the intended wording.
Verify: read the three comment sites against focus.rs:1864-1868. Fix: reword each to "returns focus as R-DK175 says (the
bell / the link, if it held focus)". This is the same kind of leftover as c19/f1 (hosts/menu.rs), but in different files
owned by c09.

Reviewer's suggested bucket: other (misleading internal comments; no runtime consequence).

Confidence: confirmed (source text against code).

proposed_drop: none

possible_cover: none known; related to c19/f1 (same leftover pattern in hosts/menu.rs) and to this group's f1 (the
R-RGF7Y spec text) for item 3

### Comments the focus-return change left behind still say closing a host or session menu returns focus to its toggle.

Reviewer record `c19/f1` (finding); location: crates/gui/farhelm-gui/src/hosts/menu.rs:126.

Reviewed commit: 182bf603e22a34a2088e0f4ede7818908071b846

Reviewer's TLDR: A reader of the hosts menu and session list code is told that closing a menu, or a dialog opened from
it, puts focus back on the button that opened it. Since this change that holds only when the button already had focus
(reached with Tab, or clicked on Linux); after a macOS click focus goes back to wherever it was before, such as the
terminal. Someone relying on these comments would reason wrongly about where a follow-up question or the Rename editor
sends focus.

182bf603e2 changed ReturnTo::Control (crates/gui/farhelm-gui/src/focus.rs:1786-1804, 1861-1868) so a named button gets
focus back only when it held focus as the layer opened, and rewrote the module docs of hosts/menu.rs,
session_list/menu.rs and order.rs to match. It left these comments untouched, and they now state the old behavior:

- crates/gui/farhelm-gui/src/hosts/menu.rs:125-128 (open_menu's docstring): "the menu names `opener` as where its
  closing returns focus, so closing it returns focus to `opener`, and the settings dialog opened from the menu returns
  it there too". This contradicts the module docs rewritten in the same commit (lines 27-32).
- hosts/menu.rs:449-450 (Re-run): "taken before the menu closes, which moves focus back to the toggle".
- hosts/menu.rs:536-537 (Remove): "Closing the menu returns focus to its toggle, which the confirmation then returns
  focus to when it closes."
- hosts/menu.rs:564 (provider Delete): "before the menu closes and returns focus to its toggle".
- crates/gui/farhelm-gui/src/session_list/menu.rs:199-200 (Opening::Button): "closing it returns focus to the button",
  with no qualification. Lines 202-204 then contrast Context with it as "neither moved focus to the button", which no
  longer separates the two cases on macOS.
- crates/gui/farhelm-gui/src/session_list/rename.rs:96: "the row menu closes itself first, which leaves focus on its
  button, or for a context menu where it was before".
- crates/gui/farhelm-gui/src/session_list/host_rail/avatar_menu_tests.rs:1-3 (module docs): "Escape returns focus to the
  avatar". The same commit rewrote the test at lines 59-95 to assert the opposite for a right press (focus goes back to
  where it was before the press). Verify by reading return_to (focus.rs:1852-1868): Control(control) with opener !=
  control and control not focused yields (None, None), so focus goes to the opener (what held focus before) and never to
  the control. Fix: reword each comment the way the commit reworded the module docs ("returns focus where it was before
  the menu opened, the toggle only if it held focus then"). For hosts/menu.rs:536-537, say the confirmation returns
  focus to wherever the menu sent it.

Reviewer's suggested bucket: other. These are comments and a test module doc, not product behavior. The open_menu
docstring contradicts its own module docs, which the next person editing focus handling there will read.

Confidence: confirmed

proposed_drop: none

possible_cover: none

### Comments state R-TB8SP's old caret wording

Reviewer record `r08/f4` (finding); location: crates/gui/farhelm-gui/src/session_pane/header_tests.rs:1903.

Reviewer's TLDR: Two comments say the header's split-button menus return focus to their caret. (1)
crates/gui/farhelm-gui/src/session_pane/header_tests.rs:1902-1903 quotes R-TB8SP as "Cancelling Restart with returns to
that persistent caret". (2) crates/gui/farhelm-gui/src/session_pane/header.rs:28-30, in the module doc's TLDR of the
rules, says the CaretMenu "names the caret as where closing returns focus; Escape or Tab closes it there, as R-TB8SP
asks of these menus alone". At the tip, R-TB8SP (CONTRACT/session-view.md:469-475) says Escape or Tab returns focus "to
where it was before the menu opened (R-DK175), to the caret only if it held focus then; cancelling Restart with returns
focus the same way". A reader of either comment would think focus always lands on the caret. That is false on macOS,
where the click that opens the menu never focuses the caret.

at b77af4809c, R-TB8SP read "Escape or Tab closes the menu and returns focus to its caret. Cancelling Restart with
returns to that persistent caret." (git show b77af4809c:CONTRACT/session-view.md, lines 469-474). #5208 changed the rule
and updated the comments at header.rs:1353-1550 and the R-TB8SP test docstring at header_tests.rs around 1597, but not
these two. The code is consistent with the new rule: header.rs names the caret via
returns_to(focus::ReturnTo::Control(caret)), which per R-DK175 applies only if the caret held focus. The
header_tests.rs:1902 test's assertions still hold because it runs under the Linux click rule. Fix: reword both comments
to the current rule. Verify with grep 'persistent caret\|closes it there' crates/gui/farhelm-gui/src/session_pane.

Reviewer's suggested bucket: other (stale comments, no behavior impact).

Confidence: confirmed.

proposed_drop: none

possible_cover: possibly the group that reviews #5208 (182bf603e), since that change updated sibling comments.

### 182bf603e2 added R-B3WX3 as the authority for the session-row bell's list focus return, but R-B3WX3 governs the session ceiling notices in the rail bell's panel and their Send feedback dialog, a different bell and surface.

Reviewer record `c09/f5` (finding); location: crates/gui/farhelm-gui/src/notices_bell.rs:27.

Reviewed commit: 182bf603e22a34a2088e0f4ede7818908071b846

Reviewer's TLDR: No user-visible effect. A developer working on a session's notification bell is pointed to the wrong
rule. They would read the rule about the navigation rail's notices and the feedback dialog, and would not find the rule
that actually governs closing a session's notification list.

crates/gui/farhelm-gui/src/notices_bell.rs:26-28 at the tip (module docs, "The list is a popover beside the bell") now
reads "Escape and the bell again close it, returning focus to where it was before the list opened (R-DK175, R-B3WX3):
the bell only if it held focus then". This commit changed that text; before, it read "close it with focus back on the
bell". The module is the session row's bell: it sends PUT /api/sessions/{id}/notifications/read, and the part calls it
"The session bell" (CONTRACT/notifications-notices.md:54-70: R-ZD3HY, R-22CEA, R-0CABA, R-0NJM3, R-MT19N). R-B3WX3 sits
under "Session ceiling notices" (notifications-notices.md:118-119 and detail at :453) and says the rail notice's Send
feedback "opens the feedback dialog and returns focus as R-DK175 says when closed (the bell if it held focus)". "The
bell" there is the rail bell (rail_notices.rs:908-909 implements it). Nothing else in the crate cites R-B3WX3 (grep
finds only notices_bell.rs:27), so its implementation site, rail_notices.rs feedback_notice_entry, carries no citation.
The closing rule for the session bell's list is R-0NJM3 (notifications-notices.md:67), with R-DK175 for focus. Verify:
read notices_bell.rs:20-30 and notifications-notices.md:54-70 and 115-119. Fix: replace R-B3WX3 with R-0NJM3 (or cite
R-DK175 alone) in notices_bell.rs, and optionally cite R-B3WX3 at rail_notices.rs feedback_notice_entry, where f3
already notes its docstring is stale.

Reviewer's suggested bucket: other (wrong rule citation in a code comment; no runtime consequence).

Confidence: confirmed (source and spec text).

proposed_drop: none

possible_cover: none known; touches the same rail_notices.rs docstring as this group's f3 item (2)

### Commissioner note: R-RDWSH

m02's reviewer recorded the same missing cross-reference as p07/f4 (m02/f2, dropped as a duplicate with the independent
drop check's agreement). It adds that R-RDWSH (CONTRACT/session-view.md:110, :454) states the same Escape-to-terminal
special case for the session view, so a fix should cover it too.

### Triage notes

c19/f4 and c09/f4 are behavior (focus lands on a fixed control after a cancelled question); the rest are spec and
comment text. The marked menu's metadata follow-up move (c19/f3) extends the existing item
trailing-marked-menu-metadata-steals-terminal-focus.md instead.
