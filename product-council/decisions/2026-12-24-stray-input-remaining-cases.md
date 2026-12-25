# How far should “ignore stray input everywhere” reach?

- Outcome: tentative
- Reserved: no
- Asked by: triage of 40 findings about clicks and keys that act on the wrong thing, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

A click or key acts on something you didn't aim at: what was under a message, what replaced a button in that instant, or
whatever came up while a key was held down. On December 24 the maintainer decided that Farhelm ignores such input. These
40 cases weren't part of that question. For example:

- You double-click a web address in a terminal, and two browser tabs open.
- You mark sessions with Shift and let go of the key a moment before the mouse button. All marks are cleared.
- You click a message to dismiss it, and the click also opens a link hidden underneath.
- You drop a file on a terminal. By the time it is uploaded, the agent is asking for permission, and the file's path is
  typed into that question.
- You paste text into a chat, and the agent ends before the paste is done. The text lands in the message box, which is
  hidden by then.
- In the instant another build finishes, Enter on “Build snapshot” starts a second paid build.

Four come up in ordinary use now and then. More than half need the screen to change in the same fraction of a second as
the press.

The choices were to fix all 40 (A), to fix those with a real chance or a real consequence (B), to fix the four that
ordinary use runs into (C), or to leave them (D). B grew from 24 cases to 36 while the council debated, because some of
the others had wrongly been called harmless.

## As the user

I double-click a link and get two tabs. I let go of Shift slightly early, and all my marks are gone. Those are ordinary.
The others I'd probably never meet, but if Enter starts a second paid build, it wouldn't help me that it was a matter of
milliseconds. If I click Reconnect just as the chat greys out and it reconnects, that's what I asked for.

## Decision

The recommendation is to fix 39 of the 40, which is three more than B. For each of them, at least two of the three
council members agree. A click or key acts only on what you saw and aimed at, and otherwise does nothing.

One case is left alone: you click a button in a chat in the instant in which the chat is greyed out. The click still
counts, and that is fine, because you saw the button and it does what its label says.

A paste that is overtaken by the end of the agent is dropped. The text stays on the clipboard.

What you would still run into:

- A press that lands on something that has only just appeared is ignored, and you press again. This is necessary,
  because Farhelm can't tell which screen you meant.
- Two quick clicks on a link open it once. This is necessary, because they look like a double-click.
- Farhelm can't always tell that a program in the terminal is asking a question, so the path of an uploaded file could
  still be typed into one. This is necessary.

## Why

The maintainer's rule from the same day makes an exception only where the consequence is tiny and the fix very complex.
Hardly any of these fixes is large, and all of them together are about 1,730 lines. Two bothered the members most: a
template name completed with Tab can start a different template when the first has been deleted, and Enter can confirm a
billed sandbox while only a sliver of its button shows.

## Where the members differed

All three first chose all 40, one of them unsure. The debate was about whether leaving some would lose anything. After
three rounds the script reports no majority, so the chair counted each case: 37 are on every list. One member would also
leave the paste and a range marked with Shift on Linux that may be a row off. One would leave only the clicks. One would
fix all 40, and for the paste would tell the user and offer the text for copying. The best argument against fixing the
paste is that finding the text in a draft later beats losing sight of it.

## Members' answers

### A, first answer

#### As the user

I double-click a link and get two tabs. I let go of Shift slightly early, and all my marks are gone. Those are ordinary,
and I'd be annoyed. Most of the others I would probably never meet. But if Enter starts a second paid build, or an agent
starts on the wrong machine, I'd be angry, and "it was a matter of milliseconds" wouldn't help.

#### Decision

Fix them all. A click or key acts only on what I could see, and otherwise does nothing.

#### Why

The maintainer said on December 24 that the only reason not to fix such a case is that the consequences are tiny and a
complete fix is a ton of complexity. None of these meets both conditions. The fixes are about 15 to 130 lines each, and
many just use a check that Farhelm already has.

B draws its line badly. It leaves the second paid build, a sandbox confirmed while its button is barely visible, a
folder tied to the wrong machine, and quick launches that start another template. What is left after those are small
slips, worth roughly 300 lines.

#### What the user would still run into

- **Ignored presses:** a press that lands just as the screen changes does nothing, and I press again. That is necessary,
  because Farhelm can't tell which screen I meant.
- **A slow second click** still counts. That is necessary, because it looks deliberate.

#### Doubts

This reverses the November 21 acceptance of two template cases, and it touches the October rulings on early input and
quick launch. The later principle seems to win, and the maintainer then reversed two other November cases, but they
should confirm it. If they keep the acceptance, fix everything else, including the paid builds and the wrong machine.

Option: A Confidence: unsure Limits: necessary

### A, final answer

#### As the user

I click Reconnect or remove an attached file just as the chat greys out, and it works. Good, that's what I asked for. I
paste text just as the agent ends. I'd much rather find it in my draft later than have it vanish.

On the Export page, I'd expect Enter to wait until I can see which options are on.

#### Decision

Fix 37 of the 40. Of the four still open:

