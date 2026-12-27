# Mac focus after inline setup questions and follow-ups for menus and waiting launches

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of menu-escape-focus-and-waiting-forms
- Commit: 113faf04e306c724d4f371809ae5445f4d7f74a7
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Several keyboard-focus and session-launch updates were recently added to Farhelm:

- **Safe keyboard focus when buttons disappear in the session form:** When **Keep sessions running** (a button shown in
  **New session** or **Clone session** while a container host still needs background session support turned on)
  disappears while holding keyboard focus — or while a separate dialog is open on top of the session form — Farhelm
  returns focus to a harmless control (**More options** on the **Agent** tab, or **Save as template** on the **Command**
  tab) instead of letting focus fall onto **Launch** or **Cancel**. The same safe fallback applies when a **Build
  snapshot** row disappears once a container image snapshot finishes building.
- **Brief key protection after self-closing menus:** When certain sidebar or host menus close on their own and return
  keyboard focus to an open session, Farhelm ignores plain Enter and Escape presses (without modifier keys) for half a
  second so a stray keypress meant for the menu does not go straight to a running agent or terminal.
- **Kept confirmation questions while another launch is busy:** When you reopen a session form that was waiting on an
  extra confirmation (such as starting an agent without approval prompts or starting a billed disposable environment)
  while another launch is already running, that confirmation stays visible with its launch-starting answers disabled and
  a clear wait message until the busy launch finishes.
- **Session names on Replace and Restart forms and waiting notices:** When a **Replace** or **Restart** launch fails or
  needs your attention after you move elsewhere, its session form stays open in the background as a waiting launch, and
  Farhelm shows one shared top notice for that kind of launch (displaying the newest waiting session's name, plus a
  count when more than one launch of that kind is waiting) with **Open launcher** and **Dismiss** buttons. Those notices
  and their forms now name the specific session being replaced or restarted, and distinguish waiting questions or
  unfinished quick launches (launches started directly without opening the full form) from failed launches.

Two follow-up questions came up afterward:

1. **On a Mac, where should keyboard focus go when Keep sessions running disappears while an inline setup question is
   open:** Suppose you are setting up a container session in **New session** or **Clone session** on a Mac with keyboard
   navigation enabled. Keyboard focus is on **Keep sessions running**, and you click an agent whose one-time
   automatic-**Restart** setup question opens inline inside the form (rather than in a separate dialog). Because
   clicking a control on a Mac does not move keyboard focus off the previously focused button before the setup question
   opens, that inline question remembers **Keep sessions running** as the control to return focus to when dismissed. If
   **Keep sessions running** disappears while the inline question holds focus — either because you pressed it moments
   earlier and the host just finished enabling background session support, or because it turned on elsewhere —
   dismissing the inline question with Escape tries to return focus to the vanished button, finds it gone, and lets
   focus fall onto a nearby button at the bottom of the form such as **Launch** or **Cancel**. A follow-up Enter can
   then start an unfinished session or throw away your draft. (The same gap affects a **Build snapshot** row
   disappearing while an inline question is open.) Should Farhelm leave this as it is, or update inline questions so
   dismissing one returns focus to the same harmless fallback (**More options** on the **Agent** tab, or **Save as
   template** on the **Command** tab) when its original return control has disappeared?
2. **Anything else needed after these menu-focus and waiting-launch updates:** Beyond item 1, does anything else across
   disappearing-button focus, self-closing menu key protection, kept launch confirmations, or named **Replace** and
   **Restart** forms and waiting-launch notices need a change right now, or should the rest of these updates be left as
   they are?

## As the user

1. I am on a Mac setting up a session on a new container host in **New session**, with a session name and an initial
   prompt already typed in. Keyboard focus is on **Keep sessions running**, and I press it to turn on background session
   support for that host. While the host is finishing that setup, I click an agent that has not yet been set up for
   automatic **Restart**, which opens a one-time setup question inline inside the form. Because clicking on a Mac leaves
   keyboard focus on **Keep sessions running** until the question opens, the question expects to return focus there when
   closed. While I read the question, background session support finishes turning on and **Keep sessions running**
   disappears. I press Escape to skip automatic **Restart** for now and keep working with the keyboard, and my next
   Enter starts an unfinished session or discards my draft because focus silently fell onto **Launch** or **Cancel** at
   the bottom of the form. I did nothing careless; I expect dismissing that question to put focus on a harmless control,
   just as it already does when **Keep sessions running** disappears with no inline question open.
