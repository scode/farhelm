# Should these separate, ordinary bugs be fixed?

- Outcome: confident
- Reserved: no
- Asked by: triage of 24 findings about separate, ordinary bugs, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

These 24 share no principle. Each is a feature that visibly does the wrong thing, with one obvious repair: how replies
are drawn, which session counts as active or unread, what search finds, and which keys start dictation. One is about
license notices. For example:

- When an agent edits a larger file, the chat view can show lines it never touched as changed.
- You only look at an idle session in a window of another size, and it jumps to the front as if it had just worked.
- Typing “~/src/app” in the quick switcher finds nothing, although that is how the folder is shown.
- When a paragraph in Hebrew or Arabic is long enough to wrap, its lines appear in reverse order. This was seen in the
  code, and nobody has looked at it on a Mac.
- The app shows the logos of OpenCode, OMP and Muse without the license notices that they require.

Twelve come up in ordinary use. The Hebrew and Arabic ones affect only people who read those.

The choices were to fix all 24 (A), to let the line order in Hebrew and Arabic wait for the Linux app (B), to fix only
the twelve that ordinary use runs into and the license notices (C), or to leave them (D).

## As the user

A diff that marks lines nobody touched, a session that looks active and isn't, or a search that finds nothing costs me
trust every week. If I read Hebrew or Arabic, every longer paragraph starts at the bottom and ends at the top.

## Decision

Fix all 24, including the line order of longer paragraphs in Hebrew and Arabic, and the missing license notices.

The work on Hebrew and Arabic starts with a look at a Mac. The council expects to find the problem there, and then it is
fixed now. If the lines turn out to be in order, the problem is only in the unreleased Linux app. For that case, two of
the three council members would put it on the to-do list for the Linux release.

What you would still run into: very large edits are still shortened in the chat view, and say so. This is necessary.

## Why

These are plain bugs with plain fixes, about 1,380 lines in all. The line order is the largest at about 250. The code
that breaks lines is shared by both systems, so readers on a Mac probably see the problem today. The work was already
promised before the Linux release, so doing it now changes when it is done, not whether.

## Where the members differed

Only on Hebrew and Arabic. Two wanted to fix it now, and one first wanted to wait for a look at a Mac. That member came
around, because the shared code makes it likely that Macs are affected. The best argument against it is that a change to
how all text wraps needs care.

## Members' answers

### A, first answer

#### As the user

- I read an agent's edit, and the chat view marks lines it never touched. I can't trust the view I use to check its
  work.
- An idle session jumps to the top because I looked at it.
- I search for `~/src/app`, exactly as shown, and find nothing.

I'd care about all of these. If I read Hebrew, every longer reply in the chat view has its lines in reverse order, which
makes it close to unusable.

#### Decision

Fix everything except the line order of wrapped Hebrew and Arabic, and include the missing license notices. Keep the
wrapping recorded as unfinished work, and check it on a Mac now. If the Mac has it too, fix it now.

#### Why

These are plain bugs with clear repairs. The rare ones B adds over C cost about 190 lines on top of the ordinary ones,
once wrapping is left out. The licenses are an obligation.

The wrapping means changing the drawing library Farhelm builds on, and the maintainer has already set its deadline:
before a Linux release. That ruling looked only at Linux, because the Mac hadn't been checked. The code that breaks the
lines is shared, so the released Mac app is probably affected.

The to-do list doesn't mention this work, so removing the finding could lose it. The approvals plan does keep a reminder
for the same remaining work.

#### What the user would still run into

Hebrew and Arabic readers see wrapped replies in reverse order until it is fixed. Nothing fundamental requires that. It
takes about 250 lines. Most users never meet it, but those readers meet it constantly.

#### Doubts

Nobody has looked at this on a Mac. If it happens there, A is right.

Option: B Confidence: unsure Limits: avoidable

### A, final answer

#### As the user

A misleading diff, a wrong "active" session or a search that finds nothing costs me trust every week. If I read Hebrew
or Arabic, every longer reply starts at the bottom and ends at the top.

