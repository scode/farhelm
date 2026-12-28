# What should a Mac show when it can’t yet route a chat link?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of direct-agent-web-labels
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-28

## The question

What should a Mac show when it can’t yet route a chat link?

## As the user

Right-click a localhost link after a tunnel lookup fails. You see Copy link alone. The menu doesn’t say why, and the
first right-click may not retry.

## Decision

**Change — retry the failed tunnel check on right-click (confident).** Today a prior failure can suppress the next
check. Start one immediately on right-click unless one is already running. Repeated failures still block opening because
the destination machine is unknown.

**Change — explain the copy-only menu (confident).** When Farhelm can’t yet tell which machine localhost means, say why
Open and Tunnel are missing and ask you to reopen after the check. This extra gesture keeps commands from shifting under
your pointer.

**Leave as landed — no follow-up (confident).** Keep hover to preview and early clicks to reveal. A rare drag can still
need a second try, and an oversized address may allow copying alone. A separate viewer would add little. Linux still
opens localhost locally, with tunneling tracked separately.

## Why

Copy stays available immediately. A retry makes reopening useful after a failure. Existing guide corrections fit the
routine refresh.

## Where the members differed

A initially wanted no change, B an explanation and C a retry. All three ‘other’ answers now request both. B also agreed
the guide needs no separate task.

## Members' answers

### Q5: A, first answer

#### As the user

On my Mac, I right-click a localhost link in a remote session just after Farhelm failed to load its tunnels. The menu
shows the address and only Copy link. I already see an error about the tunnels, so I close the menu and try again. I'd
barely remember it.

#### Decision

Leave it. A menu that is already open shouldn't change under my hand.

#### Why

Pointing at the link normally starts the check before I right-click, so this mostly needs a failed check first. Nothing
wrong opens and nothing is lost.

The link design deliberately keeps this menu as it opened, so an arrow key or Enter never lands on something that just
appeared. Option B would reverse that choice, which is reserved for the maintainer, and would add timing rules for keys
and clicks. That is too much machinery for a rare, harmless case.

#### What the user would still run into

- I may have to reopen the menu, possibly more than once, because the retry starts only after the failed attempt is
  cleared. Nothing fundamental requires this. Removing it means updating the open menu or retrying earlier. A typical
  user would rarely see it.
- The menu doesn't say why the other commands are missing. One line of text would fix that. The tunnel error usually
  explains it, so I wouldn't plan it separately.

#### Doubts

If tunnel checks are often slow or fail on real remote hosts, this would show up more. There is no data on that.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I right-click a localhost link and see only Copy link. I can't tell whether tunneling is impossible or I should try
again. I don't want commands appearing under my hand.

#### Decision

Keep the open menu fixed and do both small fixes. Right-clicking after a failed check starts a new one immediately, and
the menu says Farhelm doesn't yet know where the link opens, so reopen it to check again.

#### Why

Each fix needs the other. "Reopen to check again" is only reliable if the right-click really started a check. Today it
doesn't after a failure, because the old request still counts as made. That is about one line plus a test.

The explanation is one fixed line. A plain click in the same state already explains itself, so the menu should too.
Neither fix changes the settled design, because no command is added to an open menu.

#### What the user would still run into

- I still have to reopen the menu once the check finishes. Removing that would mean changing an open menu, which is
  settled. It costs one gesture in a rare case.
- If the check keeps failing, I can only copy the link. That is necessary, because Farhelm doesn't know which machine
  the address means.

#### Doubts

The new line makes the menu slightly taller, so the smallest-window test should include it.

#### What changed

I moved from leaving it alone. C found a real bug that I had noticed only as "possibly more than once". B is right that
the menu gives no reason. I had relied on the tunnel error, but that is missing when the check is merely slow.

Option: other Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I right-click a remote picker link on my Mac because I want to check the address and choose Tunnel and open. The menu
shows just Copy link. I can't tell whether tunnels are unavailable, the link is unsuitable, or I should try again.

