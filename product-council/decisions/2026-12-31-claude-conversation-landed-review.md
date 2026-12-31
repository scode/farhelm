# Leftovers from adding Claude (Farhelm) in the agent pane

- Outcome: tentative
- Reserved: yes, Q1 concerns stopping active work without asking and Q2 concerns waking a billed host and running YOLO
  Restart or destructive Replace without re-confirming
- Asked by: landed-plan review of claude-conversation
- Commit: 6f9eeb97b4edaed58d427e797ed1a08e5be6ccb7
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly 2026-12-31

## The question

After adding experimental Claude (Farhelm) in the Agent tab for Linux x86-64 local and SSH hosts, five questions
remained:

- **Q1 (Subagent waiting while main Claude turn works):** If a Claude (Farhelm) subagent waits for permission approval
  while the main conversation is still working (with no other subagent or background command running), Farhelm shows
  Waiting and lets Stop, Restart, Restart with…, or `farhelm agent restart` stop the session without asking. Should
  Farhelm keep this behavior and extend the same exception already accepted for Codex (Farhelm) to Claude (Farhelm), or
  track the main turn separately?
- **Q2 (Sleeping host waking on YOLO Restart or Replace):** In Restart with… or Replace with… targeting an existing
  folder (rather than a new managed checkout) on a managed sandbox or container, if the host falls asleep right before
  the user clicks "Start YOLO session anyway" (or "Start guarded session instead") in the open "Confirm YOLO launch"
  prompt before the screen updates, that click wakes the sleeping host and automatically runs the Restart or Replace
  once it reconnects. Should Farhelm fix this or leave it as is?
- **Q3 (Guarded answer on a sleeping host with a waiting template):** In New or Clone on a sleeping sandbox or
  container, if "Confirm YOLO launch" is open while a picked template is still waiting for the model list to load and
  the user clicks "Start guarded session instead", the prompt closes without switching to Guarded or dropping the
  template, so the template later applies onto a still-YOLO form (without auto-launching). Should Farhelm fix this or
  leave it as is?
- **Q4 (macOS hosts disabled and unproven live paths):** Claude (Farhelm) currently refuses macOS session hosts until
  verified on a disposable Mac, yet on a Mac the launcher asks the user to accept the global first-use consent dialog
  before refusing the launch. Real-account use, live subagents, and Guarded safety checks in practice also remain
  unproven. What should happen next?
- **Q5 (Anything else):** Does anything else from this release of Claude (Farhelm) need action?

## As the user

- **Q1:** While a subagent awaits permission, the session shows Waiting, which normally leads me to inspect the session
  before stopping or restarting it. Unlike Codex, I cannot send a new mid-turn instruction into Claude while it is busy,
  and Claude (Farhelm) does not run on auto-suspending sandboxes. Interrupting an active main reply without asking would
  be annoying if it happened, but the exposure is narrow and matches what was already accepted for Codex.
- **Q2:** I open Replace with… or Restart with… on a running sandbox and click to confirm YOLO, but the sandbox fell
  asleep right before my click and the screen hasn't caught up. Waking a billed sandbox and running a YOLO Restart or
  destructive Replace without first showing me the host went to sleep breaks what the main Restart/Replace button and
  New/Clone already do.
- **Q3:** I explicitly click "Start guarded session instead" while a template is still waiting for the model list on a
  sleeping host, yet Permissions stays on YOLO and the template later applies on top of YOLO. I expect my safer choice
  to take effect immediately and drop the waiting template.
- **Q4:** On my Mac, I pick Claude (Farhelm) in New and click Launch. Farhelm asks me to accept Anthropic subscription
  risk and saves that opt-in globally across my helm, only to immediately tell me my Mac host isn't supported. I want to
  be told this host isn't supported before being asked to enable the feature, and Mac users will miss having local
  support until it is verified.
- **Q5:** On Linux x86-64 local and SSH hosts, Claude (Farhelm) works end to end; remaining deferred work (shared
  conversation history across agents, easier host setup, voice dictation, image attachments, usage totals, individual
  stop buttons for subagents, live model switching, and website documentation updates) belongs to separate upcoming
  work.

## Decision

- **Q1 — Confident:** Keep current behavior and update Farhelm's written rules so the exception already accepted for
  Codex (Farhelm) explicitly covers Claude (Farhelm) as well.
  - _Limits:_ Stop or Restart can cut off an active main-turn reply without asking when a single subagent is awaiting
    approval and no other background work is running. This is avoidable by tracking the main turn separately, and small
    because users cannot send mid-turn instructions to Claude, Claude does not run on auto-suspending sandboxes, and the
    maintainer already accepted the same gap for Codex.
- **Q2 — Confident:** Fix this now: if the host fell asleep before the screen showed it, clicking "Start YOLO session
  anyway" or "Start guarded session instead" in Restart with… or Replace with… stops, refreshes the screen to show the
  sleeping host (explaining that launching would wake it), and waits for a fresh click instead of waking and launching
  automatically.
  - _Limits:_ If the host falls asleep in that instant, the user must click again once the sleeping host is shown; this
    is necessary so they can see and decide about waking it.
- **Q3 — Confident:** Fix this alongside Q2: clicking "Start guarded session instead" on a sleeping managed host while a
  template waits for the model list switches Permissions to Guarded, drops the waiting template with the usual notice,
  and neither wakes the host nor launches, matching how it behaves when the host is already connected.
  - _Limits:_ The waiting template is dropped and must be picked again if its other settings are still wanted; this is
    avoidable (by partial merging) and small, matching connected hosts.
- **Q4 — Tentative:** Plan a small follow-up so the launcher checks host support up front and refuses unsupported
  connected hosts (such as macOS and Linux ARM) before offering the first-use consent dialog. Keep macOS session hosts
  disabled until verified on a disposable Mac (leaving Mac support timing to the maintainer), and schedule no dedicated
  manual test pass for live accounts, live subagents, or Guarded safety checks.
  - _Limits:_ Mac session hosts remain unable to run Claude (Farhelm) locally until verified on a disposable Mac.
    Because this limit is avoidable and likely to bother Mac users, the recommendation is tentative so the maintainer
    decides whether to schedule Mac verification now or later. Real-account, live-subagent, and Guarded safety-check
    behavior remain unproven without paid runs (necessary).
