# Picking a YOLO-default agent in New session: must Farhelm show the higher permission mode in view before Enter can launch?

- Outcome: tentative
- Reserved: yes, launching an agent in YOLO mode without showing that mode weakens a permission boundary
- Asked by: triage of trailing-enter-launch-agent-higher-permissions.md, trailing-first-enter-leave-higher-mode.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

On a host with "Start YOLO sessions without asking" enabled, picking an agent whose default permission mode is YOLO
(such as OpenCode or a custom agent) raises permissions automatically from Guarded to YOLO. Two situations let a user
press Enter and start the session without ever seeing YOLO on screen:

- Picking the agent with Space or a mouse click and immediately pressing Enter before the screen redraws launches right
  away, whereas picking with Enter already waits for the updated screen to appear.
- When the window is short, or when enough custom agents are registered that the Permissions row sits below the visible
  scrolling area of New session, picking a YOLO-default agent as your first choice shows no top warning banner (a top
  banner only appears when switching from another agent) and leaves Permissions scrolled out of view. Pressing Enter a
  second time launches without showing YOLO anywhere on screen.

The choices given to the council were:

- fix both by waiting for the updated screen to appear on any automatic permission increase and auto-scrolling the
  Permissions row into view when no top warning banner is shown;
- fix only the Space/click timing gap and accept that Permissions stays scrolled out of view on a first pick;
- accept both behaviors in Farhelm's written rules;
- drop both without changing code or rules.

## As the user

I open New session in a laptop-sized window on a host where I turned off the extra YOLO confirmation question because I
check the launch settings myself. With several custom agents registered, Permissions sits below the fold. I pick
OpenCode with Enter (or pick it with Space and quickly press Enter), see the agent highlighted, and press Enter to
launch. Nothing on screen told me permissions switched from Guarded to YOLO, and my agent is already running without
asking.

## Decision