I wouldn't expect a new command to appear while I'm already navigating the menu.

#### Decision

Keep the open menu copy-only. When Farhelm hasn't established where the session runs, explain that opening is
unavailable for now and that reopening the menu checks the available commands again.

#### Why

The missing explanation is the problem worth fixing. The menu currently has no host hint when the destination is
unknown. The underlying read can succeed while the menu is open, leaving no explanation for the missing commands.

A short, fixed explanation costs little. It preserves the maintainer's explicit decision that a pending menu stays
copy-only and keeps an early Down followed by Enter from unexpectedly opening a page.

Updating commands live would require another round of handling changed selections, pending keys, pointer presses and
disclosure visibility. That complexity buys little for a menu opened before the first successful host check.

#### What the user would still run into

Someone who opens the menu during the check must dismiss and reopen it to navigate. That costs one extra gesture in a
narrow timing window. Removing it would require changing the settled menu behavior or delaying the entire menu,
including Copy link.

If the host check continues failing, navigation must remain unavailable until Farhelm knows which machine the address
refers to.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I right-click a localhost link after Farhelm fails to load tunnels. I see only Copy link. I want that deliberate action
to try the check again and tell me why opening is unavailable. I don't want commands appearing under my hand.

#### Decision

Fix both the retry and the explanation now. Right-clicking after a failed check should start another check immediately.
Keep that menu copy-only and explain that reopening it after a successful check makes the available opening commands
accessible.

#### Why

The menu currently requests a check, but the tunnel reader remembers the failed request and ignores another until
rearmed. Clearing the hover can rearm it later without actually starting the retry.

Rearm a failed check before requesting it from the menu. Preserve the existing suppression of duplicate requests while a
check is underway. Add a fixed explanation for unknown locality and a regression test covering failure, immediate
right-click, successful retry and reopening.

Both changes are small. Neither requires changing commands in an open menu.

#### What the user would still run into

A menu opened before the answer arrives still requires reopening. Live command changes or delaying the entire menu could
remove that inconvenience, at the cost of more complicated input handling or slower access to Copy link.

Repeated failures necessarily prevent safe navigation while the destination remains unknown.

#### Doubts

None.

#### What changed

C identified the missing retry, which I confirmed. My earlier explanation alone could have directed the user to reopen a
menu when no check was underway. A's preference for stable commands remains sound.

Option: other Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I'm on a Mac in a remote chat session. Loading the session's tunnel list briefly fails, and right after that I
right-click a localhost link expecting to tunnel or open it. Seeing only Copy link briefly while Farhelm rechecks is
fine if reopening the menu a moment later gives me the full actions—I definitely don't want commands to shift under my
cursor or arrow keys while the menu is open. What would frustrate me is right-clicking after a failure and having
nothing even retry until I close, move away, and open the menu twice more.

#### Decision

Keep a pending link menu copy-only rather than adding commands while it is open (honoring the existing design), but fix
a small bug now so right-clicking a localhost link right after a failed tunnel load immediately triggers a retry instead
of waiting until the pointer leaves the link.

#### Why

Mutating commands inside an already-open menu (Option B) adds real complexity and mis-click risk: `WebMenu` would need
re-layout on async arrival (possibly flipping into copy-only warning mode if the wider menu no longer fits), a lockout
timer against accidental arrow/Enter or click activation, and a reserved reversal of
`efforts/direct-agent-experience.md` (`R-99F5K`, `R-47Y29`)—all to save one reopen after a rare failure.

However, checking `open_web_menu` (`view.rs`) against `Tunnels` (`tunnels.rs`) shows a genuine bug: after a failed read,
`tunnels.failed` is `true` while `tunnels.requested` stays `true`, and `open_web_menu` calls `tunnels.request(cx)`
without `tunnels.rearm()`. If the pointer was already on the link (or no non-link frame painted yet), `request(cx)` is a
no-op; `take_menu_press` clears hover so the next paint only rearms without fetching, forcing two reopens instead of
one. Calling `tunnels.rearm()` before `tunnels.request(cx)` (safe no-op while a read is in flight) is a 1-line fix plus
a unit test.

