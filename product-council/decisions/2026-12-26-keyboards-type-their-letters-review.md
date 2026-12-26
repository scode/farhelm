# Follow-ups after non-US keyboard, input-method, and Mac dictation-key fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of keyboards-type-their-letters
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes made non-US keyboards and input methods work reliably in terminals (composing accented letters on macOS
and Linux, Alt shortcuts on non-Latin and European layouts, Ctrl with slash, and macOS Ctrl+Option with Enter or Tab),
fixed a Mac bug where returning from another app ignored the first press of a single-key dictation shortcut (such as
Right Option or Left Command on its own), made typing through an input method stop late-finishing session launches from
taking keyboard focus, and kept pasting files from a Linux file manager to attach them working when paths contain
brackets, carets, or pipes. Three follow-up questions came out of reviewing these changes:

1. **Three older terminal keyboard gaps missing from the list of accepted differences:** Farhelm's written product rules
   list every accepted difference from a plain terminal and state that the list is complete, not just examples. Three
   older keyboard gaps are missing from that list: on Linux, pressing Alt with a number-pad digit sends nothing; on
   Linux, pressing Ctrl+Alt with a non-US letter — either an accented letter like `é` or a non-Latin letter like Russian
   `и` (which sits on the same key as `B` on a US keyboard) — sends nothing; and on keyboard layouts where typing a
   terminal control symbol other than `/`, `_`, or `@` requires holding Shift — specifically `[`, `]`, `\`, or `^`,
   which terminal programs use for Escape, jumping to definitions, switching buffers, or quitting — pressing Ctrl with
   that symbol sends nothing. Should the council recommend adding all three to the accepted differences, fixing Ctrl
   with shifted symbols while accepting the two Linux gaps, fixing all three, fixing a subset while recording the rest,
   or leaving both keyboard handling and the written list unchanged?
2. **Untried Mac risk when switching back with Command held while Left Command is the dictation key:** To fix the bug
   where returning to Farhelm on a Mac ignored the first press of a single-key dictation shortcut after releasing it in
   another app, Farhelm now forgets which modifier keys were held whenever the window gains or loses focus. Because
   nobody tested this on a real Mac, one risk remained unproven: if you choose Left Command as your dictation key
   (instead of the default Right Option) and switch back to Farhelm while Command is still held (such as via Cmd+Tab or
   a Cmd-click), and macOS reports Command as held when the window becomes active, forgetting the previous state could
   make that already-held key look like a fresh press — starting dictation unasked, or stopping and sending an active
   hands-free recording. Should Farhelm leave this as is, fix it defensively in code by checking which modifier keys
   macOS says are currently held when the window becomes active, or add a manual real-Mac check to an existing list of
   manual Mac dictation checks?
3. **Anything else needed after these changes:** Beyond those two questions, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. I work in Vim or Emacs over SSH. On a layout where `[`, `]`, `\`, or `^` requires Shift, pressing Ctrl+] to jump to a
   definition or Ctrl+^ to switch buffers does nothing, even though the same keys work in my regular terminal. On Linux
   with a Russian layout, Ctrl+B and Alt+B already work using the physical US key position (`и`), so pressing Ctrl+Alt+B
   in Emacs and getting nothing makes no sense. If Alt+1 works on the top number row on Linux, I might also expect Alt
   with a number-pad digit to work the same way — whereas I have no clear idea what Ctrl+Alt+`é` ought to send in a
   terminal.
2. I chose Left Command as my dictation key in Settings on my Mac. While a hands-free recording is running, I switch to
   another app to check something and switch back with Cmd+Tab or a Cmd-click while still thinking aloud. I would be
   alarmed if returning to Farhelm stopped my unfinished recording and sent it straight to my agent, or turned on the
   microphone when I was not dictating. When I do deliberately press my dictation key after returning, I still expect it
   to work on the first try.
3. Accented letters, input-method typing (such as Japanese), Alt shortcuts, and pasting files with brackets in their
   names to attach them now work. The remaining rough edges are tiny: if I spend five full minutes on a Mac typing
   solely through an input method with zero clicks or ordinary keys like Enter, a periodic reminder that an update is
   ready can be delayed (while the update indicator itself stays visible); on Linux, pasting a file to attach it from a
   folder literally named `/c|` at the root of the disk fails with an error message (because that single-letter prefix
   looks like a Windows drive path); on a Linux German keyboard (where `/` is Shift+7), Ctrl+Shift+7 still triggers
   Farhelm's template shortcut rather than sending Ctrl+/; on Linux under Wayland, an input method that repeats or
   re-sends text without reporting individual key presses can look like fresh typing, occasionally keeping a newly
   launched session waiting unnecessarily or ending early the short pause that keeps a finishing launch from jumping in
   right after you close a tab or hold a key; and Alt with a few rare Latin letters on Linux still does nothing.

## Decision

1. **Three older terminal keyboard gaps — tentative (recommendation):** Plan a small follow-up that makes three fixes
   and adds one accepted difference:
   - Make Ctrl with shifted terminal control symbols (`[`, `]`, `\`, and `^`) work on layouts where typing those symbols
     requires holding Shift (covering both macOS and Linux).
   - On Linux, make Ctrl+Alt with non-Latin letters that have a known US-key equivalent (such as Russian `и` on the `B`
     key) send the matching US letter shortcut, consistent with how Ctrl and Alt already behave on those layouts.
   - On Linux, make Alt with a number-pad digit send the same shortcut as Alt with the matching top-row digit
     (recommended by two of three council members; the third member recommends recording Linux Alt with number-pad
     digits as an accepted difference instead, matching how other standard terminals behave).
   - Record Linux Ctrl+Alt with accented letters such as `é` or `ö` in Farhelm's written list of accepted terminal
     differences.

   Adding all three gaps to the accepted list without fixing any, or leaving the written list incomplete, was turned
   down because Ctrl with `[`, `]`, `\`, and `^` breaks real editor shortcuts on macOS and Linux, Linux Ctrl+Alt with
   non-Latin letters is an arbitrary gap beside working Ctrl and Alt shortcuts, and the written list states that it is
   complete. Fixing Ctrl+Alt with accented letters like `é` was turned down because plain terminals have no standard
   shortcut meaning for them and guessing could interfere with layouts that use Ctrl+Alt to type characters.
   - _Limits:_ On Linux, Ctrl+Alt with accented letters such as `é` or `ö` still sends nothing (necessary, because plain
     terminals define no standard shortcut meaning for accented letters; small, because few users expect a terminal
     shortcut there). On Linux, where a keyboard layout puts a control symbol on a physical key combination Farhelm
     reserves for its own shortcuts (such as template or tab shortcuts), Farhelm's shortcut still wins (avoidable only
     by dropping Farhelm's physical-key shortcuts; small and deliberate). If the maintainer prefers the minority view on
     Linux Alt with number-pad digits, that key combination would stay silent on Linux (avoidable by having the Farhelm
     app send the top-row digit shortcut instead; small, because typical users reach for top-row digits and the Linux
     app does not yet ship with an installer).
2. **Untried Mac risk when switching back with Left Command held — confident:** Plan a small defensive follow-up so that
   when Farhelm's window becomes active on a Mac, it checks which modifier keys macOS says are currently held instead of
   assuming none are held. Any modifier already held on arrival must be released and pressed fresh inside Farhelm before
   it can start or stop dictation, while returning with no modifiers held still lets the next deliberate press work
   immediately. Cover returning with Command held and returning with it released, both during and outside hands-free
   recording, with automated tests and no manual Mac test. Leaving the risk untouched was turned down because opening
   the microphone or sending an unfinished hands-free recording unasked is a serious reliability hazard and the
   defensive fix is small. Scheduling a manual real-Mac test was turned down because automated tests can cover both
   returning with Command held and returning with it released, and one manual check cannot guarantee every macOS version
   or window-switching path.
   - _Limits:_ Someone who deliberately holds their dictation key before switching back into Farhelm must release it and
     press it again to dictate (necessary, because Farhelm cannot tell a key held from switching apps apart from one
     held on purpose). This relies on macOS's reported modifier keys already being up to date when the window becomes
     active (necessary platform constraint; if macOS lagged, one first press could still be missed).
3. **Anything else — confident:** Nothing else needs to happen beyond the two follow-ups above. Leave the delayed update
   reminder when typing solely through an input method on a Mac to be weighed later with other recorded follow-up issues
   (it is already written down with its cause and fix), and let release-note wording about Ctrl+/ on German keyboards be
   handled when release notes are written for the release. Pulling the update reminder forward now was turned down
   because it only waits after five full minutes with zero clicks or non-input-method keys, never hides the update
   indicator or delays the update itself, and carries a small visual choice (counting input-method typing as general
   keyboard activity also brings back Farhelm's keyboard focus outline on buttons after you switch from mouse back to
   keyboard). Adding a manual Mac check for the rest of these changes was turned down because automated Mac tests
   already ran and passed.
   - _Limits:_ On a Mac, typing solely through an input method for five minutes without any click or ordinary key can
     delay the periodic update reminder until a later pass addresses it (avoidable by counting input-method typing as
     activity; small, because the update indicator stays visible and nothing is lost). On Linux under Wayland, repeated
     or re-sent input-method text can be mistaken for fresh typing, keeping a newly launched session waiting
     unnecessarily or ending early the short pause that guards against a finishing launch jumping in right after you
     close a tab or hold a key (necessary, because the Linux Wayland desktop layer reports finished text rather than
     individual key presses). Attaching a file pasted from a Linux root folder named `/c|` shows an error (avoidable
     with special-case path handling; small, because almost nobody has such a folder), and Alt with a handful of rare
     Latin letters on Linux stays silent (avoidable; small).

## Why

1. **Three older terminal keyboard gaps:** `crates/gui/farhelm-input-mapping/src/keys.rs` (`map_key`) already drops held
   Shift for `Ctrl+/`, so extending that rule to `[`, `]`, `\`, and `^` takes only a few lines with no supervisor
   changes and fixes both non-US layouts and US Mac `Ctrl+Shift+6` (`Ctrl+^`). For Linux `Ctrl+Alt` with non-Latin
   letters (such as Russian `и`), `keys.rs` can reuse the non-Latin US-position fallback already added for `Alt`, since
   `crates/farhelm-supervisor/src/grid_input.rs` already encodes `Ctrl+Alt+ASCII`, closing
   `review_feedback_queue/linux-ctrl-alt-non-ascii-keys-dead.md` apart from accented letters. For Linux `Alt` with
   number-pad digits, `grid_input.rs` (`alt_key_mapping`) maps only top-row `48..=57` and not keypad `96..=105`,
   matching xterm.js; the majority (Members A and B) noted that the desktop app in `keys.rs` already infers the ordinary
   digit before assigning the keypad identity and can keep the top-row digit mapping when Alt is held on a printable
   keypad digit, leaving the supervisor and shared key tables untouched and updating only native mapping tests. Member C
   instead preferred keeping the xterm.js distinction and documenting Linux `Alt+numpad` in `R-PT2FR` alongside accented
   `Ctrl+Alt` letters like `é`, which have no standard xterm control byte.
2. **Untried Mac Left Command dictation risk:** Even if plain Cmd+Tab usually switches on release, Command can still be
   held on activation via Cmd+`` ` ``, Cmd-clicking back into Farhelm, or clicking in the app switcher, and sending an
   unfinished hands-free recording unasked is a serious reliability hazard. `vendor/gpui_platform_macos/src/window.rs`
   already exposes macOS's live logical modifiers (`current_modifiers()` / `current_capslock()`), and the dictation
   gesture tracker (`ModifierTracker` in `crates/gui/farhelm-gui/src/actions.rs`) already distinguishes a modifier being
   held from a fresh lone-modifier candidate. Initializing the activation baseline from live logical modifiers blocks
   any synthetic held-Command `flagsChanged:` event without relying on per-side left/right bits from
   `+[NSEvent modifierFlags]`, while preserving the focus-change reset that fixed the missed first press. Unit tests
   cover all activation sequences, avoiding an unnecessary manual test (Principle 15).
