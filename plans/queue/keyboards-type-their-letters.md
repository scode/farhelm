# Every keyboard layout types its own characters

Accent keys, the Compose key, Alt and Ctrl shortcuts and the dictation key do what the keyboard says on more layouts, on
the Mac and on Linux. Someone who types through an input method is treated as busy like everyone else, and pasting files
with brackets in their names no longer loses them on COSMIC.

## Goal

- On Linux, typing é with the Compose key in a terminal sends only é. No key of the sequence reaches the program as a
  character of its own.
- On a Mac, pressing an accent key such as ^ and then e in a terminal gives ê, not ^e. Accents already typed with Option
  keep working.
- On Linux with a non-Latin layout, Alt with a letter key reaches the program as Alt and the letter printed on that key
  on a US keyboard, so Alt+B jumps back a word on a Russian layout too. Alt with an accented letter or another sign
  outside ASCII, such as Alt+ö, reaches the program as Escape and that character.
- On Linux with a French or German layout, Alt with a digit or symbol reaches the program as that digit or symbol: Alt+&
  arrives as Alt+&, not Alt+7.
- On a Mac, Ctrl+Option+Enter and Ctrl+Option+Tab reach the program in a terminal, as they do on Linux.
- Ctrl+/ reaches the program as byte 0x1f, on the Mac and on Linux. Where typing / takes Shift, Ctrl+Shift with that key
  does the same, unless Farhelm uses the chord itself: on Linux, Ctrl+Shift+7 on a German keyboard stays the shortcut
  for template 7.
- On a Mac, the first press of the dictation key after returning to Farhelm starts dictation, also when the key was let
  go in another app or in the microphone permission prompt.
- Someone who keeps typing through an input method while a launch or another answer is under way has moved on: the
  result waits where it belongs and does not take the keyboard. A held key's repeats still do not count where the
  platform marks them.
- Pasting files copied in COSMIC's file manager attaches the ones with [, ], ^ or | in their names too. Damaged
  addresses and addresses on another computer are still left out.

## Outcomes

- `compose-key-types-intermediate-keys.md`, `fix code`, PR 1. Treat a printable key that arrives without its text and
  without Ctrl, Alt or Cmd as part of a composition and leave it to text input (or have the Linux backend mark such
  presses). About 45 lines.
- `alt-letters-dead-on-non-latin-layouts.md`, `fix code`, PR 1. On Linux, send Alt chords as keys when the label is
  ASCII. Accented keys with no ASCII label could be left out. About 40 lines.
- `alt-symbols-wrong-on-non-us-layouts.md`, `fix code`, PR 1. When Alt is held and the key prints a symbol or digit,
  keep the Shift that belongs to that symbol on the US layout, so that the pair names the typed character. Letters and
  Ctrl stay as they are. About 45 lines.
- `mac-ctrl-option-enter-not-sent.md`, `fix code`, PR 1. Limit the Ctrl plus Alt text rule to printable keys, as its
  neighbors are, and extend the existing test to these modifiers. About 25 lines.
- `ctrl-slash-sends-nothing.md`, `fix code`, PR 1. Map Ctrl+/ to byte 0x1f in both key mappings and update both key
  fixtures (or list the chord as an accepted limit in R-PT2FR). About 20 lines.
- `mac-ascii-dead-keys-sent-uncomposed.md`, `fix code`, PR 3. Either have the Mac backend report a dead key without
  text, which already routes it to the system first, or leave plain printable Mac keys to text input. About 60 lines.
- `trailing-macos-modifier-dedup-drops-post-focus-press.md`, `fix code`, PR 4. Clear the saved modifier state when the
  window's focus changes, in the vendored file and its patch, with a test of the clearing. About 30 lines.
- `input-method-typing-not-counted-as-moving-on.md`, `fix code`, PR 2. Count an input-method key in the existing root
  listener on macOS; on Linux count composition and commits where the terminal and text fields receive them. macOS alone
  first is allowed as a smaller step. About 90 lines.
- `cosmic-paste-skips-files-with-brackets.md`, `fix code`, PR 5. Reject only the notices that mean a repaired or damaged
  address, ignore the one about unusual characters, add a bracketed name to the existing test, and update the patch
  file. About 25 lines.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, on 2026-12-24:

