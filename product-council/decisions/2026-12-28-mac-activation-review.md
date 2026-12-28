# Should a second Control-click act on a Mac?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of mac-activation
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should a rapid repeat count as part of bringing the window forward? Is a new native test warranted?

## As the user

I Control-click a background terminal. It comes forward without opening a menu, so I try again.

## Decision

**Repeated click (confident)** Let the second Control-click act as a right click. Keep ignoring rapid plain repeats. An
accidental repeat can reach a terminal program, but suppressing it would also swallow deliberate retries. Close the
revisit item.

**Native checks (confident)** Don’t commission a new Mac test now. Background Command-click behavior and a possible
swallowed next click remain unverified. These small gaps can be tested when reliable automation is available.

## Why

The target is still visible and the requested action hasn’t happened. A narrower fix is possible, but current automation
cannot reliably reproduce the native gesture.

## Where the members differed

All favored a fresh Control-click. C became confident after separating testing from behavior. B wanted automation but
withdrew the immediate request once the cost of generating genuine activation events became clear.

## Members' answers

### Q3: A, first answer

#### As the user

Farhelm is behind my browser on a Mac. I click it to bring it forward, and nothing underneath gets pressed. That's what
I want.

For the leftover, I'd have to Control-click a background window, then Control-click again at once, over a terminal
program that uses the mouse. That program gets one right click. By then the window is in front, and I probably meant the
second click.

#### Decision

Leave it. Accept the second Control-click as a normal right click, and close the "revisit" entry without scheduling a
special Mac test.

#### Why

The serious problem was one stray click ending a working agent, and that is fixed. The leftover needs an unusual gesture
and usually has a harmless result. Letting the second Control-click through may even be better, because someone who
wanted a right click gets it on the second try.

A fix needn't change how all right-clicks are counted. The Mac window code knows the original click count before it
converts the click, so it could mark only the repeat. That is small, but it adds state to code nobody has tried on a
Mac, for almost no benefit.

On verification, the change is already in v0.48.2. Its likely failures are mild: a click ignored once, or the old
behavior returning in some case. Ordinary Mac use would show the first quickly. That isn't risky enough to justify a
dedicated manual pass.

#### What the user would still run into

- One right click can reach a terminal program after two quick Control-clicks. Nothing fundamental requires it, and the
  fix is described above. A typical user wouldn't notice.

#### Doubts

I found no record of anyone trying these clicks on a Mac. If activation clicks still press Stop there, this needs fixing
immediately.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I Control-click Farhelm behind my browser. It comes forward and no menu opens. I can see that my right click did
nothing, so I do it again. I expect the second one to work, even if I'm quick.

#### Decision

Keep it as it is. The first Control-click only brings the window forward, and the second is a normal right click.

#### Why

What's visible after the first click decides this. The window is in front and nothing else happened, so repeating the
gesture is a sensible retry. Ignoring it would make Farhelm feel broken.

An ordinary double-click is different. People double-click out of habit, and the second click could press a button. Few
people hold Control and click twice just to switch windows. A right click also doesn't press Stop, open a link or copy
text.

C says suppressing the repeat would change every right click. It wouldn't. As B also found, the original click count is
available before Farhelm converts the click. So cost isn't the reason to leave this alone. The current behavior is
better for the user.

The Linux-only delivery can stand too. The change has shipped, and Q4 covers whether to add a Mac test.

#### What the user would still run into

- An accidental second Control-click can send one right click to a terminal program. Nothing fundamental requires it,
  but removing it would also block deliberate retries. A typical user wouldn't be bothered.
- A quick ordinary second click is ignored while a quick second Control-click works. Few people would notice the
  difference.

#### Doubts

A terminal program that does something destructive on a right click would strengthen the case for ignoring the repeat. I
don't know of a common one.

#### What changed

My decision is the same, but my reason is stronger. I had treated this as a harmless leftover. Thinking about what the
user sees after the first click, I now think it's the right behavior.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I Control-click a terminal in the background to bring Farhelm forward. Nothing happens inside the terminal. I
Control-click again because I actually want the program's right-click action. I'd expect that second attempt to work,
even if I'm quick.

I can also imagine accidentally clicking twice, although deliberately holding Control makes that less likely to be a
gesture intended solely to raise the window.

#### Decision

Keep treating the second Control-click as a fresh right click. Keep suppressing the activating click and the ordinary
double- or triple-click that starts with it.

