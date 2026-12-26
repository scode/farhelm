# Follow-ups after making approval cards show hidden text and right-to-left lines

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of approvals-show-hidden-text
- Commit: b13e90639aa833865f2b3c8af45a1d47fcafc23c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Agent approval cards now show how many lines or characters are scrolled out of view, state in the heading when a
new-session approval sends a first message, spell out invisible Unicode characters across approvals, agent forms, and
displayed names or paths, and keep long Hebrew and Arabic lines inside cards on Linux (with later fixes also putting
wrapped lines in reading order, keeping long text inside Add-host dialogs, keeping pasted hidden characters editable in
the New session box, and pausing approval buttons whenever an error shifts them). Five follow-up questions came out of
reviewing what landed:

1. **Keeping the cursor in view as an agent-form answer wraps:** When typing a multi-line answer in a long agent form,
   the growing text box can push the active typing line below the visible area. Should Farhelm leave it, plan a
   follow-up to keep the typing line in view, or fix it now?
2. **Visually blank symbols outside Unicode's invisible classes:** Characters such as the blank Braille symbol are still
   drawn as blank space rather than spelled out as codes. Should Farhelm stick to Unicode's invisible-character classes
   or also reveal blank symbols and unusual spaces?
3. **Conversation-ID diagnostic log:** The internal log of conversation IDs reported by agents replaces only the
   narrower set of control and direction-reversing characters, leaving other invisible Unicode characters alone. Should
   Farhelm leave it as is or strip the broader set too?
4. **Visual check of real Hebrew/Arabic glyphs and Mac card layout:** Linux test fonts rendered placeholder boxes for
   Hebrew and Arabic glyphs and no Mac was used to inspect the cards visually. Should Farhelm leave it, run a brief
   pre-release visual check on a Mac, or add automated right-to-left font rendering checks?
5. **Anything else needed now that this has landed:** Does anything else in what landed need a follow-up or fix?

## As the user

1. An agent asks me a question with a long explanation above the text box. As I type a couple of sentences and the box
   wraps downward, the line I am typing slides out of sight and I end up typing blind—even though Enter can submit the
   answer. I expect the box to scroll smoothly so my typing cursor stays visible.
2. Reading an approval card for a folder or command, I want invisible zero-width characters revealed without turning
   normal punctuation, French or Japanese spacing, Braille art, or macOS screenshot filenames into unreadable code
   noise.
3. I never open the internal troubleshooting log of conversation IDs reported by agents, and real agents use plain ASCII
   IDs rather than fabricated lookalikes.
4. On a Mac—the only released desktop platform—if an agent sends a long command, folder name, or Hebrew or Arabic
   message, I want to know someone actually looked at the rendered card before a release so counters are accurate and
   real joined letters read cleanly.
5. If I use a screen reader to review an agent's approval card or Add-host request, I hear the command and Allow button,
   but still miss critical warnings such as the notice that Farhelm cannot inspect what an agent's wrapper runs, or who
   requested adding a host.

## Decision

1. **Keeping the typing cursor in view in agent forms — confident:** Plan a small follow-up so the line being typed
   stays smoothly scrolled into view whenever an answer box grows from wrapping, Shift+Enter, or the revealed copy of
   hidden characters that Farhelm displays above the box wrapping—scrolling only far enough to keep the cursor visible
   without fighting manual scrolling, and checking whether growing text boxes in other scrolling dialogs (such as New
   session) can share the same behavior.
   - _Limits:_ Reading a very long question and answer at once still requires scrolling in a finite window (necessary).
2. **Visually blank Unicode symbols like blank Braille — tentative:** Recommend leaving it alone and sticking to
   Unicode's invisible-character classes (while keeping normal emoji readable), without adding blank Braille or separate
   space-escaping rules for paths and commands.
   - _Limits:_ A folder name or command ending in blank Braille or an unusual non-ASCII space still renders as blank
     space (avoidable by introducing a separate escaping rule just for paths and commands; small because a typical user
     is unlikely to encounter deliberate blank-Braille spoofing, whereas escaping unusual spaces in paths would add
     noise to legitimate macOS screenshot names and CJK folders).
3. **Conversation-ID diagnostic log — confident:** Leave the diagnostic log as it is.
   - _Limits:_ Two fabricated agent conversation IDs differing only by an invisible character look identical in that
     internal log (avoidable by switching the log to code-point escaping; small because real agents do not emit such IDs
     and the log never decides what resumes).
4. **Visual check of Hebrew/Arabic glyphs and Mac card layout — confident:** Before the next release, run a brief manual
   visual check on a Mac covering an approval card with a long command and folder name, cards and Add host with real
   Hebrew and Arabic text mixed with filenames, and a long Hebrew reply—planning code work only if something looks
   wrong.
   - _Limits:_ A spot-check does not test every font or window size, and regular Linux test runs still use bundled Latin
     fonts (avoidable by adding macOS visual tests to regular test runs; small because release checks run Mac tests and
     layout tests cover wrapping).
5. **Anything else — tentative:** Recommend scheduling a small follow-up from the already tracked issue so the remaining
   approval-card warnings, field labels, permission details, and Add-host details are exposed to screen readers (while
   also keeping the tracked fix for mixed Hebrew and filename word order in chat replies on track).
   - _Limits:_ In a window forced well below the minimum size, the next approval request can open scrolled down
     (avoidable by resetting scroll on card change; small). A few error messages quoting external tools still
     double-escape hidden characters cosmetically (avoidable; small).

