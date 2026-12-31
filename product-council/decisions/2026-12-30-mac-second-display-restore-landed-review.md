# How much should a Mac remember about a second screen?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of mac-second-display-restore
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-30

## The question

Should reopening on a second screen get a manual hardware check or more work on placement?

## As the user

I unplug the monitor where I used Farhelm. The window centers on my laptop screen. If it fills the screen, next time it
can open zoomed.

## Decision

Mac placement (confident). Leave as landed — no follow-up. Skip a manual multi-monitor test. Exact placement on real
hardware remains unverified. A window that fills the smaller screen may reopen zoomed. Click Zoom to restore it.

Remembering displays (confident). Leave as landed — no follow-up. Farhelm remembers one screen, so using the laptop
alone can replace the previous choice. Drag the window back when you reconnect. Saving multiple layouts would avoid that
small inconvenience. A screen with no stable identity can’t reliably be remembered.

## Why

Dragging the window or clicking Zoom is enough to recover. Automated checks cover screen choice, size and fallback. A
physical Mac could reveal placement differences, but there’s no known loss of work.

## Where the members differed

All three agreed from the start. Different monitor heights and the Mac menu bar are the strongest reasons to check on
hardware.

## Members' answers

### Q3: A, first answer

#### As the user

I keep Farhelm on my second monitor. I restart to update and expect it back there at the same size. If it opened on the
wrong screen or slightly off, I'd notice at once, drag it back and be mildly annoyed. I wouldn't lose sessions or text.
Moving it, zooming immediately and then unplugging the monitor is something I'd rarely do in one go.

#### Decision

Leave it as landed, and don't schedule a special check on a Mac with two monitors. If people report wrong placement, fix
that then.

#### Why

The worst likely result is visible, harmless and fixed with one drag. Our principles reserve manual checks for
extraordinarily risky changes without automated tests, and this is neither. Tests cover which display and size Farhelm
picks, swapped primary displays, missing displays and zooming, plus what it asks the window system to do.

What's untested is whether macOS follows that request exactly. The maintainer's ordinary use of a second monitor would
show the common case without a planned session.

#### What the user would still run into

- The window might land somewhat differently than intended on a real Mac, for example near the menu bar. This isn't
  fundamental. A check on a Mac with two displays would settle it. Nobody has seen a failure, and a typical user could
  correct one in a second.
- A window that fills a replacement display may reopen maximized. Zoom restores the ordinary size. Few users would hit
  it or mind.

#### Doubts

If macOS ignores the requested display altogether, the feature doesn't work for the people it was built for. They'd be
back to the old behavior, not worse off.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I move Farhelm to my external monitor, zoom it and restart for an update. I expect it to reopen there. If I’ve unplugged
the monitor, I want the window somewhere I can use it immediately. I’d notice an occasional unexpected zoom, but I’d
care much more about a window I couldn’t reach.

#### Decision

Leave placement as landed. Don’t require a physical multimonitor Mac check or schedule another investigation on the
evidence available.

#### Why

The automated coverage exercises the display choice, swapping the primary display, losing a display, moving and
immediately zooming, and passing the chosen display and bounds through to window creation. The Mac window code uses the
requested screen and sets the ordinary position before asking macOS to zoom.

That leaves a genuine gap between the request and what macOS actually displays. There’s no reported failure there, and
the consequences in question are recoverable window geometry. That doesn’t justify commissioning a manual check.

#### What the user would still run into

A window that almost exactly fills the replacement display can be remembered as maximized. Its ordinary size is
retained, although returning to that size may look much the same on that display.

Avoiding this would require distinguishing a deliberate zoom from a near-identical resize. The existing tolerance also
accommodates a real Mac observation where a zoomed window came back one point short. The difference matters little
unless the display arrangement changes again.

#### Doubts

Actual placement near the menu bar and the timing of Mac display changes remain unverified. Neither is evidence of a
defect requiring more work.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I keep Farhelm on a second monitor on my Mac. When I quit and reopen it, or restart to update, it comes back on that
monitor—even if I change which display is primary. If I unplug that monitor, it centers on my remaining screen and keeps
my window size when it fits. If that size happens to fill the smaller screen, it may reopen maximized next time, and
clicking Zoom brings back my ordinary size. Nothing breaks my sessions or loses work.

#### Decision

Leave the landed change as is and do not require a manual multi-monitor Mac verification pass.

#### Why

Automated tests already cover display selection by identifier, size preservation on fallback, swapping primary displays,
unplugging a display, zooming, fullscreen, and passing the target display and bounds to the window layer
(`window_state.rs`, `desktop.rs`, `bootstrap.rs`, and `gui-lifecycle.py`). Only the final AppKit placement glue is
unexercised on real hardware, which is the acknowledged native-glue gap (`R-EFNDQ`).