#### What the user would still run into

- Right-clicking a localhost link while the retry check is still in flight still shows only Copy link and requires
  reopening the menu once the check finishes. Nothing fundamental prevents live menu updates with an input guard, so
  this is avoidable, but small because tunnel loading normally completes at session open and one reopen after a
  transient failure is quick and avoids shifting commands under keys or clicks.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

On my Mac, right after Farhelm fails to load a remote session's tunnels, I right-click a localhost link to open or
tunnel it. The menu shows only the address and Copy link, with no explanation of why the open commands are missing—and
right-clicking didn't even start a retry, so closing and reopening it once still shows only Copy link. I don't want
commands shifting under my hand while a menu is open, but I do want the menu to say why opening isn't available yet and
to retry immediately so one reopen works.

#### Decision

Keep the open menu fixed and copy-only while host locality is unknown, as settled, and do **both** small fixes now:
trigger a tunnel retry immediately when right-clicking after a failed load, and show a short fixed line in that
copy-only menu explaining that Farhelm is checking where the session runs and to reopen the menu for open/tunnel
actions.

#### Why

Keeping menu contents fixed honors `efforts/direct-agent-experience.md` and avoids Option B's re-layout and
input-lockout complexity. Doing only one of the two small fixes leaves a real crack:

- **Retry without explanation** leaves a bare Copy-only menu (`Destination::Unknown` returns `None` from
  `Destination::hint` in `tunnels.rs`), so if the tunnel notice was dismissed or a check is simply in flight, the user
  has no idea why Open and Tunnel are missing.
- **Explanation without retry** tells the user to reopen the menu, yet `open_web_menu` (`view.rs`) calls
  `tunnels.request(cx)` without `tunnels.rearm()`. After a failure `failed` and `requested` are both `true`, so
  `request(cx)` is a no-op and `take_menu_press` only triggers `rearm()` on the next paint—meaning the first reopen
  STILL only starts the retry and STILL shows Copy-only!

Calling `tunnels.rearm()` before `tunnels.request(cx)` (a safe no-op while a read is already in flight) plus one fixed
hint line in `web_menu.rs` is ~10 lines plus tests.

#### What the user would still run into

- Right-clicking while the check is still in flight still takes one reopen once the check finishes. Avoidable via live
  menu mutation with an input guard, but small and deliberately avoided so commands never shift under keys or clicks.
- If the host check keeps failing, navigation stays unavailable until locality is known; necessary for safety.

#### Doubts

None.

#### What changed

Held `other`, and expanded it to **both** retry and explanation after Member B highlighted that `Destination::Unknown`
shows no hint in `WebMenu` at all. Member A's Option A didn't persuade me because the missing `rearm()` breaks the
"reopen once" recovery path itself and both fixes together are ~10 lines.

Option: other Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

The agent answers with a link called "Open the picker". I point at it, see where it goes, and click, or Cmd-click to
tunnel. That is what I wanted. If I click too fast, I see the address and click again, which is fine for a link whose
name could mislead me.

#### Decision

No other work for this change.

#### Why

The original complaint is resolved, and landing fixed three real problems with the menu and with selecting text. The
remaining oddities, a rare quick drag and slightly awkward menu wording, are harmless.

The report suggests trying it by hand, including with VoiceOver. I wouldn't schedule that. The behavior has automated
tests, and screen-reader work is deferred.

The Antigravity guide still describes the old click, and the docs refresh covers it. One bit of housekeeping can go with
any later cleanup: `efforts/user-experience-tweaks/named-link-needs-two-clicks.md` describes the problem this change
fixed.

#### What the user would still run into

- Clicking before the address appears only reveals it. That is necessary, because I can't agree to a destination I
  haven't seen.
- On Linux, a remote session's localhost link opens on my own computer without a warning. Nothing fundamental requires
  this. It predates this change, and Linux tunnels are already in the TODO list.