- Every finding above is fixed in code. For the terminal's keys: right in the cases programs really use. None of these
  nine belongs to the four that become accepted differences.
- For input methods: your last choice wins, and focus and typed text stay where they are.
- For the file paste: whatever is dropped is reported or, better, not dropped. The criteria ask only for the latter
  here.

The planner's, each open to change by the executor within the outcomes:

- Ctrl+/ is mapped, not listed as an accepted limit. The outcome's type is `fix code`, and the mapping is one entry on
  each side.
- The compose fix goes into the shared mapping, not the Linux backend.
- The Mac backend marks an accent key as character input instead of reporting it without text. The criteria offer the
  latter, or leaving plain printable keys to text input. This is the second, limited to accent keys, through a flag that
  key events already have. Without text, the system would get the press before Farhelm: it would no longer reach a
  quick-launch sequence, so a template named `bob's` could not be typed there on US International.
- Alt with an accented letter on Linux is sent as Escape and the character, although the criteria allow leaving out keys
  without an ASCII label. German ö has the guessed label `;`, so following the label would send Alt+;, a wrong key.
  Leaving such keys unsent would be a difference that R-PT2FR, whose list is complete, does not name. Text input already
  carries any character, so this costs a few lines and no protocol change.
- The label table in the vendored Linux tree has < and > swapped for the shifted comma and period keys. PR 1 corrects
  it, because Alt+Shift+comma on a non-Latin layout would otherwise reach the program as Alt+>.
- On Linux the input-method text is counted by having the vendored Wayland client send the same "an input method took a
  key" event the Mac sends. The criteria name the places that receive the text instead. GPUI Kit owns the text fields'
  receiver and Farhelm does not patch it, and those receivers also get the text of ordinary keys, held ones included.
  One event covers the terminal and every field through the listener that already exists.
- Linux and the Mac are done together in PR 2: the Linux part is a few lines once the event is used.
- X11 is left alone. The desktop app is built without it (R-XQ4XS).
- Ctrl+/ also works where / takes Shift, since that is the only way to type the chord there: Ctrl+Shift+7 on a German
  keyboard on a Mac, or Ctrl+Shift+: on a French one. On Linux, Farhelm's own Ctrl+Shift chords are matched by key
  position before the terminal sees them (R-DBRVK, R-1SFYJ, R-NV6YA, R-DYCFS), so Ctrl+Shift+7 there stays the number
  key. The report names this case. Other Ctrl chords with a symbol stay as they are, because the outcome about Alt and
  symbols says to leave Ctrl.
- R-8E0C9 is not reworded. It already says "any key press", and the outcome is `fix code`. What stays behind it on Linux
  goes on the list of known gaps in the same file.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-R42A3.

## Implementation outline

A change in a vendored tree goes into the tree and its patch file together, with the layer's line counts and description
in `vendor/README.md` (R-GMSQZ).

### PR 1: the terminal's key mapping

All of it extends `map_key` and `client_action` in `crates/gui/farhelm-input-mapping/src/keys.rs`. Binding: R-CAP7W,
R-PT2FR, R-9066H, R-Y35VV, R-869QJ, R-Q6PFX.

- Compose: one more case in the block that returns `Decision::Text { cancel: false }`: the event is a real key press
  (`event.native` is set), its label is a single printable character, space included, `key_char` is `None`, and none of
  Ctrl, Alt and Cmd is held. Shift may be held, since `"` is a usual part of a sequence. Named keys and function keys
  are not affected. Without text, the platform's text input types nothing for such a key, so only the composed character
  arrives.
- Alt and characters outside ASCII: on Linux, when Alt is held without Ctrl or Cmd and `key_char` is not ASCII, the key
  no longer goes to text input. If the character is a letter from U+0250 on (Cyrillic, Greek and other non-Latin
  scripts) and the label is one ASCII character, it goes on as a key with that label. Everything else (ö, é, ², °, €) is
  sent as `GridInput::Text` holding Escape and the character, which the supervisor writes as is. Decide this before
  `infer` can give up on a label it doesn't know, such as French é. AltGr alone is not Alt here: it arrives without the
  Alt bit, so the characters it types are unaffected. In `guess_ascii`
  (`vendor/gpui_platform_linux/src/linux/platform.rs`, native-key patch), swap the shifted labels of keycodes 59 and 60.
