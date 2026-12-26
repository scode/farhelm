# Follow-ups after fixing typing, pasting, and hover behavior in the interface

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of direct-composer-keys
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent fixes addressed seven typing, copying, pasting, and hover problems across sessions where Farhelm draws the
conversation itself (shown as Antigravity (Farhelm)), the session launcher, the template editor, and Settings (the
desktop app is supported on macOS, though it also runs unofficially on Linux). Reviewing those changes raised seven
follow-up questions:

1. **Launcher wrapper prefix locking on pasted invisible characters:** To keep hidden characters carried in from a saved
   template or previous setup from slipping by unnoticed, Farhelm locks fields loaded with invisible characters
   read-only until you clear them. By contrast, when you are typing or pasting into the launcher's initial message,
   folder, flags, command, or resume fields — or any field in the template editor, including its wrapper prefix —
   Farhelm keeps the field editable and displays each invisible character (such as a zero-width space or an invisible
   marker inside a combined emoji) as a visible character code like `<U+200B>`. The launcher's own wrapper prefix field
   (under More options) is the lone remaining exception: pasting an invisible character there still locks the field
   read-only until you clear it. Should Farhelm leave it locking, or plan a follow-up so a wrapper prefix you are
   editing stays editable with visible codes while untouched loaded prefixes stay locked until cleared?
2. **Closing a session clearing Undo in a kept unsent draft:** On Linux with Wayland, text pasted from another program
   arrives after a short delay. To block a delayed paste from landing in a closed Antigravity (Farhelm) session's
   message box — keeping the draft untouched and showing a notice that the paste was not added — Farhelm now switches
   the message box to read-only and cancels any pending paste when the session closes. Because both steps clear the
   box's edit history, Undo and Redo for edits made to a kept unsent draft before the session ended no longer work after
   you restart the session — even on a Mac, where delayed pastes from another program do not happen. The unsent draft
   text itself is kept. Should Farhelm leave Undo clearing on close, or plan a follow-up to preserve Undo and Redo in a
   kept unsent draft across an agent exit and restart while still blocking late pastes?
3. **Hover help flickering while an agent updates a table:** In an Antigravity (Farhelm) session, hovering over an
   expanded transcript line or section title shows a short hover-help reminder. Whenever live agent output widens a
   table's columns and can shift rows underneath the pointer, Farhelm clears hover hints so a hint showing a link's
   address cannot linger after that link has moved. That same safeguard makes the short hover-help reminder briefly hide
   and then reappear (before these fixes, it vanished until you moved the pointer away and back). Should Farhelm leave
   the brief flicker as is, or plan a follow-up to hold the tooltip steady across table column changes?
4. **Missing late-paste notice when a newer empty paste overtakes an earlier one at session close:** On Linux with
   Wayland, if two pastes from another program into an Antigravity (Farhelm) session's message box are still in flight
   when the session closes and the newer paste turns out to be empty, Farhelm keeps the draft untouched and inserts
   nothing wrong, but shows no notice explaining that the earlier paste was dropped. Should Farhelm leave this as is, or
   plan a follow-up to still show the notice for the earlier pending paste?
5. **Clearing and re-pasting an identical stored Windows-line-ending post-clone command on Wayland:** Farhelm now turns
   pasted Windows line endings into ordinary line breaks, while leaving Windows line endings untouched in a post-clone
   command that was already saved with them so ordinary edits and Undo do not silently change what runs. On Linux with
   Wayland, delayed pastes from another program look like ordinary text edits rather than pastes, so Farhelm cannot tell
   them apart from Undo: clearing a stored Windows-line-ending command in Settings and pasting the exact same text from
   another program without closing Settings in between keeps the Windows line endings instead of converting them (and
   pasting from another program while the box still contains another Windows line ending leaves them alone too). On a
   Mac, or when copying within Farhelm, clearing and re-pasting the command already converts its line endings. Should
   Farhelm leave this Wayland-only case as is, or plan a follow-up to distinguish delayed Wayland pastes from Undo so
   re-pasting identical text converts its line endings?