## Why

1. In `question_dock.rs`, free-text inputs start at one row and grow up to 12 rows inside a scrolling dock, while
   `reveal_field` only scrolls on initial focus or explicit newline changes in `spelled_out_lines`—missing soft wraps
   and Shift+Enter. Planning a clean cursor-following scroll avoids jumping a tall box back to its top on every
   keystroke and lets other scrollable dialogs reuse the same pattern.
2. `crates/farhelm-proto/src/text.rs` maintains one externally defined Unicode `Default_Ignorable_Code_Point` boundary
   across GUI and CLI. Splitting exact values from prose adds a second escaping tier across callers, still flags
   legitimate macOS (`U+202F`) and CJK (`U+3000`) paths, and still cannot stop basic homoglyph spoofing (like Cyrillic
   letters) by an adversarial agent.
3. `hook_report.rs` writes a private 64 KiB diagnostic log that already neutralizes controls, newlines, and bidi
   overrides (`is_presentation_unsafe`) and replaces them with `_`; accepted resume IDs must be printable ASCII anyway.
4. `terminal-scrolls-and-draws` already ran the Mac text-system wrapping tests on a hosted Mac, so the narrower
   remaining gap is visually inspecting real joined Hebrew/Arabic glyphs and CoreText overflow counters on an actual
   approval card before shipping.
5. `review_feedback_queue/approval-card-warnings-still-silent.md` is an open, untriaged finding documenting that wrapper
   warnings, badges, waiting counts, and Add-host details still lack accessible labels on main (`R-R42A3`). Neither
   `screen-readers-hear-changes` nor `screen-readers-reach-controls` includes it.

## Where the members differed

- **Q1, Q3, and Q4:** All three members agreed unanimously and confidently from round 1 on Option B (Q1), Option A (Q3),
  and Option B (Q4).
