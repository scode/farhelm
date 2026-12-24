# Typing through an input method doesn't stop a finishing launch from switching sessions mid-sentence

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user starts a session, then goes on writing to another agent in Japanese, Chinese or Korean. When the launch
finishes, Farhelm behaves as if they had touched nothing: it switches to the new session and moves the keyboard there in
the middle of the sentence. What they type next goes to the wrong agent. The same typing in English would have kept them
where they were.

## Details

Bucket: `high`. For everyone who types through an input method, words meant for one agent can go to another, and the
open session changes by itself. No loss or security effect was established; text typed to the wrong agent could be
argued to be one.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-layers-focus-3/f4`, `gui-terminal-attached-1/f5`, `gui-layers-focus-1/l8`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-52JBW's known gap says the key capture slot never sees input method text. It concerns
quick-launch sequences and says nothing about moving on. R-8E0C9's exclusions don't include input method text. R-52JBW's
known gap concerns the quick-launch capture slot only. The exceptions in R-35JH4 and R-8E0C9 don't include input method
text.

Location: `crates/gui/farhelm-gui/src/focus.rs:348`

R-8E0C9 (CONTRACT/keyboard-focus.md) says 'Moving on means any key press or any click inside Farhelm', and its only
exclusions are auto-repeat, a lone modifier, scrolling, pointer movement and switching apps. R-C6E1B says a new session
opens only if the user 'has pressed no key or pointer button'. The count rises only in note_press (focus.rs:348), called
only from the keystroke interceptor (actions.rs:631), and in note_click (focus.rs:381). macOS: with an input-method
source active, handle_key_event offers a printable key to the input method first when the input handler prefers it
(vendor/gpui_platform_macos/src/window.rs:3057-3070). That preference is accepts_text_input for an entity handler
(vendor/gpui/src/input.rs:297), true by default (input.rs:127), and nothing in crates/gui/farhelm-gui/src overrides it.
During composition every key goes that way (window.rs:3072). A consumed key produces only ImeConsumedKey
(window.rs:3103), never a KeyDown. That event carries no keystroke, so GPUI returns before the interceptors
(vendor/gpui/src/window.rs:7289 onward). Farhelm does receive it at the window root (focus.rs:1006), but uses it only to
cancel a lone dictation modifier. Wayland: a text-input commit other than a single byte is inserted straight into the
input handler and a pre-edit only sets marked text (vendor/gpui_platform_linux/src/linux/wayland/client.rs:2355-2422);
neither is a KeyDown. The receiving side counts nothing either: the terminal's commit_text (terminal/attached.rs:4504)
and mark_text (4515) send or record the text only. Route: Launch hides the launcher and the user may type in other
terminals meanwhile (R-S5F31) -> the user composes text in another session's terminal -> the create's reply reads
has_moved_on(&mark) (launcher/launch.rs:816), which is false -> opened(.., user_moved_on = false) opens the session, and
choosing its terminal passes the same test (focus.rs:652). Enter, or any other key the input method does not take, does
count, so the exposure lasts from the launch until the first such key. Every other caller of has_moved_on shares the
gap, including layers::open (layers.rs:1378), so a late question can also open over the composition. Verify by reading,
or with a focus test: take a mark, send ImeConsumedKeyEvent to the window as session_pane/tests.rs:3927 does, and assert
has_moved_on. what_counts_as_the_user_moving_on (focus_tests.rs:1604) has no such case. Fix: count an input-method key
in the root's existing listener on macOS, and count composition and commits on Wayland, where no event exists yet.
ImeConsumedKey does not say whether the key is held, so it would need that for R-8E0C9's auto-repeat exclusion.

Reviewer's bucket suggestion: high: a user's words can go to the wrong agent and the open session changes without
consent, for everyone who types through an input method; it needs a launch or other late result to finish during
composition. Confidence: confirmed by source that neither path raises the count; not observed during execution. That the
Wayland compositor withholds the composed keys from the application is the usual input-method behavior, not checked
here. Possible cover: R-52JBW (focus/CONTRACT.md), a known gap about the key capture slot not seeing input-method text.
It concerns quick-launch sequences only and says nothing about moving on. R-X3YRT says key presses are counted 'where
GPUI shows every keystroke', which is the premise that fails here.

Consumers besides launches: a New terminal's answer goes through `choose_in` (terminal/set.rs:833), which calls choose
and `focus::choose_terminal`, so the view switches to the new tab and what the user types next goes to the new shell.
The launch results test it at launcher/launch.rs:355, 816 and 1131.

X11 has the same gap: XIM commit and preedit go straight to the input handler (vendor/gpui_platform_linux,
x11/client.rs:1580-1602). On Wayland a one-byte commit is sent as a KeyDown and does count. R-TWPXK, like R-52JBW,
records only that input method text bypasses the key capture slot. Where the operating system puts a composition that is
still open at the moment focus moves was not established.

Second route, merged when recorded: Late dialogs and SSH sign-in prompts open over someone typing through an input
method

Location: `crates/gui/farhelm-gui/src/layers.rs:1378`

layers::open refuses an open only when focus::has_moved_on(mark) (layers.rs:1378). Input method text reaches neither
note_press (focus.rs:348) nor note_click (focus.rs:381), so the mark still looks fresh: on macOS a key the input method
consumes becomes ImeConsumedKey instead of a KeyDown (vendor/gpui_platform_macos/src/window.rs:3099-3104), and on
Wayland composition and longer commits go straight to the input handler
(vendor/gpui_platform_linux/src/linux/wayland/client.rs:2355-2422). Consumers: (a) the automatic SSH prompt,
sign_in.rs:210 and 276, whose startup intent uses the window-start mark; R-2A0B1 allows it to open on the answer field
'only before the first key or click after opening Farhelm'. (b) Welcome, the announcement batch and the upgrade
highlights (welcome.rs:173-215, whats_new.rs:36), which R-6MZVY holds back if the user types or clicks before the open.
(c) Late questions after a reply: hosts.rs:752, hosts/add.rs:341, 1260 and 1320, hosts/setup.rs:607 and 877,
hosts/menu.rs:170, settings.rs:270, templates/dialog.rs:311, bulk_environment.rs:566. Rules broken: R-35JH4
(layers/CONTRACT.md) and R-8E0C9 (CONTRACT/keyboard-focus.md), whose exceptions do not include input method text.
a_layer_does_not_open_once_the_user_moved_on uses ordinary input, so it cannot show this. How to verify: follow
committed input method text from the platform crates to the focused input handler and see that MovedOn.count is
unchanged, then read layers.rs:1378. Fix: advance the count for input method input, from the root's existing
ImeConsumedKey listener on macOS (focus.rs:1006) and for composition and commits on Linux. That settles every consumer
of the mark, a finishing launch or new terminal tab included. Reviewer's bucket suggestion: high: keyboard input is
redirected for everyone who writes through an input method. No loss established: the prompt still needs a separate Enter
to send an answer. Confidence: confirmed from source that the check passes; not executed. Not established: where the
operating system puts a composition that is still open when focus moves. Possible cover: none known.
