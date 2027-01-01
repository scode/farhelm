# Leftovers from selecting text in direct-agent replies and tables

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of transcript-text-selection
- Commit: f92ccd8a264e355ddea86e6223422c88cef75862
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After adding character-level text selection and copying in direct-agent replies and Markdown tables, three questions
remained:

- **Q1 (Slipped click overwriting clipboard):** Dragging more than four pixels copies immediately on mouse release. If
  you copied something elsewhere and your pointer slips slightly while clicking a tool row or a collapsible work-group
  heading to open it, the row stays closed and your clipboard is silently replaced with a few characters (or the group's
  summary line as one unit). Should Farhelm change the drag threshold or add a copy notice now, or leave it as landed?
- **Q2 (Approximate boundaries inside joined glyphs):** When a font draws several characters as one combined shape,
  Farhelm divides that shape's width evenly to find where your pointer landed. Should Farhelm pursue richer font
  measurements for exact sub-shape boundaries, or leave it as landed?
- **Q3 (Anything else):** Beyond those two points and the separate conversation-history scheduling question, does
  anything else from this selection work need attention?

## As the user

- **Q1:** I copy an error message from another window and click a tool call row in a chat to inspect it. If my hand
  slips a little past four pixels across a letter boundary, the row stays closed, those letters highlight, and my
  clipboard is replaced. I would be annoyed to re-copy the error, though I would be more frustrated if short deliberate
  selections stopped working or a popup flashed every time I copied text.
- **Q2:** I drag across part of a command or word where two letters are drawn together as one shape. The live highlight
  immediately shows which letters are selected, so nudging the pointer by a pixel gets the exact text I want.
- **Q3:** Dragging over words, wrapped lines, folded commands, and table cells now highlights and copies just what I
  picked across Antigravity, Codex, and Claude Code. However, dragging past the bottom edge of a long reply still does
  not scroll the conversation the way a shell tab does, and two old user-experience notes still describe the pre-fix
  whole-line selection and command-copying problems.

## Decision

- **Q1 — Confident:** Leave as landed, with no follow-up; keep the four-pixel drag threshold and immediate
  copy-on-release gesture, and leave the narrowed slipped-click feedback note in the queue unless everyday use shows it
  is frequent.
  - _Limits:_ A click that slips more than four pixels across a letter boundary (or anywhere on a collapsible work-group
    heading, which copies its summary line as a single unit) still replaces the clipboard without opening the row. This
    is avoidable by raising the threshold, requiring an explicit Copy command, or showing a notice, and small because
    four pixels already filters ordinary wobble, the unopened row and highlight signal what happened, and raising the
    threshold or removing copy-on-release would hurt deliberate short selections.
- **Q2 — Confident:** Leave as landed, with no follow-up; keep dividing the width of combined multi-character shapes
  evenly (accented letters and emoji already stay whole).
  - _Limits:_ In a proportional font that joins letters of unequal widths into one shape, the split point inside that
    shape can be off by a pixel or two. This is avoidable where font tables supply exact caret positions, and small
    because monospace code ligatures already have equal cell widths and the live highlight makes adjusting effortless.
- **Q3 — Tentative:** Keep all product code as landed with no new feature plan from this review, and make a small direct
  bookkeeping cleanup to remove the resolved whole-line-selection note from the user-experience tweaks list and update
  the nearby command-copying note so it matches what now works. Leave auto-scrolling while dragging past the edge of a
  long reply to be prioritized alongside other user-experience improvements.
  - _Limits:_ Dragging past the top or bottom edge of a multi-screen reply still does not scroll the conversation
    automatically (avoidable by adding edge-drag scrolling, and rated significant by two members because copying long
    replies is common and shell tabs already scroll that way), Ctrl+C on Linux still interrupts or clears instead of
    copying highlighted text (avoidable and small, since release already copied it and terminals work the same way), and
    native Mac font layout has not been checked on a real Mac (avoidable and small given automated layout coverage).

## Why

(Questions Q1–Q3 above were asked as Q4–Q6 in the shared direct-agent brief, so the member answers below keep their
original Q4–Q6 labels.)