- Links in chat need a mouse. Nothing fundamental requires this either. Terminals have the same limit, and it is already
  recorded for a separate decision.

#### Doubts

The last two could bother Linux and keyboard users. I call them small here only because each is already tracked and this
change made neither worse.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I point at a link's label, see where it goes, and open, tunnel or copy it. That is what I asked for.

#### Decision

No separate work beyond Q5 and the ordinary docs refresh.

#### Why

The outdated Antigravity guide is the only correction needed, and it belongs to the docs refresh. The odd drag and
slightly awkward menu wording don't justify work. New reference screenshots or a manual pass would add little to the
existing automated tests.

#### What the user would still run into

- Clicking before the address appears only reveals it. That is necessary, because I can't agree to a destination I
  haven't seen.
- Someone following the old guide might click to inspect a link and open it instead. Nothing fundamental requires this.
  The refresh fixes it, and the address is on screen before any click can open it.
- Linux opens a remote session's localhost link on my own computer without a warning. Nothing fundamental requires this.
  It is an accepted limit, and Linux tunnels are already on the TODO list.
- A rare quick drag may select nothing. Dragging again works.

#### Doubts

The Linux case could bother Linux users more than "small" suggests. This change didn't cause it, and the fix is already
tracked.

#### What changed

My choice didn't. B's best argument is that the old guide could lead someone to open a single-use link by accident. That
is a good reason to include it in the next refresh, but it isn't separate work.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

An agent gives me a link labelled “Open the picker.” I want to inspect the address without consuming a single-use link,
then open it on the correct machine. Sometimes I just want to copy the address into another application.

If the guide says clicking reveals the address, I might click expecting to inspect it and accidentally visit it instead.

#### Decision

Correct the link instructions at the next documentation refresh and include the same guidance for Codex and Antigravity.
Beyond Q5, leave the desktop interaction as delivered.

#### Why

The Antigravity guide still describes the old click-to-reveal behavior. The distinction between hovering, clicking after
disclosure and clicking before disclosure matters because opening a link can have consequences.

The current desktop checks what was visible at press, preserves the chosen route, and requires a separate menu command.
Existing automated tests cover these interactions, ordinary selection and changing destinations. I see little value in
commissioning separate reference screenshots or further menu wording work.

The documentation correction is small.

#### What the user would still run into

An unusually timed drag can fail to select text if the preview appears beneath a held press and the very next movement
lands on it immediately before release. Dragging again works. Deferring new previews during a held press could remove
this gap, but would change an otherwise useful interaction.

An oversized destination can leave only warned copying available. A larger window or copying the address provides a way
forward.

Linux still opens remote localhost addresses locally without warning. This is an explicitly accepted platform limitation
pending Linux tunnel support. A separate warning could reduce that risk sooner.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I can inspect a picker link without visiting it, open it through the intended route, or copy its complete address.
Clicking before the preview appears gives me a chance to inspect the destination first.

#### Decision

No separate work beyond Q5 and the routine documentation refresh. Keep the current link gestures.

#### Why

The desktop already protects against changed destinations, accidental navigation from early presses and tunnel failures
opening locally. The existing automated coverage exercises those interactions, menu commands and ordinary selection.

The Antigravity guide needs its old gesture description corrected during the normal refresh. Neither the slightly
awkward menu hint nor the absence of a dedicated reference screenshot justifies another task.

#### What the user would still run into

An unusually timed drag onto a newly appearing preview can select nothing. Holding new previews back during a press
could prevent that, but the gesture requires a particular sequence and dragging again works.

Linux users still get local opening without a remote-host warning. A warning could improve that independently of Linux
tunnels, though the current platform limitation is already explicitly accepted.

An oversized destination can leave only warned copying available. A larger window or separate destination viewer could
provide more room.

#### Doubts

None.

#### What changed

My earlier B counted the guide correction as additional work. A and C correctly placed it in the ordinary refresh. I see
no additional implementation task here.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