- Alt and symbols: `map_key` sets `key.mods = 0` for an event with a native identity and then adds the modifiers really
  held. On Linux, with Alt held and neither Ctrl nor Cmd, and a single-character label that is neither a letter nor a
  space nor a keypad key, keep the Shift that `infer` found and leave out the held one. The supervisor's US table then
  gives back the typed character.
- Ctrl+Option+Enter and Tab: add `key.kc >= 48` to the rule for Ctrl plus Alt.
- Ctrl+/: add key code 191 to the Ctrl-only arm of `client_action`, and `191 => 0x1f` to the Ctrl-only match in
  `other_key` (`crates/farhelm-supervisor/src/grid_input.rs`). In
  `crates/farhelm-supervisor/tests/fixtures/grid-keys.jsonl` the six rows with key code 191 get `1f` for Ctrl alone; in
  the mapping crate's `keydown-actions.jsonl` the same six rows take the patterns that key code 220 already uses. In
  `map_key`, a key labeled `/` with Ctrl and neither Alt nor Cmd leaves out the held Shift. On a US layout Shift with
  that key is labeled `?`, so nothing changes there.
- Comments and READMEs that become false: the doc comment of `GridInput::Text` in `crates/farhelm-proto/src/grid.rs`
  ("printable characters"; it now also carries Escape and a character for Alt), the parity claim in `grid_input.rs`
  (Ctrl+/ is a deliberate difference from the xterm.js version the table came from), the mapping crate's `README.md`
  ("Calling contract", "Known limits"), its `fixtures/README.md` ("copied unchanged"), and the note on Alt on Linux in
  the module docs of `crates/gui/farhelm-gui/src/terminal/attached.rs`, which then names only Ctrl+Alt.

Not built: the layout's Shift for Ctrl chords other than Ctrl+/, a layout-aware wire message.

Tests, in `crates/gui/farhelm-input-mapping/src/tests.rs`, most going through the real supervisor encoder for exact
bytes: a compose step (`'`, `"` and space without text) sends nothing, and the same key with its text is still sent; Alt
with Russian и gives `1b 62`, Alt+ö gives `1b c3 b6`, Alt+é (no US label) gives `1b c3 a9`, Alt+² gives `1b c2 b2`, and
the same characters without Alt stay with text input; Alt+& gives `1b 26` and a shifted French 1 gives `1b 31`, while US
Alt+Shift+1, Alt with a keypad digit and Alt+Shift+F5 are unchanged; the existing
`appkit_named_key_character_does_not_bypass_key_mapping` also tries Ctrl+Option for Enter and Tab; Ctrl+/ gives `1f` in
the fixture replays and with Shift held under the label `/` (a German 7 key on a Mac, a French key on Linux), while
Ctrl+Shift with the label `?` is unchanged. In `crates/gui/farhelm-gui/src/actions_tests.rs`, Ctrl+Shift with key
position 7 labeled `/` still runs template key 7 on Linux. In the vendored Linux tree, a test beside
`native_key_metadata_...` (named so that the recorded filter in `.agents/validation.md` runs it) checks the label of the
shifted comma key on a Russian layout.

Uncertain: which Linux desktops deliver raw keys for Compose instead of composing in an input method.

### PR 2: typing through an input method counts as moving on

`note_ime_press` (`crates/gui/farhelm-gui/src/focus.rs`) already hears of each key an input method takes, through the
root's `capture_ime_consumed_key` listener, and leaves the count alone. Make it raise `count` for a fresh key, and clear
`releasing` for every key, as `note_press` does. Everything that asks `has_moved_on` follows. Binding: R-8E0C9, R-X3YRT,
R-V4P1S, R-C6E1B, R-35JH4, R-6MZVY, R-2A0B1, R-HJR7J, R-TJPYT.