2. In normal use, disappearing form buttons land focus safely, a self-closing menu briefly keeps a stray Enter or Escape
   from hitting my agent, and reopened forms keep pending confirmations visible while another launch finishes. Where
   things can still go wrong is with the newly named waiting-launch notices: I see a top notice saying Farhelm could not
   replace my "login" session, with **Open launcher** and **Dismiss** buttons. Meanwhile, another session replacement is
   still starting in the background. Right between when I press **Open launcher** down to revisit and fix "login" — or
   press **Dismiss** down to clear the "login" notice — and release it, the second replacement fails too and takes over
   that same top notice with the second session's name. If I pressed **Open launcher**, I get the other session's form
   instead of "login". Worse, if I pressed **Dismiss**, I silently clear a brand-new failure I never saw, and could walk
   away assuming that second session was replaced. Because the notice names a specific session, pressing **Open
   launcher** or **Dismiss** should act only on the waiting launch shown before my press began, and otherwise do nothing
   so I can read the new notice and press again.

## Decision

1. **Return focus to the safe fallback when an inline question closes after its original control disappears —
   confident:** When a disappearing control in **New session** or **Clone session** (such as **Keep sessions running**
   or a **Build snapshot** row) vanishes while an inline question is open, dismissing that question moves focus to the
   same harmless fallback (**More options** on the **Agent** tab, or **Save as template** on the **Command** tab) if the
   original control is gone, while leaving focus alone if you already moved focus elsewhere before closing the question.
   - _Why alternatives were turned down:_ Leaving this as it is was turned down because setting up a first container
     host is the exact moment both **Keep sessions running** and the one-time automatic-**Restart** question appear
     together — and pressing **Keep sessions running** itself causes that button to disappear once setup completes — so
     a Mac user can hit this sequence naturally without carelessness, losing a draft or launching early is real harm,
     and giving inline questions the same fallback Farhelm already uses for separate dialogs over the session form is a
     small change. Tagging every control across every dialog in Farhelm as safe or risky so no disappearing control
     anywhere could fall back to a nearby button was turned down because it would require broad bookkeeping across
     dialogs for controls that rarely vanish mid-question, whereas covering the disappearing controls in the session
     form addresses the real pattern directly.
   - _Limits:_
     - Because the original button is gone, focus cannot return to the exact control you came from; pressing Enter on
       the replacement control (**More options** or **Save as template**) can expand options or open a template dialog
       instead. This is necessary because the original button no longer exists, and small because neither fallback
       starts a session or discards your draft.
     - If some other control elsewhere in Farhelm (without a safe fallback set for it) disappears while an inline
       question is open, dismissing the question still falls back to the nearest remaining control. This is avoidable by
       marking safe and risky controls across every dialog, and small because the disappearing session-form controls are
       covered and a typical user is unlikely to hit or mind it elsewhere.