- **Export: fix it.** The button works only once its page is on screen.
- **Paste: leave it.** The text stays in the draft.
- **Clicks as the chat greys out: leave them.** They do what their labels say.
- **Shift-drag range: leave it.**

#### Why

The rule is that a press acts on what I saw and aimed at. Export breaks it, because the page isn't showing yet. The
guard already exists on both neighboring pages, so this finishes an existing standard with a very small fix.

The greyed-out chat doesn't break the rule: I saw the button, aimed at it and got its action. A fix would ignore a
correct click.

The paste fix makes things worse. It discards text I meant to keep, against the ruling that nothing typed is lost
silently.

The Shift-drag fix only makes the marks catch up sooner. The release already checks the row again, so the result stays
the same. Nobody has measured whether the header grows enough to matter.

#### What the user would still run into

- **Ignored presses** after a sudden change. That is necessary, because Farhelm can't tell which screen I meant.
- **Pasted text out of sight** until the chat is usable again. That is avoidable by showing the draft of an ended chat,
  but small: the timing is rare and the clipboard still has the text.
- **A Shift-drag range one row off** on Linux. That is avoidable by keeping the header's height constant, but small,
  because the final marks are visible and easily redone.

#### Doubts

If someone measures the header and it jumps by a whole row in ordinary use, fix it by keeping its height constant.

#### What changed

I now fix Export. The chair's fact that both neighboring pages have this guard, and C's point about gaps in existing
guards, are better than my argument that the harm is tiny.

That argument doesn't carry over to the other three. B and C say the fixes are cheap and don't meet December's
exception. But the exception matters only when Farhelm acts on something I didn't aim at. Here it does what I asked, or
the fix doesn't change the result. Neither of them says what should happen to the pasted text.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

I press Enter on Build snapshot. If another build just finished, I expect to get the snapshot I wanted. I certainly
didn't ask to pay for replacing it.

The same goes for quick launch. I might recognize the wrong template only after an agent starts working in a different
folder with different permissions.

#### Decision

Fix all 40. A gesture belongs to the action and target I saw when I started it. If that action is no longer available,
let me make a fresh choice.

#### Why

Option B leaves the paid rebuild, a different template launching, and Enter sending unfinished text when a menu
disappears. Those aren't all cheap corrections.

The build code explicitly permits a newly drawn but unseen Rebuild to take the key. Farhelm already has a shared way to
check that an action was shown, including whether it was available. I'd use it here and for template picks, reversing
November's acceptance.

Keep the modifiers from the initial press. If an upload finishes while the agent is waiting for an answer, show the path
for copying, as Farhelm already does for voice uploads.

#### What the user would still run into

A changed target can mean pressing again. That's necessary when the original choice no longer exists.

Two deliberate clicks on the same link very close together might open it only once. A separate Open again command could
avoid that, but someone deliberately opening two copies of the same address can readily click again.

Farhelm can't always detect a terminal question before input arrives.

#### Doubts

The source establishes that a path can be sent to a waiting agent. Whether a particular agent would treat it as
permission is unverified.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

I paste a paragraph just as my agent exits. The message box disappears. I'd want to know whether the paste landed, and I
wouldn't want to discover it unexpectedly in a draft after restarting.

If I click Remove just as the chat disconnects, I'd also want to know whether the attachment is still part of my
message.

#### Decision

Fix all 40. For a paste interrupted by the agent ending, leave the existing draft untouched, tell me the paste couldn't
be inserted, and make the returned text available to copy.

#### Why

- **Paste:** Silently dropping the text is a poor fix. Preserve it separately for recovery in that session while the app
  remains open. Never insert it automatically after restart.
- **Chat clicks:** Once the chat becomes unavailable, stop accepting clicks consistently. Otherwise an attachment can
  disappear from the saved draft while the resulting change is hidden.
- **Export:** Keep my checkbox choices, but require the returning page to appear before Export works. The neighboring
  pages already do this. The Save dialog lets me cancel, but doesn't show those choices again.
- **Shift-drag:** Update the highlighted range when the rows move. The existing release check already knows how to
  determine the endpoint. The preview should agree with it.

#### What the user would still run into

A changed target can require a fresh press. That's necessary when the intended action is no longer available.
Interrupted paste recovery would follow the existing lifetime of unfinished drafts.

#### Doubts

The header movement hasn't been measured. I'd verify the mismatch before changing that behavior.

#### What changed

A convinced me that the proposed paste fix was worse than the existing behavior. I'd change the remedy. I also agree
that Export doesn't write anything immediately. Its existing consent check is still worth completing.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

I double-click a link in a terminal and two browser tabs open. I Shift-click sessions to mark a range, lift Shift a
split second before the mouse button, and lose all my marks. I click a banner to dismiss it and accidentally trigger a
link behind it. On Linux, I press Ctrl+Insert—muscle memory for Copy—with nothing selected, and it clears my draft or
interrupts my running agent. I scroll up in a sandbox confirmation to read billing terms, press Space, and confirm a
billed sandbox while the button is clipped off-screen; or I press Enter on "Build snapshot" right as a build finishes
and start a second paid build. Farhelm should act only on what I actually aimed at and saw.

