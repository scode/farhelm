# Should everything work with only the keyboard, and be read out by a screen reader?

- Outcome: confident
- Reserved: no
- Asked by: triage of 20 findings about the keyboard and screen readers, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

In twenty places, something can only be scrolled or reached with a mouse, a field stops responding, some lose your place
when a button becomes unavailable, and some tell a screen reader less than they show. For example:

- You move through a menu with the arrow keys. On an unavailable command, the highlight disappears.
- You pick a model and want another. Clicking the field again or pressing Down does nothing.
- A launch fails with a long error that the keyboard can't scroll.
- A screen reader reads greyed-out buttons like any other, so you press one and nothing happens.
- With a dialog open, a screen reader can move the focus to a terminal behind it, and what you type goes there.

The menu highlight and the model list affect everybody who uses the keyboard. The ones about screen readers affect only
people who use one, but then every time.

The choices were to fix all twenty (A), to leave the seven that only somebody with a screen reader would notice (B), or
to leave them all (C). A screen reader is a program that reads the screen aloud for people who can't see it well.

## As the user

I press Down in a menu and the highlight vanishes, so I don't know where I am. I pick the wrong model, press Down to
choose again, and nothing happens. These are small, but I meet them all the time. With a screen reader, I'd press
buttons without being told that they're off, or type into a terminal while I think I'm in a dialog.

## Decision

Fix all twenty. Everything can be reached and scrolled with the keyboard. Screen readers are told which controls are
unavailable, hear warnings and status messages, and can't leave an open dialog by accident.

What you would still run into:

- Nobody has tried these with a screen reader, so real use will probably turn up more. This is avoidable by testing with
  one, and small for most people, though not for those who rely on it.
- A few buttons may say that they are unavailable without saying why. This is avoidable and small.

## Why

Farhelm is made for people who work from the keyboard. The seven about screen readers are about 360 of the 920 lines,
and the largest is one change to the shared controls that covers every screen.

## Where the members differed

All three chose this in their first answers, so there was no debate. The best argument for leaving the seven is that few
people use Farhelm with a screen reader.

## Members' answers

### A, first answer

#### As the user

I work from the keyboard. I press Down in a menu and the highlight vanishes, so I don't know where I am. I pick the
wrong model, press Down to choose again, and nothing happens. These are small, but I meet them all the time. If I used a
screen reader, I'd press buttons that do nothing without being told they're off. I could also type into a terminal while
I think I'm in a dialog.

#### Decision

Fix them all, for the keyboard and for screen readers.

#### Why

Farhelm is meant for a power user on the keyboard, so the keyboard cases are core. The maintainer already wants keyboard
scrolling to be standard everywhere.

The seven screen reader cases are about 360 lines. One of them sends typing to a terminal behind an open dialog, which
breaks the rule that focus never goes anywhere surprising. The largest, announcing unavailable controls, is one change
in the shared controls that fixes every screen. The finding also suggests that it may not need an addition to the
interface toolkit. Telling a screen reader less than the screen shows is a silent failure for the person who depends on
it.

#### What the user would still run into

- **Other screen reader gaps:** these cases came from reading code, so real use will probably turn up more. That is
  avoidable by testing with an actual screen reader. It is small for a typical user, though not for someone who relies
  on one.

#### Doubts

No screen reader was run, so nobody knows how often focus really escapes a dialog. The maintainer's earlier support for
screen reader parity was for cheap fixes, and the shared-controls change is at the upper end of that.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I arrow through a menu and the highlight disappears. I can't tell where Enter will act. If I use a screen reader, I
might hear that a command exists without hearing why it's unavailable or what using it will clear.

With a question open, I expect my next keystroke to stay there. Sending it to the terminal behind the question would be
a serious surprise.

#### Decision

Fix all 20. Keep commands, explanations and scrollable content usable from the keyboard, and give screen reader users
the same warnings, availability information and control over where typing goes.

#### Why

For someone using a screen reader, these are recurring obstacles in ordinary work. Missing who can use a tunnel or what
Adopt clears affects informed consent.

A disabled menu item intentionally keeps keyboard focus today, but loses its visible focus ring. Keep the ring and
distinguish it from the appearance of an enabled command. Expose disabled state through the shared controls so new
buttons get it too.

The toolkit can also honor a screen reader's focus request directly while a dialog is open. Apply the same focus
boundary there, preserving access to an approval card actually displayed above the dialog.

This is worth the toolkit change. The alternative leaves a whole class of controls misleading.

#### What the user would still run into

Screen readers and their settings determine exactly what gets spoken and when. Farhelm can supply the information,
announce important changes and keep explanations available to revisit. It can't guarantee identical speech everywhere.

#### Doubts

I checked the focus and accessibility paths in the source. I couldn't verify how often particular screen readers request
background focus or how they announce these controls in practice.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

Working keyboard-only, I arrow through a menu and the highlight disappears on an unavailable item so I lose my place. I
pick a model, change my mind, and neither clicking nor pressing Down reopens the list. A launch fails with a long error
or notifications overflow, and no key lets me scroll to read them. Opening a waiting approval request by keyboard throws
my focus into the live terminal where Tab gets typed into the agent. If I use a screen reader, it is even worse: focus
can escape an open modal confirmation dialog into the terminal behind it, greyed-out controls read as available, I am
never told when the microphone is ready or fails, and warnings about what Adopt clears (with no confirmation) or who can
access recipe tunnels never reach me.

#### Decision

Fix all 20 findings so every menu, scrollable area, and focus transition works cleanly by keyboard, and screen readers
receive modal focus containment, disabled control states, live voice and refusal announcements, and all security and
consent warnings.

#### Why

Farhelm is built for keyboard power users, making the 13 keyboard fixes obvious—and the maintainer already ruled that
keyboard scrolling should be standard across all GUI components. Leaving out the 7 screen-reader findings (Option B)
saves only ~360 lines while keeping a focus-escape bug behind modal dialogs, silent security warnings on
immediate-execution Adopt and recipe tunnels, silent voice-mic readiness/shutdown warnings, and unavailable controls
that read as active. Checking the codebase shows the toolkit cost is small: GPUI is already vendored locally and already
exposes AccessKit node customization on elements, so exposing disabled state in the shared controls fixes the pattern
once across buttons, menus, checkboxes, and selects rather than patching callers piecemeal.

#### What the user would still run into

- Fixing the shared controls ensures every disabled control is announced as unavailable, though a few individual
  controls (such as two credential-editor buttons) may still read a generic description without explaining _why_ they
  are disabled until their specific callers add one (avoidable, small: the disabled state itself is now announced, and
  most callers already supply reasons).

#### Doubts

None of the screen-reader findings were verified with a live screen reader (VoiceOver or Orca)—only AccessKit's node
tree and platform adapter source were inspected. The product decision is clear, but live-reader verification during
implementation may surface minor platform quirks in live-region announcements.

Option: A Confidence: confident Limits: small

## Maintainer review

> Keyboard orientation is indeed a fundamental aspect of Farhelm. Screen reading is a little bit more best-effort, but
> since it seems like this is not costly, we should fix it.

In triage the maintainer chose to fix all twenty.