Under the council principles, we do not schedule manual tests unless a change is extraordinarily risky without automated
coverage. The worst plausible AppKit quirk here is a window opening in the wrong place or zoomed—easily fixed by
dragging or clicking Zoom, with zero risk to sessions or user data.

#### What the user would still run into

- Actual multi-monitor AppKit behavior (moving screens, zooming before settling, unplugging, or menu-bar clamping on a
  nearly full-height window) has not been tried on physical Mac hardware. Checking on a physical Mac would avoid leaving
  it untried, so it is not fundamental, but with no known defect and low impact it is small.
- An ordinary window whose saved size fills a smaller remaining screen can reopen maximized next launch, with Zoom
  restoring the ordinary size. Changing zoom detection or checking visible bounds could avoid some cases, but it is
  small because the window stays full-sized and nothing is lost.

#### Doubts

AppKit's `setFrameTopLeftPoint` plus `zoom` across displays of different heights or with menu-bar clamping can still
have subtle quirks that only show up on a real dual-display Mac.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I work at a desk with an external monitor and sometimes take the laptop away. At the desk, Farhelm now comes back on the
right screen after a restart. If I restart it while away, it opens on the laptop screen at a sensible size. Back at the
desk I may have to drag it over once, and it stays there after that. I'd expect that from most Mac apps.

#### Decision

No other work. Farhelm remembers one display and falls back to a centered window when that display is missing.

#### Why

The original annoyances are fixed: the window returning to the primary display on every restart, and shrinking when its
position was slightly off. Remembering a separate place for each monitor arrangement would add state and rules about
which memory wins, to save an occasional drag. The plan considered that and deliberately accepted one remembered
display.

I found nothing in the later desktop changes that calls for a correction here.

#### What the user would still run into

- Restarting while unplugged makes Farhelm forget the external monitor. Remembering a place per display would avoid it.
  Laptop users will meet this now and then, but it costs one drag.
- A window that fills a replacement display can come back maximized. Remembering why it filled the screen would avoid
  it. It's uncommon, and Zoom undoes it.
- If macOS can't identify a display, Farhelm can't reliably return to it. That is necessary, because the information
  isn't available.

#### Doubts

Someone who undocks daily and restarts for updates while away would notice the first limit more often. Reports of that
would justify another look.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

At my desk I keep Farhelm on the external display. I take the laptop away, open Farhelm there, and quit. Back at my
desk, I might hope it remembers my desk arrangement, but I’d also expect a window I deliberately moved onto the laptop
to stay there.

#### Decision

Keep remembering one window arrangement. Restore it on the same display when possible, and keep the usable size when the
window needs a new position. No additional work.

#### Why

The latest arrangement is a reasonable answer to both restarting for an update and changing which display is primary. It
also avoids moving a window away from where I’m working merely because a monitor reconnects.

Remembering separate arrangements would require deciding when a fallback becomes a deliberate move, which arrangement
wins after a display change, and how zoom affects each one. The plan explicitly accepted one remembered display. I see
no new evidence that warrants reopening that choice.

#### What the user would still run into

Once the laptop placement is saved, reconnecting the external display won’t restore the earlier desk arrangement.
Someone who regularly switches setups may have to drag the window back. Separate saved arrangements could remove that
inconvenience, at the cost above.

If macOS supplies no stable display identity, Farhelm can remember the size but cannot reliably recognize that screen
later. Older saved arrangements also lack that information. Native fullscreen remains temporary, and an ordinary window
that fills a replacement display can be remembered as zoomed.

#### Doubts

Frequent docking is the strongest case for multiple arrangements. I’d reconsider if users report repeatedly having to
reconstruct their workspace.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

With multi-monitor restore in place, my Mac window stays on the monitor I put it on and keeps its size when a position
no longer fits. If I unplug my external display and use Farhelm on my laptop screen, it remembers my laptop screen from
then on, so plugging the monitor back in later doesn't jump the window back on its own. That matches how ordinary Mac
apps behave, and I wouldn't expect anything more here.

#### Decision

Do no other work on this change.

#### Why

Reviewing `window_state.rs`, `desktop.rs`, `bootstrap.rs`, and `lib.rs` against the specs and tests shows the display
tracking, first-launch zoom handling, fullscreen protection, Wayland isolation, and v3 record backward compatibility are
all wired cleanly, and the related feedback, effort item, and TODO were already removed.

#### What the user would still run into

- Farhelm remembers only one display, so launching while an external display is unplugged overwrites the saved display
  once settled; replugging later does not automatically return the window. Adding per-display layout memory would avoid
  this, but it adds complexity and most users expect an app to reopen where they last used it (small).
- If macOS does not report a stable identifier for a display, Farhelm cannot remember that display and keeps the prior
  display and position while updating only the size. This is necessary because the OS supplied no identifier.
- A window whose saved size fills a replacement display can reopen maximized, with Zoom restoring the ordinary size
  (small, as in Q3).

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed without giving a reason.