- **Q2:** In both rounds, A and C chose Option A (stick to Unicode's invisible-character classes), while B chose Option
  B (plan a follow-up revealing blank Braille, unusual spaces, and leading/trailing spaces only in exact values like
  paths and commands, leaving prose alone). The best argument against A is that an agent proposes the folder path, so a
  trailing blank character can silently approve a different folder.
- **Q5:** In round 1, A and C chose Option A while B chose Option B to schedule
  `approval-card-warnings-still-silent.md`. In round 2, A moved to Option B after verifying the finding is untriaged and
  leaves consent warnings unheard by screen readers, while C stayed on Option A—the best argument against B being that
  normal review-queue triage should batch it alongside higher-priority untriaged screen-reader findings rather than
  pulling one item out ad hoc.

## Members' answers

### Q1: A, first answer

#### As the user

An agent asks me something with a long explanation above the answer box, or my window is small. I type a few sentences.
The box grows as the lines wrap, its last line slides below the visible part, and I'm typing words I can't see. I can
scroll back with the mouse, but the next wrapped line can hide it again. I would care: I might press Enter on an answer
I haven't read. Every text box I know keeps the cursor in view.

#### Decision

Plan a small follow-up: the line being typed always stays in view. The form moves only when that line would leave the
visible part, and only far enough to show it. Apply the same rule to other growing text boxes that sit inside something
that scrolls, such as the first message in the New session dialog.

#### Why

Answering an agent is core keyboard work, and typing blind isn't a minor cosmetic issue. The worry about a jumping box
comes from scrolling the whole box to its top on every key. Following the cursor avoids that.

The box stops growing at twelve rows, so the form has to be long or the window small. That makes this a normal
follow-up, not an urgent fix. Dialogs scroll to a control only when focus arrives at it, so they appear to share the
gap. One rule should cover both.

#### What the user would still run into

None.

#### Doubts

I read the code and didn't reproduce it. The dialog case needs confirming first. If the cursor's position turns out hard
to get, keeping the box's bottom edge in view while typing at the end covers most of it.

Option: B Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

An agent asks me to explain what I want changed. Its question already fills most of the available space. I start
answering, get a couple of sentences in, and suddenly I can't see what I'm typing. I scroll down, type another sentence,
and have to do it again.

I'd find that irritating, especially since Enter can send the answer.

#### Decision

Plan a follow-up to keep the typing cursor visible as an answer grows. Scroll only as far as needed, and let me scroll
away to reread the question without fighting me.

#### Why

This doesn't require an exceptionally long answer. A long explanation above the answer and a narrow pane can make the
first wrap enough.

The form currently brings the box back into view when the spelled-out copy appears or gains an explicit line break. It
misses lines created by wrapping. Bringing the entire box into view after every edit would cause another problem once
the box is taller than the available space.

The ordinary chat editor already limits its growth according to the available space. I'd investigate using that approach
here, keeping the cursor visible inside the box and accommodating the growing copy above it.

Include the existing finding about returning to a half-written answer with the cursor at the beginning.

#### What the user would still run into

A sufficiently long question, answer and spelled-out copy cannot all fit at once. Reading earlier text will still take
scrolling. That's necessary given the available screen space.

#### Doubts

None.

Option: B\
Confidence: confident\
Limits: necessary

### Q1: C, first answer

#### As the user

An agent asks me a question with a couple paragraphs of explanation and a text box at the bottom. I start typing a
multi-sentence answer, or press Shift+Enter for a second line. As the box grows downward, my cursor drops below the
bottom edge of the form and I am typing blind. I have to stop typing, scroll down to see what I wrote, and do it again
on the next line. If the answer also contains a hidden character, the spelled-out copy above the box wraps too and
pushes the box down even faster. I expect my typing cursor to stay in view automatically as I type.

#### Decision

Plan a follow-up so that typing in an agent form keeps the active typing position scrolled into view smoothly whenever
the box grows from line wrapping, Shift+Enter line breaks, or a wrapping spelled-out copy above it.

#### Why

Typing blind in a multi-line answer is an ordinary, recurring frustration for keyboard users, not an edge
case—`question_dock.rs` starts free-text inputs at one row (`TextInputState::new_composer(1, ...)`, growing to 12 rows)
inside a scrolling dock, and `reveal_field` only scrolls on initial focus or when the hidden-character copy changes
newline count (`spelled_out_lines`). Neither soft wrapping nor ordinary Shift+Enter lines trigger a scroll.

A planned follow-up (B) beats a hasty direct patch (C) because naive `scroll_to_item` on every keystroke jumps a tall
box back to its top, and growing boxes in other scrollable dialogs (Launcher, Templates, Settings) share the same
pattern. Designing caret- or bottom-edge tracking cleanly once avoids jank and lets us check whether a shared
scroll-follow helper fits.

#### What the user would still run into

If the follow-up only covers agent forms, other scrollable dialogs with growing text fields (such as New session or
Templates) could still let a growing box slip below the fold when scrolled near the bottom. Checking whether a shared
helper covers them during planning would remove that; even without it, those fields rarely sit beneath a long preamble
that fills the pane.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I can't come up with a realistic case where this hurts me. A folder name ending in a blank Braille symbol would have to
be made on purpose. I'm more likely to meet that symbol in a picture or chart drawn with Braille dots, inside a message
an agent wants to send. There I'd want to see the picture, not dozens of codes.

#### Decision

Leave it. Farhelm keeps spelling out the characters Unicode says draw as nothing, and shows blank symbols as the blanks
they are.

#### Why

The current rule has a clear edge that someone else maintains. "Looks blank" has no such edge: it takes in no-break
spaces, wide spaces and many others, some of them normal in French or Japanese text. Spelling those out would make
ordinary text worse.

A blank symbol also takes up space, unlike the characters already covered, which leave no trace. A shell doesn't treat
blank Braille as a space, so it can't quietly split a command into something else. If someone uses many blanks to push
text out of view, the card now says how much is hidden.

Adding only blank Braille would be a tiny change, but it would garble Braille drawings and still leave the other blanks.

#### What the user would still run into

Two folder names that differ only in a kind of blank, or in a blank at the end, can look alike on a card. Nothing
fundamental requires that. A typical user wouldn't meet it, because such names have to be made deliberately. Removing it
would take visible marks for unusual or trailing blanks in paths.

#### Doubts

The maintainer wants a card to show everything you agree to, and read strictly that includes this. If it's ever
revisited, marking blanks in paths is better than a longer list of symbols.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

For this to catch me, an agent has to propose a folder whose name ends in a blank symbol, that folder has to pass for my
real one, and I have to approve it. I'd be annoyed to find my session in the wrong place, but I can't picture it
happening unless something set out to fool me. What I do have is folders and files with unusual spaces I never chose.
Some Macs put one in the name of every screenshot. I wouldn't want codes in those.

#### Decision

Leave it. Farhelm keeps spelling out the characters Unicode says draw as nothing, and shows blank symbols as blanks, in
paths and commands too.

#### Why

Limiting this to exact values is a better proposal than the brief's, and Farhelm can already write out every space where
IDs are compared. But paths are exactly where harmless unusual spaces turn up, so the limit doesn't remove the noise.

It also wouldn't deliver its promise. A folder name with a Cyrillic letter that looks like a Latin one passes just as
well. Closing that would mean spelling out every non-English letter in paths, which would make cards unreadable for
people who use other alphabets.

The current rule makes a claim it can keep: characters that leave no trace are shown.

#### What the user would still run into

Two folders that differ only in a kind of blank, or a blank at the end, can look alike on a card. Nothing fundamental
requires it. A typical user wouldn't meet it, because such a lookalike has to be made on purpose. Marking only blanks at
the start or end of a path would remove the likeliest form.

#### Doubts

The maintainer wants cards to show everything you agree to. If they read that strictly, marking blanks at the ends of
paths is the version to build.

#### What changed

My answer didn't, but my reason did. I had argued mostly that "looks blank" has no clear edge. Member B's limit to exact
values partly answers that. What decides it now is that paths are where harmless odd spaces are common, and that
lookalike letters would remain. Member B's strongest point, that the agent picks the folder, applies equally to those
letters.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

An agent asks to start a session in what looks like my usual project folder. I approve it. Later I discover it's a
different folder whose name ends in a character I couldn't see.

I'd care a great deal. Even if I'd never encounter that character in my own writing, the agent gets to propose the
folder.

#### Decision

Plan a follow-up to spell out known blank symbols such as blank Braille, and make misleading spaces visible in commands,
paths and other values where the exact spelling matters. Keep ordinary prose readable.

#### Why

The maintainer has already agreed that an approval must disclose what I'm agreeing to, even when the omission is
unusual. Whether Unicode calls a character invisible makes little difference to someone looking at a folder name.

Blank Braille is a particularly straightforward addition. Farhelm already has a shared list for displaying hidden
characters, separate from the checks that refuse saved values.

I'd also cover nonbreaking spaces in commands and leading or trailing spaces in paths. Those can have the same practical
effect. I wouldn't turn every typographic space in an agent's reply into a code.

The distinction between prose and exact values deserves some design work. Widening the shared list indiscriminately
would also affect editable fields and could lock more saved template fields.

#### What the user would still run into

Two different visible characters can still look alike in a particular font. An optional view showing every character's
code would help distinguish them. Few users would need that once known blank characters and ambiguous spacing are
covered.

#### Doubts

The exact boundary between ordinary spacing and spacing worth revealing needs judgment.

Option: B\
Confidence: confident\
Limits: small

### Q2: B, final answer

#### As the user

An agent asks to start a session in what looks like my usual project folder. The name actually ends in a blank
character. I approve it and find myself working in a different folder.

I'd want that difference pointed out. I wouldn't want the same treatment applied to a French message or a chart drawn
with Braille characters.

#### Decision

Plan a follow-up to reveal blank Braille, unusual spaces and leading or trailing spaces in paths, commands and other
values whose exact spelling matters. Leave ordinary prose alone.

#### Why

A blank character taking up space doesn't help me recognize it at the end of a folder name. And a shell treating blank
Braille differently from a space is precisely why I'd want to see the difference.

There's a reasonable stopping point. Cover Unicode's space separators other than ordinary space, blank Braille, and
ordinary spaces at the edges of names and paths. Leave ordinary spaces between command words alone.

Farhelm already distinguishes identifiers, commands and prose in several places. Extending that distinction across the
relevant displays costs more than adding one character to the shared table, but avoids changing how messages read or
which saved settings are accepted.

#### What the user would still run into

A legitimate filename containing unusual spacing, such as a Mac screenshot name, would look busier. An optional
exact-spelling view could avoid that, at the expense of making differences easier to miss. I prefer the visible spelling
when approving a target.

#### Doubts

How often legitimate filenames would become harder to read is uncertain.

#### What changed

The Braille drawing and screenshot examples convinced me to narrow the scope explicitly. They argue against expanding
the general display rule. They don't persuade me to leave ambiguous approval targets alone.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I'm reading an approval card for a folder path or command. Farhelm spells out invisible characters as `<U+XXXX>` so
nothing hidden sneaks past me, while keeping normal emoji readable. If someone crafted a folder name ending in a blank
Braille symbol, it would still look like a blank space rather than `<U+2800>`. At the same time, I don't want ordinary
text—like macOS screenshot filenames, French punctuation, or Japanese spacing—turning into `<U+XXXX>` noise across my
chat transcripts and approval cards.

#### Decision

Leave this alone and stick to Unicode's invisible-character classes (with the emoji exception). Do not add visually
blank symbols like blank Braille or whitespace lookalikes.

#### Why

`crates/farhelm-proto/src/text.rs` draws a clean, standard boundary: Unicode's `Default_Ignorable_Code_Point` (which
already includes Hangul fillers `U+115F`, `U+1160`, `U+3164`, `U+FFA0` and zero-width spaces) plus controls, format
characters, and line separators. That single table drives every displayed surface (`R-BHA03`, `R-07RYQ`), including
transcripts and read-only template fields.

