# Should the terminal's keys, links, scrolling and text be right in the cases programs really use?

- Outcome: confident
- Reserved: no
- Asked by: triage of 26 findings about the terminal, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm's terminal differs from what you'd get over SSH: a key doesn't arrive, a link opens the wrong address, scrolling
goes too far, or a character goes missing. For example:

- On a Mac with a French layout, ^ and then e types ^e instead of ê, every time.
- On Linux with a Russian or Greek keyboard, Alt shortcuts do nothing.
- On Linux, one click of the mouse wheel scrolls three times as far as it should.
- A web address with parentheses, such as many Wikipedia links, opens the wrong page.
- File names in compiler errors aren't clickable, because of the colon after them.

Three happen every time for the people affected, and twelve more now and then. The rest are rare or very rare.

The choices were to fix all 26 (A), to leave five (B), to fix the 15 that ordinary use runs into (C), or to leave them
(D). The five that B leaves need a program that copies to two clipboards at once, a wide character that is half erased,
or a paste in the first moment after a reconnect.

## As the user

Wrong keys, wrong links and runaway scrolling bother me every day. And there is one rare thing I'd never forgive: I
paste several commands into a shell that has just reconnected, meaning to edit them, and they run one after another.

## Decision

Fix 22 of the 26. That is everything that B fixes, and also the paste after a reconnect: Farhelm waits until it knows
how the program wants a paste.

The other four stay as they are and go on the written list of accepted differences:

- In three of them, a double-width character, such as a Chinese one or an emoji, or the character beside it can be blank
  until the program redraws. This is avoidable for about 150 lines and small, because no supported agent is known to
  cause it.
- In the fourth, a program that asks to copy to two clipboards at once may copy to neither. This is avoidable for about
  30 lines and small, because no such program was found.

If so much output arrives that Farhelm loses some of it, a paste can still run line by line. This is necessary, because
Farhelm no longer knows what the program wants, and the maintainer accepted it earlier.

## Why

The keys and links are daily annoyances. The paste is rare, but it can run commands the user didn't mean to run, and
Farhelm already takes that care with its own prompts, so it costs only about 60 lines. The last four would each need a
lasting patch to the terminal library Farhelm uses. The 22 fixes are about 940 lines.

## Where the members differed

One first wanted all 26, and two left out five, but not the same five. In the debate all three arrived at the same 22.
The script reports no majority because each wrote its own list. Nobody tried the keyboard fixes on real keyboards, and
nobody showed that you can type before Farhelm has caught up. The option the maintainer saw was changed to these 22
after the council had answered.

## Members' answers

### A, first answer

#### As the user

I work in this terminal all day.

- On a French Mac I type ê and get ^e, every time.
- I click a Wikipedia link and the wrong page opens.
- The compiler names the file and line, and I can't click it.

I'd notice within the first hour and think the terminal was broken. I wouldn't notice a character damaged in a mode my
programs don't use.

#### Decision

Fix everything except the five obscure cases, so that keys, links and scrolling work as they do over SSH. Add those five
to the written list of differences Farhelm accepts.

#### Why

Typing, clicking and scrolling are what a terminal is for, and several of these fail every time.

The six rare ones that B adds over C cost about 230 lines. They include long sign-in links that open cut short, and a
dictated message that is pasted but not sent.

The remaining five match the November ruling on rare modes: "Not required; state it once". No supported agent was shown
to trigger four of them. The rules call their list of accepted differences complete, so these must be added or they will
be reported again.

#### What the user would still run into

- A double-width character or its neighbour is occasionally blank until the program redraws. Avoidable, for about 150
  lines. Few would notice.
- A program that copies to two clipboards at once may lose the copy. Avoidable, but no such program was identified.
- Several lines pasted just after Farhelm's background service restarts might run one by one. Avoidable, for about 60
  lines. Nobody has shown that you can type that early.

#### Doubts