2. **Tie Open launcher and Dismiss on waiting-launch notices to the waiting launch shown when the press began, and leave
   the rest of these updates as they are — confident:** Make **Open launcher** and **Dismiss** on shared waiting-launch
   top notices act only on the waiting launch and notice that were on screen before the button was pressed down
   (matching that waiting launch itself rather than its displayed title or count, so renaming the session or a change in
   how many other launches are waiting behind it does not block a valid press). If a newer waiting launch replaced that
   notice between pressing down and releasing, ignore the press so you can read the new notice and press again. Nothing
   else across these menu-focus and waiting-launch updates needs change beyond item 1 and this update.
   - _Why alternatives were turned down:_ Doing nothing beyond item 1 was turned down because naming the session in the
     shared notice turns **Open launcher** and **Dismiss** into a specific promise about which session you are opening
     or clearing; letting a newer failure arriving mid-press hijack **Open launcher** or be silently dismissed unread
     breaks that promise and can hide a failed replacement completely, while checking that the notice was already on
     screen before the press began is a small change. Keeping earlier waiting-launch notices independently actionable
     (or letting a click open an older waiting form even after a newer notice has taken over the banner) instead of
     ignoring an overlapping press was turned down because it would complicate how shared notices and dismissal work and
     leave the visible notice describing a different session than the button acts on, all for a narrow timing window
     where neither waiting session draft is lost. Expanding this change to edit the website's keyboard shortcuts page
     right away or to change what Farhelm says when a host reply to a **Restart** is lost was turned down because the
     shortcuts page can wait for the next documentation update and a lost host reply leaves Farhelm genuinely unable to
     tell whether the host restarted the session.
   - _Limits:_
     - A press on **Open launcher** or **Dismiss** that overlaps a newly arriving waiting-launch notice does nothing and
       must be pressed a second time. This is necessary under the shared-notice design so you see the new notice first
       (avoidable only by keeping superseded notices independently actionable, which was turned down as disproportionate
       complexity), and small because the timing window is brief and neither waiting session draft is lost.
     - If a newer waiting launch replaces the notice a moment _before_ you begin pressing — faster than you can react —
       the press still counts for the new notice. This is necessary because Farhelm cannot know which notice you
       finished reading before you started pressing, and small because it requires two launches of the same kind failing
       back to back right as you move to click.
     - A deliberate Enter or Escape pressed within half a second after a self-closing menu returns focus to a session is
       ignored and has to be pressed again. This is necessary because Farhelm cannot tell whether a keypress right after
       a menu closes itself was meant for the menu or for the session underneath, and small because pressing once more
       takes a moment.
     - Until the website's keyboard shortcuts page is updated next, it does not mention that half-second Enter and
       Escape pause after a menu closes itself. This is avoidable by editing the page now, and small because a typical
       user is unlikely to notice or be bothered meanwhile.
     - When Farhelm loses the host's reply to a **Restart**, it reports only that there was a problem restarting rather
       than stating whether the session restarted. This is necessary because a lost reply leaves Farhelm with no way to
       know what happened on the host, and small because the message states only what Farhelm knows instead of guessing.

## Why

1. **Safe focus fallback when an inline setup question closes after its opener disappears on a Mac (Q1):** For the user,
   losing a session draft or launching an unfinished session after pressing Escape then Enter is real harm, and the
   trigger is realistic during first container setup on a Mac: pressing **Keep sessions running** itself triggers its
   own disappearance once lingering finishes enabling on the remote host, so starting lingering and clicking an agent
   whose one-time automatic-**Restart** question is unanswered is a natural sequence rather than six unrelated
   coincidences. This fits the maintainer's standing rulings against stray actions and Mac focus surprises
   (`product-council/decisions/2026-12-24-stray-clicks-and-keys.md`,
   `product-council/decisions/2026-12-24-keyboard-and-screen-readers.md`,
   `product-council/decisions/2026-12-26-mac-focus-input.md`). On the implementation side, `prompt::ask_inline_fallible`
   captures `opener = window.focused(cx)` while **Keep sessions running** still holds Mac focus; when
   `Launcher::recover_disappeared_control` runs for **Keep sessions running** (or a disappearing **Build snapshot**
   row), `focus::recover_in_layer_to` sets a one-frame preference that expires unused while the inline prompt's Cancel
   button holds focus. Unlike a separate dialog covering the launcher — where `Launcher::recover_disappeared_control`
   already calls `layers::return_instead_to` to replace the return target — inline prompts keep no fallback target, so
   `Prompt::close` tries to focus the vanished `opener` and the next frame's recovery falls back to a footer button.
   Giving inline prompts the same replacement return target (~25 lines) fixes both **Keep sessions running** and **Build
   snapshot** rows without changing normal dismissal when the opener is still drawn or when focus moved elsewhere.
2. **Binding waiting-launch notice buttons to the displayed notice and leaving the rest of
   `menu-escape-focus-and-waiting-forms` as is (Q2):** For the user, naming the session in a shared waiting-launch top
   notice turns **Open launcher** and **Dismiss** into a specific promise about which session they act on. Letting a
   second failing launch of the same kind hijack **Open launcher** mid-click — or worse, letting **Dismiss** silently
   clear a brand-new failure unread — violates the maintainer's standing rule in
   `product-council/decisions/2026-12-24-stray-clicks-and-keys.md` ("a click or key counts only for what it was aimed
   at"). In `crates/gui/farhelm-gui/src/notices.rs`, `WaitingLaunch`'s `PartialEq` and `Hash` compare only `kind`, and
   `crates/gui/farhelm-gui/src/main_view.rs` reuses the same `"notice-open-launcher-{kind}"` and
   `"notice-dismiss-{kind}"` button IDs across replacements; **Open launcher** captures only `kind` and calls
   `launcher::launch::open_behind` (opening whatever matching form is newest when the handler runs), while **Dismiss**
   calls `notices::withdraw` by `kind` alone. Farhelm already has `ActionFrame` (`shown_before_press`) and per-post
   `sequence` numbers in `notices.rs`, so binding both buttons to the waiting form's identity (independent of title or
   count, so a rename or count update does not invalidate a press) and post `sequence` is a small follow-up (~25–30
   lines). Everything else landed in `#6847`, `#6856`, `#6861`, and `#6868` — including the landing merge with
   `approval-card-focus-and-shortcut` — works cleanly: `website/src/content/docs/docs/using/keyboard-shortcuts.mdx` will
   pick up the half-second menu guard from `CONTRACT/keyboard-focus.md` and `releasing/changelog.d/menu-guard.md` in the
   next docs refresh; the lost-answer Restart wording and slow-launch warning are already tracked in
   `review_feedback_queue/launch-lost-host-answer-says-not-launched.md`, `failed-restart-hides-stopped-agent.md`, and
   `slow-launch-warning-outlives-success.md`; and zero `#[cfg(target_os = "macos")]` code changed, so no routine manual
   Mac pass is warranted.