Crossing into visually blank glyphs has no principled stopping point. Escaping Unicode space separators (`Zs`) would
mangle everyday text—macOS screenshot filenames use `U+202F`, copy-pasted/French text uses `U+00A0`, and CJK uses
`U+3000`. Escaping only `U+2800` would break genuine Braille text while still leaving trailing plain spaces (`U+0020`),
`U+00A0` inside commands, hair spaces (`U+200A`), and confusable homoglyphs visually blank or identical. The landing
already toned down the changelog so it doesn't overpromise.

#### What the user would still run into

A folder name or command using `U+2800` (Braille Pattern Blank) or non-ASCII spaces like `U+00A0` still renders as blank
space, and a value containing only `U+2800` does not trigger the whitespace-only placeholder because `U+2800` is not
Unicode whitespace. Removing this requires either ad-hoc special cases or breaking normal non-ASCII spacing; a typical
user is unlikely to encounter blank-Braille spoofing.

#### Doubts

Because `U+2800` is uniquely non-whitespace yet universally blank (and bypasses `blank_placeholder`), a sensible person
could argue for adding just `U+2800` alone while keeping `Zs` spaces untouched.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I'm reading an approval card for a folder path or command. Farhelm spells out invisible characters as `<U+XXXX>` so
nothing hidden sneaks past me, while keeping normal emoji readable. If an agent proposed a folder ending in a blank
Braille symbol or a trailing space, it would still look blank. At the same time, real paths and commands on my Mac—like
macOS screenshot filenames or Japanese folders—legitimately contain non-ASCII spaces, and I don't want everyday paths
turning into `<U+XXXX>` noise.