Recommendation: fix both gaps without scrolling the form away from the chosen agent. Ignore Enter and Launch clicks
until the updated permission mode has appeared on screen after any agent choice that raises permissions (by Space,
click, or Enter), and show a compact permission label beside Launch in the fixed footer when launching would run in YOLO
(or with a custom agent's fixed YOLO setting). Because the council proposed this footer-label approach during the debate
and it was not among the brief's original choices, the triage page added that option—waiting for display on any pick
plus showing a compact permission label beside Launch—after the council answered.

What the user would still run into:

- An Enter pressed before the higher mode appears on screen does nothing, so the user has to press Enter again. This is
  necessary, because the user needs to see the raised mode before confirming it.
- Because the form does not scroll down to the Permissions row, someone who sees the YOLO label beside Launch and wants
  to switch back to Guarded still has to scroll to Permissions (for agents that allow switching). This is avoidable by
  scrolling Permissions into view instead, and small because stepping back is an explicit follow-up once warned, while
  auto-scrolling can push the focused agent button off the top of the window.
- Under the simpler always-shown variant of the footer label, the permission mode appears twice when Permissions is
  already in view. This is avoidable by showing the label only when Permissions is scrolled out of view, and small
  because it is a few accurate words.

The alternatives were turned down for different reasons. Auto-scrolling Permissions into view solves visibility and puts
the Guarded/YOLO control right in front of the user, but in a short window it can scroll the focused agent button out of
sight right as the user decides whether to launch. Fixing only the Space/click timing gap leaves the ordinary
short-window case broken. Accepting or dropping both lets an agent start without asking when the user never saw YOLO on
screen.

## Why

Turning off the host's extra YOLO confirmation means "don't ask again when I can already see YOLO," not "run without
asking when permissions increased out of sight." Both gaps break the maintainer's earlier rules that New must launch
with the permissions visible on screen (2026-12-26) and that scrolled-off warnings do not count as shown (2026-12-28).
Showing a compact label beside Launch works for both keyboard and mouse users, covers custom agents (which show a fixed
YOLO note inside `custom_agent_fields` instead of a selectable Permissions radio row), and keeps the focused agent
button in view.

On the implementation side, the `launch_revision` check already exists in `launcher/view/choices.rs` for `on_enter`;
moving the bump into the selection mutation covers Space, clicks, and Enter uniformly. The action row with Cancel and
Launch already sits in a fixed footer outside the scrolling `launcher-body`, and Farhelm already uses that footer to
display sleeping-host state (`Host: <phase>`), so putting a compact permission label there follows an existing pattern.

## Where the members differed

In Round 1, A and C chose Option A (wait for display on any automatic permission increase, and scroll Permissions into
view when no top warning banner is shown), while B chose `other` (wait for display plus a compact permission label
beside Launch when Permissions is out of view, without scrolling the form).

In Round 2, after checking that the footer stays fixed outside `launcher-body` and already carries sleeping-host state,
A moved to `other`—backing B's compact footer label beside Launch, though A would show it for every YOLO launch to avoid
scroll-visibility tracking whereas B would show it only when no warning banner is shown and Permissions is out of view.
C held Option A, adding that scrolling must also cover custom agents' fixed YOLO row. The script reported no majority
because both A and B wrote `other`; reading their answers shows a 2-to-1 recommendation for waiting for display plus a
compact footer label beside Launch, making the outcome tentative.

The best argument against the footer label is C's case for Option A: conditionally hiding the label when Permissions is
in view adds multi-frame layout feedback, an always-on label crowds a footer that already holds `Host: <phase>` and
repeats information for people who always use YOLO, and scrolling `launcher-permissions-row` into view puts the actual
Guarded/YOLO control directly in front of the user if they want to step back.

## Members' answers

### A, first answer

#### As the user

I open New session, and Permissions says Guarded, or is somewhere further down the form. I pick an agent and press
Enter. If that agent runs without asking, I want to see that first. The realistic case is a laptop-sized window with
several custom agents: Permissions is below the fold, and nothing I can see changes when I pick. Pressing Space and then
Enter before the screen redraws is much less likely.

#### Decision

Fix both. Whenever choosing an agent raises permissions, by key or click, Farhelm brings the new mode into view, and
only an Enter or Launch click made after it has appeared starts the session.

#### Why

I turned off YOLO confirmations on this host, but that doesn't mean I know which agents always use YOLO. The maintainer
has ruled that "New must launch with the permissions the user saw", and agreed that a Replace warning out of view must
be brought into view.

Option B fixes only the split-second case and accepts the one people would really meet. The wait already exists for
Enter on an agent, so Space and clicks can share it. The scroll must also cover the fixed YOLO label that custom agents
show instead of a choice. The host's setting stays respected, with no extra question.

#### What the user would still run into

- In a very short window, scrolling to Permissions can move the agent buttons out of view. This is necessary, because
  the space is limited.
- The form moves a little after such a pick. That is the point of the change.

#### Doubts

I read the code but didn't measure at which window sizes Permissions drops out of view.

Option: A Confidence: confident Limits: necessary

### A, final answer

#### As the user

I open New session in a laptop-sized window and pick OpenCode. Permissions is further down, so all I see is the agent
highlighted and the Launch button. Before I press Enter again, I want to see that this will run without asking. I'd
rather the form stayed still, with my chosen agent in view, so I can carry on or pick another.

#### Decision

After any agent choice that raises permissions, by Space, Enter or click, only an Enter or Launch click made after the
new mode has appeared starts the session. Farhelm shows "Permissions: YOLO" beside Launch whenever launching would start
an agent in YOLO, or the matching label for custom flags. The form doesn't scroll by itself.

#### Why

The label is where I look when launching, and it works with keyboard and mouse alike. It stays correct if I scroll away
afterwards, and it covers custom agents, which show a fixed YOLO note instead of a permission choice.

Farhelm already does this for a sleeping host: its state is shown beside Launch because that row stays put while the
form scrolls. This reuses that pattern.

Member B would show the label only when Permissions is out of view. I'd show it for every YOLO launch. That avoids
working out what is visible, and the label won't come and go as I scroll. The red banner for switching agents stays as
it is.

#### What the user would still run into

- An Enter pressed before the new mode appears does nothing. This is necessary, because I need to see the change before
  I can act on it.
- When Permissions is also in view, the mode appears twice. This is avoidable by hiding the label then. It is small,
  since it's a few accurate words.

#### Doubts

It adds a lasting label for people who always use YOLO. If the maintainer dislikes that, showing it only when
Permissions is out of view, or scrolling, would also close the gap.

#### What changed

B's label persuaded me. I had accepted losing sight of the chosen agent as a necessary cost of limited space, but it
isn't: the row beside Launch has a place for this. The sleeping-host label, which I found when checking, shows that the
approach already exists here.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

I open New session, see Guarded, choose OpenCode and press Enter. I've told Farhelm to skip the extra YOLO question
because I trust myself to check the launch settings. That only works if Farhelm shows me when choosing an agent changes
those settings.

I'd be alarmed to discover that my agent was already making changes without asking. I wouldn't expect pressing Space
instead of Enter to affect whether I get to see that choice.

#### Decision

Require a fresh launch action after any automatic permission increase becomes visible, regardless of how I chose the
agent. Show the new mode beside Launch when the ordinary Permissions row would be out of sight, keeping keyboard focus
on my chosen agent.

#### Why

Skipping the confirmation is a reasonable preference. It doesn't mean accepting an automatic increase that Farhelm never
showed me.

The launcher already distinguishes a frame drawn to handle a key from one actually shown. Apply that protection when the
selection changes, across all selection methods. Keep the existing distinction between an ordinary first choice and a
switch that warrants a red warning with Undo.

A compact permission label beside Launch avoids scrolling the focused agent out of view in a crowded form. It also gives
someone using the mouse the same information at the point of launch.

#### What the user would still run into

An Enter pressed before the higher mode appears does nothing. A fresh press is necessary to give the user a decision
after seeing the change. Ordinary choices that don't increase permissions retain their current speed.

#### Doubts

None.

Option: other Confidence: confident Limits: necessary

### B, final answer

#### As the user

I open New session, choose an agent and press Enter. I've disabled the extra YOLO question because I want launching to
be quick. I still expect to see when my choice changes Guarded to YOLO.

If I'm choosing between several agents with the keyboard, I also want to see which one has focus. Having the form scroll
my selection out of sight just as I'm deciding whether to launch would be disorienting.

#### Decision

Require a fresh launch action after any automatic permission increase becomes visible, regardless of how I chose the
agent. When there's no warning banner and Permissions is out of view, show the new mode beside Launch without moving the
form.

#### Why

The user needs to see both what they're launching and the permission it gets. The fixed footer provides room outside the
scrolling form to communicate the increase. A compact label there works for custom agents whose YOLO mode cannot be
changed, too.

Use the existing presentation check for every selection method. Keep the existing warning and Undo behavior when
switching agents warrants it. There's no need for another confirmation.

#### What the user would still run into

An Enter pressed before the higher mode appears does nothing. A fresh press is necessary to let the user decide after
seeing the change.

#### Doubts

None.

#### What changed

I kept my recommendation. A and C correctly identify the space constraint, but scrolling the focused agent out of view
is avoidable. The chair's confirmation that the footer stays outside the scrolling form strengthens the case for
displaying the mode there.

Option: other Confidence: confident Limits: necessary

### C, first answer

#### As the user

I open New session on a host where I turned on "Start YOLO sessions without asking." I select OpenCode or a custom agent
with Space (or a click) and immediately press Enter to launch, as my fingers do for every other agent. It launches into
YOLO mode before the screen even changes from Guarded. Or, in a short window—or with custom agents pushing the
Permissions row below the fold—I pick a YOLO-default agent as my first choice with Enter, see the agent highlighted,
press Enter again, and launch in YOLO mode without ever seeing "YOLO" on screen. I care about both: disabling the extra
host modal means "don't ask again when I can already see YOLO," not "run without asking when I never saw permissions
increase."

#### Decision

Fix both. Whenever picking an agent automatically raises permissions—by Space, click, or Enter—ignore Enter until the
updated permission mode has actually appeared on screen. When no top warning banner is shown (such as on a first agent
pick or after a shell), automatically scroll the Permissions row into view before the next Enter can launch.

#### Why

Both cases weaken a permission boundary in ordinary keyboard use, without rare timing. The maintainer's rules are clear:
what is visible on screen must match what launches (2026-12-26), and scrolled-off warnings do not count as shown
(2026-12-28).

In `launcher/view/choices.rs`, only the chip's `on_enter` handler bumps `launch_revision`; `on_change` (used by Space
and clicks) does not, so GPUI's pre-key dirty draw overwrites `shown` with the unpresented YOLO mode and lets a quick
Enter launch. Moving the revision bump to the selection mutation fixes all input paths uniformly. Scrolling Permissions
into view when no top banner is shown closes the clipped-form gap for ~70–130 lines total.

