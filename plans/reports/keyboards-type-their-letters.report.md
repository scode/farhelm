# Every keyboard layout types its own characters

## What this was about

The review queue held nine problems with keys and pasted files. Most hit people who don't type on a US keyboard:

- **On Linux, the Compose key leaked its steps.** Typing é with Compose, ' and e could send the ' to the program as
  well.
- **Alt shortcuts were wrong or dead on other layouts, on Linux.** On a Russian layout, Alt+B did nothing in a terminal.
  On a French one, Alt+& arrived as Alt+7.
- **Some keys sent nothing**: Ctrl+/ everywhere, and Ctrl+Option+Enter and Ctrl+Option+Tab on a Mac.
- **On a Mac, accent keys didn't compose in a terminal.** Pressing ^ and then e gave ^e, not ê.
- **On a Mac, the first press of the dictation key after returning to Farhelm could be ignored**, when the key had been
  let go in another app or while macOS asked for the microphone.
- **Someone typing through an input method, Japanese for example, didn't count as busy.** A launch that finished in the
  meantime could switch to its session and take the keyboard from them.
- **Files with [, ], ^ or | in their names were left out without a word** when pasted from COSMIC's file manager. If
  such a file was the only one, its path was typed as text instead.

On 2026-12-24 you decided that all nine are fixed in code. For the terminal, the keys have to be right in the cases
programs really use. The plan changed the code for all nine. The Mac parts and COSMIC are untried, as described below.

## Things you should know

- **Nobody has tried the Mac parts on a Mac.** There are four: the accent keys, the dictation key, Ctrl+Option with
  Enter and Tab, and typing through an input method. What Farhelm does with the keys it is told about was tested on
  Linux. The code that only runs on a Mac was only type-checked, and the unit tests for the accent keys and the
  dictation key need a Mac to run. No automatic test covers two links: that returning to the window makes the next press
  of the dictation key count, and that the system's input method reports its typing to Farhelm, on a Mac or on Linux.
- **An accent key on its own now shows nothing in a Mac terminal until the next key.** On a layout where ~ or ' is an
  accent key, such as US International, you see it only once you press the next key.
- **One risk to try on a Mac.** Use Left Command as the dictation key, switch away with Cmd+Tab and come back the same
  way. If macOS itself reports that Command is held when you arrive, dictation could start by itself, or a hands-free
  recording could stop and be sent. I found nothing in the app's own window code that would report it. Whether macOS
  does can't be seen from Linux.
- **On Linux, Ctrl+Shift+7 on a German keyboard still runs template 7** and doesn't send Ctrl+/. There, / is on the 7
  key, and Farhelm's own shortcuts go by the key's position. Other layouts that put / on a shifted number key have the
  same limit. On a Mac the same keys send Ctrl+/.
- **On Linux, typing through an input method is recognized by its text, not its keys.** So these also count as you
  typing: a key held down, and a desktop that sends the text again or commits it because you clicked elsewhere. A result
  can then wait although you did nothing new. Such text can also end two protections early: the one that keeps a second
  Escape, right after the one that closed a dialog, from reaching the agent, and the one that keeps a key still held
  from acting where the focus has moved. The rules list this as a known gap, not as accepted behavior, in the wording
  you approved on 2026-12-24. No desktop is known to do it at a bad moment.
- **Which Linux desktops let Compose keys through one by one is unknown.** Many compose them before Farhelm sees them,
  and there nothing changes.
- **COSMIC's file list is known only from its source code.** Nobody has tried the paste on a COSMIC desktop.
- The code review also found that a file whose name ends in a letter and | or a colon, such as `ab|`, still couldn't be
  attached. That is fixed too.
- The plan asked for no separate release note. Four PRs have ordinary draft changelog entries. The one for COSMIC is
  marked as having nothing for users, because the Linux app has no installer yet.

## Open questions and possible follow-ups

None of these needs an answer now.

- **Try the four Mac parts on a Mac, the Cmd+Tab case first.** Left over because no Mac was available to this run.
- **Three older gaps for terminal keys are written down in the code's notes, but not in the list of differences you
  accepted** (R-PT2FR), which calls itself complete. On Linux, Alt with a digit on the number pad sends nothing, and
  neither does Ctrl+Alt with a character that isn't on a US keyboard, such as é (with plain letters it works). Ctrl with
  a symbol other than / sends nothing on layouts where that symbol takes Shift. You can have them fixed or add them to
  the accepted differences. I recommend accepting the first two, which few programs use, and fixing the third only if
  someone misses it. Left over because they are older than this plan, and because the decision about Alt with symbols
  said to leave Ctrl as it is.