- Mac: a held key must not count (R-8E0C9). `ImeConsumedKeyEvent` (`vendor/gpui/src/interactive.rs`) gains `is_held`,
  filled in `handle_key_event` from the key press it already has. It matters for a key that starts something and is
  still down when focus lands in a field with an input method active, such as Space on a button: without the field, its
  repeats would count against the very action it started. A held key still ends the closing guard and still cancels a
  dictation gesture, as today. The tests that build the event (one in `vendor/gpui/tests/native_key_metadata.rs`, the
  others in the GUI crate) name the field.
- Linux: in `vendor/gpui_platform_linux/src/linux/wayland/client.rs` (native-key patch), the text-input handler sends
  the event through `handle_input` before `handle_ime` for a commit longer than one byte and for non-empty composition
  text. A one-byte commit already arrives as a key press and counts. The protocol reports text, not keys, so `is_held`
  is false there. R-R42A3 and R-X3YRT record what follows from that.
- Rule text: R-R42A3, R-X3YRT and R-TJPYT, below, and R-8E0C9 and R-REG31 pinned in `vendor/CONTRACT.md`, since the
  vendored code now decides which of these keys count and when that guard ends. Also the doc comments of
  `note_ime_press`, `MovedOn` and `ImeConsumedKeyEvent`, and in `vendor/README.md` the description of native-key and the
  list of what has no test anywhere.

Not built: counting inside the terminal's or GPUI Kit's text receivers, and any change on X11.

Tests: `what_counts_as_the_user_moving_on` in `focus_tests.rs` gains the event, which counts, and a held one, which does
not. A launch test beside `a_launch_the_user_moved_on_from_moves_nothing` finishes a launch after only the event and
expects focus and selection to stay. `a_key_the_input_method_takes_ends_the_closing_guard` stays as it is apart from the
field. The Wayland client's sending has no test: it needs a compositor.

Uncertain: how often a compositor sends composition text again without a key press, or commits it because the user
clicked elsewhere. Either makes a result wait although the user did nothing new, the harmless direction. The event also
ends the guards against held and doubled keys (`note_ime_press`), so on Linux such text can end them early. No
compositor is known to send it at that moment, and R-R42A3 and R-TJPYT say so.

### PR 3: Mac accent keys

In `vendor/gpui_platform_macos/src/events.rs` (native-key patch), `chars_for_modified_key` already learns from the
system that a key is dead (`dead_key_state != 0`) and drops the fact. Return it along with the characters, and set the
event's existing `prefer_character_input` for a dead key held with at most Shift. Option accents already work.
`key_char` stays.

The rest exists. The press still reaches Farhelm first, so it counts as moving on and a waiting shortcut capture or
quick-launch sequence gets it as today. GPUI then skips key bindings for it while text input is accepted, `map_key`
answers `Decision::Text { cancel: false }` for the flag, and the terminal lets the press go on. `handle_key_event` in
`src/window.rs` then hands it to the system's text input, which starts the composition, the way ´ gets there today.
Binding: R-CAP7W, R-52JBW, R-TWPXK, R-93XYS, R-APRGK, R-6VHWT.

Update the doc comment of `prefer_character_input` in `vendor/gpui/src/interactive.rs`, which names only AltGr on
Windows, and native-key's description in `vendor/README.md`.

Tests: the decision (dead, modifiers) is a small pure function with a unit test in the macOS tree: `^` with and without
Shift is marked, and with Option, Ctrl, Cmd or Fn it is not. The mapping crate gets a case for a Mac `^` press with its
text and the flag, which stays with text input.

Uncertain: observed on no Mac. The macOS tree can be type-checked from Linux but its tests need a Mac, so the report
says which of them ran.

### PR 4: the first modifier press after returning

In `vendor/gpui_platform_macos/src/window.rs` (native-key patch), `repeats_modifiers_change` compares each modifier
event with the saved one, and a release in another app is never seen. Clear `previous_modifier_flags` at the top of
`window_did_change_key_status`, before its early return, so it happens on losing and on gaining focus. Without saved
flags nothing counts as a repeat, so clearing that one field is enough. `previous_modifiers_changed_event` stays,
because `src/window/native_views.rs` compares against it. Binding: R-6VHWT, R-AM5N4.

Test: the clearing is a one-line function that the callback calls. A unit test beside
`a_modifier_event_repeats_only_when_modifiers_and_appkit_flags_both_match` runs press, clear, same press, and expects
the second press to go through. It needs a Mac to run.