#### Why

The first click is the one the maintainer wanted to make safe. The second Control-click requires another deliberate
press with a modifier, and letting it through has a useful interpretation.

The report overstates the cost of changing this. The Mac event already carries a click count before Farhelm translates
Control-click into a right click. Physical right-clicks take a different path. Farhelm could preserve the original count
specifically for deciding whether the activation gesture continues.

I still wouldn't change that distinction without evidence that users accidentally send right-clicks this way.
Suppressing an intentional retry would be a surprise too.

#### What the user would still run into

A rapid second Control-click can reach a running terminal program that accepts mouse input. A similarly quick ordinary
second click can be ignored. Making them consistent would require preserving the original click series through
Control-click translation. The discrepancy seems small because it requires repeating a modified click while switching
applications.

#### Doubts

A terminal program that commonly performs a consequential action on right-click would strengthen the case for
suppressing the repeat.

Option: A Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I Control-click a terminal in the background expecting a menu. Farhelm comes forward, but no menu appears. The same
terminal is still underneath my pointer. I Control-click again immediately because my first attempt didn't do what I
wanted.

#### Decision

Let the second Control-click work as a normal right-click. Keep suppressing ordinary repeated clicks belonging to the
gesture that brought Farhelm forward.

#### Why

What remains visible matters. Nothing opened, disappeared or moved underneath my pointer as a result of the first
Control-click. Repeating it is a reasonable way to ask for the action I still want.

That's different from double-clicking a button whose first press exposes another action. The maintainer's earlier
decisions about stray clicks protect users from accidentally acting on newly revealed choices.

The Mac code receives the original click count before converting Control-click to a right-click. Farhelm could retain
that information specifically for activation handling without changing physical right-clicks elsewhere. I see little
benefit in doing so.

#### What the user would still run into

An unintended rapid second Control-click can reach a terminal program that accepts mouse input. Preserving the original
click count and suppressing the repeat would prevent it. This seems small because it requires two modified presses over
such a program, and repeating the gesture is a plausible deliberate action.

#### Doubts

None about the desired behavior. Native delivery is a separate question.

#### What changed

The other members reinforced my conclusion. The strongest reason is that the first click leaves the intended target
visible and the requested action visibly undone. I would give the user the benefit of the second attempt.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

On a Mac, clicking an inactive Farhelm window brings it forward without pressing Stop, copying text, opening a link, or
sending a click to a terminal, while dragging the empty title bar still moves the window. If I Control-click once to
raise Farhelm and immediately Control-click again, that second click acts as a right-click—which is usually what I
wanted if I was trying to open a menu or right-click inside a terminal.

#### Decision

Keep the behavior as landed (letting a rapid second Control-click act as a fresh right-click), and do not revert the fix
over the offline test Mac.

#### Why

Nobody accidentally double-Control-clicks just to focus a window, and a right-click cannot trigger Stop, open a link, or
overwrite the clipboard; plain double-clicks and Control-click followed by a plain click are already suppressed.
Changing GPUI's Control-click translation (`click_count: 1`) would change click counts for all right-clicks across the
app with no clear user benefit. On the Linux-only verification decision: the `vendor/gpui_platform_macos/src/window.rs`
patch is five lines moving `first_mouse` consumption before Control-click translation (fixing an upstream bug where
Control-click leaked the flag to the next left click), type-checked for `aarch64-apple-darwin`, the filter in
`title_band.rs` has extensive Linux test coverage, and #7030 now also asks before Stop ends live work.

#### What the user would still run into

- A rapid second Control-click after an activating Control-click reaches a terminal or menu as a right-click.
  Suppressing it with a short timer or changing GPUI's click count would avoid this, but it is small and often what the
  user intended.
- Deliberately clicking a control in an inactive Mac window takes two clicks (necessary, since Farhelm cannot
  distinguish a focus click from an intended click, and standard on macOS).

#### Doubts

This feature is entirely Mac-only and relies on real AppKit event ordering (`acceptsFirstMouse:`, Control-click, and
native title-bar drags), which Linux fake-platform tests cannot verify, and `vendor/README.md` still notes it has never
been run on a Mac. A sensible person could reasonably want the waived Mac build and check run once a Mac is reachable
before closing the revisit entry.

Option: A Confidence: unsure Limits: small

### Q3: C, final answer

#### As the user