In Codex and Antigravity chats, I can hover over a link label to see where it actually goes without visiting it, click
to open locally (or Cmd-click a remote localhost link on Mac to tunnel after consent), or right-click to inspect the
address, copy it, or choose how to open it. Clicking before the preview appears safely reveals just that link's address
without opening anything, and dragging across a link still selects text cleanly. That gives me the smooth link flow I
wanted.

#### Decision

No other work is needed beyond Q5's small retry fix.

#### Why

The landed stack covers both primary clicks and the right-click menu with strong rendered-hit, narrow-layout,
drag-selection, consent, and clipboard tests, and the landing monitor already fixed tooltip overlap and drag
interruption. None of the remaining report notes justifies a follow-up:

- Press-wait-flick-release onto an appearing hover preview failing to select is an unusual gesture with an immediate
  retry (dragging again works).
- The Mac menu's hint starting with "Clicking the link in chat" is slightly awkward above menu items, but accurate and
  clear about what Cmd-click refers to.
- Existing components already have golden screenshots, and the Antigravity guide is owned by the next docs refresh.
- Following the council principles, automated tests cover the behavior without a dedicated manual Mac or VoiceOver pass,
  and Linux remote-localhost tunneling is already tracked in `TODO.md`.

#### What the user would still run into

- Flicking onto an appearing link preview in one move after pressing and releasing immediately selects nothing until you
  drag again. Avoidable, small.
- The Mac link menu's tunnel hint begins with "Clicking the link in chat", which reads slightly oddly inside a menu.
  Avoidable, small.
- The Antigravity guide describes the old gesture until the next docs refresh, and Linux still opens remote localhost
  locally until the tracked Linux tunnels item lands. Both avoidable, small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

In Codex and Antigravity chats, I can hover a link label to check its destination without visiting it, click to open
locally (or Cmd-click remote localhost on Mac to tunnel), click early to reveal just that address safely, or right-click
for copy and open actions. Dragging across a link still selects cleanly. That solves the workflow I wanted.

#### Decision

No separate product work is needed beyond Q5. Leave the Antigravity/Codex guide updates to the routine documentation
refresh and retiring the old effort note to normal effort cleanup.

#### Why

Both PRs and the landing fixes cover the interaction with rendered-hit, narrow-layout, drag, consent, and clipboard
tests. Distinguishing separate work from routine maintenance:

- **Routine docs refresh (no separate task):** Updating the Antigravity and Codex guides to replace the old
  click-to-expand wording is owned by the regular docs refresh, which reads `releasing/changelog.d/chat-web-labels.md`,
  `CONTRACT/`, and git history automatically.
- **Routine effort housekeeping (no separate task):** `efforts/user-experience-tweaks/named-link-needs-two-clicks.md` is
  now resolved and can be removed during the next effort cleanup.
- **No manual/screen-reader follow-up:** Per council principles, automated tests cover Mac routing and accessible names
  without scheduling a manual Mac or VoiceOver pass.

#### What the user would still run into

- Guides briefly describe the old click-to-expand gesture until the routine docs refresh; avoidable, small (since
  clicking early still only reveals the address and never opens it).
- The unusual press-wait-flick-release drag quirk and slightly awkward "Clicking the link in chat" Mac menu hint remain;
  avoidable, small.
- Linux remote-localhost tunneling and keyboard-only chat link activation remain tracked separately; avoidable, small
  here since this change made neither worse.

#### Doubts

None.

#### What changed

Held Option A. Member B's Option B didn't persuade me because routine docs refreshes already pick up
`chat-web-labels.md` and the updated contracts without scheduling separate work, and early clicks still reveal rather
than visit an unpreviewed link. Adopted Member A's note on retiring `named-link-needs-two-clicks.md` during routine
effort cleanup.

Option: A Confidence: confident Limits: small

## Maintainer review

The council appears to be proposing a bunch of follow-up work and additional coding complexity for something that seems
exceedingly and insanely rare to ever happen.