Uncertain: whether macOS sends a modifier event of its own on return. If it does while the dictation key is still held
from another app (Cmd+Tab back with Left Command as the key), the cleared state would let it start dictation, which
R-6VHWT does not mean. Look for such an event in the native code, and name this case in the report as one to try on a
Mac.

### PR 5: file names with brackets from COSMIC

In `local_file_uri` (`vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs`, attachment-clipboard patch), let
`url::SyntaxViolation::NonUrlCodePoint` pass as well as `ExpectedFileDoubleSlash`. Every other notice still rejects the
line, a host before a drive letter and a bad percent escape among them. Binding: R-ZT4FW, R-3FK26.

Test: `attachment_clipboard_prefers_local_files_from_a_mixed_list` gains a name with brackets and one with ^ and |, next
to its existing damaged and remote lines, which must stay out.

Uncertain: that COSMIC writes its list this way. The parser behavior is confirmed from its source.

## PR stack

| PR | Bookmark                   | Findings                                                                                                                                                                            | Size       | Rule files                                                                                                     |
| -- | -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | -------------------------------------------------------------------------------------------------------------- |
| 1  | `01-key-mapping`           | `compose-key-types-intermediate-keys`, `alt-letters-dead-on-non-latin-layouts`, `alt-symbols-wrong-on-non-us-layouts`, `mac-ctrl-option-enter-not-sent`, `ctrl-slash-sends-nothing` | ~190 lines | `crates/gui/farhelm-input-mapping/CONTRACT.md` (manifest)                                                      |
| 2  | `02-input-method-moved-on` | `input-method-typing-not-counted-as-moving-on`                                                                                                                                      | ~90 lines  | `CONTRACT/keyboard-focus.md`, `crates/gui/farhelm-gui/src/focus/INTERNALS.md`, `vendor/CONTRACT.md` (manifest) |
| 3  | `03-mac-accent-keys`       | `mac-ascii-dead-keys-sent-uncomposed`                                                                                                                                               | ~50 lines  | none                                                                                                           |
| 4  | `04-mac-modifier-return`   | `trailing-macos-modifier-dedup-drops-post-focus-press`                                                                                                                              | ~30 lines  | none                                                                                                           |
| 5  | `05-bracket-file-names`    | `cosmic-paste-skips-files-with-brackets`                                                                                                                                            | ~25 lines  | none                                                                                                           |

The PRs are independent and stacked only for order.

## Dependencies

None. Shared text and code, where either order works:

- `direct-composer-keys` changes keys in the direct chat's message box, not the terminal's mapping or the coordinator.
- `voice-stops-and-sends` works on voice dictation. PR 4 changes only when the Mac reports a modifier press to it, and
  PR 2 adds a field to the event that cancels a lone-modifier gesture.
- `terminal-links-open-whole` edits other parts of `crates/gui/farhelm-gui/src/terminal/attached.rs`. PR 1 changes only
  that file's module docs.
- `template-editor-refuses-bad-values` edits rule text near R-TJPYT. This plan adds one sentence to that rule's known
  gap.
- `terminal-scrolls-and-draws` adds accepted differences to R-PT2FR. This plan leaves that rule alone.
- `screen-readers-reach-controls` and `approvals-show-hidden-text` also edit R-R42A3's list of known gaps. Each plan
  changes its own bullets.
- Any other plan that changes a GPUI patch file shares `vendor/README.md`'s table of line counts.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/keyboards-type-their-letters`: after claiming the plan, find its directory with
`cargo xtask records path plan/keyboards-type-their-letters`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/keyboards-type-their-letters/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-keyboards-type-their-letters-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-CAP7W: what works over plain SSH works here. PRs 1 and 3 close gaps against it.
- R-PT2FR: its list is the whole set of accepted terminal differences. Nothing is added.
- R-Y5AV7: on Linux the text size shortcut keeps Ctrl+_. Ctrl+/ is a different chord.
- R-9066H: the legacy xterm encoding stays, and the kitty keyboard protocol stays off.
- R-869QJ: Shift+Enter still sends ESC CR once.
- R-Y35VV: Tab, Escape, Enter and ordinary keys go to the focused terminal's program.
- R-8E0C9: any key press counts as moving on, and auto-repeat does not. PR 2 closes a gap against it.
- R-V4P1S, R-DJG9G, R-C6E1B, R-W38DZ, R-35JH4, R-6MZVY, R-2A0B1, R-AMC9A, R-HJR7J, R-53Q3V, R-51X61, R-895Y0: what a
  result does after the user moved on, or has not. Only what counts as moving on is completed.