The paste case is the one I'd reopen if someone sees it happen. The keyboard fixes need trying on real layouts.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I notice wrong keys, wrong links and runaway scrolling every day. I would also never forgive one rare thing: I paste
several commands into a shell that has just reconnected, meaning to edit them, and they run one after another.

#### Decision

Fix the 21 in option B, and also make a terminal that is still catching up handle a paste correctly. Leave the four
obscure display and clipboard cases, and add them to the written list of accepted differences.

#### Why

The paste costs about 60 lines. Farhelm already waits for this moment before it sends its own prompts, so your input
should get the same care. Commands you didn't mean to run can do real damage, so rarity isn't enough reason to skip it.

Deleting past the line's end stays in, because it erases plain text and I confirmed that the fix is one expression.

Fix these 22, about 940 lines:

- `alt-letters-dead-on-non-latin-layouts`
- `alt-symbols-wrong-on-non-us-layouts`
- `bold-markdown-address-keeps-asterisk`
- `cjk-punctuation-joins-printed-links`
- `cleared-scrollback-moves-selection`
- `compose-key-types-intermediate-keys`
- `ctrl-slash-sends-nothing`
- `delete-characters-overrun-erases-left`
- `fractional-scaling-refuses-links-at-edge`
- `input-encoded-before-replay-ends`
- `long-wrapped-address-opens-cut-short`
- `mac-ascii-dead-keys-sent-uncomposed`
- `mac-ctrl-option-enter-not-sent`
- `mac-sessions-lack-utf-locale`
- `parenthesis-cuts-printed-address`
- `pointer-motion-counts-as-typing`
- `smooth-scroll-sends-full-steps`
- `tab-switch-sends-no-focus-report`
- `trailing-colon-blocks-file-link`
- `two-long-paths-joined-as-one`
- `wheel-dead-on-disconnected-terminal`
- `wheel-notch-scrolls-history-threefold`

Leave these four:

- `clipboard-write-naming-two-selections-lost`
- `cut-wide-character-blanks-left-neighbor`
- `insert-mode-blanks-character-before-cursor`
- `wide-character-over-erased-half-vanishes`

#### What the user would still run into

- A double-width character or its neighbour can be blank until the program redraws. Avoidable, for about 150 lines. No
  supported agent is known to cause it.
- A copy to two clipboards at once can be lost. Avoidable, for about 30 lines. No program was found that does it.

#### Doubts

Nobody has shown that you can type before Farhelm has caught up. The keyboard fixes haven't been tried on real layouts.

#### What changed

I now include the paste. B and C are right that this isn't the case the maintainer accepted, and that Farhelm already
guards its own prompts. I had let "not shown" outweigh the possible harm. B's case for the last four didn't move me,
because the November ruling fits them.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

I’m writing a prompt in French, following a compiler error, or scrolling back through a long answer. If I have to change
keyboards, copy addresses into a browser, or scroll back up after every wheel click, I’ll notice every day. I’d be
considerably more upset if I pasted several commands into a freshly reconnected shell expecting to edit them and they
ran immediately.

#### Decision

Fix all 26. A terminal that is still recovering should show that it is reconnecting until it can interpret my input
correctly.

#### Why

The keyboard problems are ordinary use for people with those keyboards. The link problems undermine the expectation that
the underlined address is the one that opens.

The strongest reason to go beyond B is the paste. The supervisor already knows whether it has finished recovering the
terminal and uses that information before sending prompts itself. The user deserves the same protection. This differs
from the accepted case where output was permanently lost.

The remaining wide-character problems share a small area of code that clears neighboring characters when overwriting
text. Fixing those together makes more sense than maintaining a growing list of ways that text can disappear. The
clipboard and insertion fixes also look sufficiently local to justify including them.

#### What the user would still run into

An exceptionally long address beyond the terminal’s existing recognition limit may need copying manually. Extending that
limit is possible, but keeping link detection bounded is reasonable. An incomplete address should never become clickable
merely because the search stopped.

#### Doubts

The actual keyboard events on the affected layouts and the duration of the recovery window haven’t been established by
running the app.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