#### Decision

Fix all 24, including the line order of wrapped Hebrew and Arabic text and the missing license notices. Start the text
work by looking at one such paragraph on a Mac.

#### Why

The Mac app is the one people have. The code that breaks lines walks the characters in the order they are drawn, and
both platforms share it. As far as I know, the Mac's text system also returns them in drawn order, so Mac readers
probably see this today.

The work is promised before the Linux release anyway, so doing it now changes when the 250 lines are spent, not whether.

What to do after the Mac check:

- **The Mac shows reversed lines:** fix it now, with the others.
- **The Mac is fine:** only an unreleased app is affected, so it can wait for the Linux release. Give it an entry in the
  to-do list so it isn't lost.

#### What the user would still run into

None from these 24.

#### Doubts

Nobody has looked at this on a Mac. The change touches how all text wraps, so ordinary paragraphs need checking too.

#### What changed

I moved from B to A. I had already said A was right if the Mac is affected, and the shared code makes that likely. The
December ruling was about approval cards and never considered replies in the released app.

Option: A Confidence: confident Limits: none

### B, first answer

#### As the user

I’m reviewing an agent’s changes before deciding whether to keep them. If the reply shows changes to lines the agent
left alone, I have to check everything elsewhere. If looking at yesterday’s session makes it appear active, I can’t
trust the ordering of the list either.

If I work in Hebrew, I’d have to copy ordinary replies into another application to read them in order. Opening a
shortened reply ought to solve the problem.

#### Decision

Fix all 24, including the reading order of wrapped text. Coordinate that work with the existing commitment to get
right-to-left wrapping correct before shipping the Linux app.

#### Why

A misleading diff, a missed unread indication and commands rendered with missing characters all affect decisions people
make from what they see. Even several of the unusual cases have straightforward repairs. Include the three logo notices
in the app’s existing notices window.

The December decision concerned making approvals legible immediately while allowing more time for proper wrapping. I
wouldn’t interpret that as dismissing the same problem in replies and dialogs. The current layout breaks a line after
arranging its characters for display. The shared fix belongs wherever that ordering is decided. Fixing only the
shortened titles leaves the reader stuck when they expand one.

#### What the user would still run into

Large edits can still exceed what the chat retains. The view should identify omitted content and avoid presenting an
incomplete comparison as a faithful diff. Keeping the entire edit would require changing the transcript’s storage
bounds. That is a reasonable limit for a chat history.

#### Doubts

The wrapping problem is established by source inspection on Linux. I couldn’t establish whether the Mac text renderer
produces the same result. That affects urgency on Mac.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

If I read Hebrew or Arabic, I encounter this whenever an answer grows beyond one line. Making the entire answer visible
helps little if I have to start at the bottom and work upward. Resizing the window changes which words I need to piece
together.

#### Decision

Fix all 24 now, including the reading order of wrapped Hebrew and Arabic paragraphs. Check the Mac rendering as part of
that work.

#### Why

The right-to-left problem affects replies and dialogs as well as approvals. It deserves one repair wherever Farhelm lays
out that text. The December decision gives a deadline for proper wrapping, and doing the work now meets it.

The shared layout code chooses breaks after arranging characters for display. Correcting that order also avoids building
separate workarounds for individual views. The existing test that expects the present ordering needs revisiting.

If the Mac check confirms the problem, this repairs the released product. If the Mac renders correctly, preserve that
behavior and fix the confirmed Linux problem. Both outcomes call for working examples on each platform.

#### What the user would still run into

None for these findings. Large edits can still require shortening, but the view should make omissions clear and never
represent untouched lines as changes.

#### Doubts

The Mac rendering has yet to be observed. A change to shared text layout deserves particular care around mixed-direction
text, selection and links.

#### What changed

A’s strongest point is that the Mac check could establish whether the work is urgent. I agree about checking it. I’m
less comfortable closing the finding when the remaining work has no dedicated entry and affects more than the approval
cards covered by the existing plan. The check should determine what needs repairing on Mac, without deciding whether the
shared repair gets done.