- R-P7CB7: switching to another app and back is still not moving on.
- R-TJPYT, R-WDPFA, R-9K1CK: a held key counts only where it was first pressed. A key an input method takes still ends
  the guard. R-TJPYT's known gap grows (Must change).
- R-B6QNX, R-REG31, R-22S0V: the after-close guards stay. On Linux, input-method text sent without a key press can end
  them early, a known gap that R-R42A3 gains (Must change).
- R-52JBW, R-TWPXK, R-ZTWH0, R-HMNHB: the capture slot gets every key-down, and the terminal drops committed text while
  it is armed.
- R-93XYS, R-APRGK, R-RQRZR: an accent key still reaches a quick-launch sequence and adds its character, as today.
- R-Q0EMW, R-1SFYJ, R-DBRVK, R-NV6YA, R-DYCFS: chords matched by key position stay Farhelm's and never reach the
  program, Ctrl+Shift+7 on Linux among them.
- R-C7QWK, R-SQ4MM, R-DMFXM: the new typed text holds no Enter, and the paste filter doesn't touch typed keys.
- R-6VHWT, R-AM5N4: the dictation key's hold and tap. Another key still cancels the gesture, and dictation starts only
  from a press made in Farhelm.
- R-K1HWE: answer keys keep ignoring compositions and repeats.
- R-J71VR: only the coordinator moves focus. PR 2 changes its count, not who moves focus.
- R-ZT4FW, R-3FK26, R-5W6NH: the order of paste flavors and the accepted clipboard limits stay.
- R-GMX29, R-3BX7G, R-BHMV9, R-D8EV6: encoding stays in the supervisor, and the key and text messages keep their shape,
  so there is no protocol bump.
- R-0GZCQ: PR 5 stops dropping files and adds no new silent omission.
- R-STXSN, R-SMCM7, R-F64VS: the product part governs, so the Linux gap is named there, and no confirmed decision is
  weakened.
- R-Q6PFX, R-Z4SXM: the mapping crate stays free of GPUI and tested without a window.
- R-GMSQZ, R-N5DRS: vendored trees change with their patch files, and the GPUI version stays pinned.
- R-XQ4XS: the app needs Wayland, so X11 code is not touched.
- R-8QWNH: the Linux app has no installer, so its fixes stay out of the public notes.

### Must change