I expect my usual keyboard layout to work, compiler errors to lead to the right files, and a pasted block of commands to
stay together. If reconnecting changes whether those commands run immediately, I have no reliable way to judge when it’s
safe to paste.

#### Decision

Fix 22 findings, including the reconnect paste and deletion past the end of a line. Document the other four as accepted
terminal differences.

#### Why

The reconnect case involves information Farhelm already has and is about to finish reading. Waiting for it before
enabling input is worth doing even if the opportunity for premature input is brief.

Deleting past the end of a line should never erase ordinary text before the cursor. The correction is simple enough to
justify carrying the vendor patch.

Fix these findings:

- `alt-letters-dead-on-non-latin-layouts`
- `alt-symbols-wrong-on-non-us-layouts`
- `bold-markdown-address-keeps-asterisk`
- `cjk-punctuation-joins-printed-links`
- `cleared-scrollback-moves-selection`
- `compose-key-types-intermediate-keys`
- `ctrl-slash-sends-nothing`
- `delete-characters-overrun-erases-left`
- `fractional-scaling-refuses-links-at-edge`
- `input-encoded-before-replay-ends`
- `long-wrapped-address-opens-cut-short`
- `mac-ascii-dead-keys-sent-uncomposed`
- `mac-ctrl-option-enter-not-sent`
- `mac-sessions-lack-utf-locale`
- `parenthesis-cuts-printed-address`
- `pointer-motion-counts-as-typing`
- `smooth-scroll-sends-full-steps`
- `tab-switch-sends-no-focus-report`
- `trailing-colon-blocks-file-link`
- `two-long-paths-joined-as-one`
- `wheel-dead-on-disconnected-terminal`
- `wheel-notch-scrolls-history-threefold`

#### What the user would still run into

Unusual clipboard requests can fail, and particular combinations of wide characters, insertion and overwriting can
temporarily blank text. Four additional vendor fixes would address these. The required terminal operations make them
unlikely in ordinary agent sessions.

#### Doubts

The recovery timing and physical keyboard layouts remain unverified.

#### What changed

C persuaded me that maintaining several more patches for obscure character combinations carries an ongoing cost. The
simple deletion correction still looks worthwhile. Neither argument against the paste fix outweighs the consequence of
unexpectedly executing commands.

Option: other Confidence: confident Limits: small

### C, first answer

#### As the user

I live in Farhelm's terminal all day. If typing `^e` on a Mac French keyboard prints `^e` instead of `ê`, or one Linux
scroll-wheel click jumps three times too far, or clicking a compiler error like `src/a.c:12:5:` or a Wikipedia link with
parentheses fails, I feel it immediately. Clicking a very long signed sign-in link and opening a cut-short page, hitting
Alt+symbol on a European keyboard and getting the wrong character, or pasting several lines right after a reconnect and
watching each line run in my shell are just as jarring. I wouldn't care about obscure terminal sequences that normal
shells and coding agents never emit.

#### Decision

Fix the 21 bugs in Farhelm's own terminal handling: all keyboard, link, scrolling, selection, locale, focus-report, and
reconnect-paste bugs. Leave the five obscure terminal-emulator edge cases (multi-target clipboard writes, deleting past
line end, and three half-erased or edge-cut wide-character cases) alone, and list them in Farhelm's accepted terminal
limits.

#### Why

Terminal fidelity is core to Farhelm's reliability and keyboard-first promise. Compared with Option B, this swaps two
items for about the same ~895 lines: it fixes `input-encoded-before-replay-ends` (~60 lines in the supervisor, where
`caught_up` already guards prompts, preventing unbracketed multi-line pastes from executing line-by-line when no output
was lost) and leaves `delete-characters-overrun-erases-left` with the other four upstream `vendor/alacritty_terminal`
and `vendor/vte` bugs. Carrying vendor patches—and risking snapshot-replay divergence—for sequences no supported agent
or shell is known to emit isn't worth the complexity, matching the November 21 terminal-fidelity boundary.

#### What the user would still run into