#### Decision

Fix all 40 findings so stray clicks, held key repeats, shifted menus, stale frames, and Linux Ctrl+Insert never act on
something other than what was shown on screen.

#### Why

The maintainer's December 24 ruling stated the principle clearly: ignore stray input everywhere unless the consequences
are tiny and making it correct adds a ton of complexity. Checking the 16 items Option B would leave out reveals both
serious consequences—Linux Ctrl+Insert interrupting agents, billed snapshot rebuilds, billed off-screen sandbox
confirmations, unseen template permissions applied at launch, recent folders bound to the wrong machine, and credentials
exported before the page paints—and low complexity. None of the 40 requires deep new architecture; nearly all reuse
existing presentation-frame guards, `held: false` repeat checks, mouse-down modifiers, `inert`/`retired` early returns,
or capturing the drawn target name (~25–110 lines each). Reversing the older November template-race acceptance aligns
them with the December 24 ruling.

#### What the user would still run into

- If a button, menu, or template changes in the exact instant you click or press Enter, the press is ignored and you
  must act again on the new state (necessary: Farhelm cannot know whether you saw the change before pressing).
- Rapid double-clicks will not open two copies of a link or confirm a second warning unseen; two deliberate slower
  clicks still work (necessary: accidental double-clicks and ultra-fast intentional clicks look identical).
- If a file upload finishes while an agent is asking a permission question, the path is shown in the strip instead of
  typed into the terminal (necessary: typing into the terminal would answer the prompt).

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, final answer

#### As the user

I double-click a link and get two tabs, or let go of Shift early and lose my marks. On Linux, I Shift-drag to mark
sessions, see the exact rows highlighted, release the mouse, and watch the selection jump by a row. I check "Include
saved credentials" in Export & import, browse other Settings pages, jump back via Settings search, and press Enter
before the page paints—opening a Save dialog that only asks for a filename without reminding me credentials are
included. Or I paste on Linux right as an agent exits, see the message box disappear, and don't expect my clipboard text
to be secretly stashed in a hidden draft for a future restart. By contrast, if I click Reconnect, fold a transcript
section, jump to new lines, or remove an attached file chip while I am still looking at that button in the instant
before the host drops, I got the exact thing I clicked.

#### Decision

Fix 39 of the 40 findings: fix all 36 in option B plus the Linux async paste (drop the paste when the message box has
closed or gone unavailable, leaving the text on the clipboard), the Export guard on returning to Export & import, and
the Linux Shift-drag range shift. Leave the pre-veil clicks on visible chat controls alone.

#### Why

Weighing each of the four open items (~140 lines total):

- **`trailing-direct-agent-pre-veil-inert-clicks` — Leave.** Member A is right: clicking fold, new-lines, Reconnect, or
  a visible chip's remove button before the unavailable card paints does exactly what the user aimed at. All
  remote-mutating and security-sensitive handlers already guard `inert`; blocking these four local clicks gives the user
  nothing.
- **`trailing-direct-agent-async-text-paste-closed` — Fix (drop the paste, keep it on the clipboard).** Leaving it does
  not reliably preserve pastes: one frame later, after the box unmounts, GPUI drops the paste anyway. Today's 1-frame
  window only mutates a hidden draft invisibly. Dropping it when retired, inert, or closed matches `R-5W6NH` and loses
  nothing—the text stays on the clipboard and the box visibly closed.
- **`trailing-transfer-export-frame-not-cleared` — Fix.** The OS Save panel shows only a filename, not the checked
  credentials/tunnels options. Clearing `export_frame` on page leave or search is ~3 lines matching `page_frame` and
  `custom_frame` right beside it in `settings.rs`.
- **`sweep-header-growth-changes-marked-range` — Fix.** On Linux, when the marked bar wraps or grows, releasing without
  moving makes the highlight jump away from what was shown while held; resampling on geometry change (~40 lines) matches
  macOS.

#### What the user would still run into

- A click or key landing just as a control changes is ignored and must be repeated (necessary: Farhelm cannot know which
  screen you meant).
- Rapid double-clicks on links or confirmations count once (necessary: indistinguishable from accidental double-clicks).
- An upload finishing during an agent prompt is held in the strip only when the agent reports waiting status (necessary:
  Farhelm cannot detect arbitrary terminal prompts).

#### Doubts

The 2 px height shift on Linux Shift-drag is unmeasured at wide sidebar widths, though wrapping in a narrow sidebar
clearly shifts rows by a full line.

#### What changed

I moved from Option A (all 40) to Option `other` (39 of 40). Member A convinced me on
`trailing-direct-agent-pre-veil-inert-clicks`: those four clicks are not stray input because nothing moved under the
pointer and the user gets the visible local action they clicked. On the other three, Member A's arguments did not hold
up: leaving the async paste only hides clipboard text in a closed draft during a single pre-redraw frame (dropping it
leaves the text safely on the clipboard), the OS Save panel never reminds you that credentials are checked on Export,
and the Linux Shift-drag bug makes the marked range visibly jump on release.

Option: other Confidence: confident Limits: necessary