R-R42A3, `CONTRACT/keyboard-focus.md`, PR 2. Follows from the outcome ("For Linux, count composition and commits where
the terminal and text fields receive them"). The rule's list "The known differences, each a known gap until fixed" gains
this bullet at its end. It accepts nothing: today none of this typing counts, and R-8E0C9 stays the intended behavior.
The rest of the rule stays as main has it.

> - On Linux, typing through an input method counts as moving on (R-8E0C9) by the text it produces, not by its key
>   presses. A held key's repeats, and text sent again or committed without a key press, therefore count too, and a key
>   that leaves no new text (Backspace on a composition's last character) does not. Text that comes without a key press
>   also ends the guards against a second Escape and held keys early (R-REG31, R-22S0V, R-Y35VV).

R-X3YRT, `crates/gui/farhelm-gui/src/focus/INTERNALS.md`, PR 2. Follows from the outcome. Current summary:

> - R-X3YRT: Key presses count toward "the user moved on" before any binding runs.

Proposed summary:

> - R-X3YRT: Key presses count toward "the user moved on" before any binding runs, and keys an input method takes count
>   when the platform reports them.

Current detail:

> Key presses count toward "the user moved on" where GPUI shows every keystroke before any binding runs: a key a binding
> handles (Farhelm's Tab and Escape, GPUI Kit's editing keys in a text input) never reaches an ordinary key listener.

Proposed detail (`enforced_by` gains `review`, since nothing tests the Wayland client's sending):

> Key presses count toward "the user moved on" where GPUI shows every keystroke before any binding runs: a key a binding
> handles (Farhelm's Tab and Escape, GPUI Kit's editing keys in a text input) never reaches an ordinary key listener.
>
> A key an input method takes is no keystroke to GPUI. It counts at the root, through the event the vendored platform
> code sends for it: on macOS for each such key that is not a held repeat, on Wayland for composition text and for a
> commit longer than one byte (a shorter one arrives as a key press). Wayland reports text, not keys, which leaves the
> known gap R-R42A3 lists.

R-TJPYT, `crates/gui/farhelm-gui/src/focus/INTERNALS.md`, PR 2. Follows from the outcome. The summary stays:

> - R-TJPYT: A held key counts only where it was first pressed: once focus has moved, its repeats do nothing until a
>   fresh press or a click, except for keys that walk through controls and shortcuts that repeat across tabs (detail).

Current last paragraph of the detail:

> Known gap: the check sees only repeats the platform marks as held. Text an input method commits is not among them: it
> arrives without a key-down (R-52JBW) or, for a single ASCII character on Wayland, as a key-down never marked held
> (R-K1HWE), so a held letter can still type after focus has moved.

Proposed last paragraph (the rest of the detail and `enforced_by` stay):

> Known gap: the check sees only repeats the platform marks as held. Text an input method commits is not among them: it
> arrives without a key-down (R-52JBW) or, for a single ASCII character on Wayland, as a key-down never marked held
> (R-K1HWE), so a held letter can still type after focus has moved. On Wayland an input method's key is known only by
> its text, so composition text or a commit longer than one byte ends this guard, and the after-close Escape guard
> (R-B6QNX) with it, even when it is sent again without a key press (R-R42A3).

`vendor/CONTRACT.md`, PR 2, manifest only: `implements_rules` gains `"R-8E0C9"` and `"R-REG31"`.

`crates/gui/farhelm-input-mapping/CONTRACT.md`, PR 1, manifest only: add `implements_rules = ["R-Y35VV"]`. The crate
decides which keys reach a focused terminal's program, and its manifest routes only `terminal-core`.

History, in the PR that makes the change: `spec-lore/HISTORY.md`, "Keyboard focus rulebook", gets an entry for R-8E0C9,
R-REG31 and R-R42A3 (typing through an input method counts as moving on, as part of "Your last choice wins", and what
Linux can't tell; source: the outcome). `spec-lore/crates/gui/farhelm-gui/src/focus/HISTORY.md` gets one for R-X3YRT and
R-TJPYT (the vendored Wayland client sends the event because Farhelm doesn't patch GPUI Kit's text receiver, a planner's
choice).

No rule is added or removed, and none needs the maintainer. PRs 1, 3, 4 and 5 make the code do what the rules already
say.

### Concerns

- R-3BX7G (supervisor wire): yes, harmlessly. Messages keep their shape, but the app now sends Ctrl+/ as a key. An older
  supervisor has no bytes for it and writes nothing, which is today's result. Alt with an accented letter goes as text,
  which every supervisor writes as is.
- R-6D400 (terminal and agent host wire): no. The supervisor turns keys into bytes; the hosts' frames do not change.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. Nothing is stored; the moved-on count and the modifier state live in memory.
- R-QMPWJ (running sessions): no. A running session receives more keys, all of them bytes a terminal ordinarily sends.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no message, version or stored format changes. The key fixture pins the
  encoder's output and changes with it.
- What survives a restart, or what a running session needs after an update: no.
- Installer or updater layout, Mac bundle, release site: no.
- The CLI agents are taught, or what an agent sees in its terminal: yes for the second. Programs receive keys they did
  not get before (Ctrl+/, Alt chords, Ctrl+Option+Enter and Tab) and no longer get stray compose keys. The contract is
  `CONTRACT/terminal-core.md`, R-CAP7W and R-PT2FR. The routing of `grid_input.rs` and the mapping crate reaches it.
- Outbound connection, credential flow, trust decision or destructive action: no.
- A per-harness or per-provider branch outside the named places: no.

## Release note

No release note needed.