3. **Anything else:** Hosted Mac automated tests passed at landing for all five commits.
   `review_feedback_queue/input-method-typing-counts-as-idle.md` is already tracked for ordinary triage, only affects
   the 15-minute periodic reminder after five minutes with no clicks or non-IME keys, and wiring it through `note_input`
   raises a focus-ring visibility choice (`R-QA2VK`) that belongs in triage. The German-keyboard mention in
   `releasing/changelog.d/terminal-keys-on-every-layout.md` sits in curator context rewritten at release time and is
   accurate for macOS, the only desktop build with an installer (`R-8QWNH`). Wayland's `zwp_text_input_v3` reports text
   rather than keys, and `/c|` root paths and rare Latin Extended-C/D/E characters do not justify extra complexity.

## Where the members differed

- **Q1 (script comparison corrected):** In round 3, all three members wrote `Option: other`, which the script reports as
  "no majority" because it only compares option letters and never treats `other` as agreement. Reading the actual final
  answers shows **unanimous, confident agreement** on three parts — fixing Ctrl with shifted control symbols (`[`, `]`,
  `\`, `^`), fixing Linux Ctrl+Alt with non-Latin letters that have a known US-key equivalent (such as Russian `и`), and
  recording Linux Ctrl+Alt with accented letters like `é` in `R-PT2FR` as an accepted difference — and a **2-to-1
  majority** (tentative) on the fourth part, Linux Alt with number-pad digits.
  - _Round 1:_ Members A and C chose Option B (confident: fix Ctrl with shifted symbols only and record both Linux gaps
    in `R-PT2FR`, with C flagging the Russian `и` sub-case in
    `review_feedback_queue/linux-ctrl-alt-non-ascii-keys-dead.md`); Member B chose `other` (unsure: fix shifted Ctrl
    symbols, Linux Alt+numpad, and non-Latin Linux Ctrl+Alt, accepting only ambiguous accented letters).
  - _Round 2:_ Member A moved to `other` (confident), joining B after checking the queued Russian `и` finding and the
    keypad path; Member B stayed `other` (unsure); Member C held Option B (confident) after verifying in `grid_input.rs`
    (`alt_key_mapping`) that only top-row `48..=57` are mapped and that key fixtures and regression tests pin Alt+numpad
    to silence matching xterm.js.
  - _Round 3:_ After the chair confirmed the `grid_input.rs` fact, Member C moved from Option B to `other` (confident)
    to include Linux Ctrl+Alt with non-Latin letters like Russian `и`, while still keeping Linux Alt+numpad in
    `R-PT2FR`. Member A (confident) and Member B (moving from unsure to confident) both showed that the desktop app in
    `keys.rs` can map printable keypad digits under Alt to ordinary top-row digits without modifying the supervisor
    encoder or shared fixtures.
  - _Best argument against the majority recommendation (Member C):_ The Linux desktop app is not yet released with an
    installer, `grid_input.rs` and `farhelm-input-mapping/src/tests.rs` deliberately match xterm.js by keeping keypad
    digits distinct from top-row digits under Alt, and overriding that in `keys.rs` alters an existing pinned behavior
    for an obscure chord when top-row digits already work.
- **Q2 (settled in round 2):** Round 1 split 2-to-1: Members B and C chose Option B (confident), while Member A chose
  Option A (confident), arguing Cmd+Tab usually switches on release and `+[NSEvent modifierFlags]` might lack per-side
  left/right bits needed by duplicate-event checking. In round 2, Members B and C showed that seeding at the
  gesture/logical-modifier level avoids needing per-side bits and covers Cmd+`` ` `` and Cmd-click activation too;
  Member A moved to Option B (confident), making Q2 unanimous. _Best argument against (Member A's initial view):_ it
  requires a non-default dictation key plus an unconfirmed macOS activation event, and still assumes
  `+[NSEvent modifierFlags]` is already current when `windowDidBecomeKey:` fires.
- **Q3 (settled in round 2):** Round 1 split 2-to-1: Members A and C chose Option A (confident), while Member B chose
  Option B (confident) to promote `input-method-typing-counts-as-idle.md` and qualify the Ctrl+/ changelog draft for
  Linux Ctrl+Shift+7. In round 2, after Members A and C noted the focus-ring choice (`R-QA2VK`), the fact that Linux has
  no desktop installer yet, and that the German-keyboard note is curator context in a draft fragment accurate for macOS,
  Member B moved to Option A (confident), making Q3 unanimous.

## Members' answers

### Q1: A, first answer

#### As the user

I use Vim over SSH on a Latin American Spanish keyboard, where `[` and `]` need Shift. I press Ctrl+] to jump to a
definition, and nothing happens. The same key works in my ordinary terminal, so I'd think Farhelm was broken. The other
two gaps are different. I can hardly picture someone pressing Alt with a number-pad digit, or Ctrl+Alt+é, in a terminal
program.

#### Decision

Fix Ctrl with the symbols terminal programs really use (`[`, `]`, `\` and `^`) on keyboards where they need Shift. Write
the other two gaps down as accepted differences.

#### Why

The maintainer decided that terminal keys should be right in the cases programs really use, and Ctrl+] and Ctrl+^ are
such cases. This gap also affects the Mac app, which is the one people have.

The fix is small. Ctrl+/ already ignores the Shift needed to type it, and the same condition can cover these four
symbols. `[`, `]` and `\` never need Shift on a US keyboard, so nothing changes there. From the code, Ctrl+Shift+6 on a
US Mac would start sending what terminals usually send for Ctrl+^.

The list of differences calls itself complete, so the other two belong on it.

#### What the user would still run into

On Linux, Alt with a number-pad digit and Ctrl+Alt with a letter like `é` still send nothing. Nothing fundamental
requires either. Each would take its own small key rule, but a typical user wouldn't notice, and the Linux app has no
installer yet.

On Linux, a chord that Farhelm uses itself still wins, as with Ctrl+/ today.

#### Doubts

I read the code and ran nothing. I didn't check Mac keyboards where these symbols need Option instead of Shift.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I use Vim or Emacs over SSH. Ctrl+] must work even when my keyboard needs Shift for the bracket. On a Russian layout
under Linux, Ctrl+F and Alt+F work, so I'd expect Ctrl+Alt+F to work too. If Alt+1 works on the top row, I'd expect the
same from the number pad. I don't know what Ctrl+Alt+é should do.

#### Decision

Make Ctrl with `[`, `]`, `\` and `^` work where they need Shift. In the same follow-up, on Linux:

- **(a) Alt with number-pad digits:** fix it, so it works like the top row.
- **(b) Ctrl+Alt with letters like Russian `и`:** fix it, so they act as the matching US letter.

Accept only Ctrl+Alt with accented letters such as é.

#### Why

The chair is right that the supervisor doesn't recognize Alt with number-pad digits. It doesn't have to, though. The app
chooses which key it reports, and it already reports a number-pad digit as the top-row one when it can't tell them
apart. It can do that on purpose when Alt is held, and the supervisor then sends the right bytes. That is about one
condition in the app's key mapping. The supervisor and the shared key tables stay as they are, and two tests that expect
silence change.

For the letters, the plan's test for Alt alone can be reused. The fix also closes the queued finding, apart from é.

#### What the user would still run into

On Linux, Ctrl+Alt with é or ö sends nothing. There is no agreed meaning to send, and few people would try it. Farhelm's
own shortcuts still win where they use the same keys, on purpose.

#### Doubts

I ran nothing. The Ctrl symbols matter most, because they affect the Mac app. If either Linux fix grows beyond a few
lines, drop (a) and leave (b) in the queue.

#### What changed

My choice didn't. The strongest argument against it was that the number pad needs a supervisor change. I traced the
path, and it doesn't.

Option: other Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I use Ctrl+[ to leave insert mode in my editor. On my keyboard, typing the bracket requires Shift. The shortcut works in
my usual terminal and does nothing in Farhelm. I would care every day.

I might also use Alt with a keypad digit to give a shell command a repeat count. I have a harder time identifying what
Ctrl+Alt+é should do.

#### Decision

Fix the recognized Ctrl shortcuts regardless of how the layout produces their symbols, and make Linux Alt with keypad
digits work like Alt with ordinary digits. Restore Linux Ctrl+Alt letter shortcuts where the corresponding letter is
known, and explicitly accept the remaining ambiguous combinations.

#### Why

A keyboard layout shouldn't determine whether an editor command works. The mapping already handles this distinction for
Ctrl+/. Extend it to the other established control characters.

The keypad case is inexpensive. Farhelm already distinguishes a keypad digit from a navigation key and knows how to send
Alt with that digit.

The queued Ctrl+Alt finding actually describes two cases. A Russian letter with a known equivalent shortcut key can
follow the existing Alt policy. An accented letter without an equivalent has no equally clear interpretation. Guessing
risks running the wrong command.

#### What the user would still run into

Some Ctrl+Alt combinations involving accented letters would remain silent. Supporting them would require choosing a
convention for ambiguous keys without interfering with layouts that use the combination for text input. Few users will
have bound such a chord when its meaning varies between terminals.

Farhelm's own reserved shortcuts would still take precedence.

#### Doubts

I could reasonably leave the keypad case alone, but fixing it looks cheaper than maintaining another exception.

Option: other Confidence: unsure Limits: small

### Q1: B, final answer

#### As the user

I use Ctrl+] to jump to a definition in Vim and Ctrl+Alt+F to move over an expression in Emacs. Changing keyboard
layouts shouldn't disable those commands. On Linux, I would also expect Alt+1 to work whether I type the digit on the
top row or the number pad.

I don't know what Ctrl+Alt+é should do.

#### Decision

Fix Ctrl with shifted terminal control symbols, Linux Alt with number-pad digits, and Linux Ctrl+Alt with non-Latin
letters that have a known US shortcut equivalent. Record ambiguous accented Ctrl+Alt combinations as accepted
differences.

#### Why

The shifted symbols and non-Latin letter shortcuts have established uses. Russian `и` at the US B position can follow
the same convention Farhelm already uses for Alt+B, preserving deliberate text input through AltGr.

The supervisor indeed lacks an Alt mapping for keypad digits. However, the client already infers the ordinary digit
before replacing it with the keypad identity. For Linux Alt with a printable keypad digit, it can retain that ordinary
digit mapping. The supervisor already encodes it correctly. Navigation keys retain their existing behavior.

Update the native regression tests to establish the new behavior. The supervisor's existing keypad encoding can remain
unchanged.

#### What the user would still run into

Ctrl+Alt with ambiguous accented letters would remain silent. Supporting them would require choosing a convention
without a clear terminal equivalent. Farhelm's reserved shortcuts would still win where they overlap. Both limits are
small.

#### Doubts

None.

#### What changed

C correctly identified the supervisor's encoding limitation. I disagree that changing the supervisor follows
necessarily. The client can express the intended shortcut using an existing encoding, which resolves my earlier
reservation about cost.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I use a keyboard layout where symbols like `[`, `]`, `\`, or `^` require holding Shift. In a terminal program like vim,
I press Ctrl with `]` to jump to a tag, Ctrl with `^` to switch buffers, or Ctrl with `\` to send quit, and nothing
happens. That breaks shortcuts I actually rely on. By contrast, I can't think of a realistic situation where I'd press
Alt with a number-pad digit or Ctrl+Alt with `é` in a Linux terminal and expect a standard terminal shortcut.

#### Decision

Add Linux Alt with a number-pad digit and Linux Ctrl+Alt with accented or non-US letters to Farhelm's accepted terminal
differences, and plan a small follow-up so Ctrl with terminal control symbols works even on layouts where those symbols
require Shift.

#### Why

Terminal programs genuinely use Ctrl with `[`, `]`, `\`, and `^` (including Ctrl+`^` on US keyboards, where `^` is
Shift+6). Farhelm already drops held Shift for Ctrl+`/` in `keys.rs` (`map_key`); extending that same pattern to the
remaining C0 control symbols (`[`, `\`, `]`, `^`) takes only a few lines and does not interfere with US Ctrl+Shift
chords (`{`, `}`, `|`). By contrast, xterm.js itself sends nothing for Alt with number-pad digits, and legacy xterm has
no standard byte sequence for Ctrl+Alt+`é`. Leaving `R-PT2FR` claiming to be complete while omitting gaps contradicts
the maintainer's rule to keep written rules consistent with the product.

#### What the user would still run into

- On Linux, Alt with a number-pad digit sends nothing. Nothing fundamental prevents supporting it (changing
  `client_action` and `other_key` to map keypad digits), but typical users use top-row numbers and won't be bothered.
- On Linux, Ctrl+Alt with accented letters like `é` sends nothing. Necessary: legacy xterm has no standard control byte
  for non-ASCII letters.
- On Linux, if a layout puts a control symbol on a key Farhelm binds by position (such as a Ctrl+Shift template or tab
  shortcut), Farhelm's shortcut still wins. Avoidable only by dropping physical-key shortcuts; small.

#### Doubts

`review_feedback_queue/linux-ctrl-alt-non-ascii-keys-dead.md` also covers non-Latin letters (Russian Ctrl+Alt+`и`
meaning Ctrl+Alt+B), which do have a US-key mapping; the follow-up should keep that distinction clear when updating
`R-PT2FR`.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

On a keyboard layout where `[`, `]`, `\`, or `^` requires Shift, pressing Ctrl with those symbols in Vim or a shell does
nothing, even though they work in my regular terminal. On Linux with a Russian layout, Ctrl+B and Alt+B already work as
the matching US shortcuts, so pressing Ctrl+Alt+B in Emacs and getting nothing is baffling. By contrast, I have no
realistic need for Alt with a number-pad digit or Ctrl+Alt with `é` in a Linux terminal.

#### Decision

Plan a small follow-up that makes Ctrl with shifted terminal control symbols (`[`, `]`, `\`, and `^`) work everywhere
and makes Linux Ctrl+Alt with non-Latin letters (such as Russian `и`) send the matching US letter shortcut. Add Linux
Alt with number-pad digits and Linux Ctrl+Alt with accented letters like `é` to Farhelm's accepted terminal differences.

#### Why

Both fixes are small additions in `crates/gui/farhelm-input-mapping/src/keys.rs` with no supervisor or fixture changes:
Ctrl with `[`, `]`, `\`, `^` extends the Ctrl+`/` Shift-dropping rule, and Linux Ctrl+Alt with non-Latin letters reuses
the non-Latin check already in `keys.rs` (since `grid_input.rs` already encodes Ctrl+Alt+ASCII letters), closing
`review_feedback_queue/linux-ctrl-alt-non-ascii-keys-dead.md` and removing an arbitrary gap next to working Ctrl+B and
Alt+B.

By contrast, Linux Alt with number-pad digits does not belong in this follow-up. As confirmed in `grid_input.rs`,
`alt_key_mapping` covers only top-row `48..=57`, matching xterm.js, and `farhelm-input-mapping/src/tests.rs` explicitly
pins that `Numpad1` sends nothing while `Digit1` sends `ESC 1`. Changing it either breaks that keypad distinction in
`keys.rs` or modifies the supervisor encoder and both key fixtures for an obscure, unreleased Linux chord. Accented
Ctrl+Alt letters like `é` have no standard xterm control byte.

#### What the user would still run into

- On Linux, Alt with a number-pad digit sends nothing (avoidable by changing the supervisor encoder and fixtures, but
  typical users use top-row digits; small).
- On Linux, Ctrl+Alt with accented letters like `é` sends nothing (necessary: legacy xterm defines no control byte for
  them).
- On Linux, Farhelm's physical-key Ctrl+Shift shortcuts still take precedence over matching terminal chords (small).

#### Doubts

None.

#### What changed

Changed from Option B to `other`. Members A and B made a convincing case for Linux Ctrl+Alt with non-Latin letters like
Russian `и`: the supervisor already encodes them, the fix is a few lines in `keys.rs` reusing existing logic, and it
eliminates a jarring inconsistency beside working Alt+B and Ctrl+B. I still keep Linux Alt+number-pad digits in
`R-PT2FR` because the verified `grid_input.rs` encoder and existing keypad tests deliberately mirror xterm.js's
distinction.

Option: other Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I made Left Command my dictation key and switch back to Farhelm with Cmd+Tab. I wouldn't want recording to start by
itself, or a hands-free message to be sent early. But with that key, every Command press in Farhelm already starts a
gesture, including the one that begins Cmd+Tab on the way out. I'd probably have picked another key by then.

#### Decision

Leave it as it is.

#### Why

Several things must coincide: a non-default key, a return by Cmd+Tab, and macOS reporting Command as newly held at that
moment. As far as I know, the ordinary app switcher changes apps when Command is released, so it is usually up by the
time Farhelm is active. A report that it was released starts nothing.

Option B sounds safer than it is. The duplicate check compares macOS's exact key flags, including which side was
pressed. I couldn't confirm that asking macOS for the current keys returns the same detail. If it doesn't, B adds code
without closing the gap, and it would be as untested as today's fix.

Option C is the kind of manual test the maintainer asked us not to recommend. This isn't extraordinarily risky.

#### What the user would still run into

If macOS does send such an event, dictation could start unasked, or a hands-free recording could be sent early. Nothing
fundamental requires that. Removing it would mean ignoring a modifier already held on arrival. A typical user keeps the
default key and never meets it.

#### Doubts

My account of the app switcher is general knowledge, not something I tested. One real report would justify a fix.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I chose Left Command for dictation and am recording hands-free. I switch away to check something and come back with
Cmd+Tab. I'd be upset if that sent my unfinished message, or if it opened the microphone unasked. My next deliberate
press should still work the first time.

#### Decision

When Farhelm becomes active, a modifier key that is already held doesn't count as a dictation press. Only a fresh press
does.

#### Why

Switching apps says nothing about wanting to record or send. The event may never occur, but the fix is smaller than any
of us described.

Farhelm's window layer already reads macOS's live modifier keys each time the window becomes active. The dictation code
already ignores a press if a modifier was held before it. It only has to start from that live state on activation,
instead of assuming that nothing is held. That is a few lines in the app and needs no change to the Mac window code.

It also avoids the left/right problem, because this check only asks whether any modifier is held. An event that arrives
before activation finishes can't start dictation today either. The clearing that fixed the missed first press stays.

Automated tests can cover returning with the key held and with it released.

#### What the user would still run into

Someone who deliberately holds the key while returning must release it and press again. Farhelm can't tell that apart
from switching apps.

#### Doubts

I assume macOS's live key state is current when the window becomes active. If it lagged, one first press could still be
missed.

#### What changed

My main objection was that B depended on matching exact left/right key flags. Working at the gesture level, as member B
suggested, removes that dependency, and the live state is already there to use. With the fix this small, rarity is no
longer a good reason to leave it.

Option: B Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I have configured Left Command for dictation. I start a hands-free recording, switch to another application to check
something, and return with Cmd+Tab. I am still thinking aloud. I would be alarmed if that sent the unfinished recording
to my agent.

I would also expect my next deliberate dictation press to work immediately.

#### Decision

When Farhelm becomes active, recognize modifiers already held as part of the gesture that brought me back. Require a
fresh press in Farhelm to start or finish dictation.

#### Why

Switching applications expresses no intention to record or send speech. The consequence of mistaking it for that
intention justifies a small defensive fix even without a confirmed reproduction.

The Mac window code already reads the system's current modifiers. Its duplicate-event check compares both the logical
modifiers and the full native flags. Meanwhile, the dictation gesture tracker resets on blur. Establish a consistent
baseline on activation so an already-held key cannot begin a gesture, while a release elsewhere doesn't suppress the
next genuine press.

Automated tests can exercise both possible activation sequences, including one where macOS reports the held key again,
with and without a recording underway.

#### What the user would still run into

A modifier held before returning must be released and pressed again to dictate. That is the intended distinction between
switching applications and deliberately speaking to Farhelm.

#### Doubts

I couldn't establish whether macOS actually sends the event in question. The proposed behavior makes that distinction
immaterial. Simply filling in one saved flag without reconciling the gesture tracker would give me less confidence.

Option: B Confidence: confident Limits: none

### Q2: B, final answer

#### As the user

I start a hands-free recording, switch applications to check something, and come back still talking. I expect the
recording to continue until I deliberately finish it. Switching applications should never send my unfinished thoughts to
the agent.

I also expect my first deliberate dictation press after returning to work.

#### Decision

Establish which modifiers are already held when Farhelm becomes active. A modifier held on arrival must be released
before it can begin a new dictation gesture.

#### Why

The likelihood of this particular Cmd+Tab sequence may be low. Sending an unfinished recording without permission is
serious enough to justify a small precaution.

The dictation tracker already distinguishes between a modifier being held and a candidate for a lone-key gesture.
Initialize it from the current logical modifiers, with no candidate. That prevents a held Command from starting a
gesture even if the window toolkit subsequently delivers a native event with additional left/right information.

Keep the existing side-sensitive handling for genuine presses. Automated tests should cover arrival with Command held or
released, duplicate events, and the next deliberate press, both during and outside hands-free recording.

#### What the user would still run into

None. Requiring a deliberate press after returning is the intended behavior.

#### Doubts

The actual Cmd+Tab event sequence remains unconfirmed. The decision doesn't depend on that particular sequence
occurring.

#### What changed

A identified a real weakness in simply repopulating the window toolkit's saved flags. The logical modifier state is
sufficient for the dictation tracker to know that a gesture was already underway. It needn't determine which Command key
was held until a genuinely new press. That makes the defensive fix worthwhile without weakening ordinary duplicate
detection.

Option: B Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I choose Left Command as my dictation key on my Mac, which Settings lets me pick, and I switch between apps with Cmd+Tab
like any Mac user. If returning to Farhelm with Cmd+Tab makes Farhelm think I just pressed Left Command fresh, it could
open my microphone unasked—or worse, stop an active hands-free recording and send my unfinished message straight to the
agent. I shouldn't have to worry that switching windows triggers or submits dictation.

#### Decision

Fix this defensively in code in a small follow-up: when Farhelm's window becomes active on a Mac, check which modifier
keys macOS says are currently held instead of wiping modifier memory blank. That fixes the missed first press after
returning and prevents Cmd+Tab from ever looking like a fresh dictation press, with no manual test needed.

#### Why

Even though Left Command is not the default, it is an offered choice and Cmd+Tab is the standard way to switch windows
on macOS. Turning on the mic or submitting an unfinished hands-free recording unasked is a real reliability hazard, and
manual testing on one Mac wouldn't guarantee other macOS versions or window-switching paths behave identically
(Principle 15). Reading the live modifier state synchronously in `window_did_change_key_status` (using
`current_modifiers()` / `current_capslock()`, already in `vendor/gpui_platform_macos/src/window.rs`) fixes the actual
cause in roughly 20 lines plus unit tests: returning with no modifiers held lets the next press through immediately,
while returning with Command held suppresses any synthetic held-Command event until Command is released and pressed
anew.

#### What the user would still run into

None.

#### Doubts

Because `+[NSEvent modifierFlags]` returns device-independent modifier bits (unlike a `flagsChanged:` event, which
includes left/right side bits), the follow-up must match activation-seeded state by logical modifiers (or use
`CGEventSourceFlagsState`) so a held-Command `flagsChanged:` event actually deduplicates. Also assumes macOS's live
modifier flags are up to date when `windowDidBecomeKey:` fires.

Option: B Confidence: confident Limits: none

### Q2: C, final answer

#### As the user

I choose Left Command as my dictation key on my Mac. While a hands-free recording is running, I switch windows—using
Cmd+`` ` `` between Farhelm windows, Cmd-clicking back into Farhelm, or returning through the app switcher while Command
is still held. If that makes Farhelm treat Command as a fresh press, it can start recording unasked or stop and send my
unfinished message straight to the agent.

#### Decision

Fix this defensively in code in a small follow-up: when Farhelm's window becomes active on a Mac, record which modifiers
macOS says are already held instead of wiping modifier memory blank, so only a fresh press made in Farhelm can start or
stop dictation.

#### Why

Even though plain Cmd+Tab usually switches on release, Command can still be held when a window activates (Cmd+`` ` ``,
Cmd-clicking back in, or clicking in the switcher), and submitting an unfinished voice recording to an agent unasked is
a serious reliability failure. Member A's technical objection—that `+[NSEvent modifierFlags]` may not supply per-side
left/right bits for `repeats_modifiers_change`—is easy to avoid: in `window_did_change_key_status`, seed an activation
baseline from `current_modifiers()` / `current_capslock()` (already in `vendor/gpui_platform_macos/src/window.rs`) that
suppresses any `flagsChanged:` with the same logical modifiers until a real change occurs, and keep `ModifierTracker`
consistent. That fixes the stale-release bug, blocks held-Command activation events, requires no per-side bits from
`+[NSEvent modifierFlags]`, and is covered by automated unit tests without manual testing (Principle 15).

#### What the user would still run into

None. A modifier already held on arrival must be released and pressed again to dictate, which is the intended behavior.

#### Doubts

Assumes macOS's `+[NSEvent modifierFlags]` reflects the live held state synchronously when `windowDidBecomeKey:` fires.

#### What changed

Held Option B and answered Member A's objections: held Command on activation isn't limited to plain Cmd+Tab release, and
matching activation-seeded state on logical modifiers closes the gap cleanly without relying on per-side bits from
`+[NSEvent modifierFlags]`.

Option: B Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I type accents, use a Japanese input method, or paste files with brackets in their names, and these now work. What's
left is small. An update reminder may come late while I type only through an input method. A folder named `/c|` at the
root of the disk can't be pasted, and Farhelm now says so. I'd never have such a folder.

#### Decision

Nothing else needs to happen.

#### Why

I went through the report, the landing notes and the main code changes, and each leftover is already handled or too
small to matter:

- **Late update reminder:** it is in the review queue with a clear fix, and the update itself isn't affected.
- **Accented template names in a quick-launch sequence:** this is older than the plan and also queued.
- **Linux input methods that send text without a key press:** the rules list this as a known gap, in wording the
  maintainer approved.
- **`/c|` folders and Alt with a few rare Latin letters:** these are rare and harmless.
- **Untried Mac parts:** the plan's Mac tests passed on a hosted Mac after the report was written. The maintainer's
  guidance is to rely on automated tests here.

#### What the user would still run into

The late reminder, and the rare folder and letters above. Nothing fundamental requires them, but a typical user wouldn't
be bothered. The reminder's fix is small and already written down.

#### Doubts

No automated test shows that a real input method reports its typing to Farhelm. If it didn't, a finished launch could
still take the keyboard from someone in mid-sentence, as before the plan.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I write Japanese in one session while another starts, and my typing is left alone. If I go five minutes without a click
or an ordinary key, an update reminder may come late. I wouldn't notice, because the "Update ready" pill is still there.

#### Decision

Nothing else needs to happen beyond Q1 and Q2. The late reminder stays in ordinary triage, and the release note is
settled when the release is written.

#### Why

The reminder finding is already recorded with its cause and fix. It loses nothing and delays no update. Its fix also
contains a small visible choice, whether such typing brings back the keyboard focus ring, which triage can settle.

The draft release note is accurate for the Mac app, the only one with an installer. It mentions Linux only as
background, and drafts are rewritten at release time. Adding a clause about Ctrl+Shift+7 on Linux would be harmless, but
it isn't worth its own follow-up.

#### What the user would still run into

The late reminder, until it is triaged. Nothing fundamental requires it, but a typical user wouldn't be bothered.

A root folder named `/c|` still can't be pasted, and Farhelm says so. Supporting it would take a special check for a
folder almost nobody has.

#### Doubts

No automated test shows that a real input method reports its typing to Farhelm.

#### What changed

Nothing. Member B's best argument is that the activity signal is already available, so the fix is cheap. That makes it a
good candidate for triage, but it doesn't make it urgent. Member B also says it is minor enough to stay there.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I launch a session and keep writing in Japanese in another one. The new session should wait for me. If I am still
writing when an update reminder is due, Farhelm should also recognize that I am here.

On a German keyboard, I might read that Ctrl+/ now works, try it on Linux, and find myself launching a template instead.

#### Decision

Count input-method typing as activity for update reminders, and qualify the release note about Ctrl+/ where Farhelm
reserves the same keys. Leave the existing shortcut assignments intact.

#### Why

The important focus problem is fixed. The same keyboard activity still goes unnoticed by the reminder, which waits for
an ordinary key or click after five minutes of apparent inactivity. The update rules explicitly count keystrokes. The
existing input-method listener can record activity and wake the reminder, with an automated test covering the
distinction between typing and a held repeat.

The Ctrl+/ release note specifically names a German keyboard without explaining that Linux reserves Ctrl+Shift+7 for
templates. The shortcut precedence was deliberate and is tested.

The landing's hosted Mac run covered the platform unit tests. I wouldn't add a manual verification requirement.

#### What the user would still run into

Linux input methods can report repeated or delayed text without identifying a fresh key. That can defer a launch
unnecessarily or end a held-key or Escape guard early. Separating those guards from ambiguous text reports would require
another policy for recognizing genuine intervening typing. No desktop was identified that triggers the harmful timing.

COSMIC folders named like `/c|` still need special handling. A path-preserving check would fix that unusually specific
root-directory case.

#### Doubts

The reminder is minor enough to stay in ordinary triage. I favor fixing it because the missing activity signal is
already available.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I keep writing in Japanese while a session launches. My work stays where I put it. If an update becomes available, its
reminder might come late, but the update is still visible.

On a German keyboard, I would be surprised if I read that Ctrl+/ works everywhere, then pressed it on Linux and opened a
template.

#### Decision

Leave the update reminder in ordinary triage. Qualify the Ctrl+/ claim during release curation, preserving the existing
Linux template shortcut. No additional immediate follow-up is needed.

#### Why

The reminder requires five minutes of typing exclusively through an input method, without an ordinary key or click, at
the time a periodic reminder falls due. The update remains available throughout. Its existing queue entry describes the
remedy.

The changelog fragment is a draft, and the Linux desktop has no installer yet. Release curation is an appropriate place
to correct the claim.

The hosted Mac tests passed at landing. I wouldn't commission additional manual checks.

#### What the user would still run into

The reminder can arrive late until the activity listener is corrected. Linux input methods can report text without
enough information to identify a fresh press, occasionally affecting focus and repeat protections. Separating those
protections would require additional policy.

The unusual `/c|` root folder and a few rare Latin letters would require special path and keyboard handling. These
limitations are small.

#### Doubts

Real input-method event delivery remains less thoroughly covered than the application's response to those events.

#### What changed

A and C persuaded me on timing. I still favor correcting both issues, but neither requires interrupting ordinary triage
or release curation. I previously gave too much weight to how inexpensive the fixes appeared.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

Typing accented letters, Compose sequences, Alt shortcuts on non-Latin or European layouts, and Ctrl+`/` now works in
terminals, typing through an input method no longer lets late launches steal focus, and pasting files with brackets in
their names from COSMIC attaches them. Beyond the three older terminal key gaps (Q1) and the Mac Cmd+Tab dictation risk
(Q2), I don't see a realistic problem left that needs immediate action.

#### Decision

Nothing else needs to happen after `keyboards-type-their-letters` beyond Q1 and Q2.

#### Why

The five landed commits match their goals and passed the hosted Mac test run at landing (including the new macOS unit
tests). The report's call for manual Mac verification should not be scheduled under Principle 15, since automated tests
cover the logic and Q2 addresses the one genuine untested risk in code. The remaining leftovers are either already
tracked for ordinary triage (`input-method-typing-counts-as-idle.md`, where the 15-minute update reminder waits if
someone goes five minutes using only an input method with no clicks or returned keys) or too rare to justify code
complexity (a COSMIC root directory named `/c|`, which now errors visibly instead of silently disappearing; Alt with
rare Latin Extended-C/D/E characters on Linux).

#### What the user would still run into

- On Linux under Wayland, input-method activity is detected from text rather than key presses, so repeats and re-sent
  composition text count as moving on and can end after-close or held-key guards early. Necessary: Wayland's
  `zwp_text_input_v3` protocol reports text, not keys.
- On Linux, Ctrl+Shift+7 on a German layout stays Farhelm's template shortcut instead of Ctrl+`/`. Deliberate
  physical-key shortcut priority; small.
- On a Mac, typing solely through an input method doesn't reset the update reminder's idle timer (already queued).
  Small.
- Pasting from a Linux root folder named `/c|` shows an attach error. Avoidable with custom URI parsing, but negligible;
  small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

Accents, Compose sequences, non-Latin and European Alt chords, Ctrl+`/`, input-method focus protection, and COSMIC
bracketed file pastes now work. Beyond Q1 and Q2, the only user-facing leftover is that an update-ready reminder can
wait if I spend five full minutes typing solely through an input method with zero clicks or returned keys like
Enter—while the update pill itself still shows normally.

#### Decision

Nothing else needs to happen after `keyboards-type-their-letters` beyond Q1 and Q2.

#### Why

All five commits are clean and passed the hosted Mac test run at landing. Neither item Member B raised needs action now:

- **Changelog fragment (`releasing/changelog.d/terminal-keys-on-every-layout.md`):** its German-keyboard line sits in
  the second paragraph (curator context rewritten at release time, not the entry candidate), the Linux desktop app has
  no installer or release notes yet (`R-8QWNH`), and on a Mac German Ctrl+Shift+7 _does_ send Ctrl+`/`.
- **Update reminder (`input-method-typing-counts-as-idle.md`):** already queued for ordinary triage, very minor
  (requires five minutes with no click or non-IME key, and only delays the periodic reminder), and fixing it through
  `note_input` carries a visible UI choice about showing the keyboard focus ring after a click (`R-QA2VK`) that belongs
  in triage rather than a rushed pull-forward.

#### What the user would still run into

- On Linux under Wayland, input-method activity is detected from text rather than keys, so repeats and re-sent
  composition text count as moving on and end after-close or held-key guards early (necessary: Wayland's
  `zwp_text_input_v3` protocol reports text, not keys).
- On Linux, German Ctrl+Shift+7 stays Farhelm's template shortcut (small).
- On a Mac, typing solely through an input method doesn't reset the update reminder's five-minute idle timer (already
  queued; small).
- Pasting from a Linux root folder named `/c|` errors visibly instead of attaching (small).

#### Doubts

None.

#### What changed

Held Option A after checking `releasing/changelog.d/terminal-keys-on-every-layout.md`: the German-keyboard note is
curator context accurate for macOS (the only released desktop app), and `input-method-typing-counts-as-idle.md` is minor
and already queued with an open focus-ring choice.

Option: A Confidence: confident Limits: small