6. **Multi-cursor paste with Windows line endings and a mismatched line count:** When you place multiple cursors in a
   multiline form box (such as the launcher's initial message or a post-clone command in Settings) and paste
   Windows-line-ending text whose line count differs from the number of cursors, Farhelm converts the line endings and
   pastes the full text cleanly at every cursor. Although this was raised as a general problem, checking showed that
   macOS and copies within Farhelm already keep every cursor; only on Linux with Wayland, when pasting from another
   program, does converting the line endings afterwards collapse the extra cursors back to one. Should Farhelm leave
   this Wayland-only cursor collapse as is, or plan a follow-up to keep every cursor there too?
7. **Anything else needed after these changes:** Beyond questions 1 through 6 — including whether copying on a Mac when
   both conversation rows and a multi-line column selection in the message box are selected (where the message box
   selection should win) needs a separate Mac-only check — does anything else in these changes need a fix, follow-up, or
   decision?

## As the user

1. I open More options in the session launcher, type part of a wrapper prefix, and paste an option or path from a web
   page or chat message that carries an invisible character. In every other launcher field — and in the template
   editor's wrapper prefix field — Farhelm shows a visible code I can delete and keep typing. In the launcher's wrapper
   prefix box alone, the entire field locks read-only, and Clear throws away everything I already typed.
2. I am rewriting an unsent follow-up message in an Antigravity (Farhelm) session — replacing a paragraph or trimming a
   sentence — when the agent finishes or exits unexpectedly. Farhelm keeps my unsent draft, so I restart the session and
   my text comes back. I decide I preferred the paragraph I just replaced and press Undo, and nothing happens. On a Mac,
   when I never even pasted anything, losing Undo on a draft that never left my screen feels broken.
3. While an agent streams a table in an Antigravity (Farhelm) session, my pointer rests on an expanded transcript line
   or section title to read its short hover reminder. A new row widens the table's columns, the tooltip blinks off for a
   moment, and it comes right back on its own (or restarts its short hover delay if it had not appeared yet). The
   control still works, the table is moving anyway, and I would much rather not see a stale hint for a link that moved
   out from under my pointer.
4. On Linux with Wayland, I paste text from another program into an Antigravity (Farhelm) session's message box. In the
   split second before that program answers, my clipboard somehow becomes empty, I press Paste a second time, and the
   session closes right in between. The session shows as closed and my draft is completely untouched, just without a
   notice saying the earlier paste was dropped. That chain of events almost never happens, and nothing went wrong with
   my draft.
5. My saved post-clone command has Windows line endings from before this fix and keeps failing on new checkouts. I open
   Settings, clear the box, and paste the same command again from its original file to fix it. On a Mac, that repairs it
   immediately. On Linux with Wayland, pasting the exact same text from another program leaves the Windows line endings
   in place with nothing on screen saying so, and the next checkout still fails unless I close and reopen Settings first
   or change a character.
6. I place three cursors in a multiline form box, paste a two-line snippet copied from a Windows file, and keep typing a
   detail meant for all three spots. On a Mac, all three cursors stay intact and my typing lands in all three places.
   Only on Linux with Wayland, when the snippet came from another program, do the extra cursors disappear after the
   paste — all pasted text landed cleanly at every cursor, but my next keystrokes go into only one spot until I notice
   and place the cursors again.
7. Two user-facing problems remain. First, I write a long initial message in the launcher (or a template prompt), select
   a paragraph, and paste text from a web page over it. Unexpected codes like `<U+200B>` or `<U+200D>` appear, so I
   immediately press Undo to get my paragraph back. Nothing happens — my replaced paragraph and every earlier edit are
   gone for good. Second, if I paste an initial message containing an invisible character in the launcher, click its
   Clear initial prompt button to wipe it, and then load a template containing that exact same message, Farhelm leaves
   the newly loaded template message editable instead of locking it read-only like any other loaded template with hidden
   characters. On the separate Mac copy question, copying while both a multi-line column selection in the message box
   and selected conversation rows are active already copies the message box selection as intended.

## Decision

1. **Launcher wrapper prefix locking on pasted invisible characters — confident:** Plan a follow-up so a launcher
   wrapper prefix you type or paste into stays editable, showing invisible characters as visible codes, while untouched
   wrapper prefixes filled in from a template, remembered agent setup, or previous session stay locked read-only until
   cleared. Leaving the launcher's wrapper prefix locking was turned down because it breaks an otherwise uniform rule
   across the launcher and template editor for no product reason.
   - _Limits:_ A wrapper prefix loaded from a template, remembered setting, or previous session still stays read-only if
     it contains an invisible character until you clear it (avoidable by making loaded values editable or adding an
     "edit copy" action, turned down because locking untouched loaded text is an intentional safeguard; small, because
     stored prefixes rarely hold invisible characters and remain visible to inspect and copy). If a wrapper prefix you
     edit literally contains the plain-text characters `<U+200B>`, Farhelm turns those characters into the invisible
     character when saving or launching, matching the existing rule across editable launcher and template fields
     (avoidable by escaping literal codes; intentional choice, small). Until question 7 is fixed, pasting an invisible
     character into this field also resets Undo (avoidable, covered by question 7).
2. **Closing a session clearing Undo in a kept unsent draft — tentative (recommendation):** Plan a follow-up so closing
   and restarting an Antigravity (Farhelm) session preserves Undo and Redo in a kept unsent draft on macOS and whenever
   no delayed paste from another program is actually waiting on Linux, while still keeping late pastes out of closed or
   restarted sessions. Leaving Undo to clear on every close was turned down because it is a new loss of earlier text on
   the supported Mac platform caused solely by a guard for Wayland's delayed clipboard.
   - _Limits:_ On Linux with Wayland, if a delayed paste from another program is genuinely still waiting at the instant
     the session closes, cancelling it still clears Undo (avoidable if Farhelm takes over delivering delayed pastes
     itself instead of resetting the text box; flagged as an avoidable limit that matters by one council member because
     an earlier version of a draft can be the only copy of replaced text, while two members judged it small given the
     rare timing on an unsupported desktop platform). Switching to another session and back before restarting also
     clears Undo because Farhelm keeps only the draft text when you switch sessions, and quitting Farhelm ends the
     editing session (avoidable by saving edit history alongside drafts; pre-existing behavior, flagged by one member as
     a limit to weigh and judged small by the other two).
3. **Hover help flickering while an agent updates a table — confident:** Leave the brief hover-help flicker during live
   table column updates as it is. Holding the tooltip steady across table column changes was turned down because the
   flicker is brief and recovers on its own, whereas keeping a hint up while columns shift risks showing a hint for a
   link that has moved out from under the pointer.
   - _Limits:_ Hover help on an expanded line or section title can briefly blink — or restart its short hover delay if
     it had not appeared yet — while a live table anywhere in the transcript changes column widths (avoidable by
     checking whether the exact hovered control moved or changed when columns move; small, because it happens only
     during live table streaming and stops once the table settles).
4. **Missing late-paste notice when a newer empty paste overtakes an earlier one at session close — confident:** Leave
   this as it is: omit the late-paste notice when a newer empty Wayland paste overtakes an earlier pending paste just as
   the session closes. Tracking every superseded pending paste solely to show a notice in this four-way timing
   coincidence was turned down because the draft stays safe, a newer paste already replaces an older pending one, and
   extra tracking complicates delicate timing behavior on an unsupported desktop platform.
   - _Limits:_ In that four-way timing overlap on Linux with Wayland, neither paste lands and no notice explains why
     (avoidable by remembering every earlier pending paste until the newer one settles; small, because it requires two
     overlapping delayed pastes, an empty second clipboard, and a session close at the same instant, with nothing lost
     or wrongly inserted).
5. **Clearing and re-pasting an identical stored Windows-line-ending post-clone command on Wayland — tentative
   (recommendation):** Leave this Wayland-only case as it is; do not plan separate work to convert an identical
   re-pasted stored Windows-line-ending post-clone command on Wayland. Converting delayed Wayland pastes here was turned
   down by the majority because the clear-and-re-paste repair already works on the supported Mac platform (and for
   copies within Farhelm), the Wayland case shrinks over time as new pastes no longer store Windows line endings, and
   distinguishing delayed pastes from Undo risks breaking Undo for stored commands or taking over Wayland clipboard
   delivery across form boxes.
   - _Limits:_ On Linux with Wayland, clearing a stored Windows-line-ending post-clone command and pasting the exact
     same text from another program (or pasting from another program into a box that still contains another Windows line
     ending) silently keeps the Windows line endings (avoidable by handling delayed pastes from another program on
     Wayland before they enter the text box; judged small by two members because it is narrow, on an unsupported desktop
     platform, leaves an identical re-paste unchanged from what was already saved, and can be worked around by closing
     and reopening Settings or changing a character, while one member favored handling delayed Wayland pastes alongside
     question 7's paste work). Opening an existing command or editing another part of it still keeps its stored Windows
     line endings (intentional, so ordinary edits do not silently change what a stored command runs).
6. **Multi-cursor paste with Windows line endings and a mismatched line count — tentative (recommendation):** Leave this
   Wayland-only cursor collapse as it is; do not add separate handling for delayed pastes from another program in form
   boxes just to preserve extra cursors there. Fixing it was turned down by the majority once checking showed that macOS
   and copies within Farhelm already keep every cursor, leaving only a narrow Wayland paste-from-another-program case on
   an unsupported desktop platform where all pasted text still lands cleanly at every cursor.
   - _Limits:_ On Linux with Wayland, pasting Windows-line-ending text from another program into a multiline form box
     with multiple cursors and a different line count collapses back to one cursor after inserting the converted text at
     every cursor (avoidable by converting delayed pastes from another program on Wayland before they enter the text
     box; judged small by two members because it needs five simultaneous conditions on an unsupported desktop platform
     and loses no text, while one member favored handling delayed Wayland pastes alongside question 7's paste work).
     Matching line and cursor counts continue to put one line at each cursor and keep all cursors; mismatched counts
     continue to put the full paste at each cursor (standard multi-cursor behavior).
7. **Anything else needed after these changes — confident:** Plan a follow-up with two fixes: (1) make pasting text that
   contains invisible characters into editable launcher and template fields convert those characters into visible codes
   as one undoable edit, so pressing Undo restores the text the paste replaced and keeps earlier edits intact; and (2)
   fix the Clear-then-load-template bug on the launcher fields that distinguish loaded values from hand-edited ones (the
   initial message, and the wrapper prefix in question 1) so clearing forgets earlier hand-edited text and newly loaded
   template values stay locked rather than being mistaken for hand-edited text just because the wording matches. Leaving
   Undo to reset on invisible-character pastes was turned down because it permanently destroys user-written text right
   after an ordinary paste, when converting pasted text before inserting it avoids the problem. Adding a separate
   Mac-only check for copying when both conversation rows and a multi-line column selection in the message box are
   active was turned down because the selection rule it relies on is already verified and matches how Mac copy works.
   - _Limits:_ On Linux with Wayland, pasting invisible characters from another program can still reset Undo unless
     delayed pastes from another program are also converted before they enter the box (avoidable by handling delayed
     Wayland pastes in form fields, which is not required here; small on an unsupported desktop platform). Rare
     non-paste actions that introduce or expose an invisible character — such as typing one through a special keyboard
     input method, or deleting part of a combined emoji — still reset Undo (avoidable by combining the edit and its
     display change into one Undo step; small, because they are rare and seldom replace a selected paragraph). Literally
     typing or editing a complete character code such as `<U+200B>` inside an edited field still turns it into that
     character when saved or sent (intentional product choice). Copying selected conversation rows on a Mac while the
     message box holds a column selection stays verified through the shared selection rule rather than a separate
     Mac-only check (avoidable by adding one; small).

## Why

1. The maintainer's 2026-12-24 ruling (`pasted-line-endings-lock-prompt.md` and `typed-code-in-message` in
   `TRIAGE_OUTCOMES_ARCHIVE.md`) established one rule across the launcher and template editor: untouched loaded values
   with hidden characters stay locked until cleared, while text the user edits stays editable with `<U+XXXX>` codes. The
   launcher's wrapper prefix was left locking (`Self::Wrapper => Spelling::Lock { multiline: false }` in
   `crates/gui/farhelm-gui/src/launcher/view/shown_text.rs`) only because the original triage item did not name it.
   `components::spelling` is already shared and `Opened` already tracks prompt origin, so extending the same pattern to
   `wrapper` (using the origin-tracking fix from Q7 rather than text equality alone) is small and removes an unexplained
   special case.
2. Unlike Rename saving — where the user intentionally commits an edit and sees a read-only field — an agent can exit
   mid-draft without warning, so wiping Undo on macOS solely for a Wayland delayed-clipboard workaround is an avoidable
   regression on the supported desktop platform. In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `close_editor`
   clears Undo in two places: unconditionally calling `set_read_only(true)` and calling `abandon_paste` (which calls
   `set_text`) whenever `paste_window` is set, even after an earlier synchronous macOS paste. In `gpui-base`,
   `TextareaState::paste` only starts an async clipboard read when `cx.read_from_clipboard()` returns `None` (Wayland
   foreign clipboards), never on macOS, and `composer_pasted` already blocks `paste_via_kit` once the editor is closed.
   Gating the read-only/reset guard (or dropping `set_read_only` on close/reopen and gating `abandon_paste`) on whether
   an async read is actually pending preserves Undo on macOS and ordinary Linux sessions without adding a second complex
   mechanism. Member B's concern — that cancelling a genuinely in-flight Wayland paste or recreating the editor after a
   view switch still drops Undo unless Farhelm takes over paste delivery or persists undo stacks — keeps the outcome
   tentative.
3. The flicker only affects a short hover reminder on an expanded transcript line or drawer title while a streaming
   table widens its columns, and it recovers on its own. In `crates/gui/farhelm-gui/src/layers/tooltip.rs`,
   `end_tooltip` sets `stack.warm = true`, so an already-visible tooltip reappears on the next frame rather than waiting
   another 300 ms; only a tooltip still waiting on its initial delay restarts. The hide comes from
   `direct_agent/links.rs`, where `table_moved` sets `folded_at` during render because a widened table higher up can
   shift rows underneath the pointer, keeping link tooltips from going stale. Avoiding that one-frame gap without
   weakening the link-shift guard would add fragile cross-phase state between table layout, link hit-testing, and
   tooltip settling for negligible user gain.
4. Reaching the missing notice requires a four-way timing coincidence on an unsupported desktop platform
   (Linux/Wayland): an earlier foreign paste has already reached the editor's second read (`waiting.with_editor`), a
   second Paste starts before the session closes (overwriting `waiting_paste`), the session closes before either
   finishes, and the second clipboard turns out empty (silent under `R-3FK26`). Nothing is inserted into the draft and
   nothing is lost, and `CONTRACT/terminal-links.md` (`R-5W6NH`) already accepts that a newer paste supersedes an older
   pending one. Tracking superseded in-flight pastes in `direct_agent/view.rs` adds state to delicate timing code for an
   effectively unreachable corner case.
5. Although clearing and re-pasting a broken post-clone command from its original file is a plausible repair attempt,
   that repair _already works_ on macOS (the supported desktop platform) and for same-app Linux copies through
   `paste_with_plain_line_breaks`. Only Linux/Wayland foreign-program pastes bypass `Textarea::on_paste` (in
   `gpui-component`, `paste_handler` runs only when `cx.read_from_clipboard()` returns `Some`) and fall back to
   `TextInputState::subscribe`, where `with_returns` preserves prior CRLF snapshots so Undo honors `R-GG4C8` because Kit
   emits the same `InputEvent::Change` for Undo and async Wayland pastes. Because Q7's synchronous `on_paste` fix does
   not require taking over Wayland async clipboard reads for `Field::Area` (which would also have to reproduce Kit's
   private multi-cursor line distribution), fixing Q5 is not free, and distinguishing Undo from async pastes via action
   tracking is fragile for a shrinking, Wayland-only edge case that leaves the command unchanged from what was already
   saved.
6. Code inspection corrected the brief (and the chair's round-2 note): in `gpui-base` 1.1.0, `TextareaState::replace`
   calls `replace_text_in_range_silent` (which runs `replace_text_in_ranges` and preserves every resulting cursor via
   `self.selections.replace_all(new_selections)`) and then calls `set_cursor_to(end)` (`state.rs:4303`), whose
   underlying accessor (`cursor.rs:155`) updates only `active_selection_mut()` without removing the other cursors.
   Synchronous pastes (`paste_with_plain_line_breaks` on macOS and same-app Linux) therefore _already_ preserve all
   cursors. Cursor collapse happens only on Linux/Wayland foreign-program pastes, where `TextInputState::subscribe`
   falls back to `make_line_breaks_plain` (`area.set_value(...)`). That narrows the issue to five simultaneous
   conditions on an unsupported desktop platform with no lost text, and because Q7 does not need async Wayland takeover
   in `Field::Area`, fixing it is not free.
7. Resetting Undo when pasted invisible characters turn into `<U+XXXX>` codes destroys a paragraph the user just pasted
   over right at the moment unexpected codes make pressing Undo a reflex. The plan's rationale — that keeping Undo would
   restore the raw character and loop — holds only because `respell_text` converts text _after_ insertion via
   `set_text`. Converting invisible characters _before_ insertion in `on_paste` (the same mechanism `#6325` already uses
   for Windows line endings in `paste_with_plain_line_breaks`, taking care around selection boundaries where character
   visibility depends on neighbors) makes the paste a single undoable edit via `replace(...)`. Separately,
   `Launcher::clear_prompt` (`crates/gui/farhelm-gui/src/launcher/view.rs:2081`) clears `draft.prompt` without clearing
   `opened.prompt`, so loading a template with the same text mistakenly matches `opened.prompt` and skips locking
   (`R-C4JRZ`); tracking value origin cleanly fixes this and prevents repeating the bug in Q1's `wrapper` follow-up. The
   rest of the five commits (`a45bd8df7`, `9ae53ada4`, `f7900cdf2`, `67fc6b819`, `0d4569fb3`) is settled: the Mac
   transcript-copy path calls the same `TextInputState::selection_empty` helper now fixed and unit-tested, so no
   dedicated Mac test follow-up is warranted.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option B from round 1.
- **Q2:** In round 1, A chose Option A (accepting Undo loss on close, citing the 2026-12-23 saving-field precedent and
  avoiding a second conditional guard), while B (`unsure`, `avoidable`) and C (`confident`, `small`) chose Option B. In
  round 2, A moved to Option B (`confident`, `small`) after C's code check showed `gpui-base` only starts an async read
  when `cx.read_from_clipboard()` returns `None` (never on macOS), so gating the existing guard avoids adding a second
  mechanism (though A preferred keeping `set_read_only` gated alongside `abandon_paste`, whereas C preferred dropping
  `set_read_only` on close/reopen). B moved to `confident` on preserving Undo on Mac and across restarts, but kept
  `Limits: avoidable` because a genuinely pending Wayland paste or switching away and recreating the editor can still
  lose Undo, making Q2 tentative. The best argument against Option B was A's round-1 concern about adding conditions to
  delicate close/paste timing code, which turned out to cut the other way once both existing Undo-clearing paths in
  `close_editor` were examined.
- **Q3:** All three members agreed unanimously and confidently on Option A from round 1.
- **Q4:** All three members agreed unanimously and confidently on Option A from round 1.
- **Q5:** In both rounds, A and C chose Option A (`confident`, `small`), while B chose Option B (moving from `confident`
  in round 1 to `unsure` in round 2). B's best argument was that someone with a broken stored CRLF command is the exact
  user likely to clear and re-paste the original file, and that converting incoming pastes before insertion in Q7 could
  also fix Q5 (plus pasting into a box that already contains another CR) without snapshotting prior values. A and C held
  A because the clear-and-re-paste repair already works on macOS and same-app Linux, and Q7's synchronous `on_paste` fix
  does not require taking over Wayland async clipboard reads in `Field::Area`; B agreed it would not commission a
  separate Wayland clipboard redesign solely for Q5.
- **Q6:** In both rounds, A and C chose Option A (`confident`, `small`), while B chose Option B (`confident`, `none`).
  In round 1, A and C accepted the brief's premise that synchronous pastes also collapsed cursors; B checked `gpui-base`
  and found that synchronous `TextareaState::replace` keeps every cursor. In `debate-2.md`, the chair mistakenly wrote
  that `set_cursor_to(end)` collapsed cursors synchronously too; in round 2, B re-verified `state.rs:4303` and
  `cursor.rs:155`, and both A and C checked the library and confirmed B's correction. That factual correction
  strengthened A and C's vote for Option A (leaving only Wayland foreign pastes on an unsupported desktop platform,
  where Q7 does not require async takeover), while B still favored preserving cursors on Wayland alongside Q7's paste
  work.
- **Q7:** In round 1, A chose Option B (preserve Undo when pasting invisible characters), B chose Option B (preserve
  Undo on invisible-character pastes, fix the Clear-then-load-template bug in `clear_prompt` / `opened.prompt`, and add
  an automated Mac copy test), and C chose Option A (nothing else needed). In round 2, C moved to Option B (`confident`,
  `small`) after seeing that `respell_text` destroys a replaced paragraph immediately after paste and confirming B's
  `clear_prompt` bug; A adopted B's `clear_prompt` fix alongside Q1; and B withdrew the separate Mac copy test
  recommendation after C's point that the shared selection check is already tested. All three ended unanimous and
  confident on Option B. The main remaining nuance is whether the follow-up should also intercept delayed Wayland pastes
  in form fields (B favored including delayed clipboard delivery; A and C treated Wayland fallback as a small limit on
  an unsupported platform unless it comes cheaply).

## Members' answers

### Q1: A, first answer

#### As the user

I open More options in the launcher and type most of a wrapper prefix. Then I paste a path or an option from a wiki or
chat page. An invisible character comes along, and the whole field goes read-only. My only way out is Clear, which also
throws away what I typed. If I paste from the same page again, it locks again. The template editor's wrapper prefix, and
every neighboring launcher field, would have shown me a code to delete.

#### Decision

Option B. A wrapper prefix I've typed or pasted into stays editable and shows each invisible character as a code. A
prefix that was filled in for me, and that I haven't touched, stays locked until I clear it.

#### Why

- **Unexplained difference:** the same paste works in one wrapper prefix field and traps you in another. No user could
  guess why.
- **Existing principle:** the maintainer already decided that a field you're editing stays editable. The planner left
  this field out because the ruling didn't name it, not because anyone wanted the lock.
- **Low cost:** the launcher already tells an edited initial prompt from a loaded one by comparing text. The prefix can
  use the same rule. I expect a small change plus tests.

#### What the user would still run into

- A prefix filled in from a template, a stored session or the last launch is still read-only if it holds an invisible
  character. This is avoidable by making loaded values editable too. It is a deliberate safeguard, and few people would
  meet it.
- Undo starts over when a code appears, as in the other fields. Q7 covers that.

#### Doubts

Invisible characters in wrapper prefixes are uncommon. I'd still fix it, because the pattern already exists.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I’m setting up an agent with a wrapper that selects a work profile. I’ve typed part of the command and paste an argument
from our setup instructions. A strange character code appears and suddenly I can’t delete it, finish the command or even
correct what I’d already typed. Clear removes everything.

I’d expect to delete the offending character and carry on, exactly as I can when editing the same wrapper in Templates.

#### Decision

Keep a wrapper prefix I’m editing editable, with invisible characters shown as codes. Keep the existing protection for
loaded prefixes containing invisible characters until I clear them.

#### Why

A paste shouldn’t take away my ability to repair my own command. The distinction between text I’m editing and a value
Farhelm loaded for me makes sense here for the same reasons it does in the template editor.

The launcher already has the machinery for both kinds of display. The follow-up needs to distinguish a hand edit from a
replacement by a template, remembered setting or previous launch. It should preserve that distinction through permission
Undo and allow me to finish an unmatched quote.

#### What the user would still run into

A loaded prefix containing invisible characters still needs clearing before editing. An explicit action to make an
editable copy could remove that inconvenience. It’s small because it requires a stored wrapper containing unusual
characters, and the original remains available to inspect and copy.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm starting a new session in the launcher and paste a wrapper prefix from a web page, doc, or chat message that happens
to include a stray invisible character. In every other field of the launcher—and in the exact same wrapper prefix field
inside the template editor—Farhelm shows that invisible character as a visible code and lets me delete it and keep
typing. In the launcher's wrapper prefix field alone, pasting it locks the entire field read-only, forcing me to clear
everything I typed and start over. I'd be baffled why this one box behaves differently and throws away what I already
entered.

#### Decision

Plan a follow-up so that a wrapper prefix you type or paste into the session launcher stays editable, showing any
invisible characters as visible codes, while untouched wrapper prefixes loaded from a template, remembered agent setup,
or existing session remain locked read-only.

#### Why

Having the launcher's wrapper prefix be the sole holdout breaks an otherwise uniform user rule across the launcher and
template editor: loaded values with hidden characters stay locked until cleared, while text you edit stays editable with
codes visible. The only reason it was left behind is that the original triage item named only the initial prompt and
template editor.

In `launcher/view/shown_text.rs`, `Opened` already tracks `prompt: Option<String>` to separate edited values from loaded
ones, and `components::spelling` is already shared. Mirroring that pattern for `wrapper` in `Opened`, `Input::spelling`,
and `Input::edited_text` is small and actually removes a special case rather than adding complexity.

#### What the user would still run into

- Replacing a pasted invisible character with its visible code still starts Undo afresh in that field, matching the
  initial prompt and template editor. Avoiding this would require custom undo handling around respelling; it only
  happens when pasting hidden characters, so it is small.
- Editing a wrapper prefix that literally contains a code like `<U+200B>` turns it into that character, matching the
  maintainer's uniform rule across editable launcher and template fields.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I'm writing a message when the agent's session ends. I restart it, and my draft is still there. To notice anything, I'd
have to press Undo to get back something I changed before the session ended. That's possible, but unusual. My attention
would be on why the agent ended, and my text is all there.

#### Decision

Option A. Keep the draft and accept that Undo starts over after the session closes.

#### Why

- **Small loss:** the draft as I left it survives. Only the steps back to earlier versions go, and only if I restart and
  then want one of them.
- **Precedent:** the code records that the maintainer accepted the same loss on 2026-12-23, for fields that turn
  read-only while saving. The approved plan accepted it here too.
- **Cost of the alternative:** the text box library drops Undo whenever a box turns read-only. Avoiding that means a
  second, conditional way to block late pastes, in code that already handles several timing cases.

#### What the user would still run into

- Undo can't reach edits made before the session closed, including a passage I deleted just before. This is avoidable by
  blocking late pastes only when one is actually on its way. A typical user is unlikely to be bothered, because it takes
  a session ending mid-draft, a restart, and a wish to reverse an older edit.

#### Doubts

On a Mac this gives up a little for protection that matters almost only on Linux, where the desktop app isn't supported.
If the late-paste code is reopened for another reason, narrowing the guard would be worth doing then.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I replace a paragraph in a message I haven't sent. The agent exits, I restart it, and my draft comes back. I decide the
old paragraph was better and press Undo, and nothing happens. I wouldn't connect that to the agent having ended, since I
never touched the message box. It would be rare, but it would feel like Farhelm lost something.

#### Decision

Option B. Closing and restarting a session keeps Undo for the unsent draft, unless a paste from another program may
still be on its way. A late paste still never lands in the draft.

#### Why

- **It's a new loss on the supported platform:** a Mac user gives up Undo for a problem that can't occur there in this
  form.
- **The fix looks modest:** the text box waits for a late paste only when the clipboard didn't answer at once, which
  doesn't happen on a Mac. Farhelm can remember that and apply today's guard only then.
- **Both causes need the condition:** turning the box read-only and resetting its text each clear Undo. I'd keep both
  for a possible late paste, rather than drop read-only entirely as C suggests.

#### What the user would still run into

- On Linux with Wayland, closing after a paste from another program can still clear Undo. This is avoidable if Farhelm
  handles the whole paste itself. The draft is kept, and the Linux desktop app isn't supported.
- Undo is also lost if Farhelm has to rebuild the session's view, or if I quit the app. This is avoidable by storing the
  edit history, was true before this work, and few would expect it to survive quitting.

#### Doubts

I read the code and didn't run it. If the condition proves harder than it looks, Option A is tolerable.

#### What changed

I moved from A to B. I had assumed that avoiding the loss needed a second way to block pastes. C's point about when the
text box really waits shows that a condition on the existing guard is enough. The maintainer's earlier acceptance was
about fields being saved, not about a draft interrupted by an agent ending.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I’m drafting a follow-up while the agent works. I replace a paragraph with a shorter version. The agent exits
unexpectedly, I restart it, and my unfinished message comes back. I decide I preferred the original paragraph and press
Undo. Nothing happens.

I’d be glad the draft survived. I’d also be surprised that the agent exiting changed what I could recover from a message
I hadn’t sent.

#### Decision

Keep Undo and Redo with an unsent draft across an agent restart while Farhelm is running. Continue rejecting pastes
belonging to the closed editor, including ones that finish after the agent has restarted.

#### Why

The agent’s lifetime and the lifetime of my unfinished writing are different. An unexpected exit is a particularly bad
time to throw away the only remaining copy of text I just replaced.

There are two causes here. Making the editor read-only clears its history. Farhelm also resets its text to invalidate
outstanding clipboard reads, which independently clears history. Skipping one of those steps on the Mac wouldn’t fully
fix it.

I’d investigate taking responsibility for completing or cancelling the paste before handing the text to the editor. That
could also simplify the overlapping reads in Q4. It must preserve ordinary editing, multiple cursors and attachment
handling.

#### What the user would still run into

Quitting Farhelm still ends the editing session. Keeping unfinished drafts and their edit history on disk would be a
separate persistence decision. The maintainer has already declined persistence of unfinished drafts across app closure.

#### Doubts

The editor library makes this more complicated than the brief suggests. I’m unsure how much additional machinery
preserving history across recreated editors would require.

Option: B Confidence: unsure Limits: avoidable

### Q2: B, final answer

#### As the user

I’m rewriting a long follow-up when the agent exits unexpectedly. I restart it and my draft comes back. I press Undo to
recover the paragraph I just replaced. Nothing happens.

I’d be surprised that restarting the agent changed what I could recover from a message I hadn’t sent, particularly if I
hadn’t pasted anything.

#### Decision

Preserve Undo and Redo when the same unsent draft returns after an agent restart. Keep blocking late pastes, including
ones arriving after the restart.

#### Why

The agent exiting is outside my control. It shouldn’t cost me an earlier version of my writing when Farhelm still has
the editor open.

The Mac case is particularly compelling. The editor never needs to wait for a foreign clipboard there. Farhelm already
checks whether the session closed before handing over the paste.

Both the read-only switch and the unconditional cancellation after an earlier paste need attention. On Wayland,
cancellation must still cover outstanding editor reads that Farhelm’s record of the newest paste has forgotten.

#### What the user would still run into

A genuinely outstanding Wayland paste could still cost Undo if cancelling it requires resetting the editor. Eliminating
that risk requires controlling the actual insertion. It matters because an earlier version may contain the only copy of
something the user wrote.

Switching away and recreating the editor can also lose Undo. Preserving that would require keeping editing history
alongside the draft. Quitting remains the existing boundary for unfinished drafts.

#### Doubts

I’m unsure whether preserving history across recreated editors warrants the additional state.

#### What changed

C’s argument convinced me that preserving Undo on Mac is worth doing independently. A’s saving precedent carries less
weight here because the user never asked to save or finish editing.

Option: B Confidence: confident Limits: avoidable

### Q2: C, first answer

#### As the user

I'm composing a careful follow-up in an Antigravity (Farhelm) session's message box—rewriting a paragraph, deleting a
line, tweaking wording—when the agent finishes or exits. Farhelm keeps my unsent draft, so I restart the session and my
text comes right back. I decide I liked what I had before my last deletion and press Cmd+Z. Nothing happens. Losing Undo
on a draft that never left my screen—on a Mac, when I never even pasted anything—feels like a bug.

#### Decision

Plan a follow-up so closing a session keeps your unsent draft's Undo history intact when you restart, on macOS and
whenever no delayed clipboard paste is actually waiting on Linux, while still blocking late pastes from landing in a
closed or restarted session.

#### Why

Clearing Undo on every close is a new regression on macOS, the supported desktop platform, caused by a workaround for
Wayland's delayed clipboard on unsupported Linux.

Checking `direct_agent/view.rs` and `gpui-base`'s `TextareaState::paste` shows that `set_read_only(true)` in
`close_editor` is now redundant: Kit only starts an asynchronous clipboard read when `cx.read_from_clipboard()` returns
`None` (Wayland foreign clipboards), never on macOS, and `composer_pasted` already blocks `paste_via_kit` once closed.
Meanwhile, `close_editor` also calls `abandon_paste` whenever `paste_window` is set (even after an earlier synchronous
macOS paste), which calls `set_text` and wipes Undo too. Dropping `set_read_only` on close/reopen and running
`abandon_paste` only when Kit actually has an async read pending fixes the root cause cleanly and removes redundant
state.

#### What the user would still run into

- Switching to another session or closing the app before restarting still drops Undo history, because Farhelm persists
  only the draft text across view switches. Persisting undo stacks across sessions would avoid this, but it is
  pre-existing and small.
- On Linux/Wayland, if a foreign-program paste really is waiting inside the editor at the moment the session closes,
  cancelling it still resets Undo unless Kit exposes a way to cancel a pending paste without resetting text. That is
  rare and small.

#### Doubts

If `set_read_only(true)` was also meant to block a regular keystroke typed in the brief undrawn instant between a
session closing and the next frame hiding the box, that would need a separate check on edits without toggling
read-only—though typing into a still-visible box is deliberate user input.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I'm editing a follow-up in an Antigravity (Farhelm) session's message box—rewriting a paragraph, deleting a
sentence—when the agent exits unexpectedly. Farhelm keeps my unsent draft, so I restart the session and my text comes
back. I decide I preferred what I had before my last deletion and press Cmd+Z. Nothing happens. Losing Undo on a draft
that never left my screen—on a Mac, when I never even pasted anything—feels broken.

#### Decision

Plan a follow-up so closing a session preserves Undo and Redo in a kept unsent draft across an agent restart (on macOS,
and on Linux whenever no delayed clipboard paste is waiting), while still keeping late pastes out of closed or restarted
sessions.

#### Why

Unlike Rename saving (where I intentionally pressed Enter and see a read-only field while saving), an agent can exit
unexpectedly mid-edit. Losing Undo on macOS solely for a Wayland clipboard workaround on unsupported Linux is an
unnecessary regression.

Checking `direct_agent/view.rs` shows this does not add a second complex guard—it removes a redundant one.
`close_editor` currently both calls `set_read_only(true)` unconditionally and calls `abandon_paste` whenever
`paste_window` is set (even after a synchronous macOS paste). In `gpui-base`, Kit only starts an async read when
`cx.read_from_clipboard()` returns `None` (Wayland foreign clipboards), and `composer_pasted` already blocks
`paste_via_kit` once closed. Dropping `set_read_only` on close/reopen and running `abandon_paste` only when Kit actually
has an async read pending is simpler and preserves Undo on macOS and in ordinary Linux sessions without replacing Kit's
paste path.

#### What the user would still run into

- Switching to another session or closing Farhelm before restarting still drops Undo history, because Farhelm persists
  only the draft text across view switches (pre-existing, avoidable by persisting undo stacks, small).
- On Linux/Wayland, if a foreign-program paste really is waiting in the editor at the moment the session closes,
  `abandon_paste` still resets Undo unless Kit exposes a cancel-paste call (rare and small).

#### Doubts

None.

#### What changed

Held Option B (`confident`, `small`). Member A's best point—avoiding a second conditional mechanism in subtle timing
code—turns out to point the other way: `close_editor` already has two overlapping mechanisms (`set_read_only` and
`abandon_paste`), and keeping only a gated `abandon_paste` is cleaner. Unlike Member B, I wouldn't expand scope to
replace Kit's paste handling or persist Undo across view switches.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

An agent is writing a table, and my pointer rests on a shortened path or link in it. A short hint says that I can show
the full path. A new row changes the column widths, the hint disappears, and it returns a moment later. The table is
moving under my pointer anyway, so I'd hardly notice.

#### Decision

Option A. Leave the brief blink.

#### Why

- **Harmless:** the hint is one short sentence, it comes back by itself, and nothing I can do is affected.
- **Already improved:** before this work it stayed away until I moved the pointer off and back.
- **The alternative can mislead:** when columns move, a different piece of text may be under the pointer. Taking the
  hint down and checking again is reasonable. Holding it steady means guessing that the target hasn't changed, which
  risks a hint about the wrong thing.

#### What the user would still run into

- The hint can blink, perhaps more than once, while a table is being written. This is avoidable by recognizing that the
  same text is still under the pointer after the columns move. A typical user wouldn't be bothered, because it stops
  when the table is finished.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I’m reading an earlier expanded line while the agent builds a table further down the conversation. The little reminder
about shortening the line disappears briefly and comes back. I might notice it, particularly if the table changes
several times. I’m unlikely to have trouble understanding the conversation or using the control.

I’d care much more if an address stayed on screen after the link it described had moved.

#### Decision

Leave the brief interruption in hover help alone. Keep withdrawing link information when the text under the pointer may
have changed.

#### Why

The interruption affects a short reminder about how to use a control. The help returns without requiring me to leave the
line and find it again.

The brief overstates the delay slightly. The tooltip system can show help immediately following the disappearance of an
already visible tooltip. A fresh full delay isn’t inevitable.

The table movement guard also applies when a table elsewhere in the transcript changes. Keeping help perfectly steady
would require distinguishing a control that remains under the pointer from one whose contents or position changed, while
retaining the existing safeguards for links. That distinction has little value for this reminder.

#### What the user would still run into

Help can blink or take longer to settle during repeated column changes, even over an earlier line. This is avoidable by
checking whether the same control and help still apply after layout. It’s small because the user has to be hovering over
such a control during those changes, and the underlying action remains available.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

An agent is streaming a reply containing a table. While it streams, I happen to hover my mouse over an expanded
transcript line or a step's title to read its short hover tooltip. If a new row widens the table's columns, the tooltip
flickers off for a split second and comes right back (or restarts its brief hover delay if it hadn't appeared yet). Once
the table stops widening, it stays steady. Before this change, it vanished for good; a brief flicker during live table
streaming would barely register.

#### Decision

Leave the brief tooltip flicker during live table column updates as it is.

#### Why

The user impact is tiny: it only happens when hovering an expanded transcript line or drawer title during the brief
window a streaming table changes column widths, and the tooltip recovers automatically. In fact, `layers/tooltip.rs`
sets `stack.warm = true` when `end_tooltip` hides a showing tooltip, so an already-visible tooltip reappears on the very
next frame (a one-frame blink), not after the 300 ms hover delay; only a tooltip still waiting on its initial delay
restarts its wait.

The cause is `direct_agent/links.rs`: `table_moved` sets `folded_at` during render (because a widened table higher up
can re-wrap and shift rows below it under the pointer), which makes `line_help` return `false` for that frame until
`repainted` clears `folded_at` after paint. Eliminating that one-frame gap without letting a shifted link's row show
stale help would add fragile cross-phase state between table layout, link hit-testing, and tooltip settling, which isn't
worth it for a harmless flicker.

#### What the user would still run into

- Hovering an expanded transcript line or drawer title while a streaming table widens its columns can cause a one-frame
  blink on a showing tooltip, or restart the 300 ms delay if the tooltip hadn't appeared yet. Tracking whether rows at
  or above the pointer actually changed height, or deferring tooltip hiding past paint, would avoid this, but a typical
  user is unlikely to notice or mind.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I can't come up with a realistic situation. I'd have to paste from another program on Linux, paste again before the
first text arrives, have the second paste turn out empty, and have the session end in that same moment. I'd then see the
session-ended message and might wonder where my paste went. I'd copy it again.

#### Decision

Option A. Leave it as it is.

#### Why

- **Several unlikely things at once:** it needs two pastes on their way, an empty second one, and a session ending in
  between, on a platform where the desktop app isn't supported.
- **Tiny consequence:** the draft is untouched, nothing wrong is inserted, and the source text is still in the other
  program.
- **Already written down:** the rule about late pastes says that an earlier paste may get no notice when the user pastes
  again, and calls that accepted.
- **Cost:** remembering several pending pastes would add states to timing code that is already delicate.

#### What the user would still run into

- One dropped paste without an explanation. This is avoidable by remembering every pending paste instead of only the
  newest. A typical user would never meet it, because it needs that whole chain of events within a moment.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I paste something from another app. Nothing appears immediately, so I press Paste again. The agent exits before either
attempt finishes. When I restart it, the draft is unchanged.

I’d appreciate a message explaining what happened. Usually both attempts would be reading the same clipboard, though. I
struggle to come up with an ordinary reason why only the second would contain no text in that interval.

#### Decision

Keep the existing behavior. Don’t commission a separate fix for the missing notice when the newer paste is empty.

#### Why

Pasting again already gives up the earlier attempt’s claim to a notice. Farhelm reports when the latest text paste would
have landed and the session closing prevented it.

The remaining case needs a delayed clipboard, overlapping attempts, an empty result for the newer one and a session
closing at the relevant moment. No text is inserted into the wrong draft, and Farhelm neither sends a message nor
overwrites the clipboard.

Tracking every outstanding attempt solely to explain this combination would add bookkeeping to a path that already has
several overlapping reads. If Q2 simplifies that path, I’d take the opportunity to report a known discarded paste
without adding separate tracking just for this case.

#### What the user would still run into

Occasionally neither paste lands and there’s no explanation. Keeping the earlier attempt’s outcome until the newer one
settles would avoid that. The combination above makes this a small inconvenience.

#### Doubts

The historical rare-glitches recommendation cited in the brief was marked unreviewed. My decision rests on the
circumstances and consequences here.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I'm using Farhelm on Linux with Wayland. I paste text from another program into an agent's message box, and in the
milliseconds before that program answers, I somehow empty my clipboard, press Paste a second time, and at that exact
moment the agent's session closes. My draft stays completely untouched and the session clearly shows as closed, just
without a notice saying the earlier paste wasn't added. I can hardly imagine actually doing this, and even if I did,
nothing is wrong with my draft.

#### Decision

Leave this as it is: omit the late-paste notice when a newer empty paste overtakes an earlier pending paste just as the
session closes.

#### Why

This is a four-way coincidence on an unsupported desktop platform (Linux/Wayland): an earlier foreign paste must have
already passed Farhelm's first read into the editor's second read (`waiting.with_editor.is_some()`), a second Paste must
start _before_ the session closes (overwriting `waiting_paste`), the session must close before either finishes, and the
second clipboard must turn out empty (so `R-3FK26` keeps it silent). If the earlier paste hadn't reached the editor yet,
the second Paste already superseded it regardless of closing; if the second Paste happened after closing, `late_paste`
is already preserved.

Nothing is inserted into the draft and nothing is lost. Tracking superseded in-flight pastes in `direct_agent/view.rs`
solely to show a notice in this extreme corner case adds state for negligible benefit.

#### What the user would still run into

- In that four-way Wayland timing case, no notice appears for the superseded earlier paste, though the draft and
  clipboard stay untouched. Remembering whether an earlier paste was still with the editor when a new paste arrives
  would avoid this, but a typical user will essentially never encounter it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

My saved command that runs after cloning has Windows line endings and fails. I clear the box in Settings and paste the
same command again from the file it came from. On a Mac that fixes it. On Linux with Wayland the line endings stay, and
the command keeps failing. That would puzzle me, but few people would ever get there.

#### Decision

Option A. Leave it as it is.

#### Why

- **Very narrow:** it needs a command saved with Windows line endings before this fix, Linux with Wayland, a copy from
  another program, and exactly the same text. New pastes no longer save such line endings, so these commands become
  rarer. The Linux desktop app isn't supported.
- **Nothing gets worse:** the result is what was already saved.
- **Easy ways out:** from reading the code, the box remembers the old text only while it is open. Clearing, saving and
  reopening Settings before pasting should work, and so should pasting text that differs at all.
- **Cost:** the text box library reports a late paste and an Undo in the same way. Telling them apart risks breaking
  Undo, which has to restore the saved command exactly.

#### What the user would still run into

- Pasting the identical command can leave its Windows line endings in place, with nothing on screen saying so. This is
  avoidable by tracking whether a change came from a paste. A typical user won't run into it, for the reasons above.

#### Doubts

If the Linux desktop app becomes supported, this deserves another look, because pasting again is the natural attempt at
a repair.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

My saved post-clone command has Windows line endings and fails. I clear the box and paste the same command from its
source. On a Mac that repairs it. On Linux with Wayland it doesn't, and nothing tells me. That would be frustrating, but
very few people could get there.

#### Decision

Option A. Don't plan work for this case alone.

#### Why

- **Narrow and shrinking:** it needs a command saved before this fix, the unsupported Linux desktop app with Wayland,
  another program's clipboard, and identical text.
- **Nothing gets worse:** the command stays as it was saved.
- **A targeted fix is risky:** the text box reports a late paste and an Undo in the same way. A wrong guess would change
  a saved command when the user presses Undo.
- **It may disappear anyway:** if the work in Q7 also takes over late pastes, Farhelm will know what was pasted.

#### What the user would still run into

- Pasting the identical command can keep its Windows line endings without saying so. This is avoidable by having Farhelm
  handle late pastes itself. A typical user won't meet it. From the code, clearing, saving and reopening Settings before
  pasting should get around it.

#### Doubts

If the Linux desktop app becomes supported, I'd switch to B.

#### What changed

My answer didn't change. B's best argument is that people with a broken command are the ones likely to paste it again,
and that is right. It makes the case less of a coincidence, but it doesn't widen the group beyond an unsupported
platform.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

My post-clone command keeps failing because I copied a script with Windows line endings. I hear that Farhelm now fixes
those on paste. I clear the command, copy it again from the original document, paste it and save. The next checkout
fails in exactly the same way.

That’s a plausible sequence specifically for someone affected by the original bug. The command looks right throughout,
so I have little chance of working out why the fix didn’t work.

#### Decision

Convert Windows line endings in newly pasted text, including when it matches an earlier version of the command. Preserve
the original line endings when I undo an edit.

#### Why

Pasting the original again is a natural attempt to repair an existing command. The conditions aren’t independent
coincidences. Someone with a broken stored command is particularly likely to return to the same source.

The current workaround remembers every distinct earlier field value containing a carriage return and assumes that seeing
one again means Undo. It also skips conversion of newly pasted text whenever the field already contains a carriage
return.

Distinguishing an incoming paste from an ordinary edit would address both problems and remove the need to remember
complete earlier values. I’d do this together with the paste work in Q7.

#### What the user would still run into

Opening a stored command or making an unrelated edit still leaves its original line endings intact. That’s intentional
because changing existing shell text can change what runs. Replacing the affected text by pasting it again would work.

#### Doubts

The practical incidence is probably low on Wayland. I’d be less inclined to pursue this independently if the shared
paste work proved expensive.

Option: B Confidence: confident Limits: none

### Q5: B, final answer

#### As the user

My post-clone command fails because I originally copied it from a Windows file. I clear it and paste it again after
upgrading Farhelm. The next checkout fails exactly as before.

That’s particularly puzzling because I’ve just tried the repair that the new paste behavior should make possible.

#### Decision

Convert newly pasted Windows line endings even when the text matches an earlier version of the command. Preserve stored
line endings through Undo. Include this in the shared paste work from Q7.

#### Why

The conditions aren’t independent coincidences. Someone with a broken stored command is especially likely to paste the
original again.

The existing workaround recognizes Undo by remembering earlier field contents. It also leaves newly pasted carriage
returns alone whenever the field already contains one. That makes the problem broader than the identical-text example
suggests.

I agree that guessing whether a change was Undo by tracking shortcuts and menu actions would be fragile. The better
approach is to handle incoming clipboard text before it becomes an ordinary edit. That also addresses the lost Undo on
delayed pastes.

#### What the user would still run into

Opening an existing command or editing an unrelated part would preserve its stored line endings. That’s deliberate.
Changing existing shell text without an explicit replacement can change what runs.

#### Doubts

I wouldn’t commission a separate redesign of Wayland clipboard handling solely for this case. Its value depends
substantially on sharing the work with Q7.

#### What changed

A and C make a persuasive case against a dedicated workaround. They haven’t persuaded me to keep distinguishing pastes
from Undo by comparing complete field contents if we’re already fixing how pastes enter the editor.

Option: B Confidence: unsure Limits: none

### Q5: C, first answer

#### As the user

I'm on Linux with Wayland editing a post-clone command in Settings that already has Windows line endings stored in it. I
select all, clear the box, and paste the exact same Windows-line-ending text back from another program. Instead of
converting the line endings to ordinary ones, Farhelm keeps the exact Windows line endings that were already stored
there. I wouldn't expect to do this in ordinary work—if I wanted different line endings I'd edit them, and if I cleared
and pasted the same thing back I just got back what was already saved.

#### Decision

Leave this as it is: re-pasting the exact same previously stored Windows-line-ending text from another program on
Wayland keeps those stored line endings.

#### Why

New pastes of Windows-line-ending commands already normalize cleanly everywhere (including on Wayland), so hitting this
requires an unsupported platform (Linux/Wayland), a command that _already_ had Windows line endings stored, clearing it,
and pasting byte-for-byte identical text from another program. Even then, the result is the exact text already stored.

In `components/text_input.rs`, `TextInputState::subscribe` keeps `with_returns` so Undo after deleting a stored carriage
return restores it (`R-GG4C8`), because Kit emits the same `InputEvent::Change` for Undo and for async Wayland pastes
(which bypass `Textarea::on_paste`). Distinguishing them would require tracking Undo/Redo actions across shortcuts and
menus or patching Kit's async paste path—real fragility for an almost unreachable, benign edge case.

#### What the user would still run into

- On Linux/Wayland, clearing a stored Windows-line-ending post-clone command and pasting the exact same text from
  another program keeps its original Windows line endings instead of normalizing them. Patching Kit to fire `on_paste`
  for async pastes or tracking Undo state explicitly would avoid this, but a typical user won't hit or mind it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I'm editing a post-clone command in Settings that already has Windows line endings stored in it. If I'm on a Mac and
clear the box to paste the command again from the original file, Farhelm converts the line endings and fixes it. Only on
Linux with Wayland, pasting the exact same text from another program without closing Settings in between keeps the
stored Windows line endings, leaving the command unchanged from what was already saved.

#### Decision

Leave this as it is: re-pasting the exact same previously stored Windows-line-ending text from another program on
Wayland keeps those stored line endings.

#### Why

Member B is right that re-pasting from the original source is a natural repair attempt—and on macOS (the supported
desktop platform) and same-app Linux copies, that repair _already works_ through `paste_with_plain_line_breaks`. Only
Linux/Wayland foreign-program pastes bypass `Textarea::on_paste` (in `gpui-component`, `paste_handler` runs only when
`cx.read_from_clipboard()` returns `Some`).

Fixing Q7 for synchronous pastes only needs pre-insert conversion inside `on_paste`, not taking over Kit's async Wayland
clipboard pipeline for `Field::Area` (which would also have to reproduce or hand back Kit's private multi-cursor line
distribution). So Q5 does not come for free with Q7, and building async clipboard takeover in form boxes solely for this
pre-existing-CRLF corner case on an unsupported desktop platform isn't worth the complexity.

#### What the user would still run into

- On Linux/Wayland, clearing a stored Windows-line-ending post-clone command and pasting byte-for-byte identical text
  from another program (or pasting into a box that still contains another carriage return) keeps Windows line endings
  without a warning. Intercepting async Wayland pastes in `Field::Area` or patching Kit would avoid this, but a typical
  user won't encounter it (and closing/reopening Settings or editing any character works around it).

#### Doubts

None.

#### What changed

Held Option A. Member B's strongest argument—that re-pasting the original document is a natural repair and could
piggyback on Q7—doesn't hold up once checked against the code: the repair already works on macOS, and Q7's synchronous
`on_paste` fix doesn't require taking over Wayland async pastes in `Field::Area`.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I place three cursors in a first message and paste two lines copied from a Windows file. Both lines land at all three
places, as they should. If I keep typing, the text goes in at only one place. I'd notice at once, undo what I typed, and
set the cursors again.

#### Decision

Option A. Leave it as it is.

#### Why

- **Rare combination:** several cursors in a form's text box, Windows line endings, and a different number of lines than
  cursors.
- **Nothing is lost:** the pasted text is complete and correct everywhere. The change is visible as soon as I look or
  type.
- **The common case works:** when the number of lines matches the number of cursors, each cursor gets its own line and
  stays.
- **Cost:** a fix is probably small, but it needs its own handling of cursor positions and its own tests, for something
  people do almost never.

#### What the user would still run into

- Only one cursor is left after such a paste. This is avoidable by putting the other cursors back afterwards. A typical
  user wouldn't meet it, because few people use several cursors in these boxes at all.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I set several cursors in a first message, paste lines copied from a Windows file, and keep typing. On a Mac, as far as I
can tell from the code, all my cursors stay. On Linux with Wayland, a paste from another program can leave me with one.
I'd see that when I typed, and set them again.

#### Decision

Option A. Leave it as it is.

#### Why

- **The problem is smaller than described:** the brief and the chair's note say that an ordinary paste also drops the
  extra cursors. I checked the text box library, and B is right. It puts a cursor after each pasted copy, and its last
  step moves only the active one.
- **What remains is rare:** the loss needs a late paste on Wayland, where Farhelm replaces the whole text afterwards and
  restores one cursor.
- **Nothing is lost:** the pasted text is complete everywhere.

#### What the user would still run into

- On Linux with Wayland, such a paste leaves one cursor. This is avoidable by converting the text before it goes in. A
  typical user won't meet it, because it needs several cursors, Windows line endings and an unsupported platform.

#### Doubts

I read the library's code and didn't run it. No existing test covers cursors after a paste with a different number of
lines.

#### What changed

My answer stays, but my description was wrong. I had said that only one cursor is left on every platform. B's correction
makes the case for a separate fix weaker, not stronger. If the work in Q7 covers late pastes, this goes away with it.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I put cursors in three places in a template, paste the same two-line instruction at each, then start typing the
qualification that should follow all three copies. It appears only once. If I don’t notice immediately, I save a
template with subtly different instructions.

The pasted text is there, but I’ve lost the selection I deliberately set up. I wouldn’t think to check what kind of line
endings another application copied.

#### Decision

Preserve every cursor after the paste. Include this in the shared handling of pasted line endings.

#### Why

The brief appears to overstate the affected platforms. In the pinned editor library, the ordinary replacement used for a
mismatched line count applies the edit at every cursor and retains the resulting cursors. Its final cursor adjustment
changes only the active one.

The clear loss occurs when text from another Wayland application bypasses that conversion. Farhelm subsequently replaces
the entire field with normalized text and restores just one caret.

That makes this a narrower problem than advertised, but also gives it the same cause as the lost Undo in Q7. Converting
incoming text before inserting it would let the editor retain its existing behavior. There’s little reason to accept a
separate cursor limitation if that work goes ahead.

#### What the user would still run into

When the line count matches the cursor count, each cursor still gets one line. Otherwise each gets the whole paste.
That’s the existing editor convention and is useful in both cases.

#### Doubts

I checked the pinned library and Farhelm’s handling by reading them. I couldn’t establish a cursor collapse on the
ordinary synchronous path.

Option: B Confidence: confident Limits: none

### Q6: B, final answer

#### As the user

I place three cursors in a template and paste a two-line instruction at each. Then I type a qualification intended for
all three copies. If only one receives it, I have to notice the difference and place the cursors again.

That’s annoying, although the original paste itself succeeded.

#### Decision

Preserve the cursors when converting pasted line endings. Address the actual cursor loss as part of Q7’s shared paste
work, without adding special cursor-restoration logic to ordinary pastes.

#### Why

I rechecked the pinned editor library because the chair’s factual note contradicts my earlier reading.

In `gpui-base` 1.1.0, `state.rs:4303`, `set_cursor_to` changes only the active selection. Its underlying accessor in
`cursor.rs:155` returns the first selection without removing the others. The preceding batch edit creates a cursor for
each insertion. Removing additional cursors is a separate operation.

Consequently, the ordinary synchronous replacement already preserves distinct cursors. The delayed Wayland conversion
genuinely loses them because Farhelm replaces the entire text and restores one caret.

Converting that incoming paste before insertion would let the editor retain its own cursor handling.

#### What the user would still run into

Matching line and cursor counts continue to distribute one line per cursor. Different counts continue to paste the
complete text at each. Both are useful existing behaviors.

#### Doubts

I verified this by source inspection only.

#### What changed

A and C are right that calculating replacement cursor offsets ourselves would be disproportionate. The library already
calculates them. The chair’s interpretation of `set_cursor_to` doesn’t hold against its implementation, so I still favor
preserving them through the shared fix.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

In a multiline form box like the launcher's initial prompt or Settings' post-clone command, I deliberately place
multiple cursors and paste a multi-line snippet copied with Windows line endings whose number of lines doesn't match how
many cursors I placed. Farhelm converts the line endings cleanly and inserts the full snippet at every cursor, so all my
text is right, but it collapses my extra cursors back down to one. If I want to keep typing at all those spots
afterward, I have to place the extra cursors again. That's a minor annoyance in an unusual multi-cursor form edit.

#### Decision

Leave this as it is: keep pasting the normalized text cleanly at every cursor without adding custom cursor-restoration
logic for this mismatched multi-cursor case.

#### Why

All pasted text lands intact with plain line breaks at every cursor, nothing is lost, and the primary multi-cursor paste
workflow (pasting N lines into N cursors) already goes through Kit's native paste and keeps every cursor. This only
affects form growing boxes (`Field::Area`, not the agent message composer) when the user combines multi-cursor editing,
Windows line endings, and a mismatched line count.

In `gpui-base`, `TextareaState::replace` inserts at every selection via `replace_text_in_range_silent` and then calls
`set_cursor_to(end)`, collapsing to one cursor. Preserving every cursor from `paste_with_plain_line_breaks` would
require manually recomputing merged, ordered UTF-8 selection offsets around Kit's `replace` (or patching Kit), risking
subtle offset bugs for a narrow, harmless edge case.

#### What the user would still run into

- Pasting Windows-line-ending text whose line count doesn't match the number of cursors in a form box collapses back to
  a single cursor after inserting the text at every cursor. Computing and restoring all post-paste cursor offsets via
  `set_selections` (or patching Kit) would avoid this, but a typical user is unlikely to run into or be bothered by it
  in form boxes.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

On a Mac (or copying within Farhelm on Linux), placing multiple cursors in a multiline form box and pasting
Windows-line-ending text with a different number of lines already inserts the normalized text at every cursor and keeps
every cursor intact. Only on Linux with Wayland, when pasting from another program, does normalizing the line endings
collapse the extra cursors back to one—while still leaving all pasted text intact at every spot.

#### Decision

Leave this as it is: do not add async Wayland paste takeover for form boxes just to preserve extra cursors in that
narrow Wayland-only case.

#### Why

Member B's code check caught an important error in the brief (and in my first answer): in `gpui-base`,
`TextareaState::replace` calls `replace_text_in_range_silent` (which runs `replace_text_in_ranges` and preserves all
resulting cursors via `self.selections.replace_all(new_selections)`) and then `set_cursor_to(end)` (line 4303), which
updates only `active_selection_mut()` without removing other cursors.

That means synchronous pastes (`paste_with_plain_line_breaks` on macOS and same-app Linux) _already_ keep every cursor!
The cursor collapse occurs only on Linux/Wayland foreign-program pastes, where `TextInputState::subscribe` falls back to
`make_line_breaks_plain` (`area.set_value(...)`). That makes the problem even narrower than advertised—five simultaneous
conditions on an unsupported desktop platform with no lost text—and because Q7 doesn't require replacing Kit's async
Wayland paste path in `Field::Area`, fixing this isn't free.

#### What the user would still run into

- On Linux/Wayland, pasting Windows-line-ending text from another program with multiple cursors and a mismatched line
  count into a form box collapses back to one cursor, though all text lands cleanly at every cursor. Intercepting async
  Wayland pastes in `Field::Area` (or patching Kit) would avoid this, but a typical user won't hit it.

#### Doubts

None.

#### What changed

Held Option A, with corrected facts. Member B rightly caught that `TextareaState::replace` does not collapse extra
cursors on synchronous pastes; verifying `set_cursor_to` and `replace_text_in_ranges` in `gpui-base` confirmed it
happens only on Wayland async foreign pastes, which actually strengthens Option A.

Option: A Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I've written a long first message in the launcher. I select a paragraph and paste something from a web page over it.
Codes such as `<U+200B>` appear, so I press Undo to get my paragraph back. Nothing happens. My paragraph is gone, and so
is every earlier step. Undo right after a bad paste is a reflex, and the codes are exactly what would make me press it.

#### Decision

Option B. Plan a small follow-up so that Undo takes back a paste that brought invisible characters, and restores the
text it replaced. This should cover the launcher and template editor fields that show such codes. I found nothing else
that needs action.

#### Why

- **It loses the user's work:** the replaced text can't be recovered from the field.
- **The stated reason isn't fundamental:** the plan says that keeping Undo would bring the raw character back, to be
  turned into a code again. That is true only because the character goes in first and is converted afterwards.
- **The better method already exists:** the same change converts Windows line endings before inserting them, precisely
  so that Undo works. Codes can be written the same way, for a modest change in the shared text field.

The report mentions this limit, but as something settled. The untested Mac copy case it also lists needs no manual
check.

#### What the user would still run into

- On Linux with Wayland, text from another program would still reset Undo, because it bypasses that step. This is
  avoidable with separate handling. Few would meet it, because the desktop app isn't supported there.
- An invisible character that arrives without a paste, for example from an input method, would also still reset Undo.
  This is avoidable, but rare.

#### Doubts

I read the code and didn't run it. Some characters count as invisible only next to certain others, so the edges of a
paste need care.

Option: B Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I select a paragraph in a first message or a template and paste a replacement from a web page. Codes such as `<U+200B>`
appear. I press Undo at once to get my paragraph back, and nothing happens. It's gone, along with every earlier step.

#### Decision

Option B. Plan a follow-up so that Undo takes back a paste that brought invisible characters, and restores the text it
replaced. It covers the launcher and template editor fields that show such codes.

#### Why

- **It loses the user's work** right after an ordinary edit, on the supported platform.
- **Nothing fundamental requires it:** Undo gets stuck only because the raw character goes in first and is converted
  afterwards. Windows line endings are already converted before they go in, and Undo works there.
- **B's second bug is real but harmless:** after Clear, a template with exactly the text I had pasted opens editable
  instead of locked. Its codes are still visible, so nothing is hidden. Making Clear forget the earlier edit looks like
  a tiny change, so it can go along with Q1.
- **No separate Mac test work:** the Mac copy path uses the same selection check that was fixed and tested here. A test
  is welcome if someone changes that code.

#### What the user would still run into

- On Linux with Wayland, a paste from another program could still reset Undo. This is avoidable if these fields handle
  the whole paste themselves, as the agent's message box partly does. I'd include it if it comes cheaply. The Linux
  desktop app isn't supported.
- An invisible character that arrives without a paste, such as from an input method, still resets Undo. This is
  avoidable, but rare, and it seldom replaces a paragraph.

#### Doubts

Whether a character counts as invisible can depend on its neighbors, so the edges of a paste need care. So does a paste
that puts one line at each cursor.

#### What changed

My answer stays B, and I added the small Clear fix from B. C calls everything else settled, but doesn't address the lost
paragraph. That the plan accepted this limit doesn't make it necessary, because the same change already avoids it for
line endings.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I select a paragraph of a first message and paste a replacement from a web page. A joined emoji appears with a visible
character code. I decide the old paragraph was better and press Undo. Nothing happens. My original paragraph is gone.

This is considerably worse than losing Undo after restarting an agent. I’m still in the same box, immediately after a
perfectly ordinary edit.

#### Decision

Make a paste that needs visible character codes or converted line endings one undoable edit, preserving earlier edits
too. Also correct when a newly loaded initial prompt is locked, and add automated coverage for copying with competing
selections on a Mac.

#### Why

The report acknowledges that displaying codes resets Undo. The same happens when Farhelm converts a delayed Wayland
paste. Both use whole-field replacement, which clears history. The user can lose selected text immediately. Convert
incoming text as part of the edit, or group the edit and its display correction into one undoable operation. Undo must
never get stuck repeatedly restoring and converting the same character.

There’s a separate reproducible sequence by inspection. Paste a prompt containing an invisible character, press Clear
initial prompt, then load a template containing that same prompt. The launcher remembers the last hand-edited text and
mistakes equality for evidence that the newly loaded value was edited. Track which action supplied the current value.
Use that distinction for Q1 too.

The Mac copy logic looks correct. An automated test should establish that a focused block selection with an empty first
row beats selected transcript rows, including through Edit → Copy.

#### What the user would still run into

A complete character code in an edited field still stands for its character. The maintainer explicitly chose that
interpretation.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q7: B, final answer

#### As the user

I select a paragraph of my first message and paste a replacement from a web page. Unexpected character codes appear, so
I immediately press Undo. Nothing happens. The paragraph I wrote is gone.

Separately, I paste a message containing an invisible character, clear it, then load a template containing that message.
It’s editable this time, although opening the same template in a fresh launcher locks it.

#### Decision

Make pasting text that needs visible character codes or converted line endings one undoable edit, preserving earlier
edits. Apply the loaded-text protection consistently whenever a template replaces the initial prompt.

#### Why

Undo is the natural response to a bad paste. Losing the selected paragraph is a direct loss of work during ordinary
editing.

The current conversion replaces the whole field after insertion. Keeping that replacement as a separate undoable step
would indeed cause repeated conversion. Converting before insertion or grouping the changes into one edit avoids that
problem. Include delayed clipboard delivery and account for characters whose visibility depends on neighboring text.

The launcher separately remembers the last hand-edited prompt and compares its contents with the current one. Clear
doesn’t reset that record. A template supplying the same text can therefore inherit an earlier edit’s status. Track
whether the current value was supplied by the user or loaded, sharing the distinction with Q1.

#### What the user would still run into

A complete character code in an edited field continues to stand for its character. That’s the maintainer’s explicit
choice.

#### Doubts

None.

#### What changed

A’s example reinforces the importance of immediate Undo. C convinced me that the existing shared selection tests and
inspected Mac copy logic are adequate evidence. I withdraw the separate Mac test recommendation. The Clear-then-load
case remains a concrete inconsistency worth fixing alongside Q1.

Option: B Confidence: confident Limits: none

### Q7: C, first answer

#### As the user

Everything else from this work behaves cleanly: links stay hovered while I type, transcript hover help returns after
crossing a link, block selections with an empty first line copy and cut properly, Ctrl+Insert only copies, pasted
Windows line endings in post-clone commands and prompts become plain line breaks while stored commands survive Undo,
hidden characters appear immediately as codes while editing, and the late-paste warning reads clearly whether the
session is closed or already restarted. Nothing else gets in my way.

#### Decision

Nothing else needs a fix, follow-up, or decision beyond Q1–Q6.

#### Why

Checking all five commits (`a45bd8df7`, `9ae53ada4`, `f7900cdf2`, `67fc6b819`, `0d4569fb3`), the plan, and the report
shows the rest is settled cleanly:

- The landing review caught and fixed the stored post-clone command Undo bug and removed the newly settled
  `pasted-post-clone-keeps-carriage-returns.md` finding; all eight queue items are cleanly closed.
- The wording review updated `LATE_PASTE_TEXT` to
  `"The prompt editor closed before your paste finished, so the text wasn't added."`, which fits both closed and
  reopened surfaces.
- The four minor rule additions (`R-KYSGE` press suppression and the three `R-5W6NH` clarifications) accurately record
  agreed behavior without weakening any promise.
- The Mac transcript-copy path (`direct_agent/view.rs:6979`) calls the exact `TextInputState::selection_empty` helper
  now fixed and unit-tested for multi-line block selections; missing a dedicated Mac-only test does not warrant a
  follow-up or manual test pass.
- `with_returns` in `components/text_input.rs` retains prior carriage-return snapshots for the lifetime of an open form,
  which is negligible for short-lived Settings dialogs.

#### What the user would still run into

- Beyond Q1–Q6, the Mac transcript-copy interaction with a block selection in the message box relies on unit tests of
  the shared selection check plus code review rather than a dedicated Mac-platform test, and an open Settings form
  editing a stored CRLF command retains prior text snapshots in memory until closed. Neither is fundamental, and neither
  should affect a typical user.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I've written a long first message in the launcher (or a template prompt). I select a paragraph and paste text from a web
page or chat over it. A joined emoji or zero-width space turns into a `<U+200D>` or `<U+200B>` code, so I immediately
press Undo to get my paragraph back. Nothing happens—my paragraph is gone for good. Separately, if I paste a prompt with
a hidden character, click Clear initial prompt, and then load a template with that same prompt, Farhelm leaves the newly
loaded template prompt editable instead of locking it like any other loaded template.

#### Decision

Plan a follow-up so pasting text with invisible characters into editable launcher or template fields converts them to
visible codes as one undoable edit—keeping Undo intact so you can recover replaced text—and track whether a launcher
prompt (and wrapper prefix in Q1) was hand-edited rather than relying on text equality alone.

#### Why

Both Members A and B caught a real lost-work bug I missed by accepting the report's rationale at face value. Seeing
unexpected `<U+XXXX>` codes replace a selected paragraph makes pressing Undo an immediate reflex, and losing
user-written text is never small.

The report's excuse (that Undo would restore raw characters and loop) is true only because `respell_text` runs _after_
insertion via `set_text`. Converting invisible characters before insertion in `on_paste`—the exact pattern `#6325`
already uses for Windows line endings in `paste_with_plain_line_breaks`—makes the paste a single atomic undoable edit
via `replace(...)`, cleanly restoring the replaced paragraph.

Member B also caught a genuine bug in `Launcher::clear_prompt` (`launcher/view.rs:2081`): it empties `draft.prompt`
without clearing `opened.prompt`, so loading a template with the same text mistakenly matches `opened.prompt` and skips
locking (`R-C4JRZ`). Fixing origin tracking takes a few lines and prevents repeating the same mistake in Q1's `wrapper`
follow-up. (Adding a unit test for `CopyTerminalSelection` with an empty-first-row block selection is also cheap, since
that action isn't Mac-gated in `direct_agent/view.rs:11326`, though secondary.)

#### What the user would still run into

- On Linux/Wayland, pasting invisible characters from another program bypasses `on_paste` and still falls back to
  `respell_text`, resetting Undo (avoidable by intercepting async Wayland pastes; small on an unsupported platform).
- Rare non-paste paths that expose a hidden character (an input method committing one, or deleting the base character of
  a combined emoji) still fall back to `respell_text` and reset Undo (avoidable with custom undo grouping, small).

#### Doubts

Edge cases where a character is hidden only depending on its neighbor (such as a variation selector pasted next to an
emoji) will need care around the selection boundaries in `on_paste`.

#### What changed

Changed from Option A to Option B. Member A and Member B both identified that resetting Undo on pasted invisible
characters permanently destroys a paragraph you just pasted over—and that converting in `on_paste` before insertion
avoids it using the same mechanism already built for Windows line endings. I also adopted Member B's verified
`clear_prompt` / `opened.prompt` bug so loaded templates always lock properly.

Option: B Confidence: confident Limits: small
