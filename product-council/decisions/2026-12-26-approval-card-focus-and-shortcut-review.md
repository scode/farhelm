# Follow-ups after approval-card keyboard focus and shortcut changes

- Outcome: confident
- Reserved: yes, Q3 adds an exception to the confirmed general focus-return rule and guards against accidental deletion
- Asked by: landed-plan review of approval-card-focus-and-shortcut
- Commit: 2a50e2cfb8e7f3490e3b764b537a19bf9a62632d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work made agent approval cards workable from the keyboard and fixed two card-accuracy issues: restart approval
cards now say resuming depends on a saved conversation whenever a fresh start is possible, and refusal messages on Add
host approval cards clear automatically once the blocking dialog or host change finishes; when a keyboard-focused
approval card disappears (or a warning opened from a keyboard-focused card closes) over an open dialog or menu, keyboard
focus returns to the prior control if harmless or falls back to **Cancel** (in a dialog) or another safe item instead of
landing on a destructive button like **Delete**; and pressing Shift+Cmd+A on a Mac (or Ctrl+Shift+A on Linux) moves
focus straight to a waiting approval card's **Copy ID** button without closing open dialogs or losing drafts, keeps Tab
inside waiting cards over a dialog, advances focus to the next waiting card on keyboard answers or expiry, and lets
Escape return focus safely. Three follow-up questions came out of reviewing these changes:

1. **Clicking Tunnel and open on an approval card with the mouse over a Delete confirmation returns focus to Delete if
   the request expires:** If a destructive confirmation dialog (such as deleting a session) is open with **Delete**
   focused, and you click **Tunnel and open** on an approval card with the mouse instead of reaching the card from the
   keyboard, keyboard focus stays on **Delete** underneath while the tunnel security warning opens on top with its
   **Cancel** button focused. If the approval request then expires and the warning closes automatically just as you
   press Enter on **Cancel**, Farhelm follows its general rule that closing a dialog returns focus to wherever it was
   before opening—sending focus straight back to **Delete**, where that Enter can confirm the deletion. (If you had
   focused the card from the keyboard first, the same expiry already returns focus safely to **Cancel**.) Should Farhelm
   keep the general focus-return rule unchanged, add a narrow exception only when an approval-card dialog closes
   automatically on expiry, treat every dialog or warning opened from an approval card (such as the tunnel security
   warning or an Add host dialog) the same whether opened by mouse or keyboard so closing it over an open dialog or menu
   always skips destructive controls like **Delete**, or guard automatic closure generally across all dialogs and
   warnings?
2. **The new Mac approval shortcut Shift+Cmd+A has not been tried on a real Mac against the built-in macOS Services
   shortcut:** Shift+Cmd+A is also macOS's built-in Services shortcut ("Search man Page Index in Terminal"). Because the
   changes were built and tested on Linux, Shift+Cmd+A has not been pressed on a real Mac—for instance, with text
   selected in a terminal or text field. Checking how Farhelm handles shortcuts and sets up its menu bar indicates
   Farhelm should receive Shift+Cmd+A first. Should Farhelm accept that check and leave verifying Shift+Cmd+A to
   ordinary Mac use (revisiting it only if macOS Services actually intercepts it), schedule a dedicated live Mac check
   first, or change the Mac shortcut now?
3. **Anything else needed after these approval-card and keyboard-focus changes:** Beyond items 1 and 2, does anything
   else in these changes need a fix, follow-up, or decision?

## As the user

1. I am looking at a confirmation dialog asking whether to delete a session, with **Delete** focused. An agent's
   approval card asking to open an SSH tunnel sits above it. I click **Tunnel and open** with my mouse, and a security
   warning opens on top with **Cancel** focused. I decide against allowing the tunnel and press Enter on **Cancel**—or I
   press **Allow** and press Enter again while the warning stays open saving my consent. Right then the request expires
   (or saving finishes), the warning disappears on its own, focus snaps straight back to **Delete** underneath, and my
   Enter deletes my session even though I was answering the tunnel warning.
2. I am typing in a terminal on my Mac when an approval card appears. I see Shift+Cmd+A shown on the card and press it,
   expecting keyboard focus to jump to the card even if I have text selected. If macOS Services hijacked that shortcut
   instead, Terminal's manual-page search would open; I would see that right away, nothing would be approved or lost,
   and I could click the card with the mouse instead.