#### Decision

Leave this alone and stick to Unicode's invisible-character classes (with the emoji exception). Do not add blank Braille
or introduce separate space-escaping rules for paths and commands.

#### Why

`crates/farhelm-proto/src/text.rs` draws an exact, externally maintained boundary: `Default_Ignorable_Code_Point` (which
already covers Hangul fillers and zero-width spaces) plus controls, format characters, and line separators, shared
across the GUI and CLI (`R-BHA03`, `R-07RYQ`).

Member B's proposal to separate "exact values" from "prose" breaks that single-table invariant. Every display caller,
CLI listing, and editable field would have to classify values—and the boundary blurs immediately when commands contain
quoted text or real filenames (macOS screenshot names use `U+202F`, CJK paths use `U+3000`). Meanwhile, unlike
zero-width ignorable characters, `U+2800` and non-ASCII spaces take up visible width inside a path or command, and
`U+2800` is not shell whitespace; only a trailing blank is hidden, just like a plain trailing space. Even with
exact-value space escaping, an adversarial agent able to create a spoofed folder could still use visually identical
homoglyphs (such as Cyrillic `рroject`). Paying ongoing classification complexity for an open-ended visual-confusables
problem fails principles 7 and 11.

#### What the user would still run into

A folder name or command ending in `U+2800` (Braille Pattern Blank), a non-ASCII space, or a plain space still renders
as blank space, and a value containing only `U+2800` bypasses the whitespace-only placeholder. Removing this requires
either a separate exact-value escaping tier or mangling normal non-ASCII spacing; a typical user won't hit deliberate
blank-Braille spoofing.

#### Doubts

None.

#### What changed

Held A. Member B's split between exact values and prose is the strongest case for B because it avoids garbling Braille
art and prose spacing, but it adds a new escaping tier across the GUI and CLI, still flags legitimate macOS/CJK paths,
and cannot stop basic homoglyph spoofing by an adversarial agent anyway.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I can't come up with a realistic situation. This is a troubleshooting log that few users ever open. To be misled, I'd
have to be comparing two conversation IDs that an agent invented to look the same. Real agents use plain letters, digits
and dashes.

#### Decision

Leave it. Nothing the user sees or relies on changes.

#### Why

Farhelm accepts only conversation IDs made of plain printable characters. An ID with a hidden character can't become the
conversation a session resumes, so at worst a log line about a report looks odd. Line breaks and direction-changing
characters are already replaced there, so nobody can forge a line or reverse its text.

The change would be small, but it would solve nothing for anyone. A more realistic neighbor, hidden characters in
session IDs in other logs, is already part of a scheduled plan (`replies-match-session-changes`).

#### What the user would still run into

Two made-up IDs could look identical in that log. Nothing fundamental requires it, and replacing the larger set of
characters there would remove it. A typical user would never run into it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm investigating why an agent's conversation didn't resume. The report log shows an ID that looks perfectly ordinary,
followed by a refusal. I'd appreciate seeing the offending character, but I can't think of a realistic reason my usual
agent would put one in its ID.

#### Decision

Leave the report log alone. I wouldn't schedule work on it.

#### Why

The distinction that matters is between an ID an agent reported and one Farhelm accepted for resuming a conversation.

The reporting command can record a malformed ID before the supervisor judges it. Bare IDs accepted for resume must
contain printable ASCII. The log doesn't decide which conversation gets resumed.

The log already replaces controls, direction-changing characters and spaces in identity fields with underscores, and
limits their length. It's deliberately a lossy diagnostic record. Expanding the replacement list would expose some
malformed reports but still wouldn't make every pair of IDs distinguishable.

I wouldn't extend the approval work to this case. A misleading approval can change what I authorize. This requires an
unusual malformed report and someone investigating it by reading the log.

#### What the user would still run into

A person investigating such a report could miss the reason an ID looks valid but was refused. Escaping the additional
characters in the shared log writer would remove that ambiguity. The consequence is small because it concerns diagnosis
of an already unusual failure.

#### Doubts

I'd reconsider if a supported agent starts reporting non-ASCII conversation IDs in ordinary use.

Option: A\
Confidence: confident\
Limits: small

### Q3: C, first answer

#### As the user

I never open the internal log of conversation IDs that agents report unless I'm deep in troubleshooting a broken session
resume. Even then, real agents report ordinary ASCII IDs or UUIDs, not two fabricated IDs that differ only by an
invisible Unicode variation selector. I wouldn't notice or care.

#### Decision

Leave the conversation-ID report log as it is, with no follow-up.

#### Why

This is a last-resort 64 KiB diagnostic file inside the supervisor's private `0700` state directory (`hook_report.rs`),
never shown on approval cards and never read by the product itself. Whenever a conversation ID is actually displayed in
the desktop app or CLI, it goes through `shown_chars` and is spelled out.

`hook_report::sanitize` already neutralizes every control character, newline, bidirectional override, line separator,
zero-width space, and positional whitespace (`is_presentation_unsafe`), so an agent cannot forge log lines, reorder
`refused`/`written` verdicts, or inject terminal escapes. Furthermore, `sanitize` replaces unsafe characters with `_`:
even widening it to the larger set would turn `abc\u{FE0F}` into `abc_`, which still collides with literal `abc_`.
Distinguishing them would require changing the log format to hex escaping, which is unnecessary churn for a rare,
contrived scenario (principles 8 and 11).