Option: A Confidence: confident Limits: none

### C, first answer

#### As the user

Every one of these is a feature visibly doing the wrong thing in normal work. Seeing untouched lines marked as changed
in a chat diff breaks my trust when reviewing an agent's edits. Having an idle session jump to the front when I resize a
window, or missing a waiting Claude question in a narrow pane, breaks the signals I rely on to manage several agents.
Typing `~/src/app` or `grok` into search and getting nothing, seeing a voice error while typing a special character, or
reading a Hebrew or Arabic reply with its lines stacked upside-down are all immediate, obvious bugs—and shipping
third-party logos without their MIT notices is a compliance miss.

#### Decision

Fix all 24 bugs, including proper line order for wrapped Hebrew and Arabic text and the missing license notices.

#### Why

All 24 have clear, localized fixes (~1,380 lines total). Option C saves only ~190 lines compared with B while leaving
real broken features behind—such as a waiting Claude question reading as idle in a narrow pane, muted sessions hiding
post-mute output after sleep, and typing `grok` failing with a bogus Model-field message. Compared with Option B, fixing
wrapped right-to-left line order now (~250 lines) addresses the shared root cause in GPUI's line wrapper
(`compute_wrap_boundaries` slices visual-order glyphs left to right). Because macOS CoreText also returns visual-order
glyphs, macOS users reading Hebrew or Arabic transcripts likely already see reversed paragraphs today, and Farhelm is
already committed to fixing this before the Linux release anyway.

#### What the user would still run into

None for these bugs; very large edits whose changed lines alone exceed the transcript size cap will still be shortened
cleanly with a marker, which is a necessary memory bound.

#### Doubts

Wrapped Hebrew and Arabic line order on macOS was inferred from GPUI and CoreText behavior, not observed live. If the
maintainer prefers sticking strictly to the December 24 schedule for right-to-left wrapping, Option B is a reasonable
fallback.

Option: A Confidence: confident Limits: necessary

### C, final answer

#### As the user

Every one of these visibly breaks ordinary use: wrong changed lines in a chat diff, idle sessions jumping to the top
when resized, missed Claude questions in narrow panes, broken `~/src/app` and `grok` search, spurious voice errors,
missing third-party license notices, and Hebrew or Arabic replies whose wrapped lines read bottom-to-top.

#### Decision

Fix all 24 bugs now, including proper line order for wrapped Hebrew and Arabic text and the missing license notices.
Check Hebrew and Arabic wrapping on a Mac first; if Mac unexpectedly already wraps them in order, deferring the wrapping
fix to pre-Linux (recorded on the to-do list) is fine, otherwise fix it now with the rest.

#### Why

All 24 have clear, localized repairs (~1,380 lines total). Because GPUI's shared line wrapper
(`compute_wrap_boundaries`) slices already-reordered glyphs left-to-right on both platforms and macOS CoreText also
returns visual-order glyphs, shipped Mac users reading Hebrew or Arabic almost certainly see reversed paragraphs today.
Fixing it once in the shared layout path (~250 lines) resolves transcripts, dialogs, and approval cards together,
fulfills the existing pre-Linux commitment cleanly, and avoids leaving users expanding a fixed folded row
(`right-to-left-row-cut-to-few-characters`) only to read reversed lines.

#### What the user would still run into

Very large edits whose changed lines alone exceed the chat transcript size cap will still be shortened cleanly with a
marker, which is a necessary memory bound.

#### Doubts

Wrapped Hebrew and Arabic line order on macOS is inferred from shared GPUI layout code and CoreText behavior, not
observed live.

#### What changed

Held Option A (aligned with B) and answered the chair's Mac-check question directly: verify on Mac first, fix now if Mac
is affected (expected), and only defer with an explicit `TODO.md` entry if Mac unexpectedly wraps in order.

Option: A Confidence: confident Limits: necessary