## Where the members differed

- **Q1 (Mac focus fallback when Keep sessions running disappears while an inline setup question holds focus):** All
  three members agreed on Option B with confidence from the start (3–0 confident in round 1, no debate needed). Member A
  pointed out that pressing **Keep sessions running** itself causes it to disappear once setup finishes, and Member C
  noted that giving inline prompts a safe replacement target covers disappearing **Build snapshot** rows as well. The
  best argument against this follow-up is that the sequence has never been reproduced on a live Mac and requires Mac
  keyboard navigation plus unlucky timing during an inline setup question, so leaving it as is (Option A) would avoid
  even a small follow-up for a rare edge case.
- **Q2 (anything else needed after `menu-escape-focus-and-waiting-forms`):** In round 1, Members A and C picked Option A
  (nothing else beyond Q1, confident), while Member B picked Option B (confident), flagging the click-target race on the
  newly named shared waiting-launch notices where a second failing launch of the same kind replaces the notice mid-click
  so **Open launcher** opens the newer session's form or **Dismiss** silently clears an unread failure. After the chair
  verified from source that `WaitingLaunch`'s `PartialEq` and `Hash` compare only `kind`, both buttons reuse their IDs
  across replacements, **Open launcher** calls `open_behind` by `kind`, and **Dismiss** calls `notices::withdraw` by
  `kind`, Members A and C both moved to Option B (confident) in round 2 alongside Member B, settling Q2 3–0 confident.
  The best argument against Q2's follow-up is that the race has never been reproduced in practice, requires two launches
  of the same kind to fail within a fraction of a second during a click, and opening the wrong form does not itself
  start a replacement, so stopping at Q1 alone (Option A) remained defensible.

## Members' answers

### Q1: A, first answer

#### As the user

I'm on a Mac and moving around New session with the keyboard. I press **Keep sessions running**, then click an agent
that hasn't been set up for automatic Restart. A question about that opens in the form. Meanwhile my first press works,
and the button I was on goes away. I press Escape to say "not now", then Enter. Farhelm starts a session or throws away
my draft. I'd rarely get here, but I'd be annoyed, because I did nothing careless.

#### Decision

Fix it with a small follow-up. If the button I came from disappears while the setup question is open, dismissing the
question puts me on the same harmless control as in every other case.

#### Why

The brief says the button goes away because of something done elsewhere. My own press removes it too, so one of the "six
conditions" is the ordinary reason for pressing it. It's still rare: Tab reaches buttons on a Mac only with Keyboard
navigation on, or with Option-Tab.

The maintainer has ruled on such cases: leave one only if the consequences are tiny and the fix is very complex. Neither
is true here. A lost draft is lost work. Farhelm already remembers a safe place to return to when a _separate dialog_
covers the launcher. Only a question inside the form lacks that. Give inline questions the same memory, which also
covers the snapshot-build buttons that use the same recovery.

The plan excluded the setup question to limit its scope. That isn't a verdict that the problem is acceptable.

#### What the user would still run into

None.

#### Doubts

I read this in the source and didn't see it happen. If the fix turns out to need more than this small addition, its
rarity would justify dropping it.

Option: B Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

I'm setting up a container session on my Mac. I've entered a name and an initial prompt. I choose an agent, get a
question about automatic Restart, and press Escape because I want to finish configuring the session first.