3. On a Mac with default system settings (where macOS's Keyboard navigation setting is off), I see Shift+Cmd+A
   advertised on a waiting approval card and press it. Focus lands on **Copy ID**. I press Tab to move to **Deny**,
   **Allow**, or the headers that switch between waiting requests, and Tab skips the buttons completely—either doing
   nothing when a dialog is open underneath, or jumping off the card to a text field elsewhere—leaving me reaching for
   the mouse even though the shortcut was supposed to let me answer from the keyboard. Separately, if I had keyboard
   focus on a kept voice recording's **Discard** button (which deletes unsent speech immediately without confirmation)
   or on **Discard** in an unsaved-changes prompt, jumped to an approval card with the shortcut, and the request expired
   right as I pressed Enter, focus returns straight to **Discard** and wipes out my work because those buttons are not
   styled red.

## Decision

1. **Clicking Tunnel and open on an approval card with the mouse over a Delete confirmation — confident (reserved for
   the maintainer's approval):** Recommend scheduling a follow-up that treats every dialog or warning opened from an
   approval card (such as the tunnel security warning or an Add host dialog) the same whether opened by mouse or
   keyboard: whenever it closes over an open confirmation dialog or menu—whether by expiry, after **Allow** finishes
   saving consent in the background, or on deliberate dismissal—return focus to the prior control if it is harmless, or
   fall back to **Cancel** (in a dialog) or another safe item (in a menu or page) instead of a destructive control like
   **Delete**. Keeping the general rule unchanged was turned down unanimously because it leaves an accidental-deletion
   trap on the mouse path that does not exist on the keyboard path. Limiting the exception only to automatic expiry
   (either on approval-card dialogs or across dialogs generally) was turned down unanimously because pressing **Allow**
   keeps the tunnel warning open until consent finishes saving in the background—closing without request expiry—so an
   expiry-only rule would still drop a stray Enter onto **Delete**, and no dialog outside approval cards can currently
   open over a confirmation dialog anyway. (Because this adds an exception to Farhelm's general focus-return rule and
   guards against accidental deletion, it waits for the maintainer's approval before implementation.)
   - _Limits:_ If you had **Delete** focused, clicked **Tunnel and open** with the mouse, deliberately dismissed the
     tunnel warning with **Cancel** or Escape, and still wanted to confirm deletion by keyboard, focus now lands on
     **Cancel** so you must move back to **Delete** (one Tab press or a click). This limit is avoidable (a narrower rule
     could return to **Delete** on deliberate dismissal, at the cost of extra complexity and leaving a double-tapped
     Enter on **Cancel** exposed), and is considered small and safer after detouring into an unrelated warning. Also, if
     a future feature ever allows a dialog not opened from an approval card to open over a destructive confirmation, it
     would need the same safe-return rule (avoidable if that case ever arises; no such path exists today, so small).
2. **The new Mac approval shortcut Shift+Cmd+A — confident:** Accept checking how Farhelm handles shortcuts and leave
   verifying Shift+Cmd+A to ordinary Mac use, revisiting the shortcut only if someone actually sees macOS Services
   intercept it. Changing the shortcut now was turned down unanimously because Shift+Cmd+A was already chosen knowing
   about the built-in Services shortcut, and changing it without evidence of a clash would trade a speculative problem
   for another shortcut users have to learn. Scheduling a dedicated live Mac check was turned down unanimously because
   Farhelm handles its own shortcuts before the menu bar and does not include a Services menu, and even if macOS did
   intercept it the failure is obvious, harmless (nothing is approved or lost), and easily worked around with the mouse.
   - _Limits:_ Until tried on a real Mac (including with text selected), there remains a small chance that macOS
     Services could intercept Shift+Cmd+A and open a manual-page search instead of focusing the approval card, in which
     case the user would click the card or turn off that Services shortcut until Farhelm changes the binding. This limit
     is avoidable (by running a live Mac check or choosing a different shortcut now), and is considered small given the
     non-destructive failure mode and how Farhelm handles keys and menus.
3. **Anything else needed after these approval-card and keyboard-focus changes — confident:** Schedule a follow-up for
   two verified issues: (a) on a Mac, once keyboard focus is on an approval card, let Tab and Shift+Tab move across the
   card's buttons and the headers that switch between waiting requests regardless of macOS's Keyboard navigation system
   setting; and (b) mark immediate work-discarding buttons—kept-recording **Discard** (on both the recording bar and
   in-window banners for kept recordings) and unsaved-changes **Discard** prompts—as destructive so safe focus return
   from an approval card skips them too, instead of relying only on red button styling. Leaving these unfixed was turned
   down unanimously because default Mac Tab leaves the new Shift+Cmd+A approval flow unusable without Option-Tab or a
   system setting change, and returning focus to a **Discard** button that is not styled red can immediately wipe out
   unsent speech or unsaved edits on a stray Enter. The restart-card wording and Add host refusal-message fixes need no
   follow-up, and website documentation updates are already scheduled separately.
   - _Limits:_ Tab inside approval cards will move across buttons even when macOS's Keyboard navigation setting is off,
     differing from ordinary Mac forms (avoidable only by leaving Mac approval cards unnavigable with plain Tab, and
     small—intentional and matching destructive confirmation dialogs). Returning from an approval card after focusing a
     **Discard** button will require selecting **Discard** again (necessary tradeoff of the protection, small). Pressing
     the shortcut when no approval is waiting does nothing visible (avoidable by showing a message, which would be
     noise, so small). Other consequential buttons that are not styled red (such as starting a paid cloud sandbox) were
     not swept here and may deserve a quick look separately (avoidable, small). The website's Keyboard shortcuts and
     Approving requests guide pages will lag until the next documentation update, though the app already shows the
     shortcut on each card and in Keyboard shortcuts (avoidable, small).

## Why

1. **Uniform safe focus return for card-opened dialogs (Q3):** Users cannot guess why opening the SSH tunnel warning
   from a keyboard-focused approval card returns safely to **Cancel** over a **Delete** confirmation while
   mouse-clicking **Tunnel and open** on the same card leaves a trap that drops a stray Enter onto **Delete**. In
   `crates/gui/farhelm-gui/src/layers.rs`, `layers::open` sets
   `opener_on_card = stack.read(cx).focus_in_region(window, cx)`, so a mouse click leaves `opener` on **Delete** with
   `opener_on_card = false`, and `layers::opened_from_approval_card` (`approvals/tunnel.rs`, `hosts/add.rs`,
   `hosts/setup.rs`) clears `layer.parent` without changing `opener_on_card`, causing `focus::return_to` to bypass
   `return_from_card` and return focus straight to **Delete**. Crucially, pressing **Allow** on the tunnel consent
   warning runs an asynchronous `save_consent` RPC (`terminal/tunnels.rs`) that closes the warning asynchronously via
   `layers::close` rather than a `Subject` expiry—so an expiry-only exception (Options B or D) would still leave that
   async-**Allow** close path and a double-tapped Enter on **Cancel** exposed. Meanwhile, modal veils (`R-1Q5TH`) and
   `layers::focus_layer_open` prevent any non-card dialog from opening over a confirmation dialog today, so Option D
   adds broader closing-cause machinery for no current non-card case while still missing async **Allow**. Routing all
   closes of `opened_from_approval_card` dialogs through `return_from_card` (Option C) reuses the existing tag and
   safe-return path, keeps harmless prior controls intact, skips destructive controls uniformly, and aligns `R-DK175`'s
   exception with `R-EN4P4`.
2. **Accepting the source check for `Shift+Cmd+A` (Q4):** The maintainer chose `Shift+Cmd+A` during planning after being
   told about macOS's built-in Services shortcut, so changing it now (Option C) would reverse a settled choice without
   evidence of an actual clash. In source, `crates/gui/farhelm-gui/src/actions.rs` binds `cmd-shift-a` on focused
   elements (which GPUI dispatches before the menu bar) and `crates/gui/farhelm-gui/src/desktop/menu.rs` installs only
   Window and Edit menus with no Services submenu. Under `product-council/PRINCIPLES.md` #15, dedicated manual checks
   are reserved for extraordinarily risky changes; a Services clash here cannot lose data or grant an unintended
   approval, is immediately obvious on first Mac use, and leaves the mouse available.
3. **Default-Mac `Tab` in approval cards and neutral-styled Discard buttons (Q5):** The three landed commits (`#6815`,
   `#6824`, `#6833`) otherwise delivered accurate Restart headings, self-clearing Add host refusal lines, IME-safe
   shortcut capture, raised tunnel-warning protection, and safe focus return. However, two verified gaps undercut the
   new workflow in practice:
   - **Default-Mac `Tab`:** In `crates/gui/farhelm-gui/src/focus.rs` (lines 87–95, 156–162),
     `TabReach::TextFieldsAndPopups` (used when macOS's Keyboard navigation setting is off, the macOS default) skips all
     buttons (`is_button`) on plain `Tab`. Because approval cards contain only buttons (**Copy ID**, **Allow**,
     **Deny**, waiting headers), pressing `Shift+Cmd+A` lands on **Copy ID** and then `Tab` either stalls (over a
     dialog) or jumps off the card, forcing `Option-Tab` (which the card never mentions) or a system preference change.
     Letting `walk` include buttons inside the approval region takes a few lines and matches the maintainer's 2026-12-26
     decision allowing `Tab` to traverse destructive confirmation dialogs on a Mac.
   - **Neutral-styled Discard controls:** In `crates/gui/farhelm-gui/src/focus.rs` (lines 694, 1426, 1434) and
     `components/button.rs`, `destructive` is derived purely from `Tier::Danger*` visual styling. As a result,
     kept-recording **Discard** (`voice/overlay.rs`, `voice/notice.rs`, which permanently deletes speech without
     confirmation) and Settings/unsaved-changes **Discard** have `destructive: false` and are not skipped by safe focus
     return. Adding an explicit `.destructive()` opt-in on `Button` (keeping danger tiers destructive by default and
     revisiting the Settings exception in `R-XY93X`) fixes the modeling flaw cheaply and guards against irreversible
     loss of user work.

## Where the members differed

- **Q3 (confident, 3–0 for Option C):** All three rejected Option A in round 1, splitting between Option C (A unsure, C
  confident: apply safe focus return to all closes of dialogs opened from an approval card, noting the async
  `save_consent` **Allow** close path) and Option D (B confident: guard automatic subject-driven overlay closure
  generally across the app while preserving ordinary return on deliberate dismissal). In round 2, A became confident in
  Option C and B moved from Option D to Option C (confident) after confirming that pressing **Allow** keeps the warning
  open until the async consent save finishes—a transition an expiry-only rule would miss—and finding no current non-card
  overlay that opens over a destructive confirmation. The best argument against Option C is that it narrows `R-DK175`
  even after a deliberate **Cancel** or Escape on a card-opened warning over **Delete**, requiring one extra Tab press
  or click to re-select **Delete**.
- **Q4 (confident, 3–0 for Option A):** All three members agreed confidently in round 1 to accept the source-based check
  and leave verification to ordinary Mac use (Option A).
- **Q5 (confident, 3–0 for Option B):** In round 1, A and C chose Option A (confident: nothing else needed beyond Q3 and
  Q4), while B chose Option B (confident), identifying both the default-Mac `Tab` skip on approval-card buttons in
  `focus.rs` and the neutral-styled **Discard** controls (`voice/overlay.rs`, `voice/notice.rs`, and Settings) lacking
  `destructive: true`. In round 2, after the chair verified both code paths, A and C both moved to Option B (confident)
  for a unanimous recommendation to schedule a follow-up covering both issues. The best argument against the **Discard**
  part of Option B is that the Settings **Discard** exception is currently accepted in `CONTRACT/keyboard-focus.md` and
  requires focus to sit on **Discard** before jumping to an approval card, though all three agreed the fix is small and
  prevents permanent loss of speech or edits.

## Members' answers

### Q3: A, first answer

#### As the user

I'm being asked whether to delete a session, with Delete focused as usual. An agent's request appears, I click Tunnel
and open, and a security warning opens with Cancel focused. I decide against it and press Enter. If the request expired
just before that, my Enter deletes a session. This is rare, but I'd be furious, because I pressed Enter on Cancel.

#### Decision

When a warning or dialog opened from an approval card closes over another question or menu, focus should never land on a
destructive button. It returns to where it was if that is harmless, and otherwise to Cancel. This applies whether I used
the mouse or keyboard, and however the warning closed.

#### Why

Users can't guess why the keyboard route is safe and the mouse route isn't. Farhelm already promises that focus leaving
the cards never lands on a destructive control, and this extends that promise to the mouse.

I prefer C to B because expiry isn't the only risky close. After Allow, the warning stays up until the choice is saved,
so a second Enter can arrive just as it closes. A double tap on Cancel has the same problem. B would leave both.

C also needs no distinction between kinds of closing. It covers the Add host dialog an agent's request opens, which also
closes by itself. I found no case that needs D's wider rule.

#### What the user would still run into

After deliberately cancelling the warning, the user must choose Delete again. Nothing fundamental requires this, and B
would avoid it. It costs one key or click in a rare situation, and the mistake it allows is harmless.

#### Doubts

This changes a focus rule the maintainer confirmed. B departs from it less, and a sensible person could prefer that.
Leaving it alone (A) is the one choice I'd reject.

Option: C Confidence: unsure Limits: small

### Q3: A, final answer

#### As the user

I'm being asked whether to delete a session, with Delete focused. I click Tunnel and open on an agent's request, and a
warning appears. I press Enter on Cancel just as the request expires, or press Enter again after Allow because nothing
seemed to happen. The warning is gone, and my Enter deletes the session. I never meant to answer that question.

#### Decision

When a warning or dialog opened from an approval card closes over another question or menu, focus never lands on a
destructive button. It returns to where it was if that is harmless, and otherwise to Cancel. This applies to mouse and
keyboard, and however the warning closed.

#### Why

The user can't tell why the keyboard route is safe and the mouse route isn't. Farhelm already promises that focus
leaving the cards avoids destructive buttons, and this makes that true for the mouse.

It also covers Allow, where the warning closes only once the choice is saved. A rule limited to expired requests would
miss that.

Farhelm already marks every dialog opened from a card, so the change is contained. It needs no new distinction between
kinds of closing.

#### What the user would still run into

After deliberately cancelling the warning, the user must choose Delete again. Nothing fundamental requires that.
Preserving Delete after a deliberate Cancel would remove it, but a double-tapped Enter could then delete the session. It
costs one key or click in a rare situation.

#### Doubts

This narrows a focus rule the maintainer confirmed, even for a deliberate Cancel. That part is a judgment call.

#### What changed

I'm now confident. B's best argument is that the same hazard could exist beyond approval cards. I found no such case
today, and neither did C. D as described would also miss the delayed close after Allow. If another kind of dialog ever
opens over a destructive question, it should get the same treatment.

Option: C Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I have a session deletion waiting for confirmation when an agent asks to open a tunnel. I click the request, read the
warning and reach for Enter to cancel it. The warning disappears just before I press the key, and my session is deleted.

I would find that inexplicable. I was trying to decline an unrelated action.

#### Decision

Whenever a dialog or warning disappears automatically because its subject has gone away, return focus to a harmless
control in the underlying confirmation. Preserve ordinary focus return when I deliberately close the upper dialog
myself.

#### Why

The important distinction is whether I caused the transition. When I close a warning myself, I have reason to expect the
previous dialog back. An expiry can happen halfway through my response.

That distinction applies equally to a warning opened by mouse or keyboard and to other dialogs that disappear
independently of me. Restricting the fix to approval cards would leave the same hazard elsewhere.

The existing focus machinery already knows how to find Cancel and skip destructive controls. The additional work is
distinguishing automatic closure from explicit closure, which currently share a path. That is worth doing for a rule
that protects against unintended deletion throughout the app.

Keep deliberate Delete followed by Enter working as before.

#### What the user would still run into

If I was ready to delete the session when the interruption happened, I may have to select Delete again. Preserving that
selection would expose the very Enter mistake this decision prevents. An Enter already on its way may cancel the
underlying confirmation, requiring me to reopen it.

#### Doubts

The broader rule needs care around nested dialogs and explicit actions that finish asynchronously. The reason for
closing should determine whether the exception applies.

Option: D Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I have a Delete confirmation open when an agent asks to open a tunnel. I click the request and get a warning. I might
decline it, or approve it and wait for the warning to disappear.

Either way, I've turned my attention to the tunnel. I don't expect my next Enter to delete a session underneath it.

#### Decision

Whenever a dialog or warning opened from an approval card closes over another dialog or menu, return focus to the
previous harmless control, or to Cancel or another safe control. Apply this regardless of how I opened or closed it.

#### Why

The interruption itself makes returning directly to Delete unsafe. Whether I dismissed the warning, the request expired,
or Farhelm finished saving my answer shouldn't determine whether my session survives another Enter.

The existing approval-card opening path identifies the relevant dialogs. Extending safe return there covers both mouse
and keyboard use without having to distinguish all the different reasons a warning might close.

This is a justified exception to the general focus-return rule. Ordinary Delete followed immediately by Enter remains
unchanged.

#### What the user would still run into

After deliberately dismissing a warning, I might need to select Delete again. Preserving the old selection on deliberate
dismissal would remove that extra step but restore the risk from a second Enter. The extra step only arises when I
interrupted a destructive confirmation to handle another request.

#### Doubts

I would reconsider a broader rule if another kind of overlay demonstrated the same hazard.

#### What changed

A and C identified a decisive omission in my earlier recommendation. I checked that Allow keeps the warning open until
the asynchronous consent save succeeds. My proposed expiry rule would miss that transition. C covers both paths with a
simpler rule, and I found no concrete reason to combine it with D.

Option: C Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I have a Delete confirmation dialog open with Delete focused. An agent approval card asking to open an SSH tunnel sits
above it. I click Tunnel and open with my mouse, and the tunnel consent warning opens on top with its Cancel button
focused. I decide to decline and press Enter for Cancel—or I press Allow and wait while consent saves. Right then the
request expires (or the save finishes), the warning closes on its own, focus jumps straight back to Delete underneath,
and my Enter deletes my session. Doing the exact same thing from the keyboard already sends focus safely to Cancel;
having mouse clicks open a hidden deletion trap would feel broken.

#### Decision

Treat every dialog or warning opened from an approval card the same whether opened by mouse or keyboard: when it closes
over an open confirmation dialog or menu, return focus to a harmless prior control or fall back to Cancel instead of a
destructive button like Delete.

#### Why

Accidental deletion is irreversible harm, and keyboard vs. mouse opening on an approval card should not produce opposite
safety outcomes. Crucially, Options B and D both miss a second asynchronous race: pressing Allow on the tunnel warning
starts an async `save_consent` RPC (`terminal/tunnels.rs`), and when it succeeds the warning closes asynchronously via
`layers::close`—not a `Subject` expiry—so focus would still snap back to Delete under B or D. Meanwhile, modal veils and
`layers::focus_layer_open` prevent any non-card dialog from opening over a confirmation dialog today, so Option D adds
broader machinery for no current non-card cases while still missing async Allow. Option C is simplest and fixes the
cause: `layers::opened_from_approval_card` already marks every card-opened dialog (`approvals/tunnel.rs`,
`hosts/add.rs`, `hosts/setup.rs`). Routing their closes through the existing `return_from_card` safe-return rule keeps
harmless prior controls intact, skips destructive controls uniformly, and keeps `R-DK175`'s exception aligned with
`R-EN4P4`.

#### What the user would still run into

- If I had Delete focused, clicked Tunnel and open, deliberately pressed Cancel or Escape on the warning, and still
  wanted to delete by keyboard, focus is now on Cancel, requiring Tab then Enter (or a click). After detouring into an
  unrelated approval warning, requiring one deliberate move back to Delete is safer than blind Enter, and small.

#### Doubts

This narrows `R-DK175` slightly even on deliberate Cancel or Escape of a card-opened warning over Delete; someone
prioritizing strict `R-DK175` fidelity on deliberate dismiss might prefer Option B, though at the cost of leaving the
async Allow close exposed.

Option: C Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I have a Delete confirmation dialog open with Delete focused. An agent approval card asking to open an SSH tunnel sits
above it. I click Tunnel and open with my mouse, and the tunnel consent warning opens on top with its Cancel button
focused. I go to press Enter on Cancel—or I press Allow and wait while consent saves. Right then the request expires (or
the save finishes), the warning vanishes on its own, focus jumps straight back to Delete underneath, and my Enter
deletes my session. Doing the exact same thing from the keyboard already sends focus safely to Cancel; mouse clicks
shouldn't open a hidden deletion trap.

#### Decision

Treat every dialog or warning opened from an approval card the same whether opened by mouse or keyboard: whenever it
closes over an open confirmation dialog or menu, return focus to a harmless prior control or fall back to Cancel instead
of a destructive button like Delete.

#### Why

Option D leaves a real race open: pressing **Allow** on the tunnel consent warning runs an asynchronous `save_consent`
RPC (`terminal/tunnels.rs`), and when it succeeds the warning closes asynchronously via `layers::close`—not a `Subject`
expiry—so focus would still snap back to Delete under Option D (or B). Option D also leaves mouse vs. keyboard
approval-card detours inconsistent on Escape/Cancel, whereas once you detour from Delete into an unrelated approval
warning, landing on Cancel (matching the keyboard path) is safer than blind Enter and costs at most one Tab press.

Meanwhile, modal veils (`R-1Q5TH`) and `layers::focus_layer_open` prevent any non-card dialog from opening over a
confirmation dialog today, so Option C already covers every reachable case while staying minimal by reusing
`layers::opened_from_approval_card` (`approvals/tunnel.rs`, `hosts/add.rs`, `hosts/setup.rs`) and `return_from_card`.

#### What the user would still run into

- After clicking Tunnel and open over a Delete confirmation and deliberately dismissing the warning with Cancel or
  Escape, confirming Delete by keyboard now takes moving back from Cancel to Delete (Tab then Enter). This is small and
  safer after a detour.
- If a future feature ever allows non-card overlays over destructive confirmations, automatic subject closures there
  would need the same safe-return rule; today modal veils prevent that.

#### Doubts

This narrows `R-DK175` even on deliberate Cancel/Escape of a card-opened warning over Delete; a maintainer who strictly
wants deliberate Escape to return to Delete could combine automatic-expiry and async-Allow guarding instead, at extra
complexity.

#### What changed

Held Option C, `confident`, `Limits: small`. Member B's distinction between automatic and deliberate closes is
principled in the abstract, but fails on the verified async-Allow close path in `terminal/tunnels.rs`, leaves mouse and
keyboard approval-card behavior mismatched, and adds broader machinery for non-card overlays that modal veils prevent
today.

Option: C Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

An approval appears while I'm typing in a terminal on my Mac. I press Shift+Cmd+A and expect to land on the card. If
macOS took the key, a Terminal window with a manual page search would open. I'd see that at once, find it odd, and click
the card instead. Nothing would be approved or lost.

#### Decision

Keep Shift+Cmd+A and don't schedule a Mac check. Reconsider only if someone actually sees macOS take the key.

#### Why

If this went wrong it would be obvious and harmless, and the mouse would still work. The council's principles reserve
manual tests for extraordinarily risky changes, and this isn't one.

The source supports the expectation. On a Mac, Farhelm's window offers a Command shortcut to its own bindings first and
reports it as handled, so macOS has no reason to look further. Farhelm also installs no Services menu. Selected text
doesn't change that order.

The maintainer chose this shortcut after being told about the Services clash. Changing it now would undo that choice
without evidence of a problem.

#### What the user would still run into

None expected. If macOS did take the key, the user could click the card, or turn off that Services shortcut in System
Settings.

#### Doubts

Nobody has pressed the keys on a real Mac. Other Mac apps are known to clash with this Services shortcut, so the concern
is reasonable. Farhelm's key handling is why I expect a different result.

Option: A Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I see Shift+Cmd+A on an approval card and press it while working in a terminal. I expect the card to receive the
keyboard immediately, including when I have text selected.

If Terminal opened a manual-page search instead, I would be surprised and annoyed. I could still answer the request with
the mouse, and I wouldn't have authorized anything accidentally.

#### Decision

Keep Shift+Cmd+A and accept the source-based assessment. Revisit the shortcut if ordinary Mac use reveals an actual
conflict.

#### Why

The shortcut is discoverable, memorable and already chosen with knowledge of the potential conflict. Changing it now
would trade a speculative problem for another shortcut that users have to learn and that could have conflicts of its
own.

The Mac event handler gives Farhelm an opportunity to consume the key equivalent, the application owns the binding, and
its menus contain no Services submenu. That is meaningful evidence in favor of the shortcut working.

A dedicated manual check would provide additional evidence, but the plausible failure is visible and recoverable. It
doesn't justify an exceptional testing exercise. The existing automated coverage establishes what Farhelm does once it
receives the shortcut.

#### What the user would still run into

If macOS intercepts the shortcut in a particular context, users in that context would need another way to reach the
card. A confirmed conflict could warrant changing the binding. I found no evidence that this actually happens.

#### Doubts

The source cannot establish every interaction with macOS Services. My confidence is in accepting that uncertainty given
the consequences.

Option: A Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

On a Mac, I see Shift+Cmd+A shown on a waiting approval card and in Keyboard shortcuts, and press it to reach the card
without touching the mouse. If macOS Services hijacked that shortcut instead—say when text is selected—it would open
Terminal's man-page search instead of focusing the card. I would notice on the first try, click the card instead, and
report it; no work would be lost and nothing would be approved by mistake.

#### Decision

Accept the source-based check and leave verifying Shift+Cmd+A to ordinary Mac use, changing the shortcut only if macOS
Services actually intercepts it in practice.

#### Why

During planning, the maintainer explicitly chose Shift+Cmd+A after being told about the built-in macOS Services
shortcut, so changing the chord now (Option C) would reverse a settled decision without evidence of a real conflict.
From source, Farhelm binds `cmd-shift-a` in `actions.rs` on focused elements (which GPUI dispatches before the menu bar)
and `desktop/menu.rs` installs only Window and Edit menus with no Services submenu. Under Principle 15, dedicated manual
verification passes are reserved for extraordinarily risky changes with no automated coverage. A shortcut conflict here
cannot lose data, weaken security, or grant an unintended approval; it is immediately visible on first Mac use and easy
to rebind later if needed.

#### What the user would still run into

- On a Mac where macOS Services does claim Shift+Cmd+A first (for example if that Service is enabled and AppKit
  intercepts the chord when text is selected), pressing Shift+Cmd+A would trigger the Service instead of focusing the
  approval card until the user disables the Service or Farhelm changes the binding. Running a live Mac check (Option B)
  or choosing another chord (Option C) would remove that uncertainty; given the menu setup, focused binding dispatch,
  and non-destructive failure mode, this is small.

#### Doubts

GPUI's macOS event dispatch for `Shift+Cmd+A` with selected text was not observed live on a Mac; if AppKit Services ever
preempts it despite the lack of a Services menu, a Mac user will discover it first.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

Several agents ask for approval while I'm typing. I press the shortcut, read the card, answer it, land on the next one,
and press Escape to return to my work. The shortcut is shown on the card, so I can discover it. A stray Enter only
copies an ID. That is what I'd want.

#### Decision

Nothing else is needed beyond Q3 and Q4.

#### Why

I read the report and the main code for the shortcut, moving between cards, and returning focus:

- New requests still don't take focus.
- Mouse answers don't pull the keyboard to another card.
- The shortcut can't reach behind the tunnel warning.
- Leaving the cards avoids destructive buttons on the main page too, not only in dialogs.

The clearer Restart wording and the self-clearing Add host messages fix real confusion and need no follow-up.

The website doesn't mention the shortcut yet. That belongs to the next docs refresh, and the card and the Keyboard
shortcuts list already show it. The overlap with the queued plan about Escape in menus is a merge reminder for whoever
lands it.

#### What the user would still run into

- Pressing the shortcut when nothing is waiting does nothing visible. No card is on screen, so I doubt anyone would be
  bothered. A message could be added, but it would be noise.
- Until the docs refresh, the website lacks the shortcut. Few people would notice, since the app shows it.

#### Doubts

I read the main code paths, not every line or test of the three changes.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I'm on a Mac with the usual settings. An approval appears, I press the advertised shortcut and land on Copy ID. I press
Tab to reach Deny or Allow, and Tab skips them. With no dialog open, it can even take me off the card to a text field
elsewhere. The shortcut got me to the request but not to an answer, so I reach for the mouse.

#### Decision

Once the keyboard is on an approval card, let Tab and Shift+Tab reach its buttons and the other waiting requests,
whatever the Mac's keyboard setting. In the same follow-up, make focus returning from a card avoid Discard for
recordings and unsaved changes, as it already avoids Delete.

#### Why

The Tab problem is the main reason. It affects default Mac settings every time and undercuts the purpose of the
shortcut. Option-Tab works, but the card doesn't say so.

The maintainer has just decided that Tab should move between buttons in destructive questions on a Mac. That fix is
still pending, covers the same behavior and doesn't mention cards, so the two belong together.

The Discard case is much rarer. The user must have left focus on Discard, moved to a card, and pressed Enter just as the
request ended. But it permanently loses their words, and marking those buttons is simple. Today the protection depends
on a button's color, not on what it does.

#### What the user would still run into

- After visiting a card, someone who had chosen Discard must choose it again. That is the cost of the protection, and
  small.
- Tab on cards will differ from Mac forms that follow the system setting. It's visible and helpful there.
- The website lacks the shortcut until the next docs refresh. The app shows it.

#### Doubts

The Tab behavior was read from source, not tried on a Mac. The written rules currently allow focus to return to Discard
in Settings, so that part changes an accepted exception.

#### What changed

B is right, and I missed the Tab problem. I had checked that the shortcut reaches the card, not that a Mac user could
then answer. The Discard case alone would have been marginal. It's worth including because the fix is small and the loss
is permanent.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I'm deciding whether to discard an unsent recording when an approval arrives. I switch to the request with the shortcut.
It expires as I press Enter, and my recording disappears permanently.

There is also a more everyday frustration on a Mac. I use the advertised shortcut, land on Copy ID, then press Tab to
reach Deny. With the default keyboard settings, Tab skips the answer buttons.

#### Decision

Make safe focus return depend on what a control does, including discarding recordings or unsaved edits. On a Mac, let
Tab and Shift+Tab reach approval answers and waiting requests once the keyboard is on a card, regardless of the system’s
Keyboard navigation setting.

#### Why

The new protection identifies destructive controls by their visual styling. The recording bar’s Discard is neutral, its
notice uses ordinary banner styling, and Settings’ unsaved-changes Discard uses another ordinary style. All can throw
away user work immediately.

The written rules explicitly accept the Settings example. I would reconsider that boundary. Give controls a way to
declare that returning focus to them is unsafe independently of appearance, retaining the existing danger styling as a
default.

The Mac shortcut also exposes a mismatch between reaching a card and working through it. The focus coordinator still
skips buttons when Keyboard navigation is off. The maintainer’s recent decision to let Tab traverse destructive
questions supports a similarly targeted exception here.

#### What the user would still run into

Returning from an approval can require deliberately selecting Discard again. Tab inside approvals would differ from
ordinary Mac forms. Both are modest costs for making the keyboard flow predictable. Escape should remain the way back
over an open dialog.

#### Doubts

The exact boundary for other consequential actions, particularly paid launches, deserves a deliberate review. The
recording and draft examples already justify the change.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I have Discard selected on an unsent recording when an approval arrives. I use the shortcut to inspect it. The request
expires just as I press Enter, and my recording disappears permanently.

On a Mac with default settings, I can also reach Copy ID with the advertised shortcut only to find that Tab skips the
answers. I would wonder how to finish the job from the keyboard.

#### Decision

Schedule both follow-ups. Protect against returning focus to controls that discard user work, regardless of their
appearance, and let Tab and Shift+Tab reach approval answers and waiting requests on a default Mac once focus is on a
card.

#### Why

The current protection identifies destructive buttons through their visual styling. Recording Discard, its notice
equivalent and Settings’ Discard can all destroy work without qualifying. Give controls a way to declare this
consequence independently of their appearance. The explicit exception for Settings deserves reconsideration.

The Mac shortcut solves getting onto the card. Answering it still requires knowing about Option-Tab or changing a system
preference. The maintainer already accepted an exception to the Mac Tab convention for destructive questions. Approval
cards merit their own targeted exception because keyboard use is the feature's purpose.

#### What the user would still run into

Returning from an approval may require selecting Discard again. Ordinary Mac forms would retain their usual Tab
behavior. Making every form behave identically would require a wider change to keyboard navigation, which these cases
don't justify.

#### Doubts

Other actions that incur charges or grant permissions may also warrant protection. The identified Discard controls are
sufficient reason to proceed.

#### What changed

A and C establish that the planned behavior was implemented. The verified exceptions show why that behavior falls short
in ordinary use. I retain both recommendations.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

With these three changes, Restart approval cards tell the truth when a fresh conversation is possible, stale Add host
refusal lines clear automatically once the blocking dialog or host change ends (even on failure), Shift+Cmd+A /
Ctrl+Shift+A jumps straight to Copy ID from terminals, editors, and open dialogs without closing dialogs, losing drafts,
breaking IME composition, or reaching behind a raised SSH tunnel warning, Tab stays inside the cards over a dialog,
keyboard answers advance smoothly across waiting cards, and Escape returns safely without dropping focus onto Delete.

#### Decision

Nothing else needs to happen beyond Q3 and Q4.

#### Why

The three landed commits (`#6815`, `#6824`, `#6833`) fulfill the planned behavior cleanly and are backed by targeted
automated tests covering `restart_can_start_fresh` consistency, clearing host-change refusals even on failed probes
without store pushes, IME composition guards in both `TextInput` (`capture_action`) and terminal/direct-agent surfaces
(`surface_is_composing`), raised tunnel-warning protection (`above_approval_region_open`), Tab trapping, Escape repeat
guards, and safe focus return. The remaining noted items need no action here: stale website pages belong to the next
dedicated docs refresh per `website/AGENTS.md`, and the `R-B6QNX` co-edit note with
`menu-escape-focus-and-waiting-forms` is internal landing coordination rather than a user-facing gap.

#### What the user would still run into

- The website's keyboard-shortcuts and approving-requests pages will not mention the new shortcut until the next docs
  refresh. The shortcut is already visible on every approval card and in the in-app Keyboard shortcuts dialog, so this
  is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

On a Mac with default system settings, I see Shift+Cmd+A advertised on a waiting approval card. I press it and focus
lands on Copy ID. Then I press Tab to reach Allow or Deny—and Tab either refuses to move at all (over a dialog) or jumps
straight out of the approval card onto the page. The headline keyboard approval workflow is broken out of the box on a
default Mac.

Separately, if I had keyboard focus on a kept voice recording's Discard button (which permanently deletes minutes of
speech without confirmation) or on Discard in an unsaved-changes prompt, then switched to an approval card and it
expired as I pressed Enter, focus returns straight to Discard and wipes my work because Discard isn't styled red.

#### Decision

Schedule a follow-up for both issues: (1) on a Mac, let Tab and Shift+Tab move across approval-card buttons and waiting
request headers once focus is on an approval card, regardless of the system's Keyboard navigation setting; and (2) mark
immediate work-discarding buttons—kept-recording Discard (bar and notice) and unsaved-changes Discard prompts—as
destructive so safe focus return from an approval card skips them too.

#### Why

Both facts Member B raised are real and directly affect everyday users:

1. **Default Mac `Tab` in approval cards:** Verified in `focus.rs::walk`: under macOS's default
   `TabReach::TextFieldsAndPopups`, plain `Tab` skips every button (`is_button`). Since approval cards hold buttons
   (Copy ID, Allow, Deny, waiting headers), `Shift+Cmd+A` followed by `Tab` cannot reach the answers at all. Letting
   `walk` include buttons inside the approval region matches the maintainer's 2026-12-26 decision for Tab in
   confirmation dialogs and fixes a broken default-Mac workflow in a few lines.
2. **Neutral-styled Discard controls:** Every `Button` is a tab stop (`components/button.rs:1071`), and `track_button`
   derives `destructive` purely from `Tier::Danger*`. Kept-recording Discard (`voice/overlay.rs`, `voice/notice.rs`)
   deletes speech permanently with no confirmation, and Settings/editor Discard drops unsaved edits. Adding an explicit
   `.destructive()` opt-in on `Button` (keeping danger tiers destructive by default, updating `R-XY93X`) fixes the root
   modeling flaw cheaply.

#### What the user would still run into

- Tab behavior inside approval cards will differ slightly from ordinary Mac forms when Keyboard navigation is off, and
  returning from a card after focusing Discard requires re-selecting Discard. Both are small, intentional tradeoffs.
- Website docs lag until the next docs refresh (small).

#### Doubts

Other consequential neutral buttons (such as paid launches) may deserve a quick sweep later, though Discard of speech
and unsaved edits are the clear irreversible-loss cases.

#### What changed

Changed from Option A to Option B (`confident`, `Limits: small`). I had missed both issues; verifying `focus.rs::walk`
and `components/button.rs` confirmed that default-Mac `Tab` breaks the new `Shift+Cmd+A` flow completely and that
neutral Discard buttons bypass safe focus return despite permanently deleting speech or unsaved edits.

Option: B Confidence: confident Limits: small