#### What the user would still run into

If a rogue agent fabricated two conversation IDs differing only by a variation selector or reserved ignorable code
point, they would look identical when reading the plain-text hook log. Switching that log from `_` replacement to full
hex escaping would remove this, but typical users never open the file and real agents don't emit such IDs.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I use Farhelm on a Mac, the only released desktop app. If an agent sends a message in Hebrew, I need to read it
correctly before I allow it, because words in the wrong order can reverse its meaning. If I only read English, I'd want
the "6 more lines" note to be right and not cover anything.

#### Decision

Before the next release, someone opens a few things on a Mac and looks: an approval with a long command and a long
folder name, one with a long Hebrew and a long Arabic message, and a long Hebrew reply in the chat view. Plan work only
if something looks wrong.

#### Why

This takes minutes and checks what tests can't judge: whether real joined letters look right and the card reads well.
Ordinary use would soon expose a broken long-command card, but nobody on the project may ever open a Hebrew one.

The gap is smaller than the brief suggests. When the later right-to-left work landed, the app's tests ran on a hosted
Mac and passed, including one that checks the order of wrapped right-to-left rows with the Mac's own text system. The
same tests run again at every release. That makes new font tests poor value, and Linux fonts can wait until a Linux
release is near.

#### What the user would still run into

None from this decision. A fault the check finds would get its own fix.

#### Doubts

A reminder that lives only in a report gets forgotten, so it should go on the maintainer's list for the next release.
Whoever looks may not read Hebrew or Arabic, so they need sample text with a note of what should stand where.

Option: B Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I read Arabic and use Farhelm on a Mac. An agent asks to send a long first message containing two English filenames. I
need to be able to read the sentence in order, see which filename goes with which instruction, and notice if there's
more below.

I'd be particularly concerned if a sentence could look complete while part of it was missing.

#### Decision

Do a brief visual check on a Mac before the next release, using real Hebrew and Arabic text. Add further automated
checks if that reveals a problem.

#### Why

There is more evidence than the original report suggests. The later `terminal-scrolls-and-draws` landing ran the app's
tests on a hosted Mac, including the test of wrapped Hebrew and Arabic reading order using Apple's text system. They
passed.

That leaves a narrower gap. Nobody inspected real letters on a complete approval card. Checking glyph positions alone
doesn't establish that the finished result is readable.

I'd try long messages with filenames, a long command and a long folder name, in ordinary and narrow windows. Scroll each
to the end and check the counts, the last visible text and the answer buttons. Include Add host.

That is a modest check of the platform people actually use. I wouldn't introduce a separate font installation and
screenshot maintenance requirement yet.

#### What the user would still run into

A spot-check won't catch every combination of fonts, scripts and window sizes. Automated rendering comparisons with
known fonts would improve coverage, but the existing layout tests already cover the main failure modes.

#### Doubts

None.

Option: B\
Confidence: confident\
Limits: small

### Q4: C, first answer

#### As the user

I use Farhelm on my Mac—the only released desktop platform. Approval cards just gained new overflow counters, longer
headings, and right-to-left text handling, and text wrapping itself was patched afterward. Nobody has run those checks
or looked at an approval card on a Mac yet, or seen real Hebrew or Arabic letters instead of placeholder boxes. Before
this ships to Mac users, I want someone to actually verify it on a Mac so I don't hit clipped counters, broken wrapping,
or unreadable Hebrew/Arabic text after updating.

#### Decision

Before the next release, run the existing Mac host-text tests and do a brief manual visual spot-check on a Mac covering
long overflowing approval cards and real Hebrew and Arabic text, with no code plan unless an issue turns up.

#### Why

macOS shapes text with CoreText, which differs from Linux's `cosmic-text` in font metrics, glyph ordering, and fallback
fonts—and `.agents/validation.md` notes that CI never runs `farhelm-gui` tests on macOS (only the release tag gate
does), while explicitly recommending running `host_text::` on a Mac whenever `host_text.rs` or a GPUI patch changes.
Both `approvals-show-hidden-text` and `#6519`/`#6520` changed `host_text.rs` and added a 208-line GPUI RTL wrapping
patch without a single Mac run.

Option B beats Option C because Linux tests showed placeholder boxes deliberately
(`CosmicTextSystem::new_without_system_fonts` uses only bundled Latin fonts for deterministic goldens), and Linux
desktop isn't released yet. Bundling Hebrew/Arabic fonts or maintaining Linux RTL golden tests costs ongoing bloat while
still missing CoreText. One quick Mac run plus spot-check tests both real Hebrew/Arabic glyphs (via macOS system fonts)
and CoreText card layout at minimal cost.

#### What the user would still run into

Without macOS GUI tests or RTL-font visual checks in regular CI, a later layout change could introduce a Mac-only visual
regression that goes unnoticed until the release-tag test run or manual check. Adding macOS GUI runs to CI would avoid
that, at meaningful CI and maintenance cost; the tag gate and this pre-release spot-check keep the risk small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

Approvals now tell me when something is out of view, say when a first message is sent, and show hidden characters. The
one remaining problem I'd care about is a Hebrew sentence with a file name in the chat view: "delete X and not Y" can
read as its opposite. If I read Hebrew, that matters a lot.