#### What the user would still run into

- In a short window, scrolling Permissions into view can move the focused agent chip above the top edge (Enter still
  launches, and arrowing or tabbing scrolls back to the focused control). Necessary due to finite screen height.
- In an unusually tiny window where even Permissions barely fits, layout can still clip. Necessary for the same reason.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, final answer

#### As the user

I open New session on a host where I turned on "Start YOLO sessions without asking." I select OpenCode or a custom agent
with Space (or a click) and immediately press Enter—and it launches into YOLO mode before the screen changes from
Guarded. Or, in a short window—or with custom agents pushing Permissions below the fold—I pick a YOLO-default agent as
my first choice with Enter, see the agent highlighted, press Enter again, and launch in YOLO mode without ever seeing
"YOLO" on screen. Turning off the extra host modal means "don't ask again when I can already see YOLO," not "run without
asking when permissions increased out of sight."

#### Decision

Fix both. Whenever choosing an agent automatically raises permissions—by Space, click, or Enter—ignore Enter and Launch
clicks until the updated mode has appeared on screen. When no top warning banner is shown (such as on a first pick or
after a shell), automatically scroll the Permissions row (including a custom agent's fixed YOLO label) into view before
the next launch action counts.

#### Why

Both gaps break the rule that what is visible on screen matches what launches (2026-12-26), and scrolled-off warnings do
not count as shown (2026-12-28).

In `launcher/view/choices.rs`, moving the `launch_revision` bump from `on_enter` into the selection mutation fixes
Space, click, and Enter together. For a clipped first pick, scrolling `launcher-permissions-row` into view reuses
existing reveal mechanics and puts the actual Guarded/YOLO control right in front of the user if they want to step
back—without adding layout-bounds feedback across frames or crowding the pinned footer that already carries
`Host: <phase>`, Cancel, and Launch.

#### What the user would still run into

- In a short window, scrolling Permissions into view can move the focused agent chip off the top edge (Enter still
  launches, and arrowing or tabbing scrolls back to the focused control). Necessary due to finite screen height.
- In an unusually tiny window where even Permissions barely fits, layout can still clip. Necessary for the same reason.

#### Doubts

None.

#### What changed

Held Option A, adding Member A's note that scrolling must cover custom agents' fixed YOLO row too. Member B's compact
footer label beside Launch avoids scrolling the agent chip offscreen, which is its strongest point, but it did not
change my mind: conditionally showing a footer label only when Permissions is clipped adds multi-frame layout feedback
(Principle 7), crowds the footer next to `Host: <phase>`, and leaves a user who wants to switch back to Guarded still
having to scroll down to find the real control. Scrolling the Permissions row into view is simpler, directly actionable,
and matches the 2026-12-28 launcher precedent.

Option: A Confidence: confident Limits: necessary