- **A related finding stays in the review queue**, `input-method-typing-counts-as-idle`. On a Mac, the reminder that an
  update is ready waits while you type only through an input method, because that typing still doesn't count as recent
  activity. Left over because it is a separate finding that has not been triaged. I updated its text to say what this
  plan changed.
- **A folder at the root of the disk named with one letter and |, such as `/c|`, is still misread when pasted**, as a
  Windows drive. Before, its files were left out silently; now each shows an error that it couldn't be attached. Left
  over because the library that reads the addresses makes that change without reporting it, so Farhelm would need a
  check of its own, and nobody is known to have such a folder.

## The PRs

- [#6497](https://github.com/scode/farhelm/pull/6497/changes): the Compose key, Alt with letters and symbols, Ctrl+/,
  and Ctrl+Option with Enter and Tab in terminals.
- [#6498](https://github.com/scode/farhelm/pull/6498/changes): typing through an input method counts as being busy.
- [#6499](https://github.com/scode/farhelm/pull/6499/changes): accent keys compose with the next letter on a Mac.
- [#6500](https://github.com/scode/farhelm/pull/6500/changes): the first press of the dictation key counts after
  returning to Farhelm on a Mac.
- [#6501](https://github.com/scode/farhelm/pull/6501/changes): pasting files with [, ], ^ or | in their names from
  COSMIC.

## Checks run, reused and skipped

Run on the finished stack. After these runs, except the one marked last, only comments, rule texts, the lists that say
which rules a file is reviewed against, links in the archive of review outcomes and one test changed. That test, for an
accent key in a quick-launch sequence, is in the last run.

- The key mapping's tests, `cargo nextest run --locked -p farhelm-input-mapping`: 25 passed, run
  `45c76303-c4c2-4baa-89ef-9cbce9c7fb1b`. They send keys through the real encoder and compare the bytes.
- The encoder's tests, `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^grid_input::/)'`: 34 passed,
  run `a8c940f8-2d58-44f8-8bb3-7cfa4150b885`.
- A selection of the app's tests, for shortcuts, terminal keys, focus, launches, dialogs and dictation:
  `cargo nextest run --locked -p farhelm-gui --lib -E '<filter>'` with `test(/^actions::/)`,
  `test(/^terminal::attached::tests::/)`, `test(/^focus_tests::/)`, `test(/^launcher::launch_tests/)`, `test(/voice/)`
  and `test(/^layers_tests::/)`: 541 passed, run `19afd71a-3459-4669-8d2d-25bf361fe894`.
- Last, after the final changes, another selection from the same package, with `test(/^templates::/)`,
  `test(/^focus_tests::/)` and `test(/^terminal::attached::tests::/)`: 711 passed, run
  `d58f3a32-88ef-4f4c-b8eb-6c0d1e2e4222`.
- The tests of the patched window toolkit (GPUI): 10 passed for its Linux part (`cargo test -p gpui_platform_linux`, the
  clipboard, key and drop tests), run `97887138-036a-4b90-8883-9bf9a52bcffc`, and 5 for its core
  (`--test native_key_metadata`), run `41a5fef0-7547-4cb7-85c5-8d3ca27c6f43`.
- The toolkit's Mac part and its unit tests were type-checked from Linux: clean.
- Clippy on the four changed crates, the formatter, the test sleep check, the spec tree check, the changelog format and
  the agent instructions check: clean.
- With the old code put back, the new tests for the key mapping and for typing through an input method failed, as they
  should.

One failure on the way: the new test for accent keys did not compile at first (run
`07a03f5e-85db-454c-bb26-a1b4e937c5dc`). The final run above includes it.

Reused: none.

Skipped:

- Running anything on a Mac, for lack of one.
- Trying real layouts, input methods and COSMIC by hand. The tests build the key presses themselves.
- The app's reference pictures and end-to-end tests. Nothing that is drawn changed, and no message or stored format did.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) found one medium problem, in the first PR: some
  characters were sent as the wrong key with Alt. Everything else was low: one more in the first PR, one in the second,
  two in the third and one in the fifth. The fourth had none. All are fixed, and the fixes were tested but not sent
  through another code review.
- The spec-compliance review found no broken rule. For the first two PRs it asked for one stale comment to be corrected,
  which I checked myself, and for two more rules to be listed for review whenever the patched toolkit changes, which a
  follow-up review found clean. For the whole stack it found that one rule about quick-launch sequences was wrong for a
  Mac's accent keys, and that a third rule should be listed. Both are corrected, and a follow-up review of those
  corrections was clean.
- The review of on-screen wording was skipped, because no text in the app changed.