- **Q1 (Q4 in brief):** Before `#7512`, a >4 px slip copied an entire paragraph; now `DRAG_SLOP` (4 px) filters normal
  mouse jitter (unlike terminals' 0 px selection bug) and ordinary text also requires crossing a character boundary.
  Special-casing clickable rows would make copying behave inconsistently without visible reason, and a toast on every
  release would add constant noise without restoring overwritten clipboard text.
- **Q2 (Q5 in brief):** In `crates/gui/farhelm-gui/src/host_text.rs` (`SelectionGeometry::new`), grapheme clusters with
  combining marks already stay whole; even division only applies inside multi-grapheme ligatures. Plumbing platform
  font-shaper caret tables (`GDEF`/`lcar`) through GPUI adds fragile cross-platform complexity for virtually no user
  gain.
- **Q3 (Q6 in brief):** Commit `2c2fd40fe` (#7512) met all agreed selection gestures and fixed landing edge cases, but
  left `efforts/user-experience-tweaks/transcript-selects-whole-lines-only.md` (which the plan asked to check at
  delivery) listed as an open `high` item, and left `ran-command-has-no-clean-copy.md` partly stale now that dragging
  over a folded command copies just the command without `run ` or status/time. Cleaning up both notes directly avoids
  wasted triage. Meanwhile, `transcript-drag-does-not-scroll.md` is already tracked in
  `efforts/user-experience-tweaks/INDEX.md` with competing designs (drag-scroll vs. a Copy reply button), so it belongs
  in that effort's prioritization rather than reopening this review.

## Where the members differed

- **Q1 and Q2 (Q4 and Q5 in brief):** All three members agreed unanimously and confidently from Round 1.
- **Q3 (Q6 in brief):** In Round 1, A chose Option A (nothing else needed here), B chose `other` (plan drag-scrolling
  plus retire the resolved whole-line note), and C chose `other` (direct housekeeping cleanup only for the two stale
  notes, no new plan). In Round 2, all three used `other` (requiring a manual comparison beyond option letters): all
  three agreed on keeping the landed code and cleaning up both stale notes directly, and B moved to join C in leaving
  drag-scrolling to `user-experience-tweaks` prioritization rather than spawning a plan here, while A preferred
  proposing drag-scrolling as a separate plan in that effort's review. Because A and B both marked the lack of
  drag-scrolling an avoidable limit that matters (and A differed slightly on proposing a plan), the outcome for Q3 is
  tentative. The best argument for planning drag-scrolling immediately is that copying multi-screen replies is common
  and shell tabs in the same session already scroll while dragging.

## Members' answers

### Q4: A, first answer

#### As the user

I copy an error, click a tool call to check something, and my hand slips. The row doesn't open and a few characters
light up. I click again, paste, and get the wrong text. I'd be annoyed, then go back and copy the error again. I'd be
far more annoyed if short, deliberate selections stopped working.

#### Decision

Leave it as it is and keep the finding in the review queue. Don't change the gesture or add a notice now.

#### Why

The maintainer chose copying on release days ago, and this change already made the slip much milder: a few characters
instead of a whole paragraph. It takes a slip of more than four pixels that also crosses a character, just when
something uncopied elsewhere matters. The row staying closed and the highlight both hint at what happened.

The alternatives cost more than they give. A larger threshold makes selecting one or two characters harder and would
differ from the four pixels used for links. Ignoring short drags on clickable rows would make copying work in one place
and fail in another for no visible reason. A "Copied" notice would appear on every deliberate copy and wouldn't restore
the lost text.

The terminal version deserves attention first. There a wobble of a pixel or two is enough. Triage could bring terminals
to the same four pixels, giving one standard.

#### What the user would still run into

An occasional slipped click replaces the clipboard, and on a work heading it copies the whole summary. It's avoidable by
requiring an explicit copy or a longer drag, both of which worsen everyday copying. I call it small because it's
infrequent, visible and usually fixed by copying again.

#### Doubts

I have no measurements of how often trackpad clicks slip this far.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I've copied an error from my browser and click a command to inspect its output before pasting. If my hand slips, the
command stays closed and a few characters become highlighted. I might miss that and paste the wrong thing. I'd be
particularly annoyed if the previous clipboard contents were difficult to recover.

#### Decision

Keep the four-pixel threshold and immediate copy on release. Leave the slipped-click finding open for ordinary review,
without scheduling a gesture change or adding a copy notice now.

#### Why

Selecting a single character is a legitimate action, especially in commands and paths. A short deliberate selection can
look exactly like a slipped click. Raising the threshold makes that selection harder. Special handling for clickable
rows would make the same drag behave differently depending on where it started.

The transcript already ignores movement within four pixels on each axis. Ordinary text also requires a nonempty
selection, and the highlight remains visible. The separate terminal finding describes a materially different problem
because even a tiny movement across a cell boundary can copy text there.

A notice after every selection would add frequent feedback without preserving the previous clipboard contents.

#### What the user would still run into

A slip beyond the threshold can still overwrite the clipboard, especially on a work heading that selects as a whole. The
user must also have wanted to retain the previous clipboard contents for this to cause a loss. A larger threshold or
explicit Copy would reduce that risk at a cost to deliberate selection.

#### Doubts

There is no evidence here about how frequently actual clicks exceed the threshold. Repeated reports would change my
assessment.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I copy an error message from elsewhere, return to a Farhelm agent conversation, and click a folded tool call or work
heading to open it. If my hand twitches slightly while clicking, I expect the row to open and my clipboard to stay
intact. When I intentionally drag over a few words to copy them, I want them copied right away without a noisy popup
every time. If I actually slip far enough to drag across letters, I see the row stayed closed and those letters stayed
highlighted, which tips me off.

#### Decision

Leave it as landed. Keep the agreed 4-pixel drag threshold and copy-on-release gesture, and keep the narrowed feedback
note open until real daily use shows whether people actually run into it.

#### Why

Before `#7512`, any >4 px slip copied an entire paragraph even without crossing a character boundary. Now `DRAG_SLOP` (4
px in `crates/gui/farhelm-gui/src/direct_agent/view.rs`) already absorbs ordinary mouse jitter—unlike terminals' 0 px
selection bug in `wobbly-click-overwrites-clipboard.md`—and on ordinary rows and tool titles a drag only writes to the
clipboard if it also crosses a character boundary. The highlight stays visible and the row stays closed, giving
immediate visual feedback.

Raising `DRAG_SLOP` makes deliberate short selections (like a single flag or character) sluggish; adding a toast on
every mouse-up adds constant visual noise for power users; and making work headings unselectable would reverse the
maintainer's 2026-12-30 choice to copy work-group summaries as one unit. Under Principle 8, we should leave a
just-landed tradeoff alone until real users report hitting it.

#### What the user would still run into

A click that slips more than 4 pixels across a character boundary—or more than 4 pixels anywhere on an atomic work-group
heading—will leave the row closed and silently overwrite the clipboard. This is avoidable by raising the drag threshold,
adding a brief copy cue, or requiring an explicit Copy command, and small because 4 pixels filters normal click wobble
and the visible highlight plus unopened row already signals what happened.

#### Doubts

If real use shows frequent accidental copies specifically on clickable work-group headings (where any >4 px slip copies
the whole summary without needing to cross a character), revisiting headings or adding a subtle cue later is
straightforward.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I drag over part of a word where the font draws two letters as one shape. The selection edge might switch a hair earlier
or later than the ink suggests. I see the highlight, adjust by a pixel or two and get what I want. I doubt I'd ever
notice.

#### Decision

Leave it as it is.

#### Why

Every character can still be selected, and the highlight shows what will be copied, so a slightly approximate edge can't
silently give me the wrong text. Accented letters and similar combinations that read as one character are kept whole
anyway. The approximation therefore only matters inside joined shapes such as ligatures.

Dividing the width evenly is a reasonable approach. Exact positions would need more detail from the text drawing layer,
which is a lot of work for something nobody has reported.

#### What the user would still run into

The selection edge inside a joined shape can be off by a fraction of a character. It's avoidable with richer font
measurements, and small because the highlight is visible and a tiny movement corrects it.

#### Doubts

Scripts that join many letters into one shape would show this more than English does. I'd reconsider if someone who
works in such a script reports it.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I want to copy part of a command or name exactly. If two letters are drawn together, I might need to move the pointer
slightly to select just one. I'd care much more if copying an accented letter dropped its accent or split an emoji.

#### Decision

Keep the current positioning within joined letters. Continue treating a character with its combining marks as one
selectable character.

#### Why

The brief conflates two cases. Farhelm identifies user-perceived characters before dividing the space occupied by a
glyph. A letter and its combining accent stay together. The approximation applies when one glyph represents several
separately selectable characters.

The implementation uses the actual painted width and accounts for text direction. The highlight and copied text come
from the same selection. Someone choosing an endpoint inside a ligature can see which part they selected before
releasing.

More precise placement would require additional information from the text renderer, potentially different across
platforms. The ordinary case of selecting a complete word or command gains nothing from that work.

#### What the user would still run into

In a font that joins letters with unequal widths, the boundary between them may feel slightly misplaced. Richer
measurements could improve that where available. The user has to aim inside that particular glyph for the difference to
matter, and can adjust using the highlight.

#### Doubts

I'd reconsider if an affected writing system regularly produces difficult or unreachable selection boundaries. I found
no evidence of that here.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I drag across code or prose in an agent's reply to copy a snippet. If the font renders two characters like `->` or `fi`
as one joined shape and I start dragging right inside that single shape, the highlight appears live under my pointer as
I move. Even if the boundary snapped a pixel early or late inside that joined character, I almost never want half of
`->` or `fi`, and if I did I would see the highlight immediately and nudge my cursor.

#### Decision

Leave it as landed and keep dividing the width of a combined multi-character glyph evenly across its characters.

#### Why

In `crates/gui/farhelm-gui/src/host_text.rs` (`SelectionGeometry::new`), combining character clusters (such as accented
letters or emoji) are already kept whole as single grapheme units via `selection_units`. Even division applies only when
a font shaper merges multiple graphemes into one ligature glyph.

In Farhelm's monospace transcript, characters in programming ligatures (`->`, `!=`, `===`) already have equal cell
widths, so even division is effectively exact. Even in proportional text, dividing a ligature's advance evenly is
standard fallback behavior across browsers and editors. Plumbing native ligature caret tables (`GDEF`/`lcar`) out of
CoreText, DirectWrite, and HarfBuzz through GPUI would add fragile cross-platform text-layer complexity for near-zero
user benefit—and many fonts omit those tables anyway.

#### What the user would still run into

When selecting inside a multi-character ligature in proportional text, the pointer split point can be approximate by a
pixel or two. For fonts without ligature caret tables this is necessary; for fonts that include them it is avoidable by
plumbing shaper caret positions through GPUI, and small because monospace ligatures are already equal-width and live
highlighting makes any tiny offset harmless.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I drag over a command in a reply and paste exactly that command. Double-click takes a word, triple-click a line or a
table cell, and it works the same with Antigravity, Codex and Claude Code. That's what I wanted.

On Linux I might highlight some text and press Ctrl+C out of habit. That interrupts the agent or clears my draft instead
of copying.

#### Decision

Nothing else needs to happen for this change. Leave the Ctrl+C question to the review queue, where it already is.

#### Why

The agreed gestures were delivered, and the landing review fixed several edge cases in dragging, double-clicking and
replies that grow during a selection. The only gap in evidence is how text lines up on a real Mac. The automated tests
cover the shared behavior, and ordinary use will show any visible misalignment, so I wouldn't schedule a manual pass.

The old finding that chats only copy whole lines is now resolved. Its removal is covered by the other effort's review,
so it needs no separate action here.

#### What the user would still run into

- Ctrl+C on Linux interrupts the agent even with conversation text highlighted. It's avoidable by letting the first
  press copy. I call it small because the release already copied the text, terminals behave the same way, and a cleared
  draft stays in the prompt history.
- A highlight disappears if the selected text is replaced. That is necessary, since the text is no longer there.

#### Doubts

Precise selection may make the Ctrl+C habit more common. That's a reason to look at it in triage, not to reopen this
work.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I can copy a command out of a sentence now. Next I want a two-screen answer in an issue. I drag past the bottom of the
chat and wait for it to scroll, as it does in a shell tab. It doesn't move. I let go, and may only notice after pasting
that half is missing.

#### Decision

Keep the landed work. Recommend scrolling while a selection is dragged past the edge as a small separate plan under the
user-experience effort, chosen in that effort's review. Retire the resolved whole-line note and correct the
command-copying note there too, as direct text cleanup.

#### Why

Copying a long answer is ordinary, the result can be silently partial, and the same drag works in a terminal. No user
could guess why the two differ. The landed plan deliberately excluded new scrolling, so this isn't a defect in it and
needn't hold up its approval or the history work.

The cleanup is worth doing because stale notes waste someone's time later. That effort owns the list and is being
reviewed separately, so doing it there avoids two competing edits.

#### What the user would still run into

- Until that plan lands, a long answer needs the wheel during the drag, or several copies. It's avoidable by adding the
  scrolling, and typical users would meet it.
- Ctrl+C on Linux still interrupts the agent when chat text is highlighted. It's avoidable and small: release has
  already copied the text, terminals behave the same way, and it's already in the review queue.

#### Doubts

The wheel may work well enough during a drag that this ranks below other annoyances. I only read the code and didn't try
it.

#### What changed

Member B convinced me. I listed what had been delivered but didn't try copying something longer than the screen. I
confirmed that terminals have this scrolling and the chat's selection code doesn't. Member C is right that it was out of
scope and is already tracked, which is why I'd plan it in the other effort rather than reopen this one. Member C also
spotted the second stale note.

Option: other Confidence: confident Limits: avoidable

### Q6: B, first answer

#### As the user

I can finally copy a command out of a paragraph. Next I try to copy a two-screen answer into an issue. I hold the mouse
below the conversation and expect it to scroll, as it does in a shell tab. The conversation stays put. I can release and
discover that I copied only part of what I wanted.

#### Decision

Accept the landed selection work. Plan a separate follow-up under the existing user-experience effort to scroll the
conversation while a selection drag is held beyond its top or bottom edge. Retire the resolved whole-line selection
finding there as a direct housekeeping change.

#### Why

The landed change addresses its agreed gestures across all three agents, including wrapped prose, partial table cells,
growing replies and invalidated selections. I found no reason to reopen that implementation.

The existing `transcript-drag-does-not-scroll` finding remains relevant. Following the pointer outside a row now works
better, but the transcript still lacks the terminal's repeating drag-scroll behavior. Long answers are an ordinary
reason to copy agent output, and the difference between two views in the same session is hard to explain.

This deserves a separate plan because scrolling must keep the selection anchored while rows move, output arrives and
tables have pinned headings. The original plan explicitly excluded new scrolling behavior.

#### What the user would still run into

Until that follow-up lands, copying beyond the visible pane requires coordinating scrolling with a held drag. This is
avoidable and likely to bother people copying long answers. It needn't delay conversation history.

#### Doubts

None.

Option: other Confidence: confident Limits: avoidable

### Q6: B, final answer

#### As the user

I can drag over `cargo test` in a command heading and paste exactly that into a shell. That's the improvement I wanted.

If I try to copy a two-screen answer, holding the pointer below the conversation still doesn't scroll it as it does in a
shell tab. That remains frustrating.

#### Decision

Keep the product change as landed. Make a small direct cleanup in the user-experience effort to retire the whole-line
selection finding and narrow the command-copying finding. Leave automatic scrolling for prioritization alongside the
other outstanding selection improvements in that effort.

#### Why

The landed tests specifically demonstrate copying `cargo test` from a longer folded command without the leading `run` or
separate status information. Both the old command-copy report and its index entry describe behavior that has changed.

The original plan requested checking the parallel whole-line finding, and the user-experience brief calls for keeping
its findings current. One bookkeeping change can address both without creating another product plan.

Automatic scrolling remains worthwhile, but it has its own existing finding. It introduces interactions with scrolling,
pinned headings and arriving output that deserve consideration alongside other ways of copying long answers.

#### What the user would still run into

Copying beyond the visible pane still requires coordinating scrolling with a held drag. Users copying long answers can
reasonably encounter this and be bothered. Automatic edge scrolling would remove the inconvenience. A dedicated Copy
command action also remains absent, although precise selection now provides a workable alternative.

#### Doubts

None.

#### What changed

C identified a second stale finding that I verified against the landed command-copy test. A and C persuaded me that
automatic scrolling can remain with its existing effort without losing track of it. I still consider the limitation
significant.

Option: other Confidence: confident Limits: avoidable

### Q6: C, first answer

#### As the user

Dragging across words, wrapped paragraphs, folded commands, and table cells in Antigravity, Codex, and Claude Code now
highlights and copies the exact characters I picked, and double-click and triple-click work as expected. Aside from Q4,
Q5, and future history retention, nothing in the app feels broken or unfinished here.

#### Decision

Keep all product code as landed with no follow-up plan, and make one direct small bookkeeping cleanup to remove the
now-resolved whole-line-selection note from the user-experience tweaks list (and update the nearby command-copying note
so it reflects what now works).

#### Why

Checking `plans/queue/transcript-text-selection.md`, `plans/reports/transcript-text-selection.report.md`, and commit
`2c2fd40fe` shows the implementation, 1,562 GUI/grid tests, landing fixes, spec updates, `TODO.md` removal, changelog
fragment, and `review_feedback_queue` updates are all complete. Not running a manual Mac font-layout test pass is right
under Principle 15.

However, the plan explicitly asked to check `efforts/user-experience-tweaks/transcript-selects-whole-lines-only.md` at
delivery, and `efforts/user-experience-tweaks.md` requires keeping `INDEX.md` in step as items are resolved (as other
recent fixing PRs do). That `high`-bucket entry is now completely fixed; leaving it listed invites wasted triage later.
Nearby `efforts/user-experience-tweaks/ran-command-has-no-clean-copy.md` is also stale in part—dragging over a command
now copies just the command without `run ` or `84 lines · failed 0:12`, leaving only triple-click including `run ` and
the lack of a one-click Copy button. Cleaning up both notes is a tiny direct doc fix.

#### What the user would still run into

- Native Mac font layout for partial selection has not been verified on a Mac (avoidable with a manual Mac check, small
  per Principle 15 given automated layout tests).
- Dragging past the edge of the pane still does not auto-scroll, which is out of scope here and already tracked
  separately (`transcript-drag-does-not-scroll.md`; avoidable, small for this landing).

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

Dragging across words, wrapped paragraphs, folded commands, and table cells in Antigravity, Codex, and Claude Code now
highlights and copies the exact characters I picked, and double-click and triple-click work as expected. Aside from Q4,
Q5, and broader conversation ergonomics tracked elsewhere, nothing in this selection change feels broken.

#### Decision

Keep all product code as landed with no follow-up plan, and make one direct small housekeeping cleanup now to remove the
resolved whole-line-selection note from the user-experience tweaks list and update the nearby command-copying note so it
reflects what now works.

#### Why

On drag-scrolling (`transcript-drag-does-not-scroll.md`), I disagree with Member B about spawning a new plan out of this
review. The landed plan explicitly excluded new scrolling behavior, and `transcript-drag-does-not-scroll.md` already
sits in `efforts/user-experience-tweaks/INDEX.md` alongside sibling copy/navigation items
(`reply-markdown-cannot-be-copied.md`, `transcript-has-no-right-click-menu.md`, `conversation-cannot-be-searched.md`).
That note itself lists competing fixes—drag-scroll, Shift-click, or a Copy reply button that could also cover Markdown
copying—which should be weighed together under `user-experience-tweaks`, not jumped ahead of the queue here.

On housekeeping, I disagree with Member A about leaving `transcript-selects-whole-lines-only.md` for a later
`user-experience-tweaks` review. The plan itself (`plans/queue/transcript-text-selection.md`) explicitly asked to check
that finding at delivery, `efforts/user-experience-tweaks.md` requires keeping `INDEX.md` in step as items are resolved,
and recent fixing PRs retire resolved entries immediately rather than leaving stale `high`-bucket items to waste future
triage. Nearby `ran-command-has-no-clean-copy.md` is also now partly stale (dragging selects just the command and omits
status/time; only triple-click still includes `run ` and there is no one-click Copy button). Updating both is a trivial
direct doc cleanup.

#### What the user would still run into

- Dragging past the pane's top or bottom edge still does not auto-scroll, and Linux `Ctrl+C` still acts as
  interrupt/clear rather than copy; both are avoidable and already tracked in their respective queues
  (`user-experience-tweaks`, `review_feedback_queue`), small as leftovers of this scoped landing.
- Native Mac font layout wasn't exercised on a Mac (avoidable by manual Mac testing, small per Principle 15 given
  automated layout tests).

#### Doubts

None.

#### What changed

Held `Option: other` (direct housekeeping cleanup only, no new plan). Member B is right that drag-scrolling is a real
gap when copying multi-screen replies, but it was explicitly out of scope here and has competing designs tied to
`reply-markdown-cannot-be-copied.md`, so it belongs in `user-experience-tweaks` triage rather than a standalone
follow-up from this review. Member A's deferral of `transcript-selects-whole-lines-only.md` misses that this plan
explicitly called for checking it at delivery and that leaving a resolved `high`-bucket finding in `INDEX.md` creates
avoidable triage churn.

Option: other Confidence: confident Limits: small