- **Q5 — Confident:** Nothing else needs to happen beyond Q1–Q4; keep the rest as built and continue with the planned
  shared conversation-history work.
  - _Limits:_ Deliberately deferred first-release features (easier host setup, live model and effort switching, voice
    dictation, image attachments, usage totals, and individual stop buttons for subagents) remain absent, which is
    avoidable and small for an experimental release.

## Why

- **Q1:** On 2026-12-28 the maintainer rejected separate main-turn tracking for Codex
  (`2026-12-28-codex-subagent-permission-wait.md`, PR #7247) as not worth the complexity. Claude (Farhelm) is strictly
  narrower (no mid-turn steering, no sandbox auto-suspend, and no live subagent evidence of independent main-turn work),
  and counting any open `view.turn` would add false prompts while the main turn simply waits on its child. Extending the
  general restart/status spec wording to Claude (Farhelm) keeps the rules accurate at zero runtime cost.
- **Q2 and Q3:** Both live on the same line of `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`
  (`accepts_yolo_destination`, line 369). Removing the accidental `self.ends_a_run()` exemption left over from PR #7069
  (and updating `stale_launcher_answer`) closes the unseen wake-and-launch hole in Restart with… and Replace with… by
  deleting special-case code; replacing it with `edit_only` (already added 17 lines above in PR #7484 for connected
  hosts) fixes Q3 and prevents Q2's fix from introducing Q3 into Restart with… and Replace with….
- **Q4:** The supervisor already sends `claude_direct_supported` in protocol 131 `Hello` and the helm enforces it in
  `check_claude_policy`. Passing that boolean to `HostView` lets `Launcher::launch_refusal` stop unsupported hosts
  before `needs_claude_consent` pops the global consent modal and saves `allow_claude_direct = true`. Keeping macOS
  verification separate avoids stalling that small front-door fix on Mac hardware, while manual live-account tests
  conflict with Principle 15.
- **Q5:** The landed stack met all acceptance criteria and passed isolated real-SDK/CLI driver proofs, local and SSH
  probes, 2,344 Rust tests, 47 adapter tests, goldens, and spec/wording checks.

## Where the members differed

- **Q1 and Q5:** All three members agreed unanimously from Round 1.
- **Q2 and Q3:** In Round 1, A chose to leave both as landed (narrow race, safe fallback on Q3) while B and C chose
  direct fixes. In Round 2, A moved to C on both after checking that the written rule already requires showing a wake
  before Restart with… / Replace with… answers carry through, and that fixing Q2 without Q3 would introduce the
  waiting-template bug into Restart with… and Replace with…. Best argument against fixing: both timing windows are
  narrow.
- **Q4:** In Round 1, A chose to leave Mac support as a maintainer priority call (unsure, avoidable limit), while B and
  C chose B (follow-up to refuse unsupported hosts before consent; B also bundled Mac verification). In Round 2, all
  three agreed on planning the launcher host-eligibility follow-up before consent and keeping Mac enablement gated on a
  disposable Mac check without a manual live-account pass; A suggested Mac verification as a separate second step while
  B and C left Mac timing to the maintainer and flagged missing Mac support as an avoidable limit that matters.

## Members' answers

### Q1: A, first answer

#### As the user

Claude hands part of a job to a helper and keeps working. The helper asks permission to run something, so the session
reads **Waiting**. If I click Restart without answering, Claude's current reply is cut off without a question.

I'd be mildly annoyed. But **Waiting** should send me to the session first, where I can see what Claude is doing. I also
can't have given the main conversation a new task meanwhile, because Claude queues my follow-ups.

#### Decision

Leave it as it is, and say in the written rules that the gap accepted for Codex (Farhelm) also covers Claude (Farhelm).

#### Why

The maintainer turned down the same protection for Codex three days ago: "It's just not worth it." The case is weaker
here. With Codex the user could steer new work into the main conversation while a helper waited. With Claude they can't.

The harm is limited. Files already changed stay changed, and Restart resumes a confirmed conversation. Separate tracking
would touch every check that decides whether a session is working.

Only the general rules on restart, status and working sessions need the edit. The two sandbox suspension rules shouldn't
name Claude (Farhelm), because it can't run on those hosts.

#### What the user would still run into

Stop or Restart can cut off a reply in progress without asking. Nothing fundamental requires this. Removing it means
tracking the main conversation separately. A typical user would rarely restart a session that is asking them something,
and would usually lose only part of a reply.

#### Doubts

Nobody has watched live Claude helpers do this. If Claude often keeps working for long stretches beside a waiting
helper, it would come up more than I expect.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

Claude asks a subagent to investigate a problem. The subagent wants permission to run a command. I leave that question
unanswered while Claude works on something else. Later I see **Waiting** and restart the session to change models. I'd
be surprised to lose an unfinished reply without the usual warning.

#### Decision

Keep the current behavior and document the same exception for Claude (Farhelm) that the maintainer accepted for Codex
(Farhelm).

#### Why

The brief understates the exposure slightly. Claude cannot take steering mid-turn, but Farhelm can start a new turn
while an earlier subagent still awaits permission. The implementation explicitly supports that.

Even so, the maintainer rejected separate tracking for Codex, where the same problem also affects automatic suspension
and mid-turn steering. Neither applies to Claude on its supported hosts.

An open main turn can simply be waiting for the subagent. Counting every such turn as active would bring back
unnecessary confirmations. Distinguishing genuine progress would require maintaining that distinction across the session
list, reconnects and final checks before stopping.

#### What the user would still run into

Stop or Restart can interrupt real work without warning, including an agent-requested restart. Resuming a saved
conversation cannot guarantee recovery of the unfinished turn.

This is avoidable with separate activity tracking. I judge the exposure small because it requires an unanswered child
request, independent main work, no other reported work and a decision to stop or restart during that overlap.

#### Doubts

Live Claude behavior could make that combination more common than the available evidence suggests.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm running a Claude (Farhelm) session where a subagent paused to ask for permission on a tool call. The sidebar shows
**Waiting**, so I expect the session to be paused on my answer. If Claude's main conversation happened to still be doing
its own work in the background while that subagent waits, and I click **Stop** or **Restart**, Farhelm stops the session
immediately without asking and could interrupt that in-progress turn. Because I can't send new instructions into the
main turn while Claude is busy anyway, and Claude (Farhelm) doesn't run on auto-suspending sandboxes, I'd rarely be
surprised by this unless I chose to stop or restart a session visibly marked Waiting right during parallel main-turn
work.

#### Decision

Leave the behavior as landed and update the written rules to extend the existing accepted gap from Codex (Farhelm) to
Claude (Farhelm).

#### Why

This is strictly narrower than the Codex case the maintainer already ruled on (2026-12-28,
`2026-12-28-codex-subagent-permission-wait.md`). Codex lets users actively steer the main agent while a child waits and
runs on sandboxes where idle auto-suspend can freeze work unasked. Claude (Farhelm) queues follow-up prompts instead of
steering and excludes sandboxes and containers, and no live subagent run has even shown independent main work during a
child wait.

The maintainer rejected tracking the main turn separately for Codex as not worth the protocol and check complexity.
Because Claude's SDK also doesn't distinguish a main turn doing independent work from one passively parked on its
blocked child, counting any open `view.turn` in `Core::status` would introduce unnecessary Stop/Restart prompts on
ordinary subagent waits. Extending PR #7247's accepted-gap wording to cover Claude (Farhelm) keeps the rules honest at
zero runtime complexity.

#### What the user would still run into

If Claude's main turn does independent work while a single subagent awaits approval and no other subagent or background
command runs, Stop, Restart, Restart with…, and CLI `farhelm agent restart` without `--stop-if-running` will interrupt
it without asking. Nothing fundamental blocks reporting an open main turn separately from `Waiting`, though
distinguishing active main work from waiting on the child is not cleanly available from Claude. Typical users are
unlikely to hit this or be bothered given the lack of steering and auto-suspend.

#### Doubts

If live Claude subagents frequently run parallel to substantial main-turn work and users report losing turns to
accidental Restarts, revisiting this later is straightforward.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I choose Restart with… or Replace with…, pick YOLO, and Farhelm asks me to confirm. I click **Start YOLO session
anyway**. In that instant the sandbox falls asleep. Farhelm wakes it and does what I asked.

I'd probably notice only that it took longer. Being told to click again would annoy me more.

#### Decision

Leave it. Farhelm carries out the YOLO or Guarded choice the user just made, on the same host, after waking it.

#### Why

The answer still means what the user meant. They approved YOLO for this session on this host, and falling asleep changes
neither. I checked that the approval stays tied to the same installation. If the host turns out to be a different
machine or setup, the launch stops.

The other protections remain. A newly appeared unsent draft still stops the launch, and so does a refusal from the host
about the old session's state. For Replace, the user had already chosen to replace the old session.

The timing is also very narrow: the host must fall asleep between the last screen update and the click. The ordinary
Launch button is stricter about this, so the two are inconsistent, but that alone doesn't justify a follow-up.

#### What the user would still run into

A sleeping host can wake, and start costing money, without the screen having said so. Nothing fundamental requires this.
Removing it means stopping the click and asking again. A typical user is unlikely to hit it, and they wanted a session
running there anyway.

#### Doubts

None that change the answer. I read the code and didn't run this case.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I'm replacing or restarting a session on a sandbox and get the YOLO question. I click an answer, but the sandbox has
just gone to sleep and the screen hasn't caught up. My click starts it again, which can cost money, and then replaces my
session.

I did want that session. But in the same spot, the ordinary Launch button would stop and show me that the host is
asleep. I'd expect both buttons to behave alike.

#### Decision

Fix it now. If the host fell asleep before the screen showed it, neither answer wakes it. Farhelm keeps the form, says
that launching would have woken the host, and waits for another press.

#### Why

Clicks should act on what was on screen. The written rule for YOLO answers already says so for Restart with… and Replace
with…: an answer carries through a wake "once the launcher has shown it".

The fix removes an exemption and adds no new state. I checked the case that could have made it annoying. When the
question already shows the host asleep, Farhelm records that, so one click still wakes the host and finishes the launch.

The permanent YOLO answer already stops here. Its message should also name the sleeping host instead of saying that
settings changed.

#### What the user would still run into

If the host falls asleep at that instant, they press again and may have to answer the YOLO question again. That is
necessary, because only the user can decide about something they hadn't seen.

#### Doubts

The timing is still very rare. If the fix grows beyond this small correction, leaving it alone would be reasonable.

#### What changed

I had treated this as an inconsistency that wasn't worth fixing. B and C showed that the exemption looks like an
oversight. I then found the written rule that already covers these two actions, and confirmed that the correction keeps
the normal single click. My rarity argument still holds, but the principles make an exception for a truly simple fix.

Option: C Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I open Replace with… on a running sandbox. I review the settings and decide to allow YOLO this once. The sandbox has
just suspended, but I haven't seen that yet. My click wakes it, resumes billing and eventually replaces my old session.

I intended to replace the session. I'd still want to know that doing so now requires starting the sandbox again.

#### Decision

Fix this directly. If the host newly needs waking, either launch answer should leave the draft intact, explain the
change and wait for a fresh press after showing the sleeping host.

#### Why

The user already chose the permission level. The missing consent concerns waking the host, which can incur charges.
Replace also makes the consequences difficult to undo.

The ordinary Restart with… and Replace with… buttons already enforce that distinction. The one-time YOLO and Guarded
answers bypass it. I traced the wake through reconnect and submission. The YOLO answer does carry its authorization into
the subsequent request.

The existing launcher already records whether the question showed a wake and checks that information for New and Clone.
Applying the same check here is a narrow correction. It needs no additional confirmation system or new state.

#### What the user would still run into

If the host falls asleep during the press, the user has to act again. That is necessary to let them decide about the
newly visible consequence. When the question already showed the same host asleep, one answer should still suffice
through reconnect.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I open Replace with… on a running sandbox, review my choices and confirm YOLO. The sandbox has just suspended, but the
screen hasn't caught up. My click wakes it, restarts billing and eventually replaces my old session.

I wanted the replacement. I'd still expect to see that the host needs waking before committing to it.

#### Decision

Fix this directly. If the host newly needs waking, either launch answer should preserve the draft, explain the change
and wait for a fresh press after showing the sleeping host.

#### Why

The user approved the permission level and the replacement. Waking the host adds a consequence they haven't seen.

The ordinary Restart with… and Replace with… buttons already enforce that distinction, as do the permanent YOLO answer
and the corresponding answers in New and Clone.

The one-time YOLO and Guarded answers bypass the existing wake check. Removing that exception restores the same behavior
across these controls without introducing new state. Preserve the separate case where choosing Guarded only edits the
form.

#### What the user would still run into

Someone whose host falls asleep during the press must press again. That interruption is necessary to give them a choice
about waking it. A confirmation that already showed the same host asleep should still carry through reconnect.

#### Doubts

None.

#### What changed

A makes a fair point that most users would still want the launch. That argues against another confirmation whenever a
host wakes. It doesn't justify skipping the existing visibility check in this narrow case, particularly when removing
the exception simplifies the launcher.

Option: C Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I open **Restart with…** or **Replace with…** on a connected sandbox or container, pick a YOLO launch, and reach
**"Confirm YOLO launch"**. Right before I click **"Start YOLO session anyway"** (or **"Start guarded session
instead"**), the host falls asleep, before the screen updates to show it's asleep. Clicking the button immediately wakes
the sleeping host—restarting billing on a sandbox—and, once it reconnects, automatically proceeds with the YOLO Restart
or deletes my old session for Replace without ever showing me that the host had gone to sleep. I would expect the click
to stop, show me the host is now asleep, and let me confirm with my eyes open.

#### Decision

Fix this immediately so clicking **"Start YOLO session anyway"** or **"Start guarded session instead"** in **Restart
with…** or **Replace with…** after a host falls asleep stops, updates the screen to show the sleeping host, and waits
for a fresh click instead of waking and launching automatically.

#### Why

Waking a billed sandbox unseen and proceeding into a YOLO Restart or destructive Replace breaks the rule every adjacent
control already enforces: the main Restart/Replace button stops on unseen sleep (`shown_consent`), the permanent
**"Start, and don't ask again"** button stops (`shown_yolo_launch` switches from `Connected` to `Wake`), and New/Clone's
one-time and Guarded buttons stop (`accepts_yolo_destination`).

This bypass wasn't a deliberate tradeoff—it's a leftover bug from PR #7069. `accepts_yolo_destination` in
`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs` skips the wake check when `self.ends_a_run()` is true,
assuming `shown_consent` guards Restart with… and Replace with…, even though YOLO prompt buttons don't go through
`shown_consent`. Removing `self.ends_a_run()` there (and in `stale_launcher_answer` so the permanent button also names
the wake) deletes complexity rather than adding any, making a tiny direct fix clearly better than leaving a reserved
guard hole or scheduling a full plan.

#### What the user would still run into

None. Clicking before the sleeping state appears stops and refreshes the form; clicking after the sleeping state is
drawn still wakes and proceeds as expected.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q2: C, final answer

#### As the user

I open **Restart with…** or **Replace with…** on a connected sandbox or container, pick YOLO, and reach **"Confirm YOLO
launch"**. Right before I click **"Start YOLO session anyway"** (or **"Start guarded session instead"**), the host falls
asleep before the screen updates. My click wakes the sleeping host—restarting sandbox billing—and automatically runs the
YOLO Restart or deletes my old session for Replace without ever showing me the host had gone to sleep. I'd expect
Farhelm to stop, show me the host is now asleep, and let me confirm with my eyes open.

#### Decision

Fix this immediately so clicking **"Start YOLO session anyway"** or **"Start guarded session instead"** in **Restart
with…** or **Replace with…** after a host falls asleep stops, updates the screen to show the sleeping host, and waits
for a fresh click.

#### Why

Member A's strongest point is that the user already approved YOLO for this session and installation and the race window
is narrow. What's missing is consent to _wake_ a sleeping host (which resumes sandbox billing) before a Restart or
destructive Replace—the exact safeguard Farhelm already enforces on the main Restart/Replace button (`shown_consent`),
on the permanent **"Start, and don't ask again"** button (`shown_yolo_launch`), and on New/Clone's YOLO buttons.

Decisively, this inconsistency isn't an expensive edge case to guard—it's a stray bypass left behind by PR #7069.
Removing `self.ends_a_run()` from `accepts_yolo_destination` (`yolo_question.rs:367`) and `stale_launcher_answer`
(`yolo_question.rs:757`) deletes special-case code rather than adding state. When the host is already shown asleep, one
click still wakes and launches as expected.

#### What the user would still run into

If the host falls asleep right before the click, the user has to click a second time once the screen shows the sleeping
host. That is necessary so they can see and decide about waking it.

#### Doubts

None.

#### What changed

Held Option C and updated `Limits` from `none` to `necessary` after Member B rightly noted that requiring a second click
in that narrow race is a user-visible (and necessary) effect. Member A's argument didn't change my mind because waking a
billed sandbox unseen matters—especially before Replace—and the fix simplifies existing code by deleting an accidental
exception.

Option: C Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I struggle to picture this happening. The YOLO question is open for a sleeping host. I pick a template while the model
list is still loading, then choose **Start guarded session instead**.

The question closes, nothing starts, and I'm told to wait for the model list. I'd be puzzled that Permissions still says
YOLO, but I'd see it and click Guarded.

#### Decision

Leave it. Nothing starts, the form says why, and the user can choose Guarded directly.

#### Why

It takes an unusual sequence: a sleeping host, an open YOLO question, a template picked underneath it and a model list
still loading. The result is safe. No session starts, no host wakes and nothing launches later by itself.

The fix looks small, probably one extra condition and a test. I'd still not schedule it, because it covers a state
almost nobody will reach. If someone is changing this part of the launcher anyway, they could include it.

#### What the user would still run into

The Guarded choice isn't kept, and the waiting template is applied later to a form that still says YOLO. Nothing
fundamental requires this, and the small fix above would remove it. A typical user wouldn't get here. Anyone who did
would see YOLO on the form before launching.

#### Doubts

The written rule says the Guarded answer drops a waiting template, so this is a real mismatch with it. Someone could
reasonably prefer the small fix for that reason.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I pick a template while the model list is loading, then decide against YOLO and click **Start guarded session instead**.
The question closes, but the form still says YOLO.

This would rarely happen to me. If it did, I'd wonder whether Farhelm had ignored the safer choice I just made.

#### Decision

Fix it together with Q2. The click switches the form to Guarded, drops the waiting template with the usual explanation,
and neither wakes the host nor launches anything.

#### Why

The user's latest choice should win, especially when it is the safer one. The written rule already says that the Guarded
answer counts as an edit and drops a waiting template.

This belongs with Q2 because both concern the same check. Restart with… and Replace with… currently avoid this problem
only through the exemption that Q2 removes. Fixing Q2 alone would spread the problem to them.

Farhelm already makes this distinction for connected hosts. Applying it to sleeping hosts needs no new state. The checks
for a changed host stay in place.

#### What the user would still run into

The template isn't applied, so they must pick it again if they still want its other settings. This isn't fundamental.
Avoiding it would need rules for merging a waiting template with a newer choice. A typical user wouldn't get here, and
Farhelm tells them that the template was dropped.

#### Doubts

None.

#### What changed

I had already said that this fix was small and could be included if someone was changing this part anyway. Q2 now means
that someone is. The deciding point was B's and C's: without this, the Q2 fix would introduce the same problem in two
more places.

Option: C Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I pick a template while the model list loads, then decide I want Guarded after all. I click **Start guarded session
instead**. The question disappears, but the form still says YOLO. When the template arrives, it changes the form again.

I'd wonder whether Farhelm understood my answer. I shouldn't have to choose Guarded twice.

#### Decision

Fix this alongside Q2. Choosing Guarded should switch the form to Guarded, discard the waiting template with the usual
explanation, and leave the host asleep until I launch again.

#### Why

The latest explicit permission choice should win. Loading the model list has no bearing on whether I can choose Guarded.

The present behavior doesn't silently launch YOLO. That makes the immediate risk modest. The sequence also requires a
pending template while the confirmation is open on a sleeping host.

The correction is worthwhile because the launcher already distinguishes an edit that cannot launch from an answer that
can. The sleeping-host check overlooks that distinction. Reusing it there also avoids making Q2's correction introduce
the same problem in Restart with… and Replace with….

Keep the existing checks against answering for a different installation or an unseen new connection.

#### What the user would still run into

The waiting template won't apply. The launcher should say so and require a fresh launch press. Someone who still wants
the template's other settings can pick it again.

Preserving selected parts of the template would require rules for combining pending edits. That would be
disproportionate for this uncommon sequence.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I pick a template while the model list loads, then decide against YOLO. I click **Start guarded session instead**.
Nothing starts, and the form tells me to wait. Permissions still says YOLO.

I'd wonder whether Farhelm understood my answer and whether the template will change it again.

#### Decision

Fix this alongside Q2. Choosing Guarded should switch the form to Guarded, discard the waiting template with the usual
explanation, and leave the host asleep until I launch again.

#### Why

The user's latest permission choice should win. Changing the draft requires neither a running host nor a loaded model
list.

The launcher already recognizes this case as an edit that cannot launch. The connected-host check honors that
distinction. The sleeping-host check overlooks it.

Replacing the exception for Restart with… and Replace with… with the existing edit-only condition addresses both
problems together. It also prevents the Q2 correction from introducing this behavior into those two modes.

#### What the user would still run into

The waiting template won't apply. Someone who still wants its other settings must pick it again. Preserving selected
parts would require rules for combining pending edits, which is disproportionate for this unusual sequence. The existing
explanation makes the outcome clear.

#### Doubts

None.

#### What changed

A correctly points out that nothing launches automatically and the user can recover easily. I wouldn't commission a
separate project for this. But A's condition for including the fix is met because Q2 changes the very same decision.

Option: C Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm in **New** or **Clone** targeting a sleeping sandbox or container with **"Confirm YOLO launch"** open, and a
template I picked is still waiting for the model list to reload. I decide against YOLO and click **"Start guarded
session instead"**. The YOLO prompt closes, nothing switches to Guarded, Permissions stays on **YOLO**, the template
stays queued, and the form tells me to wait for the model list before launching. Once the model list arrives, the
template applies onto a form still set to YOLO. I'd be surprised and worried—I explicitly asked to switch to Guarded,
not stay in YOLO.

#### Decision

Fix this immediately so clicking **"Start guarded session instead"** on a sleeping host while a template waits for the
model list switches Permissions to Guarded, drops the waiting template, and neither wakes nor launches, matching
connected hosts.

#### Why

Clicking **"Start guarded session instead"** and ending up still on **YOLO** violates both user expectations and
defaulting to the safer choice. Even though hitting a waiting template beside an open YOLO prompt on a sleeping host is
uncommon on its own, this omission was just introduced by PR #7484 in this very plan: `accepts_yolo_destination` in
`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs` added `edit_only`
(`guarded && !self.waiting_batches.is_empty()`) to the `Connected` branch and missed the sleeping-host branch 17 lines
below—the exact same line as Q2.

When `edit_only` is true, `GuardedAction::run` only switches Permissions to Guarded, calls `changed()` to drop the
waiting template, and returns without waking or launching. Replacing `self.ends_a_run()` with `edit_only` on that line
fixes both Q2 and Q3 together with zero new state and one clean regression test.

#### What the user would still run into

None. Connected and sleeping managed hosts behave identically, and clicking **"Start guarded session instead"** never
leaves Permissions on YOLO.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q3: C, final answer

#### As the user

I'm in **New** or **Clone** for a sleeping sandbox or container with **"Confirm YOLO launch"** open, and a picked
template is still waiting for the model list to reload. I click **"Start guarded session instead"**. The question
closes, Permissions stays on **YOLO**, the template stays queued, and once the model list arrives it applies onto a
still-YOLO form. I'd be surprised that my explicit switch to Guarded didn't stick.

#### Decision

Fix this immediately alongside Q2 so clicking **"Start guarded session instead"** on a sleeping host while a template
waits switches Permissions to Guarded, drops the waiting template with the usual message, and neither wakes nor
launches.

#### Why

Member A is right that hitting this in New or Clone takes an uncommon sequence and launches nothing on its own. Two
facts tip this clearly to fixing it now:

1. **Q2's fix touches the exact same line.** As Member B caught, removing `self.ends_a_run()` from
   `yolo_question.rs:367` without also adding `edit_only` there would actively introduce this same Guarded-button bug
   into **Restart with…** and **Replace with…** on sleeping hosts.
2. **PR #7484 just added `edit_only` 17 lines above** for connected hosts
   (`the_guarded_answer_drops_a_waiting_template_and_sends_nothing`) and simply missed the sleeping-host branch.

When `edit_only` (`guarded && !self.waiting_batches.is_empty()`) is true, `GuardedAction::run` only switches Permissions
to Guarded and calls `changed()` without waking or launching. Replacing `self.ends_a_run()` with `edit_only` fixes Q2
and Q3 together with zero new state.

#### What the user would still run into

Dropping the waiting template means the user must pick it again if they still wanted its other fields, which matches the
existing rule on connected hosts (`R-4VP47`). Avoiding that would require partial-template merge rules disproportionate
to this rare case.

#### Doubts

None.

#### What changed

Held Option C and updated `Limits` from `none` to `small` to note the dropped template, matching Member B. Member A's
"too rare on its own" argument doesn't hold once Q2 edits that exact line—and Member A even noted it makes sense to
include if touching this code anyway—while Member B's catch that Q2 would otherwise spread this bug to Restart with… and
Replace with… seals it.

Option: C Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I run sessions on my Mac and see Claude (Farhelm) in the launcher. I press Launch, read a notice about subscription
terms and charges, accept it, and only then learn that it needs Linux x86-64.

I'd be irritated at agreeing to something that couldn't work. Mostly I'd want it to work on my Mac. Terminal Claude
still does.

#### Decision

Keep it off on Macs for now and schedule no live-account test pass. Treat Mac support as the maintainer's choice of
priority, not as a leftover to clean up automatically.

#### Why

The agreed plan says not to enable a platform nobody has verified, and the feature is experimental. Text selection and
shared history are already agreed as next.

A dedicated live-account pass would be a manual test, which the principles advise against. Real use will show more.

The early notice is a small flaw. It normally appears once per Farhelm setup, and accepting it alone starts nothing.
Folder trust is a separate switch. Fixing it means telling the app which hosts support Claude (Farhelm), which fits
naturally with Mac work.

#### What the user would still run into

- **No Claude (Farhelm) on Mac session hosts.** Nothing fundamental is known to require this. Removing it takes an
  isolated check on a disposable Mac, then enabling it. Someone who works mainly on a Mac would plausibly hit this and
  be bothered.
- **The notice comes before the refusal.** This is avoidable as described above, and minor.
- **Real accounts and live helpers are unproven.** Automated checks with a scripted provider can't settle this.

#### Doubts

I don't know how many users run sessions on Macs. If many do, Mac support should come sooner, and B would be right.

Option: A Confidence: unsure Limits: avoidable

### Q4: A, final answer

#### As the user

On my Mac I choose Claude (Farhelm) and press Launch. I'm asked to accept a risk about subscription terms and charges. I
accept, the setting is saved for all my hosts, and only then does Farhelm say that this Mac can't run it.

I'd want to know that before being asked to accept anything. I'd also like it to work on my Mac eventually.

#### Decision

Plan a follow-up that refuses unsupported hosts before the first-use notice and suggests terminal Claude. As a separate
second step, check Mac hosts on a disposable Mac and enable them only if that succeeds. Schedule no live-account test
pass.

#### Why

Anyone trying this on a Mac host before enabling it would see the notice first. The Linux requirement is visible
beforehand only inside a collapsed setup section. Asking someone to accept a risk for something that can't run is poor
treatment, even in an experimental feature.

The host already reports whether it supports Claude (Farhelm), but the launcher doesn't receive that. Passing it along
is a modest change, and the launcher already refuses sandboxes at the same point.

The Mac step is larger, because the existing isolated check runs only on Linux x86-64. It shouldn't delay the first
step.

#### What the user would still run into

- **Macs stay unsupported until the check succeeds.** This is necessary for now, because nobody knows whether it works
  there.
- **ARM Linux hosts stay unsupported.** Nothing fundamental is known to require this. It would take the same kind of
  check. I'd expect it to bother few people, and they'd now be told up front.
- **Real accounts and live safety decisions stay unproven.** This is necessary, because Farhelm can't guarantee another
  company's service.

#### Doubts

The Mac step may turn out larger than it looks. The maintainer may prefer to do conversation history first, which
wouldn't affect the launcher step.

#### What changed

B and C persuaded me that the early notice deserves its own fix. I had tied it to Mac support, but it affects every
unsupported host and can be fixed without waiting. I also called it minor because it appears once, which gave too little
weight to its being the first thing a Mac user meets. Planning the Mac check removes the limit that I had marked
avoidable.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I use Farhelm on a Mac and try Claude (Farhelm) locally. I accept a warning about my subscription and possible charges,
then learn that the feature can't run here. I've enabled it across my helm for no immediate benefit.

I'd want to find that out before changing anything. I might still want to use it on my Linux SSH host.

#### Decision

Plan a follow-up to show host eligibility before first-use consent and verify macOS support on a disposable Mac before
enabling it. Keep the current Linux restriction meanwhile. Don't schedule a dedicated live-account or manual
verification pass.

#### Why

The unsupported-host experience is predictable on every affected first launch. The Linux requirement is behind a
collapsed setup panel. Accepting the disclosure saves a lasting preference before the refusal arrives.

The supervisor already reports platform support to the helm. Passing that information to the launcher would let it
explain the restriction and offer terminal Claude before asking for consent.

The isolated runs exercised the real SDK and CLI. Guarded checks model support and requires acceptance of automatic mode
before sending input. The scripted provider used explicit permission rules, so those runs establish no guarantee about
live safety decisions. A paid walkthrough wouldn't establish one either.

#### What the user would still run into

Mac session hosts remain unavailable pending verification. Accounts, hooks and live safety decisions can differ from the
tested setup. Farhelm can check the requested mode and surface failures, but cannot guarantee another service's
decisions or subscription coverage.

#### Doubts

Mac support may require more work than the Linux implementation suggests. Verification should determine that before
committing to enablement.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I try Claude (Farhelm) on my Mac. Farhelm asks me to accept the subscription risk and possible charges. I agree, then
discover the feature can't run on this host. I've enabled it across my helm without getting a usable session.

I'd want that explanation before changing the setting. I might still want to use Claude (Farhelm) on a Linux SSH host.

#### Decision

Plan a small follow-up to explain unsupported destinations before offering first-use consent. Keep macOS session hosts
disabled until verified on a disposable Mac, leave the timing of Mac support to the maintainer, and schedule no
dedicated live-account verification pass.

#### Why

The eligibility check prevents a lasting permission change for a launch that cannot succeed. The supervisor already
tells the helm whether it supports Claude (Farhelm). Passing that information to the launcher would also cover
unsupported Linux hosts.

The isolated runs exercised the real SDK and CLI. Guarded checks model support and requires acceptance of automatic
mode. Those checks cannot establish how Claude's live safety decisions will behave. A dedicated walkthrough would
provide limited additional assurance.

#### What the user would still run into

People working primarily on Macs still cannot use the integrated conversation locally. Terminal Claude remains
available. Removing this limitation requires isolated Mac verification and any resulting platform work. No fundamental
obstacle has been established, and Mac users could reasonably be bothered.

Live-account and subagent behavior remain unproven.

#### Doubts

I don't know how much demand there is for local Mac support relative to shared history.

#### What changed

A persuaded me that scheduling Mac enablement is a separate priority decision. C identified why the consent correction
should proceed independently of that decision. I also reconsidered my earlier classification of missing Mac support as
necessary. Lack of verification justifies withholding support today, but doesn't establish a fundamental limitation.

Option: B Confidence: confident Limits: avoidable

### Q4: C, first answer

#### As the user

I'm using Farhelm on my Mac and open **New** on my local Mac host. I see **Claude (Farhelm)** in the agent list—nothing
visible on screen warns that it requires Linux x86-64 unless I expand the setup instructions. I click **Launch**.
Farhelm asks me to accept Anthropic terms risk and turn on **Allow Claude (Farhelm)** for the whole helm. I agree, the
setting turns on permanently, and Farhelm immediately refuses me saying Claude (Farhelm) requires a Linux x86-64 host.
That's frustrating and unnecessarily widens a global opt-in for a launch that could never work there.

#### Decision

Plan a small follow-up so the launcher refuses unsupported hosts (such as macOS or Linux arm64) up front before offering
the first-use consent dialog. Keep macOS session hosts disabled until they can be verified on a disposable Mac, and
don't schedule a manual test pass for live accounts, live subagents, or Guarded mode.

#### Why

First, this is the front-door experience for every Mac desktop user trying the new option locally. PR #7484 already
added `claude_direct_supported` to the supervisor hello specifically so the helm wouldn't ask for folder trust on an
unsupported host; exposing that existing boolean on `HostView` lets `Launcher::launch_refusal` stop unsupported
connected hosts before `needs_claude_consent` pops the consent modal and flips `allow_claude_direct` on permanently.
That helps Linux arm64 and older hosts even after macOS is eventually enabled.

Second, keeping macOS disabled until verified on a disposable Mac matches the plan's safety rule, and terminal Claude
remains available on Mac. Third, scheduling a dedicated manual live-account pass conflicts with our principles against
manual testing and experimental-feature over-polishing: the production driver, adapter, and real SDK/CLI already passed
isolated end-to-end tests against a local scripted provider plus 2,344 Rust and 47 adapter tests.

#### What the user would still run into

- macOS and Linux arm64 session hosts remain unable to run Claude (Farhelm) until verified and enabled. Nothing
  fundamental prevents macOS support (verifying on a disposable Mac would remove it), but as an experimental feature
  scoped to Linux x86-64 with terminal Claude still available, this is an expected rough edge.
- Real-account behavior, live subagents, and Guarded auto mode in practice remain unverified until real experimental
  use, which is necessary without spending paid vendor turns.

#### Doubts

If the maintainer wants local macOS support soon, verifying and enabling macOS on a disposable Mac could be planned
alongside or right after the launcher check.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I use Farhelm on my Mac and try **Claude (Farhelm)** on my local Mac host. Nothing visible tells me it needs Linux
x86-64 unless I expand setup instructions. I click **Launch**, read and accept a warning about Anthropic subscription
terms and charges—turning the setting on across my whole helm—and am immediately told my host isn't supported. I'd want
to know it can't run here before accepting anything, and ideally I'd want it to work on my Mac too.

#### Decision

Plan a small follow-up so the launcher refuses unsupported connected hosts (including macOS and Linux arm64) before
offering the first-use consent dialog. Keep macOS disabled until verified on a disposable Mac (left as a separate
maintainer priority call), and schedule no manual live-account, subagent, or Guarded test pass.

#### Why

All three of us agree macOS stays disabled until verified on a disposable Mac and no manual live-account pass should be
scheduled. Where I disagree with Member A is waiting for Mac work to fix premature consent: `claude_direct_supported` is
already in supervisor `Hello` (protocol 131) and checked by helm `check_claude_policy`, so exposing it on `HostView` and
checking it in `Launcher::launch_refusal` is small, needs no disposable Mac, fixes the front-door Mac experience now,
and stays needed for Linux arm64 and older hosts even after macOS is enabled.

I also prefer keeping macOS disposable-Mac verification separate from that launcher fix (unlike Member B's combined
follow-up) so the trivial consent fix isn't blocked on Mac hardware or ahead of the agreed shared conversation history
work without the maintainer's priority call.

#### What the user would still run into

- **No Claude (Farhelm) on macOS session hosts yet.** Nothing fundamental prevents this; removing it requires an
  isolated proof run on a disposable Mac and enabling macOS. Mac desktop users who run local sessions will plausibly hit
  this and be bothered, even with terminal Claude available.
- **Live accounts, live subagents, and Guarded auto mode in practice remain unproven** until real experimental use,
  which is necessary without spending paid vendor turns.

#### Doubts

If the maintainer wants macOS local support soon, queuing disposable-Mac verification alongside or right after the
launcher check makes sense.

#### What changed

Held Option B for the launcher host-eligibility follow-up, but changed `Limits` from `small` to `avoidable` after Member
A's persuasive point that keeping macOS session hosts disabled is not fundamentally required and will plausibly bother
Mac users—making macOS timing a real maintainer priority decision rather than something to wave off as `small`. Kept
macOS verification separate from the launcher fix rather than bundling them as Member B proposed so the self-contained
consent fix isn't stalled on a disposable Mac.

Option: B Confidence: confident Limits: avoidable

### Q5: A, first answer

#### As the user

I can choose Claude in the Agent tab, follow its work, answer its questions and return to the conversation. What I'd
miss next is reading old messages after a restart and easier setup on each host. Both are already in the direct agent
plans.

#### Decision

Nothing else needs to happen because of this landing.

#### Why

I read the whole report, including its landing section. The remaining items already have a place or were deliberately
left out:

- Shared conversation history is agreed as the next larger piece of work.
- Simpler setup is listed as a later milestone.
- Voice, images, usage totals and richer controls for helpers were outside the agreed first delivery.
- The website pages belong to the separate docs workflow.
- The release note already says that the feature needs Linux x86-64 and is off by default.

The problems found during landing were fixed there. The final code matched the tested version, and the selected tests
passed. The report also mentions existing code-quality warnings, but they don't affect users and weren't caused by this
work.

#### What the user would still run into

None beyond the limits in the other answers and the features already planned or left out.

#### Doubts

I relied on the report for the test results and didn't rerun anything.

Option: A Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

I come back to a long Claude conversation and want to find my original request, copy an earlier answer and continue
where I left off. I'd also want to know whether Claude actually received my last message before I send it again.

Those are more important to me than adding another way to change models or richer controls for individual subagents.

#### Decision

Leave the remaining work as landed. Keep shared conversation history next in the existing effort, with no additional
Claude-specific follow-up from this report.

#### Why

The landed work covers the core conversation, approval, reconnect, interruption and confirmed-resume paths. The report
identifies the boundaries of the evidence clearly.

The remaining omissions were deliberate first-release choices. Model and effort changes have a route through Restart
with…. Voice is refused before recording. The existing installation requirements have setup guidance. Simplifying
distribution would need a separate decision.

The effort already covers the most consequential remaining issue, retaining earlier conversation content beyond the live
view. It should handle Claude, Codex and Antigravity together. A separate Claude history project would duplicate that
work.

#### What the user would still run into

Earlier messages can fall out of the live view, and restarting cannot establish that every outstanding prompt was
received. Shared history can address retention. Delivery uncertainty still requires evidence from the agent.

Other deferred conveniences remain unavailable, but I found no additional issue in the report that warrants changing the
agreed sequence.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

On a Linux x86-64 local or SSH host, I can enable Claude (Farhelm), follow the setup steps, run Guarded or YOLO
conversations with tool approvals, structured questions, Escape interruption, `/clear`, and Restart, and keep using
terminal Claude, Codex, and Antigravity unchanged. Apart from the specific points in Q1–Q4, nothing in the landed work
leaves me stuck or surprised.

#### Decision

Nothing else needs to happen—leave the rest of `claude-conversation` as landed and continue with the agreed shared
conversation history work.

#### Why

Checking `plans/reports/claude-conversation.report.md`, `TODO.md`, `releasing/changelog.d/claude-pane.md`, and the
landed commits confirms all acceptance goals are met: the completed TODO is removed, the changelog fragment is concise
and accurate, and the final merged tree (`8a609aff5`) passed the isolated real-SDK/CLI driver proof, local and SSH
desktop probes, 2,344 focused Rust tests, 47 Node adapter tests, GUI goldens, and spec and wording checks.

Every remaining item in the report is already handled elsewhere or deliberately outside this first experimental
delivery: website docs refreshes have their own workflow, shared SQLite history is already the agreed next effort step,
strict Clippy and spec warnings are pre-existing, and simpler per-host installation, live model/effort switching, voice,
native image input, usage totals, and per-task stop controls were explicitly deferred. Leave landed leftovers alone
until real users ask for them.

#### What the user would still run into

Deferred experimental limitations remain—installing Node.js and the SDK manually on the session host, using Restart
with… to change model or effort, no voice/native images/usage totals/individual task stop buttons—and website docs will
lag until the next docs refresh. Nothing fundamental prevents adding these later, and typical users trying an
experimental release won't be stuck by them.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

I don't like the idea that we would invest extra work just to change the timing of the consent screen, given that this
feature is currently considered experimental and we are clearly going to fix macOS support as part of the effort.