If an unusual program writes to two clipboards at once, deletes past a line's end, or manipulates half of a wide
character, a copy can drop or a character can vanish until redraw. Nothing fundamental prevents patching the vendored
emulator, so this is avoidable, but normal shells and agents don't trigger it. After a true output gap where mode
changes were actually lost, multi-line paste can still run line-by-line; that is necessary because the lost bytes are
gone.

#### Doubts

None of the keyboard fixes were verified on physical non-US hardware, and the reconnect-paste race wasn't measured in a
live crash.

Option: other Confidence: confident Limits: small

### C, final answer

#### As the user

I live in Farhelm's terminal all day. Broken accent keys on a French Mac, three-times-too-fast Linux wheel scrolling,
unclickable compiler file paths, cut-short sign-in links, and wrong Alt+symbol keys on European keyboards hit me right
away. Pasting several lines just after a reconnect and watching them execute immediately in my shell would be even
worse. I wouldn't notice rare wide-character or two-clipboard sequences that normal shells and coding agents don't send.

#### Decision

Fix 22 of the 26 bugs: every keyboard, link, scrolling, selection, locale, focus-report, reconnect-paste, and plain-text
delete-past-end bug. Leave the four rare-mode and half-wide-character emulator cases alone, and list them in Farhelm's
accepted terminal limits.

#### Why

The supervisor already tracks catch-up to protect its own prompts (`R-21907`); extending that guard to user input
(`input-encoded-before-replay-ends`, ~60 lines) prevents unbracketed multi-line pastes from executing line-by-line when
no output was lost. Unlike the four remaining vendor edge cases, `delete-characters-overrun-erases-left` (~40 lines)
corrupts plain ASCII text and is a one-expression clamp matching neighboring handlers. The other four
(`clipboard-write-naming-two-selections-lost`, `cut-wide-character-blanks-left-neighbor`,
`insert-mode-blanks-character-before-cursor`, `wide-character-over-erased-half-vanishes`) fit the November 21 boundary,
and patching wide-character cleanup in vendored `alacritty_terminal` risks snapshot-v1 replay compatibility.

Fix these 22: `alt-letters-dead-on-non-latin-layouts`, `alt-symbols-wrong-on-non-us-layouts`,
`bold-markdown-address-keeps-asterisk`, `cjk-punctuation-joins-printed-links`, `cleared-scrollback-moves-selection`,
`compose-key-types-intermediate-keys`, `ctrl-slash-sends-nothing`, `delete-characters-overrun-erases-left`,
`fractional-scaling-refuses-links-at-edge`, `input-encoded-before-replay-ends`, `long-wrapped-address-opens-cut-short`,
`mac-ascii-dead-keys-sent-uncomposed`, `mac-ctrl-option-enter-not-sent`, `mac-sessions-lack-utf-locale`,
`parenthesis-cuts-printed-address`, `pointer-motion-counts-as-typing`, `smooth-scroll-sends-full-steps`,
`tab-switch-sends-no-focus-report`, `trailing-colon-blocks-file-link`, `two-long-paths-joined-as-one`,
`wheel-dead-on-disconnected-terminal`, `wheel-notch-scrolls-history-threefold`.

#### What the user would still run into

If an unusual program writes to two clipboards at once or manipulates half of a wide character, a copy can drop or a
character can vanish until redraw. Avoidable by patching vendored emulator code, but normal shells and agents don't
trigger it. After a true output gap, multi-line paste can still run line-by-line (necessary, because lost mode changes
can't be recovered).

#### Doubts

None of the keyboard fixes were tried on physical non-US layouts, and the reconnect-paste window wasn't measured live.

#### What changed

Added `delete-characters-overrun-erases-left` after the chair confirmed it affects plain text with a one-expression
clamp (aligning with A and B). Held `input-encoded-before-replay-ends` against A because `caught_up` already exists and
unbracketed shell execution is serious harm; held out the four rare-mode/wide-character vendor bugs against B because
wide-character patches risk v1 replay compatibility.

Option: other Confidence: confident Limits: small