Farhelm is behind my browser on a Mac. I Control-click inside a terminal to bring Farhelm forward, and nothing opens or
fires—the window simply comes to the front. Seeing that my first Control-click only raised the window, I immediately
Control-click again because I actually want a right-click action. I expect that second Control-click to work, not force
a third try.

#### Decision

Leave the behavior as landed: keep suppressing the activating Control-click (and rapid plain repeats), and let a rapid
second Control-click act as a fresh right-click. Close the revisit entry.

#### Why

What remains visible after the first Control-click—the newly raised window with no menu opened and no action taken—makes
a rapid second Control-click almost certainly an intentional retry. Unlike plain left clicks, people rarely hold Control
merely to focus a window, and a right-click cannot press Stop, open a link, or overwrite the clipboard. Plain
double-clicks and a Control-click followed by a plain click are already suppressed.

Members A and B rightly noted that `vendor/gpui_platform_macos/src/window.rs` sees the original `click_count` before
translating Control-click into `MouseButton::Right` with `click_count: 1`, so suppressing a repeat would not require
altering right-click counts globally. Even at that lower cost, suppressing an intentional second Control-click would
make right-clicking an inactive window harder without solving a real accident risk, while adding more Mac-specific
state.

#### What the user would still run into

- Two rapid Control-clicks starting on an inactive Mac window send one right-click to a mouse-reporting terminal (or
  open a menu). Preserving the repeat state before Control-click translation would avoid it, but the effect is small and
  usually what the user intended.
- Deliberately clicking a control in an inactive Mac window takes two clicks (necessary on macOS).

#### Doubts

None, unless users report a terminal program taking destructive action on right-click.

#### What changed