I'd be surprised if the next Enter launched the session or threw away my draft. I wouldn't think to check whether a
warning elsewhere in the form disappeared while I was reading the question.

#### Decision

Make the follow-up. When the control that held focus before the question opened has disappeared, return to **More
options** on Agent or **Save as template** on Command. Leave focus alone if I've already moved elsewhere.

#### Why

The circumstances are unusual, but losing a draft matters. The maintainer has explicitly favored preventing unintended
actions even when they require unlucky timing.

The one-frame recovery preference can expire while the inline question still holds focus. Unlike a covering dialog, the
question doesn't retain a replacement return target. Its remembered control can also cease to exist altogether.

Give the launcher a way to supply a safe return target for its inline questions. That addresses the underlying problem
without changing normal dismissal or adding another timed key guard.

#### What the user would still run into

The original button is gone, so returning to precisely the same place is impossible. Enter on the replacement control
can open another panel or change what's expanded, but the draft survives.

#### Doubts

The exact button that wins ordinary recovery depends on the layout. I haven't established that Launch or Cancel wins on
a particular Mac screen. The absence of a guaranteed safe return is clear enough to fix.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I'm on a Mac setting up a session on a container host that still needs lingering turned on. I tab to **Keep sessions
running** and press Enter or Space to enable it—which runs on the remote host and takes a moment—and while it's
finishing, I click an agent like Claude whose one-time automatic-Restart setup question opens inline in the form.
Because clicking a control on a Mac doesn't move keyboard focus first, the setup question remembers **Keep sessions
running** as where to return focus. While I read the question, lingering finishes and **Keep sessions running**
disappears. I press Escape to dismiss the setup question, and focus lands on **Launch** or **Cancel** at the bottom of
the form. A follow-up Enter starts a session I wasn't done configuring or throws away my draft. I expect focus to land
on a harmless control, just as it already does when **Keep sessions running** vanishes with no inline question open.

#### Decision

Make a small follow-up so that when a disappearing control in the launcher names a safe fallback while an inline
question is open, dismissing that question returns focus to the safe fallback (**More options** on the Agent tab, **Save
as template** on the Command tab) if its original return target is gone, instead of falling onto **Launch** or
**Cancel**.

#### Why

Setting up a first container host is the exact moment both **Keep sessions running** and the one-time Restart setup
question appear together, so starting lingering and picking an agent while it finishes is a natural sequence on a
Mac—not six unrelated coincidences. The same gap also hits **Build snapshot** rows disappearing while an inline question
is open. The fix is small and mirrors what already exists for dialogs covering the launcher:
`Launcher::recover_disappeared_control` calls `layers::return_instead_to` when another layer is on top, and giving
inline prompts the same fallback target when `Prompt::close` finds `opener` no longer drawn fixes the whole pattern (~25
lines) without disturbing still-present openers. This matches the maintainer's rulings on stray keys and Mac focus
safety.

#### What the user would still run into

If a control without a named safe-focus fallback disappears while an inline question is open, dismissing the question
still falls back to the nearest remaining control. Removing that everywhere would require tagging safe versus
risky/discarding controls across all dialogs; after covering the disappearing launcher controls, a typical user is
unlikely to hit or mind it.

#### Doubts

This hasn't been reproduced on a live Mac, and someone viewing the trigger as rare could lean toward Option A; the tiny
fix size and realistic first-container-setup flow favor B.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

A menu closes by itself and my Enter doesn't reach the agent. I reopen a waiting launch and its question is still there.
Replace and Restart name the session I'm changing. If I press Enter within half a second of a menu closing itself,
nothing happens and I press again. I'd barely notice.

#### Decision

Nothing else needs to happen. Approve the plan once Q1 is settled.

#### Why

I looked for something a user would run into beyond Q1 and found nothing that isn't already tracked or deliberate:

- The shortcuts page says Enter and Escape go straight to a focused terminal. The new half-second exception is missing
  there, but it's in the pending release note, and the docs refresh owns that page.
- A Restart whose answer was lost says there was a problem, which is as much as Farhelm knows. A queued finding covers
  the rest.
- The slow-launch banner that stays too long is also in the queue, and this plan didn't cause it.
- Nobody tried this on a Mac. The tests imitate the Mac's focus rules, and the maintainer doesn't want routine manual
  tests.

#### What the user would still run into

