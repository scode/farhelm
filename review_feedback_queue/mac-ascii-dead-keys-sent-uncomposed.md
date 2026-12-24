# On a Mac, accent keys such as ^ and \~ type the bare accent in a terminal instead of composing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac with a keyboard layout that has accent keys (French, for example, or US International), pressing such a key and
then a letter in a terminal types the bare accent and the plain letter (^e, \~a) instead of the accented letter (ê, ã).
Which accents are affected depends on the layout.

## Details

Bucket: `high`. Ordinary typing is wrong on common layouts every time such a character is typed. The app side is
confirmed by reading; how macOS reports these keys was not observed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md's filter for unestablished routes was considered, because the macOS half was not
observed. It was not applied: the vendored code's own handling of dead keys assumes that behavior. The input-mapping
README limits what its tests prove and accepts nothing.

Location: `crates/gui/farhelm-input-mapping/src/keys.rs:151`

Route, by source: a layout with a dead ^ key; press it, then e, in a focused live terminal.

- How a dead key is reported: `vendor/gpui_platform_macos/src/events.rs:531-593`, `chars_for_modified_key`, passes 0 as
  the no-dead-keys mask, so UCKeyTranslate may start a dead key. When `dead_key_state` is nonzero the function
  translates a Space next, which gives the accent on its own, and returns only that string. The dead-key fact is
  discarded.
- `events.rs:438-487` therefore builds key "^" and `key_char` Some("^"), the same fields a real caret key has.
- `vendor/gpui_platform_macos/src/window.rs:3057-3077` sends a key to the input context first only when composing, when
  `key_char` is None (without Ctrl, Fn or Cmd), or when `is_ime_input_source_active` (`window.rs:2970-2995`) holds,
  which needs an input mode that is not ASCII-capable. The terminal's handler does ask for the last route when it
  accepts text (`vendor/gpui/src/input.rs:297-300`), but a plain keyboard layout is not an input mode. So
  `window.rs:3111` offers the KeyDown to the app first.
- `crates/gui/farhelm-gui/src/terminal/attached.rs:2111-2136` calls `map_key`. `infer()` recognizes ASCII '^'.
  `key_char` equals the label, so none of the text-input fallbacks at `keys.rs:164-186` apply. `client_action` returns
  Send for a lone printable key (`keys.rs:461-469`).
- `attached.rs:1389-1394` stops propagation and sends ^. The callback reports the key handled, so `window.rs:3112-3114`
  returns before inputContext handleEvent (3134-3148), which is the only place this path hands the event to AppKit's
  text input. The next e is an ordinary e.

Accents outside ASCII (´ and ¨) are unaffected: `infer()` returns None and the key reaches AppKit. Option dead keys on a
US layout are unaffected: `keys.rs:165-169` leaves Option characters to text input.

Rule: R-CAP7W (`CONTRACT/terminal-core.md`) says what works over plain SSH must work here, within R-PT2FR, whose list
"is the whole set of accepted divergences" and has no dead-key entry. `attached.rs:199-202` and 2101-2103 also say a
dead key is left to text input.

Tests miss it. `a_composition_reaches_the_program_only_when_it_commits`
(`crates/gui/farhelm-gui/src/terminal/attached/tests.rs:10516-10538`) claims the Mac dead key's path, "where the
terminal used to send the spacing accent and then a plain letter", but starts from marked text and uses ´, which is not
ASCII. The mapping's tests use only the label `dead_acute` (`src/tests.rs:655-700`), which this macOS code does not
produce.

Verify: `map_key` on `Platform::Mac` with native Mac(0x21), key "^", `key_char` Some("^") and no modifiers returns Send.
On a Mac, select a layout with a dead ^ and type ^ then e into cat.

Fix: have the macOS platform layer report the dead key (for example `key_char` None, which already selects the
input-context-first path), or leave unmodified printable keys on macOS to text input. Add a test that starts from the
KeyDown.

Unproven:

1. Never observed on a Mac.
2. That UCKeyTranslate reports a nonzero `dead_key_state` for these keys and that the following Space yields the ASCII
   accent. The function's own second call assumes it; no captured event confirms it.
3. That AppKit does not start the dead key before keyDown: reaches the view. The vendored view code read here hands the
   event over only at the calls above; AppKit's own behavior is outside the checkout.
4. Which layouts have which ASCII dead keys. The layouts named are from general knowledge.

Confidence: likely. The app-side path is confirmed by reading; points 1 to 4 are not.

Possible cover: the input-mapping README says its tests do not establish international-layout conformance. That limits
what the tests prove; it does not accept this behavior.