#### Decision

Nothing new needs to happen. The Hebrew word-order problem in the chat view should still be fixed, through the review
queue where it already waits.

#### Why

That problem is recorded with high priority, a clear description and a proposed fix: draw the agent's prose the way
approval cards already do. A second plan from here would duplicate it.

I looked at the other leftovers:

- A card that opens scrolled down needs a window well below the app's smallest size, by a reviewer's estimate.
- Error messages that spell a hidden character twice are ugly, but hide nothing.
- The four items the brief lists as fixed later each have a matching change on main.
- The draft release note about hidden characters still matches how templates behave. An untouched template value with
  such a character is still read-only, while text you edit stays editable.

#### What the user would still run into

None that this decision causes. Until the queued fix lands, mixed Hebrew and file names in the chat view can still read
in the wrong order. Nothing fundamental requires that, and it's already waiting to be fixed.

#### Doubts

The queued item could wait a long time. It's about reading the opposite of what an agent wrote, so it deserves to be
picked up early, especially if permission requests in the chat view are affected too. I didn't confirm that they are.

Option: A Confidence: confident Limits: none

### Q5: A, final answer

#### As the user

I use a screen reader. An agent wants to start a session through a wrapper command. I hear the heading, the command and
the Allow button. I don't hear the warning on the card that Farhelm can't inspect what the wrapper runs. When an agent
asks to add a host, I don't hear who is asking or what Add approves. I'd be agreeing to something I was never told, and
nothing would tell me so.

#### Decision

Plan a small follow-up from the finding already in the review queue: everything an approval card or an Add host request
says is also available to a screen reader. Schedule the queued Hebrew word-order fix for the chat view too. Neither
needs a new product decision.

#### Why

This plan promised that a card shows what you agree to, or says what it isn't showing. For someone listening, the
warnings are still missing. On main, the wrapper warning is still drawn as plain text that a screen reader can't reach,
and Farhelm's own rules list these parts as a known gap.

The maintainer has already settled the principle. They called screen reading "a little bit more best-effort", but said
that "since it seems like this is not costly, we should fix it". This is the same kind of work: labels on text that is
already drawn. No scheduled plan I found covers it.

Using the existing findings avoids a duplicate. The fix should remove the finding and the rule's list of gaps together.

#### What the user would still run into

- In a window forced well below the app's minimum size, the next request can open scrolled down. Nothing fundamental
  requires it, and resetting the scroll would fix it. Typical users won't reach that size.
- A few error messages spell a hidden character twice. Nothing fundamental requires it. It's ugly, but hides nothing.

#### Doubts

Normal triage would probably reach the same result, since the rule already requires it. Naming it here mainly keeps it
from waiting in a long queue. I checked the source and didn't listen to a card.

#### What changed

I missed this finding in the first round, and Member B was right to raise it. Members A and C treated "already in the
queue" as "nothing to do", but the finding hasn't been triaged, so nobody has decided to fix it. I also resolved my
earlier doubt: by the written rules, permission requests in the chat view get the same left-to-right treatment as other
chat text, so the Hebrew problem can reach them too. That's a reason to schedule both.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I use a screen reader. An agent asks to start a session, and I hear the command and the Allow button. Someone looking at
the card also gets a warning that the agent supplied a wrapper and Farhelm can't inspect what it runs.

I'd want to hear that before deciding. The same goes for who requested a new host and what accepting it will add.

#### Decision

Plan a follow-up through the existing review finding to make the remaining approval warnings, field labels, permission
information and Add host details available to screen readers. Keep the existing follow-up for mixed Hebrew and filename
ordering in chat.

#### Why

The original work made much more of the card available to screen readers, including the long text and overflow
indicators. Some important information still has no accessible label. The wrapper warning and the explanation of what
removing a host does are examples I checked on main.

This is already recorded in `approval-card-warnings-still-silent.md`. The maintainer agreed with the earlier council
decision that screen readers should convey warnings and consent information. That finding deserves execution without
another product decision.

I wouldn't reopen the later fixes or require everyone to scroll through a card before answering.

#### What the user would still run into

An exceptionally short window could retain the previous card's scroll position. Resetting it when the request changes
would address that, but the reported case appears to require a window below the app's minimum height.

Some quoted errors can show an escape twice. Escaping once at display time would improve them. They remain readable, and
neither issue warrants separate work here.

#### Doubts

I checked the accessibility information in the source. I haven't heard the resulting card through a screen reader.

Option: B\
Confidence: confident\
Limits: small

### Q5: B, final answer

#### As the user

I'm using a screen reader to review an agent's request. I hear the command and the Allow button, but I miss the warning
that Farhelm can't inspect what the agent's wrapper runs.

I'd want that warning before deciding. I'd also want to hear who asked to add a host and exactly what Add will approve.

#### Decision

Make the remaining screen-reader omissions an explicit follow-up through the existing review finding. Keep the mixed
Hebrew and filename ordering problem in chat on its existing review path.

#### Why

The approval work has made long commands, messages and overflow indicators available to screen readers. The remaining
omissions include information that can reasonably change someone's answer.

I checked the card's fixed warnings and Add host's approval details. They still lack the accessibility information
supplied for other parts of the card. The maintainer has already endorsed making consent and warning text available to
screen readers.