- **An ignored key:** a deliberate Enter or Escape right after a menu closes itself does nothing. This is necessary,
  because Farhelm can't know whether the key was meant for the menu or the agent.
- **The shortcuts page:** it is slightly out of date until the next refresh. This is avoidable by editing one sentence,
  but a typical user wouldn't be bothered.

#### Doubts

The docs refresh could miss the exception, since no note was left for it. That would cost very little.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

A notice says Farhelm couldn't replace "login", with **Open launcher** and **Dismiss**. As I click, a second replacement
fails and its notice takes over the same spot. If I pressed Open launcher, I get the other session's form. That's odd,
but the form names its session, so I'd probably notice. If I pressed Dismiss, I've dismissed a failure I never saw. I'd
go on believing that session was replaced.

#### Decision

Track a small follow-up. **Open launcher** and **Dismiss** act only on the waiting form that was on screen when I began
the press. If the notice changed in between, the press does nothing and I can press again.

#### Why

A failure shouldn't be able to disappear unseen. The maintainer's standing rule covers this: a click counts only for
what it was aimed at, and such a case is left alone only if the consequences are tiny and the fix is very complex.
Missing a failure isn't tiny, and the fix is small. Farhelm already checks elsewhere what was on screen before a press
began, and the **Keep sessions running** button uses that check.

The race itself is older than this plan. Naming the session makes the promise more specific, so a button that acts on
another session is now plainly wrong.

It's rare and needn't hold up approval.

#### What the user would still run into

- **A repeated press:** if the notice changes during my click, I press again. This is necessary, because the press was
  aimed at something no longer there.
- **A change just before I press:** if the notice changes a moment earlier, faster than I can react, the press still
  counts for the new one. This is necessary, because Farhelm can't know which one I had read.

#### Doubts

Nobody has reproduced it. It takes a second launch of the same kind failing within a fraction of a second.

#### What changed

I had missed this. B's point about Dismiss convinced me, and I confirmed in the code that both buttons identify the
notice only by its kind. I also applied the maintainer's rule to Q1, so I should apply it here.

Option: B Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I've got a notice saying Farhelm couldn't replace my “login” session. While another replacement is starting, I press
**Open launcher** to revisit “login”. The second replacement fails just as I click.

If I get the second session's form instead, I could start editing the wrong replacement. If I was dismissing the first
notice, I could miss the second failure altogether.

#### Decision

Track a follow-up binding **Open launcher** and **Dismiss** to the waiting form the notice showed when the press began.
If another form has taken its place, ignore that press and let me press again.

#### Why

Naming the session makes the notice a much clearer promise about what its button opens. The button needs to honor that
promise.

In `main_view.rs`, the opening handler captures only the notice kind. `open_behind` in `launcher/launch.rs` finds the
newest matching form when the handler runs. Dismissal also compares notices by kind alone. A new posting replaces the
old notice while retaining both button identities.

The existing tests cover successive failures and opening an older form during another launch, but those steps leave room
for the second failure to arrive during the press. Farhelm already has machinery for checking what was shown before a
press. Keep the shared notice and use that machinery with the waiting form's identity.

#### What the user would still run into

A press overlapping a replacement notice may need repeating. Opening the original form through a frozen reference could
avoid that, but would complicate dismissal and leave the newest visible notice describing a different action. The timing
window is short and neither draft needs to be lost.

#### Doubts

I haven't reproduced the pointer timing. The handlers' lack of a check against the displayed form is apparent from
source.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I have a notice about a failed replacement of “login”. While another replacement is starting, I click **Open launcher**
to revisit “login”. The second replacement fails just as I click.

I'd be surprised to get the second session's form. Worse, if I was dismissing the first notice, I could dismiss a
failure I never saw.

#### Decision

Track a small follow-up. **Open launcher** and **Dismiss** should act only on the waiting form the notice showed when
the press began. If another form has taken its place, ignore the press.

#### Why

The session name tells me which form I'm opening. That promise should survive a background update.

Both buttons retain their identity across new postings. Opening looks up the newest form by notice kind when the handler
runs, and dismissal compares notices by kind alone. Neither checks whether the form being acted on is the one I saw.

Keep the shared notice and its newest-first behavior. Use the existing checks for presses that began before a changed
action was shown, identifying the waiting form independently of its title. A rename or a change in the count alone
needn't invalidate the press.

#### What the user would still run into

An overlapping press could require another click. Keeping the previous notice independently actionable would avoid that,
but complicate the shared notice for a narrow timing window. Neither draft needs to be lost.

