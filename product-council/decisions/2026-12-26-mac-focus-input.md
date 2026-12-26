# Should Mac input favor avoiding unintended actions over native shortcuts?

- Outcome: confident
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `mac-tab-keeps-delete-chosen.md`, `window-raising-click-presses-stop.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-26

## The question

Should Mac input favor avoiding unintended actions over native shortcuts? Earlier decisions allow Delete then Enter and
on Dec 24 favored guards against unintended actions.

## As the user

Tab can leave Delete selected. A click intended to raise the window can also press Stop.

## Decision

Let Tab and Shift+Tab traverse buttons in destructive questions on Mac. The click that raises the window can focus it
but cannot activate a control or send terminal input.

## Why

A user trying to focus or cancel could otherwise end work. The extra click on an inactive window is a small cost for
predictable behavior.

## Where the members differed

All three agreed immediately. Some would extend Tab handling to all button-only questions.

## Members' answers

### A, first answer

#### As the user

I choose Delete, change my mind, press Tab to reach Cancel, and press Enter. The session is deleted. I was backing out,
and the only hint was a mark that hadn't moved.

Or Farhelm is half hidden behind my browser. I click it to bring it forward, and I happen to hit Stop. My working agent
ends without a question. On a Mac I expect that first click only to bring the window forward.

#### Decision

In any question that has only buttons, Tab and Shift+Tab move between them, whatever the Mac's keyboard setting. A click
that brings a Mac window forward presses nothing. At most it puts the keyboard in the terminal or text box I clicked.

#### Why

Both can end work through ordinary habits. You accepted Delete then Enter because the intent is clear. Someone who
presses Tab has shown the opposite intent.

I'd cover all button-only questions, not just destructive ones, so Tab doesn't work in one and fail in the next. Nobody
benefits from a Tab that does nothing.

Ignoring the first click is ordinary Mac behavior, so this isn't really a choice against native habits. Both changes are
contained, and the window already reports which click activated it.

#### What the user would still run into

- From another app, pressing a button or choosing a session takes two clicks. Letting harmless controls through would
  avoid that, but then I'd have to know which ones count. It's small and usual on a Mac.
- In dialogs that also have text fields, Tab still follows the Mac setting. Changing that everywhere would remove it.
  It's small, because Tab visibly moves to a field there.

#### Doubts

The activation click was read from source and never tried on a Mac. Linux should stay as it is, since clicks there often
pass through on purpose.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I choose Delete, reconsider, press Tab to get to Cancel and press Enter. If the session disappears, I'll have very
little sympathy for an explanation about my Mac's keyboard settings.

I also click an exposed piece of Farhelm to bring it forward while working between windows. I don't expect that click to
stop a running agent or replace what I just copied.

#### Decision

Let Tab and Shift+Tab move between the available answers in destructive questions regardless of the Mac keyboard
setting. A click that activates an inactive Farhelm window should bring it forward without acting on its contents.

#### Why

The maintainer's reason for starting on Delete still holds when I choose Delete and immediately press Enter. Pressing
Tab in between is evidence that I'm trying to move somewhere else. Preserve the existing initial choices, including
Cancel for whole-environment deletion.

The Mac window already identifies activation clicks. Suppress the entire gesture before buttons or terminals act on it,
including the press itself. Stop can end work immediately when there are no extra terminal tabs. Guarding just Stop
would leave the same surprise elsewhere.

#### What the user would still run into

Someone accustomed to clicking straight through an inactive window will sometimes need another click. Allowing selected
harmless actions through could save that click, at the cost of having to remember which areas react. The extra click
seems a small burden. Tab also behaves differently inside these questions, with a visible focus change.

#### Doubts

The Mac behavior was traced in source, without observing it on a Mac. I wouldn't extend the activation rule to other
platforms on this evidence.

Option: A\
Confidence: confident\
Limits: small

### C, first answer

#### As the user

On a Mac with default settings, I choose Delete on a session. The dialog opens with Delete selected. I change my mind,
press Tab to move to Cancel, and press Enter—and my session is deleted, because Tab silently left Delete selected.

Another time, Farhelm sits partly behind my browser. I click it just to bring the window forward, and my pointer happens
to land on Stop, a printed URL, or a bottom-bar copy field. That single window-raising click immediately kills my live
agent, pops the browser back over Farhelm, or overwrites what I just copied to paste. I expect Tab in a two-button
question to actually switch buttons, and a window-raising click on a Mac to focus Farhelm without pressing what's
underneath.

#### Decision

Let Tab and Shift+Tab move between buttons in button-only confirmation questions on macOS regardless of the system
keyboard-navigation setting, and make a click that activates an inactive Mac window only raise and focus it without
firing buttons, copy fields, or terminal clicks (while still allowing titlebar drags).

#### Why

In a button-only confirmation dialog, skipping buttons makes Tab completely inert while Delete starts visibly focused—a
trap that gives no Mac user any benefit, unlike skipping toolbar buttons in a form full of text fields. Escape,
Option+Tab, and Delete-then-Enter all keep working unchanged, and letting Tab move between buttons in all button-only
questions avoids an arbitrary split between destructive and non-destructive dialogs.

On macOS, non-activating click-through (`acceptsFirstMouse: YES`) actually goes _against_ standard AppKit behavior,
where bringing a window forward does not press buttons. GPUI already tags these events with `first_mouse` /
`first_focus`, so guarding shared click helpers and terminal presses while exempting `title_band.rs` window drags (and
keeping Linux/Wayland separate) is clean and localized.

#### What the user would still run into

- Intentionally clicking a button or sidebar row in an unfocused Mac window now takes two clicks: one to raise Farhelm
  and one to activate the control (necessary, because Farhelm cannot tell a window-raising click from a button-aimed
  click, and standard on macOS).

#### Doubts

Neither behavior was observed live on a Mac, and titlebar drags in `title_band.rs` must stay exempt so dragging an
unfocused window still works.

Option: A Confidence: confident Limits: necessary

## Maintainer review

The maintainer agreed and gave no reason.

The maintainer chose both changes. On Mac the first click only activates the window. Tab moves between buttons in
destructive questions.