The existing finding is an appropriate description of the work. It hasn't been accepted for execution or included in
either screen-reader plan. I'd recommend accepting it and scheduling it through that route.

#### What the user would still run into

Extremely short windows can retain a previous card's scroll position. Resetting it when the request changes would
address that. Some quoted errors show escape codes twice, which could be corrected by escaping them once. Both are small
enough to leave alone.

#### Doubts

I haven't verified the experience with a running screen reader.

#### What changed

I agree that duplicating an existing finding would waste effort. The chair's clarification strengthens my recommendation
because the finding is still awaiting a decision. Recording a missing consent warning doesn't settle whether it will be
fixed.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

With the follow-up fixes already landed, approval cards now show how many lines or characters are out of view, tell me
up front when a new session sends a first message, reveal hidden characters without breaking normal emoji or locking
pasted prompts, pause buttons if a refusal moves them, and keep Hebrew and Arabic text in reading order inside cards and
dialogs. Beyond Q1–Q4 and the chat-surface mixed-direction row issue already in the queue, nothing gets in my way.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

Every significant leftover from the original report has already been addressed on main (`#6519` and `#6520` for RTL
wrapping and Add-host clipping, `#6325` for editable hidden characters in New session and Templates, `#6192` and `#6300`
for refusal button pauses and scrolling) or is already tracked in `review_feedback_queue/` (mixed Hebrew/filename
ordering in chat rows, unmarked scrolling in other dialogs, and chat permission-request truncation). I also checked the
unreviewed landing move of the agent-form hidden-character notice (`HIDDEN_TEXT` in `question_dock.rs`): it sits cleanly
in the pinned footer with accessible labeling and test coverage.

The two tiny untouched leftovers don't warrant follow-up work: an approval region opening scrolled down on a second
request only happens when a window is forced well below the `720×560` minimum (`MIN_WINDOW_SIZE` easily fits the pinned
parts even with a late notice and waiting list), and double-escaped hidden characters (`<U+003C>U+FE0F>`) in a few
backend error messages are cosmetic and hide nothing.

#### What the user would still run into

If a window manager forces the window far below its minimum `720×560` size so the whole approval region scrolls,
answering one request can leave the next request opened scrolled down toward Allow (still guarded by the 700 ms pause);
resetting `region_scroll` when the open card changes in `approvals/region.rs` would remove this in one line, though
typical users won't reach that window height. A few external-tool error messages also double-escape hidden characters
cosmetically.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

With the later fixes landed, approval cards now mark hidden lines and characters, announce first messages in headings,
reveal invisible characters without locking pasted prompts, pause buttons when a refusal moves them, and keep Hebrew and
Arabic lines in reading order. The remaining issues—mixed Hebrew and filenames on one chat row, and parts of approval
cards that screen readers still don't hear—are real, but both are already queued for triage rather than missing from
view.

#### Decision

Nothing else needs to happen from this plan beyond Q1–Q4. Leave the remaining screen-reader gaps on approval cards to
normal review-queue triage alongside the other queued screen-reader and chat-direction findings.

#### Why

`review_feedback_queue/approval-card-warnings-still-silent.md` is a real gap (`R-R42A3` names the remaining plain-text
notes, wrapper warning, badge, waiting count, wrapped field names, template permission chip, and Add-host details), and
it deserves to be fixed. However, `approvals-show-hidden-text` did not introduce it—it fixed half of the pre-existing
`R-R42A3` gap—and the remainder is already recorded cleanly from the whole-product UX review (`#6232`) with exact
locations and a proposed fix.

Pulling one pre-existing queue item out as a dedicated follow-up to this plan duplicates the review queue's triage
pipeline and jumps it ahead of higher-priority untriaged screen-reader findings from the same review
(`slash-menu-silent-to-screen-readers.md`, `agent-waiting-on-you-not-announced.md`) as well as related screen-reader
items (`question-consequences-silent-to-screen-readers.md`). Batching it with those in normal triage also matches the
maintainer's guidance on `2026-12-24-keyboard-and-screen-readers.md` (treating screen-reader work as best-effort when
cheap). The remaining tiny leftovers—whole-region scroll staying down only well below the `720×560` minimum window size,
and cosmetic double-escaping in a few quoted backend errors—don't warrant separate work.

#### What the user would still run into

Until normal triage schedules the queued items, screen-reader users still miss approval-card warnings like the wrapper
note and Add-host details (important to screen-reader users, small for typical users, and already tracked), and mixed
Hebrew/filename rows in chat can reorder within a row. Below-minimum-size approval-region scroll retention and
double-escaped quoted errors also remain and are small.

#### Doubts

Because `approval-card-warnings-still-silent.md` sits in the `high` bucket rather than `highest`, it could wait behind a
long queue if not grouped with the next screen-reader triage pass.

#### What changed

Held A. Member B rightly flagged that `approval-card-warnings-still-silent.md` is untriaged and leaves real consent
warnings unheard by screen readers, but because it is a pre-existing finding already tracked alongside other (including
higher-priority) screen-reader queue items, normal queue triage is the right place to schedule it—just as we both do for
`approval-hides-right-to-left-prompt.md`.

Option: A Confidence: confident Limits: small