#### Doubts

The race requires unfortunate timing, and opening the wrong form doesn't itself authorize a replacement.

#### What changed

I retain B. The other members accounted for the reported leftovers, but the chair's verification confirms a separate
problem with the newly named notices. The maintainer's earlier ruling on stray clicks applies directly.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

After this plan lands, disappearing **Keep sessions running** buttons land focus safely, self-closing sidebar and host
menus briefly block stray Enter and Escape presses from hitting my agent, reopened forms keep pending YOLO or
billed-sandbox confirmations visible while another launch finishes, and Replace/Restart forms and waiting notices
clearly name the session and distinguish questions from failures. Apart from Q1's Mac inline-question case, everything
behaves as expected.

#### Decision

Nothing else needs to happen; approve `menu-escape-focus-and-waiting-forms` once Q1 is settled.

#### Why

All four PRs match the plan's requirements and accepted decisions, including the landing merge with
`approval-card-focus-and-shortcut` (where leaving an approval card with Escape keeps guarding only a second Escape,
while only the listed self-closing menus guard both Enter and Escape). The other leftovers belong to existing flows: the
website's keyboard shortcuts page will pick up the half-second menu guard from `CONTRACT/keyboard-focus.md` and
`releasing/changelog.d/menu-guard.md` during the next docs refresh without needing a separate note; the lost-answer
Restart limitation is already tracked in `review_feedback_queue/launch-lost-host-answer-says-not-launched.md`; and no
macOS-specific code changed, so no manual Mac pass is warranted.

#### What the user would still run into

- Until the next docs refresh, the website's keyboard shortcuts page doesn't mention the half-second Enter/Escape guard
  after a menu closes itself. Updating it here would violate the docs-refresh boundary; typical users won't be bothered
  meanwhile.
- A Restart whose host reply was lost still says "There was a problem restarting" because Farhelm cannot know whether
  the host restarted it; that's fundamental for lost replies and the rest is already tracked in the feedback queue.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I see a banner saying Farhelm couldn't replace my “login” session. While another replacement is starting, I click **Open
launcher** to fix “login”—or **Dismiss** to clear it—and right as I click, the second replacement fails too and replaces
the banner with the new session's name. Instead of opening “login”, **Open launcher** opens the other session's Replace
form; or **Dismiss** silently clears the brand-new failure before I ever saw it. If a banner names a specific session,
clicking its button should act on the notice I saw, or do nothing so I can read the new one and click again.

#### Decision

Track a small follow-up (alongside Q1) so **Open launcher** and **Dismiss** on waiting-launch notices only act when the
notice shown on screen before the press began is still the one being acted on; if a newer waiting launch replaced it
right as the user clicked, ignore the press so the user can see the new notice and press again.

#### Why

Naming the session turns the shared banner into a concrete promise about which session's form will open or which failure
is being dismissed. In `notices.rs`, `WaitingLaunch` compares equality by `kind` alone, and `main_view.rs` keeps the
same `"notice-open-launcher-{kind}"` and `"notice-dismiss-{kind}"` button IDs across replacements; **Open launcher**
captures only `kind` (`open_behind`) and **Dismiss** calls `notices::withdraw` by `kind`, so a replacement notice
arriving mid-press gets opened or dismissed unread. Farhelm already has `ActionFrame` (`shown_before_press`) and
per-post `sequence` numbers in `notices.rs`, so binding both buttons to the displayed form and post sequence is small
(~25–30 lines) and follows the maintainer's standing rule on stray clicks (`2026-12-24-stray-clicks-and-keys.md`).
Everything else in the plan (docs refresh, lost-answer Restart wording, no manual Mac test) needs no action.

#### What the user would still run into

- A click that collides with a newly arrived waiting-launch notice does nothing and needs a second click. That is
  necessary so the user sees the new notice first, and neither draft is lost.
- Until the next docs refresh, the website's keyboard shortcuts page won't mention the half-second menu guard (avoidable
  by editing docs here, which breaks the docs-refresh boundary; small).

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member B's source check exposed a genuine click-target race introduced by naming
sessions in the shared notice: both handlers match only by `kind` under reused button IDs, so a newly arrived failure
can hijack **Open launcher** or be silently dismissed unread. Binding presses to the shown post sequence/form is cheap
and fits Farhelm's stray-click standard.

Option: B Confidence: confident Limits: small