Moved from `unsure` to `confident` while keeping Option A and `small`. Two things changed: A and B corrected the cost
claim (a fix wouldn't have to change all right-clicks), yet the user-facing reason—treating an immediate retry after an
inert first Control-click as intentional—still favors leaving it alone; and confirming `ddef6cd92` already shipped in
`v0.48.0`–`v0.48.2` (with native Mac testing separated into Q4) removed my Q3 verification reservation.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I click Farhelm to bring it forward, then click the button I want. The extra click is normal on a Mac.

If I click twice very quickly in the same spot, both clicks are ignored and I click again. If I hold Cmd and click a
link in Farhelm while it's in the background, perhaps nothing happens. I'd click the window normally and carry on.

#### Decision

Nothing more is needed. Keep the rule simple: a click on an inactive Mac window doesn't press anything.

#### Why

Every remaining case costs at most another click. None ends a session, sends something unintended or loses work.

- **Quick second click.** Ignoring it protects people who double-click to bring a window forward. Letting it through
  would bring back accidental presses.
- **Cmd-click in the background.** macOS may deliver this without raising the window. The code would then ignore the
  click. An exception would let Cmd-click press Stop in a background window, which is worse than doing nothing.
- **A click macOS announces but never delivers.** The next ordinary click would be ignored once. This comes from reading
  code, and nobody has seen it happen.

Dragging the window by its title bar and dropping files afterwards were both handled and tested in simulation.

#### What the user would still run into

- An immediate second click in the same place is ignored. Farhelm can't know whether it was deliberate, so this is the
  safer reading.
- A Cmd-click on a background window may do nothing. Nothing fundamental requires it. Changing it would take a special
  exception and a Mac to confirm the behavior. Few users would be bothered.
- One ordinary click might be lost in the unconfirmed case above. Clearing the mark when no click follows would remove
  it. It's too speculative to build now.

#### Doubts

The Cmd-click and undelivered-click cases depend on macOS behavior I couldn't check. If users report that Farhelm
ignores clicks, look at the undelivered case first.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I click Farhelm to bring it forward many times a day. If that click still opened links or replaced my clipboard, I'd
notice in ordinary use. If one later click were ignored, I'd click again.

#### Decision

Add nothing now, neither a new Mac test setup nor extra steps in the release test. Keep the shipped behavior, and fix it
promptly if someone reports a first click that acts or a later click that's lost.

#### Why

**A new test setup** isn't justified. It would need a logged-in Mac, another app in front and real system clicks, all to
check one small behavior.

**Extending the existing release check** is cheaper, and it's the strongest form of B's case. That check already uses
real gestures on a Mac. But they're performed by a supervised person or an agent using the screen, so this isn't the
simple automated check B describes. Its own instructions record clicks and drags that had no effect for unknown reasons.
Here, "nothing happened" is the expected result, so a click that never arrived could look like a pass. Each step would
also have to prove that the click brought the window forward.

The remaining harm is limited. Stop now asks before ending live work unless confirmations are off. The other failures
are small and mostly easy to notice.

If someone is already changing that release check, one step is reasonable: put Finder in front, click Farhelm over a
copy button, confirm that it came forward and the clipboard didn't change, then click again and confirm that it copies.

#### What the user would still run into

- A Cmd-click on a background window may do nothing, or may act. Finding out takes a Mac. Few users would be bothered.
- One ordinary click might be ignored if macOS announces a click it never delivers. Nobody has seen this. Clearing the
  mark would remove it.

#### Doubts

With confirmations off, a failure of this protection could still end live work. I also found no record of anyone
confirming the behavior on a Mac, so B's concern is legitimate.

#### What changed

The chair's distinction made me consider the cheaper extension separately. It's more reasonable than a new setup, and
I've described the smallest useful version. I still wouldn't schedule it, because its results would be hard to trust and
ordinary use tests the same thing daily.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I'm switching between my browser and Farhelm. I click over Stop to bring Farhelm forward, then click something I
actually want to use. I need the first click to leave my session running and the next fresh click to work. I also expect
to be able to drag the window out from behind the browser.

#### Decision

Keep the shipped protection and add a focused automated check on a Mac covering switching applications, modified clicks,
dragging and the first fresh click afterward. Include the two unanswered cases from the landing review in that check.

#### Why

The original danger was ending live work. The Linux tests establish what Farhelm does when told that a click activated
the window. They supply that information themselves. They cannot establish which clicks macOS actually marks.

The Mac code also remembers that macOS asked whether the window accepts a click until the next press arrives. If the
expected press never arrives, a later unrelated click could be swallowed. Command-clicking a background window is
another unresolved case because the window might stay behind.

The existing Mac release checks already exercise window gestures. Extending that automation costs some Mac-specific
setup and needs a disposable session whose terminal can report received clicks. That's worthwhile for a protection
against accidental Stop. I would fix any demonstrated mismatch at the shared window boundary.

#### What the user would still run into

A user intending to press a button in an inactive window needs a fresh click after activation. Allowing selected
controls through could avoid that inconvenience, but would make switching applications less predictable.

#### Doubts

I found no native evidence establishing either suspected failure. They warrant coverage, not a speculative change to
Command-click behavior.

Option: C Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I switch back to Farhelm by clicking over Settings. I expect the window to come forward with Settings still closed. A
fresh click should open it. If that sequence fails, I'd worry about what happens when I click over Stop instead.

#### Decision

Keep the shipped behavior. Don't build a new native Mac test harness for this. Add an activation check when existing
automated Mac coverage can exercise genuine background-window clicks reliably.

#### Why

The existing Mac release checks already click the Settings gear and verify that Settings opens. That makes it an
attractive target for a future check. The missing capability is reliably delivering a click while another application is
frontmost, without the automation activating Farhelm first.

A useful extension would establish that another app is active, click the exposed gear, verify Farhelm came forward with
Settings closed, then verify a fresh click opens it. Control-click followed by an ordinary click would cover the
specific Mac translation change if modifier delivery is reliable.

The current in-app tests bypass that boundary. The release checks use supervised or guest-native interaction with
documented gesture-delivery problems. Building dependable native event delivery and observation solely for this issue is
disproportionate, especially now that Stop normally asks before ending work.

#### What the user would still run into

A background Command-click might act or be ignored. An undelivered activation press might swallow the next click. Both
remain unobserved. Correcting them would require establishing actual native event ordering and adjusting how Farhelm
identifies the activating press.

#### Doubts

Users who skip confirmations still depend on activation protection alone.

#### What changed

A and C established that I underestimated the cost of extending current automation. I still see value in a genuine
native check, but its prerequisite is substantial enough that I wouldn't commission it independently.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

Clicking an inactive Farhelm window on a Mac raises it cleanly without firing buttons, links, copies, or terminal input,
and dragging the empty title bar still works even with a dialog open. I don't hold Command just to bring a window
forward, and I expect ordinary clicks once Farhelm is active to work normally.

#### Decision

Leave it as landed; do not add speculative macOS window patches for the remaining untracked observations without
evidence from a real Mac.

#### Why

Two untracked landing-review leftovers remain: how macOS delivers a Command-click on a background window, and whether
AppKit can ever call `acceptsFirstMouse:` without delivering a `MouseDown` to `handle_view_event` (which would leave
`lock.first_mouse` set and swallow the next ordinary click). On macOS, Command-clicking an inactive window is a
deliberate background gesture, not an accidental focus click. The `lock.first_mouse` flag mechanism already comes from
upstream GPUI, and if a stale flag ever occurred it fails safe—ignoring one click with no lost work or unintended
action. Writing an untested AppKit workaround in `vendor/gpui_platform_macos/src/window.rs` (such as matching the
`NSEvent` identity) without a Mac risks breaking real click delivery. Intervening `main` changes (#7076) already kept
inactive title-bar drags working over open dialogs.

#### What the user would still run into

- If macOS delivers a Command-click on an inactive window without marking it as an activation click, Command-clicking a
  link in a background window could still act.
- If AppKit ever queries `acceptsFirstMouse:` without delivering the press, the next ordinary click would be ignored
  once. Matching the native event identity in `gpui_platform_macos` would prevent stale flags, but both cases are
  unobserved and minor compared to patching Mac window code blindly.

#### Doubts

Neither background Command-click delivery nor undelivered `acceptsFirstMouse:` calls have been observed on a Mac; if
either causes trouble in real use or Mac testing, it can be fixed then.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

On a Mac, clicking an inactive Farhelm window brings it forward without pressing Stop, copying text, opening a link, or
clicking inside a terminal, while dragging the empty title bar still moves it and the next click works normally. Even if
a rare macOS quirk ever swallowed one ordinary click, clicking again carries on without losing work.

#### Decision

Neither a new native Mac test harness nor extending the existing Mac release checks is warranted now. Keep the shipped
behavior as landed and fix any real Mac issue promptly if observed.

#### Why

Inspecting the repository shows extending existing coverage cannot cleanly test what Member B asks for:

- In-app GUI tests (`TestAppContext` / `gpui-agent`) inject synthetic events inside the app, bypassing AppKit's
  `acceptsFirstMouse:`.
- `.github/workflows/ci.yml` has no macOS GUI test suite (only `uninstall-macos`).
- `releasing/mac-vm-test/` is not lightweight CI automation: its default runner (Skydive) is human-supervised, and its
  guest-native runner (`guest_ui.py`) only exposes `click`, `drag`, `scroll`, and `pressKey`—not split modifier
  sequences like releasing Control before mouse-up—inside heavyweight Tart VMs where `BRICK-TEST.md` already documents
  dropped modifier chords and flaky synthetic drags.

Closing the gap properly therefore requires building a new native macOS WindowServer/`CGEvent` test harness running a
second frontmost app. That cost is disproportionate to the remaining risk: `ddef6cd92` is already published in `v0.48.0`
and `v0.48.2`; its 5-line `vendor/gpui_platform_macos/src/window.rs` patch builds on upstream GPUI's established
`acceptsFirstMouse:` hook; Stop now asks before ending live work even without extra tabs (#7030); and the two unanswered
leftovers (background Command-click and an undelivered `acceptsFirstMouse:`) are unobserved and benign. If a native Mac
OS-event GUI harness is built later for broader coverage, add activation clicks then.

#### What the user would still run into

- Background Command-clicks might act without raising the window or do nothing depending on macOS delivery; few users
  would be bothered.
- An undelivered `acceptsFirstMouse:` query would ignore one subsequent ordinary click (avoidable by matching native
  event identity in `gpui_platform_macos`, but unobserved and minor).

#### Doubts

Users with confirmations disabled rely on first-click suppression alone to stop an accidental Stop click on a Mac; if
ordinary Mac use ever shows an activation click getting through or a later click swallowed, fix it immediately.

#### What changed

Held Option A, `confident`, `small`. Checking `releasing/mac-vm-test/guest_ui.py` confirmed it cannot even express B's
split modifier-release gestures, and `BRICK-TEST.md` shows the existing Mac window checks are heavyweight,
modifier-fragile Tart VM release passes rather than cheap CI automation—so B's "extend existing coverage" effectively
becomes building a new native Mac harness, which the reduced remaining risk does not justify.

Option: A Confidence: confident Limits: small
