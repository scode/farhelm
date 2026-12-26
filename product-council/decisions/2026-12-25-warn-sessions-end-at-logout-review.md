# Follow-ups after warning when Linux sessions end at logout

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of warn-sessions-end-at-logout
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm now warns when a Linux host does not keep user sessions running after logout, offers a **Keep sessions running**
button for container hosts in New session and in Settings → Containers, and records an administrator's command when a
Linux host refuses to turn that setting on during host setup or an automatic Update. Three follow-up questions came out
of reviewing these changes:

1. **Where keyboard focus lands when Keep sessions running disappears:** When a keyboard user presses Enter or Space on
   **Keep sessions running** and it succeeds, the warning and button vanish and keyboard focus falls back to the closest
   remaining control. In New session, pressing Enter on most nearby controls starts the session immediately, so a quick
   second Enter can launch a half-configured session. In Settings → Containers, if two warned container hosts sit next
   to each other, focus moves to the next host's **Keep sessions running** button, where a quick second press turns the
   setting on for that second host with no button in Farhelm to undo it (or onto a nearby leftover container's Delete
   button, which asks first). Should Farhelm leave focus fallback as it is, fix both places now in a small standalone
   change, or combine them with existing planned work for other disappearing Settings buttons in New session?
2. **Host setup and Update warnings hidden when the row closes:** When Linux host setup or an automatic Update finishes
   cleanly except that the host refused to keep sessions running after logout, Farhelm puts the warning and
   administrator's command inside that host's row. When the host list's **Details** toggle is off, a finished setup row
   collapses automatically, and an automatic Update never opens the host row at all, so a user who does not open the row
   by hand can miss the warning until their sessions end at logout. Should Farhelm leave host row expansion as it is,
   plan a follow-up that surfaces completed-with-warning runs visibly across host setup and Updates, or make a narrow
   patch only for the logout-warning case?
3. **Anything else needed now that these changes are in place:** Does anything else in these changes need a follow-up or
   fix?

## As the user

1. I am configuring a container session from the keyboard, or reviewing hosts in Settings → Containers. I press Enter on
   **Keep sessions running**, nothing seems to happen for a moment while Farhelm checks the host, and I tap Enter again
   just as the button disappears. In New session, an unfinished session starts; in Settings → Containers, I silently
   turn the setting on for the next host's account with no button in Farhelm to turn it back off. I want a stray second
   press after the button vanishes to hit something harmless.
2. I add a new Linux host, see setup finish, start overnight agents, and close my laptop—or an automatic Update runs in
   the background while Hosts is closed. The host refused to keep sessions running after logout, so Farhelm recorded the
   warning and the administrator's command inside the host's row, then folded the row shut (or never opened it). I never
   see the warning until my sessions end when I log out.
3. I press **Keep sessions running** on a slow container host. After a wait, Farhelm tells me the host did not answer in
   time and that the warning will disappear if the change succeeds. Soon afterward the warning disappears—so I assume my
   sessions are safe—even though Farhelm merely failed to read the setting and sessions will still end at logout.
   Separately, if I leave Settings or New session open for several minutes while a host entry with no active sessions
   yet has its address repointed at a different machine or account, pressing **Keep sessions running** beside the old
   warning enables the setting on that replacement machine or account without telling me first.

## Decision

1. **Where keyboard focus lands when Keep sessions running disappears — tentative:** Recommendation: fix both places now
   in one small standalone change so that when a focused **Keep sessions running** button disappears (and the user has
   not already moved focus elsewhere), keyboard focus moves to a harmless, non-launching, non-side-effecting
   control—**More options** on the Agent tab of New session, a harmless non-launching control (such as a short status
   line or link to Containers settings) on the Command tab (which has no **More options** button), and **Refresh** in
   Settings → Containers—following the same safe-focus rule as planned work for other disappearing New session buttons
   without waiting for unrelated custom-agent work bundled into that item. (Sending focus to Cancel in New session was
   turned down because a stray Enter on Cancel discards the user's draft; waiting to combine with that planned New
   session work was turned down by two of three council members because it also carries unrelated custom-agent work and
   does not cover Settings → Containers.)
   - _Limits:_ After the warning clears, a keyboard user must Tab back from the safe landing control before launching or
     moving to another host, and a stray Enter can toggle **More options** or refresh the Containers list (avoidable by
     moving focus to a non-interactive spot that ignores Enter or by briefly ignoring fresh input; small because both
     actions are harmless and reversible).
2. **Host setup and Update warnings hidden when the row closes — confident:** Plan a follow-up so that any host setup or
   automatic Update that finishes with a warning—not only a refused logout-survival check—leaves a persistent,
   plain-language warning indicator on the closed host row, flags the host for attention when Hosts is closed, survives
   restarting Farhelm until fixed or dismissed, and reveals the administrator's command when the row is opened. (A
   narrow patch that only keeps the setup row expanded was turned down because it still misses automatic Updates when
   Hosts is closed and leaves other completed-with-warning runs silent.)
   - _Limits:_ If an administrator enables the setting outside Farhelm, the warning note can stay visible until the next
     Update, recheck, or dismissal (avoidable with background rechecking; small). If an administrator refuses to enable
     the setting, Farhelm cannot guarantee sessions will survive logout and can only keep the risk and remedy visible
     (necessary, because host policy is outside Farhelm's control). On a locked-down host where the setting cannot be
     changed, a dismissed warning must not nag on every Update while remaining inspectable in Hosts (avoidable by
     remembering the dismissal cleanly; small).
3. **Anything else needed — tentative:** Recommendation: plan a small follow-up for two container-host warning gaps
   (confident on the first, tentative on the second):
   - **Keep confirmed warnings across unreadable checks (all three council members agree):** Once Farhelm has confirmed
     that a container host will end sessions at logout, do not let a later unreadable check silently clear the
     warning—especially after a timeout that promised the warning would disappear only if the change succeeded. Instead,
     tell the user Farhelm could not verify whether the change took effect, while continuing to stay quiet on hosts
     whose setting has never been readable.
   - **Bind the button to the shown machine and account (recommended by two of three council members):** Tie **Keep
     sessions running** to the specific machine and account whose warning was shown, so if a host entry with no active
     sessions has since moved to another machine or account after Farhelm's earlier check expires (about five minutes
     later), Farhelm refreshes the warning and asks again instead of changing the replacement account silently.
   - _Limits:_ When a host stops answering, Farhelm cannot prove whether the setting changed until a later check gets
     through, so the warning stays up in the meantime (necessary, because Farhelm cannot know sooner). If a host entry
     changes to another machine or account, the user must review the refreshed warning and press the button again
     (necessary for consent). Two smaller leftovers remain: an opened host row currently repeats the same setup-warning
     paragraph twice (avoidable and small; best tidied up alongside the host-row warning follow-up above), and the user
     documentation still needs to mention the case where Linux hosts end sessions at logout (avoidable and small;
     already queued for the next documentation refresh).

## Why

1. **Disappearing Keep sessions running focus:** Because the button stays visible while Farhelm rechecks the host, a
   quick second Enter is natural user behavior. Both surfaces already have focus-recovery machinery for vanishing
   controls (`focus::recover_in_layer_to` / `layers::return_instead_to` in the launcher, used for finished snapshot
   builds, and `choices::RefreshFocus` in `crates/gui/farhelm-gui/src/settings/containers.rs`, used for vanished
   leftover containers). Extending `Containers::follow` when `lingering_command` clears is a few lines, and redirecting
   launcher focus in `crates/gui/farhelm-gui/src/launcher/view/placement.rs` only needs a safe non-launching fallback on
   the Command tab (where **More options** does not exist; Cancel is unsafe because Enter discards the draft). The
   existing Immediate TODO in `TODO.md` ("Return launcher focus to a safe non-billing control when a Settings button
   disappears, and carry the required custom agent ID into Add custom agent for Restart with…") covers `open_setup` and
   `open_fix`, carries unrelated custom-agent registration work, and omits Settings → Containers, so fixing both places
   now avoids waiting on unrelated work while following the same safe-focus rule.
2. **Collapsed host setup and Update warnings:** Running user sessions are at stake, and hiding the warning and
   `sudo loginctl enable-linger` command the instant setup completes defeats the purpose of recording them. In
   `crates/gui/farhelm-gui/src/hosts.rs`, `disclosed()` currently treats `RunStatus::Completed` with
   `StepStatus::Degraded` identically to a clean completion and clears the warning indicator, `Collapse` only exists
   while `RunStatus::Running`, and `R-ZCG2R`/`R-0JGEP` govern row expansion. Run history also lives only in memory, so
   reopening Farhelm loses the warning unless persisted or rechecked. Planning this as a general follow-up (building on
   the existing highest-priority `review_feedback_queue/host-setup-warning-hidden-after-success.md`) covers automatic
   Updates when Hosts is closed, handles all degraded completed runs consistently, avoids nagging across future Updates
   once dismissed, and lets us remove the duplicate warning text shown inside an opened host row (`hosts/progress.rs`
   plus `provisioning/service.rs`).
3. **Unreadable re-checks and stale target identity:** Auditing `crates/farhelm-helm/src/environment/podman_probe.rs`
   turned up two concrete gaps:
   - Lines 1340–1346 map both `Lingering::On` and `Lingering::Unknown` to `lingering_command: None`. After the 20-second
     timeout, `enable_lingering` spawns `check_again`, whose `read_lingering` uses a 5-second timeout; on the same slow
     or stuck-`logind` host that just timed out, `read_lingering` can return `Unknown`, silently erasing both the
     warning and the timeout notice right after Farhelm promised the warning would disappear if enabling succeeded.
     Preserving the last confirmed `Off` state across `Unknown` re-checks (while keeping an initial `Unknown` quiet) is
     a small fix that prevents false reassurance about running work.
   - Lines 1639–1652 take only `host: HostId` in `enable_lingering` and call `self.fresh(store, host)`. On an unused
     container host whose 5-minute probe cache has expired, `claim_podman_place_with_twin` can silently overwrite
     `podman_place_claims` with a newly observed machine or account and run `enable-linger` against that new identity
     without re-asking. Existing tests check an expired cache and a changed machine separately, missing their
     combination. Binding the button to the observed machine/account identity closes that gap cleanly.
   - Everything else in commits `635193864` (#6138) and `be0ae9523` (#6155) is already covered or tracked
     (`website/docs-notes.d/linux-hosts-without-lingering.md` for docs,
     `review_feedback_queue/logout-ended-sessions-give-no-cause.md` for post-logout exit explanations).

## Where the members differed

- **Q1:** In round 1, B chose Option B (fix both places now in a small standalone change), while A and C chose Option C
  (bundle with the existing Immediate TODO for disappearing launcher Settings buttons). After the chair verified that
  the existing TODO covers `open_setup` and `open_fix`, carries unrelated custom-agent work, and omits Settings →
  Containers, A moved from C to B in round 2, leaving a 2–1 split (A and B for Option B; C holding Option C). All three
  agreed on the user-visible behavior (moving focus to a harmless non-launching control in both places, keeping Cancel
  out of the fallback, and preserving any deliberate focus move). The best argument against a standalone fix (C's
  position) is that the Command tab has no **More options** button, so fixing it standalone requires picking a
  Command-tab focus target before the Immediate TODO settles one unified launcher focus rule across all tabs and modes.
- **Q2:** All three members agreed unanimously and confidently on Option B from round 1.
- **Q3:** In round 1, A and C chose Option A (nothing else needed beyond Q1–Q2), while B chose Option B after spotting
  the unreadable-check clearing and stale machine/account identity gaps in `podman_probe.rs`. After the chair verified
  both code paths, A and C both moved to Option B in round 2. Correction to the script's comparison: although all three
  finished with `Option: B` and `Confidence: confident`, they did not agree on the full scope—all three agreed that an
  unreadable re-check must not silently clear a confirmed warning, and B and C also wanted to bind the button to the
  shown machine and account identity, whereas A argued the changed-machine half needs no work. The best argument against
  binding the button's identity (A's position) is that it requires an unused host entry whose address was repointed plus
  an expired 5-minute cache, and the command still verifies the machine it finds before changing a benign setting on the
  user's own account at the host Farhelm was pointed to. Because of that scope split, Q3 is recorded as tentative
  overall (confident on the unreadable-check fix, tentative on identity binding).

## Members' answers

### Q1: A, first answer

#### As the user

I'm setting up a container session by keyboard. I press Enter on **Keep sessions running** and nothing seems to happen
for a moment. I press Enter again just as the button goes away, and a half-configured session starts. In Settings, the
same second press could change a login setting on another server. I'd want the extra press to do nothing important.

#### Decision

When the button disappears, keyboard focus goes somewhere harmless: **More options** in New session, **Refresh** in
Settings → Containers. Build this with the already planned fix for disappearing Settings buttons, as one rule.

#### Why

- **The second press is natural.** The button goes only after Farhelm rechecks the host, so there is a pause that
  invites it.
- **The result isn't what I asked for.** Farhelm also has no button to undo the change on the second host.
- **It's cheap.** Finished snapshot builds and the leftover containers list already move focus this way.
- **It's the same problem as the planned fix.** The maintainer agreed with that direction for the launcher. The plan
  must explicitly add this button and the Containers page, which the TODO entry omits.
- **Command sessions have no More options.** There, a short "Sessions will keep running" line could replace the button
  and hold focus. Cancel is a poor target, because a stray Enter discards the draft.

#### What the user would still run into

- I must Tab onward before Enter launches. Nothing fundamental requires that, but it's harmless and few would mind.
- Until the plan lands, the stray press remains possible.

#### Doubts

A small separate fix (B) would give the same behavior sooner. I read the code and didn't run it.

Option: C Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I press Enter on **Keep sessions running** and nothing seems to happen, so I press it again just as the button
disappears. An unfinished session starts, or another server's login setting changes. I'd want the extra press to do
nothing important, and I'd want that fixed soon.

#### Decision

Fix both places now, in one small change. When the button disappears, focus goes to a harmless control: **More options**
in New session, **Refresh** in Settings → Containers. Focus I've already moved elsewhere stays put.

#### Why

- **The second press is natural**, because the button lingers while Farhelm rechecks the host.
- **It's cheap.** Finished snapshot builds and the leftover containers list already work this way.
- **Command sessions have no More options.** There, a short "Sessions will keep running" line could take the button's
  place and hold focus. Cancel is a poor target, because it discards the draft.
- **The planned launcher fix should follow the same rule**, but this needn't wait for it.

#### What the user would still run into

I must Tab onward before Enter launches, and an extra Enter may open options or refresh the list. Nothing fundamental
requires that, but it's harmless.

#### Doubts

The Command tab needs a small design choice. I read the code and didn't run it.

#### What changed

I moved from C to B. I had bundled this to get one consistent rule. But the TODO entry also carries unrelated
custom-agent work, and its suggested targets (the Recipes button, or Cancel in Restart with…) don't suit these two
places. Waiting gains little. C is right that the rule should be shared, and a small change can still follow it.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I’m setting up a container session and press Enter on Keep sessions running. The host takes a moment to respond. I press
Enter again just as the warning disappears, and suddenly my unfinished command is running.

In Settings, the same habit could change how another machine handles everything my account runs. I might never notice
that happened.

#### Decision

Fix both places now. Move focus to a harmless control when the focused warning disappears, preserving my draft and
leaving any control I deliberately moved to alone.

#### Why

A second press is ordinary input, but Farhelm chooses what receives it. There’s no good reason to choose something that
starts work or changes another account’s settings.

The launcher already handles disappearing snapshot-build buttons this way. Settings already sends focus to Refresh when
a container’s Delete button disappears. Both have suitable machinery for this fix.

More options works for agents. For commands, provide a safe destination such as a link to Containers settings. Cancel is
a poor fallback because it can discard a draft.

The existing launcher follow-up should use the same rule, but it also covers unrelated custom-agent work. I wouldn’t
wait for it.

#### What the user would still run into

A second Enter might open options or refresh the list. Preventing even that would require a passive focus destination or
ignoring fresh input. Neither seems worthwhile for a harmless, reversible action.

#### Doubts

The cited `settings-links-at-control` council record is missing from this checkout. The sandbox decision and the
existing TODO independently support this approach.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I press Enter on Keep sessions running and wait for the host to respond. I press it again just as the button disappears.
My unfinished session launches, or I change an account setting on another host without realizing it.

I want to continue configuring the same session or host without worrying about where Enter might land.

#### Decision

Fix both places in a small follow-up now. Use More options when available, a harmless focus destination on the Command
tab, and Refresh in Settings → Containers.

#### Why

The consequences include an account-wide setting change that Farhelm cannot undo. The existing launcher and Settings
focus mechanisms already support choosing a safe destination when a control disappears.

Apply one rule across these cases. Only redirect focus if the disappearing control still holds it, including when
returning from another dialog. Preserve any deliberate move elsewhere.

The existing TODO also requires work on custom-agent registration. Neither that work nor the disappearing sandbox
Settings buttons need to be finished before these two cases can be fixed.

#### What the user would still run into

A stray Enter could toggle More options or refresh the list. A passive focus destination would prevent even that, but
these actions are harmless and reversible.

#### Doubts

None.

#### What changed

I still favor B. Both other members make a good case for sharing the rule. The existing focus mechanisms already give us
that opportunity. Bundling the changes offers little additional consistency and makes this fix wait for unrelated work.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I am creating a new container session or checking Settings → Containers with the keyboard. I see the warning that
sessions may end at logout, Tab to **Keep sessions running**, and press Enter. Nothing appears to happen for a moment
while Farhelm checks the host, so I tap Enter again just as the warning disappears. In New session, my second Enter can
launch a half-configured session immediately. In Settings → Containers, if two warned hosts sit next to each other, my
second press immediately turns lingering on for the second host—with no button in Farhelm to undo it. I want a stray
second press after a button vanishes to land somewhere harmless.

#### Decision

Address this together with the existing open work for disappearing launcher Settings buttons, so disappearing action
buttons in New session and Settings → Containers consistently move keyboard focus to a safe, non-launching,
non-side-effecting control.

#### Why

In New session, nearly every nearby control (Container host, Recipe, Name, and the Agent/Command tabs) launches on
Enter. **More options** is safe on the Agent tab but disappears on the Command tab, and the existing Immediate TODO for
`open_setup` and `open_fix` already has to establish one consistent safe target across launcher tabs and modes. Solving
all disappearing launcher helper buttons in one plan avoids divergent ad-hoc targets (principle 12). In Settings →
Containers, `Containers` already has `choices::RefreshFocus` to route vanished leftover rows to **Refresh**; extending
`Containers::follow` to trigger it when a host's `lingering_command` clears is minimal and matches the maintainer's
2026-12-26 agreement on `sandbox-launcher-polish`.

#### What the user would still run into

After the warning clears, I have to Tab back from the safe landing control (such as **Refresh** or a non-launching
launcher control) to continue configuring the session or reach another host, and a stray Enter may trigger a harmless
refresh or toggle. Nothing fundamental requires moving away from the button's spot—a brief Enter pause or disabled
placeholder would avoid it—but this is harmless and small.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I am setting up a container session or checking Settings → Containers with the keyboard. I press Enter on **Keep
sessions running**, pause while Farhelm checks the host, and press Enter again just as the warning disappears. In New
session, that stray press can launch a half-configured session immediately; in Settings → Containers, it can turn
lingering on for the next warned host without asking and with no way in Farhelm to undo it. I want a stray press after
the button vanishes to do nothing consequential.

#### Decision

Address this together with the existing open work for disappearing launcher Settings buttons, establishing one
consistent rule so disappearing action buttons in New session and Settings → Containers always move keyboard focus to a
safe, non-launching, non-side-effecting control.

#### Why

In New session, nearly every nearby control launches on Enter, and **More options** does not exist on the Command tab.
That is the exact same safe-target design problem the existing Immediate TODO for `open_setup` and `open_fix` must solve
across launcher tabs and modes. Solving them in one plan follows principle 12 instead of inventing an ad-hoc Command-tab
control (such as a new link to Containers settings) in a standalone patch only to redesign or diverge from it next. In
Settings → Containers, reusing `choices::RefreshFocus` when `lingering_command` clears is a few lines. The existing TODO
is already in `Immediate`, so bundling adds minimal delay while keeping one coherent launcher focus contract.

#### What the user would still run into

After the warning clears, I have to Tab back from the safe control (such as **Refresh** or a non-launching launcher
control), and an extra Enter may trigger a harmless refresh or toggle. Nothing fundamental requires moving away from the
button's spot, but this is harmless and small.

#### Doubts

None.

#### What changed

I held Option C. Member B rightly notes that the existing TODO entry also carries an unrelated custom-agent ID fix and
omits Settings → Containers, so a standalone fix (B) could ship slightly sooner. That doesn't outweigh principle 12:
because the Command tab has no **More options** button, an isolated fix would have to invent a one-off safe target in
the launcher right before the Immediate TODO settles the same rule for `open_setup` and `open_fix`.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I add a server, see it connect, start agents and close my laptop. Overnight the server ends them. Farhelm knew this
could happen and had the command to prevent it, but the message folded away as setup finished. I'd be angry. With an
automatic Update, I'd never have known there was a message.

#### Decision

Plan a follow-up. A setup or Update that finishes with a warning leaves a visible note on the host's closed row. If
Hosts wasn't open, the host also gets a mark in the sidebar. The note stays, even after restarting Farhelm, until the
problem is fixed or I dismiss it.

#### Why

- **Running work is at stake**, and this is the only notice about this particular host.
- **Expanding the row isn't enough.** It doesn't help when Hosts is closed, which is the usual case for automatic
  Updates.
- **The cause is general.** Farhelm treats "finished with a warning" as plain success and clears its warning mark. Fix
  that for every such warning, not just this one.
- **The note must survive a restart.** Farhelm keeps the finished run only in memory, and closing the app is exactly
  when this matters.
- **Don't nag.** Opening Hosts should clear the sidebar mark. A dismissed note shouldn't return with every Update.
- **It's already recorded.** `host-setup-warning-hidden-after-success.md` sits in the review queue at highest priority.
  Plan that item instead of adding a duplicate.

#### What the user would still run into

- If an administrator fixes the setting outside Farhelm, the note may stay until the next Update or until I dismiss it.
  A recheck would remove this limit. It's a minor annoyance.
- Until the plan lands, the warning stays easy to miss.

#### Doubts

Nobody has watched sessions end this way. The claim comes from systemd's documentation.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I add a Linux host, see setup finish, and start an overnight job. I close Farhelm expecting to come back to a running
session. The next morning it’s gone.

I might remember that setup mentioned this possibility. I had no reason to think it actually happened on my host. An
automatic update gives me even less reason to look.

#### Decision

Show a persistent, plain-language warning on the folded host row and flag the host for attention when Hosts is closed.
Opening the row should reveal the administrator’s command. Apply the same treatment to other completed runs with
consequences that need attention.

#### Why

The important distinction is whether I can rely on my sessions surviving, even when installation succeeded.

The current interface loses both opportunities to tell me. A completed run stops expanding the setup row and clears its
action’s warning mark, even when a step reported a warning. Automatically expanding rows alone would still miss someone
working outside Hosts.

Keep the user’s expansion choice. Treat the warning as a property of the host until resolved, and distinguish it from a
failed installation. The current run history lives in memory, so reopening Farhelm needs some way to recover or recheck
the warning.

#### What the user would still run into

An administrator may refuse the change. Farhelm cannot guarantee that sessions survive under that policy. It can explain
the risk and show the remedy without blocking work.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I add a new Linux host, read the setup question promising that if lingering is refused I will be shown the
administrator's command, and confirm. Setup runs with the host row open, lingering is refused, and the instant the last
step finishes, the row snaps shut before I can read or copy the command. On an automatic Update, the host row never
opens at all and nothing in Hosts indicates a warning. Unless I happen to turn Details on, I will not find out until my
sessions die when I log out.

#### Decision

Plan a follow-up so that when host setup or an Update finishes with a warning—including a refused lingering step—Farhelm
keeps the warning visible (such as keeping a setup row open with a way to collapse it, or showing a warning indicator on
the collapsed host row), and apply that consistently to any degraded host setup or Update outcome.

#### Why

Hiding the warning and `sudo loginctl enable-linger` command the moment setup succeeds defeats the purpose of adding
them and violates "don't fail silently." Fixing this as a small general plan rather than a lingering-only patch is
better because `disclosed()` in `hosts.rs` currently treats any `RunStatus::Completed` with `StepStatus::Degraded`
identically to a clean completion, `Collapse` only exists while `RunStatus::Running`, and `R-ZCG2R`/`R-0JGEP` govern row
expansion. Planning it properly also lets us decide how automatic Updates surface a warning without nagging endlessly on
hosts where the user lacks admin access, and lets us stop showing the same long warning paragraph twice when the row is
open.

#### What the user would still run into

On a locked-down host where I cannot get an administrator to enable lingering, a warning marker on the host row in Hosts
may remain visible across future Updates until collapsed or dismissed. Nothing fundamental requires repeating it after I
have seen it, but because it lives inside the Hosts panel rather than interrupting my terminal, the annoyance is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I choose a container host, read that sessions may end at logout, and press the button or copy the command. That works
and tells me what I need. Beyond Q1 and Q2, I can't think of an ordinary situation where I'd be stuck.

#### Decision

Nothing else needs to happen for this plan.

#### Why

- **The main cases are covered.** The warning appears where I choose a container host and where I manage them. Launching
  still works, and a refusal leaves the administrator's command on screen.
- **The documentation gap is recorded.** A note for the next docs refresh covers the pages that promise sessions keep
  running.
- **The after-the-fact gap is recorded.** `logout-ended-sessions-give-no-cause.md` covers sessions that were ended by a
  logout and only say "Exited". It also suggests confirming the behavior on a disposable machine, which would be worth
  doing when that item is planned.

#### What the user would still run into

Nothing fundamental requires any of these, but few users would be bothered:

- An opened host row shows the same long message twice. The Q2 work should show it once.
- If a slow host refuses after 20 seconds, the reason is only in the log. The warning and the command stay visible.
- The container warning appears only in New session and Settings, so a launch that skips both doesn't show it. A mark on
  the host would remove that limit, and could be considered with Q2.

#### Doubts

The whole feature rests on behavior nobody has observed. If it turned out to be wrong, the warnings would be needless
but harmless.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I press **Keep sessions running** on a struggling server. Farhelm says it didn't answer in time, and that the warning
will disappear if the change succeeds. The warning disappears, so I close my laptop. In fact Farhelm merely failed to
read the setting, and my agents may be stopped.

#### Decision

Make a small fix. Once Farhelm has seen that a host may end sessions at logout, the warning stays until Farhelm confirms
the setting is on. A failed check never clears it. The other point, about a host entry that now reaches a different
machine, needs no work.

#### Why

- **It's false reassurance about running work.** Farhelm promises that a disappearing warning means success, but a
  failed check looks the same.
- **One cause can trigger both halves.** A stuck login service can delay the change and then make the follow-up check,
  which waits five seconds, fail too.
- **The fix is small.** Keep the last clear "off" for the same machine and account when a new check can't tell. A host
  that never gave a clear answer still shows nothing, as planned.
- **The changed-machine case is different.** It needs an unused host whose address now leads elsewhere, plus an expired
  check. Farhelm verifies the machine it finds before acting. The result is a harmless setting on my own account at the
  host I pointed Farhelm to.

#### What the user would still run into

- The warning can stay a while after a successful change, until a check gets through. That is necessary, since Farhelm
  can't know sooner.
- In the changed-machine case, the setting could turn on for an account I wasn't shown. Sending the shown identity with
  the press would prevent it. Typical users won't meet this.

#### Doubts

I found this by reading the code. A stuck login service is uncommon, and a later successful check would bring the
warning back.

#### What changed

I moved from A to B. Member B's second point is correct and contradicts what Farhelm tells the user. Their first point
is also accurate, but too rare and mild to act on.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I leave Settings open while configuring a remote machine. Later, its SSH shortcut points to a replacement machine or
another account. I return and press Keep sessions running beside the old warning.

I expect Farhelm to change the account I was shown. If it discovers a replacement, I want to see that before agreeing to
anything.

I’d also be concerned if a warning disappeared simply because Farhelm could no longer check the setting.

#### Decision

Bind the button to the machine and account whose warning I saw. Ask me to choose again if either changed. If a
previously confirmed warning becomes impossible to verify, say so instead of silently clearing it.

#### Why

The button changes an account-wide setting. The existing identity check protects against a machine changing between
verification and execution, but the request carries only the host entry’s ID.

After five minutes, pressing the button can trigger a fresh check. An unused container host can acquire a different
machine and account during that check. The command then verifies the **new** identity. The tests cover an expired check
and a changed machine separately, missing their combination.

There’s a second ambiguity. An unreadable setting and a confirmed enabled setting both remove the warning. That’s
particularly misleading after a timeout, when Farhelm explicitly says the warning will disappear if the change succeeds.

#### What the user would still run into

A changed destination requires another deliberate press. An unreachable host can leave the outcome unknown until it
answers. Both follow from the information and consent Farhelm actually has.

#### Doubts

I established the changed-destination case by reading the code, without reproducing it against real hosts.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I leave Settings open while replacing a development machine. Later I press Keep sessions running beside a warning I read
earlier. If the connection now reaches another machine or account, I expect Farhelm to tell me before changing anything
there.

Separately, if a slow host stops answering and its warning disappears, I’ll assume my sessions are safe to leave
running.

#### Decision

Make the button apply only to the machine and account whose warning I saw. If either changes, show the updated
information and require a new press. When a previously confirmed warning becomes unreadable, explain that Farhelm could
not verify whether the problem was resolved.

#### Why

The command verifies the machine and account against the most recent check. Once the five-minute check expires, that can
be a different identity from the one behind the displayed warning. An unused host can acquire a different identity
during that refresh.

The existing tests address an expired check and a changed machine separately. The combination matters because the
setting affects everything the account runs.

There’s also a misleading outcome after a timeout. Farhelm tells me the warning will disappear if the change succeeds,
yet an inconclusive check removes it too. Preserve uncertainty without introducing warnings on every host that has never
supplied a readable answer.

#### What the user would still run into

A changed destination needs fresh consent. An unresponsive host can leave the outcome unknown. Both are necessary.

#### Doubts

None.

#### What changed

The chair’s verification strengthens my original decision. The other members identified legitimate minor leftovers, but
neither addresses these two ways Farhelm can misrepresent what I authorized or what succeeded.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

Host setup now warns me before and after when sessions may end at logout, gives me the administrator's command on
refusal, and container hosts warn me in both New session and Settings → Containers with a working **Keep sessions
running** button that stays responsive even on slow hosts. Beyond the focus landing and collapsed-row issues in Q1–Q2,
nothing else gets in my way.

#### Decision

Nothing else needs to happen beyond Q1–Q2.

#### Why

Inspecting commits `635193864` and `be0ae9523` shows the core behavior is solid: `linger_admin_command` strictly
validates account names before building the `sudo` command, `ENABLE_LINGER_SCRIPT` treats already-enabled lingering as
success so Updates do not warn needlessly, `ENABLE_LINGER_TIMEOUT` was already raised to 60 seconds during landing for
hung `logind` buses, `settle_refusals` clears stale refusals from both surfaces, and the Gemini 4 Neon wording review
fixes landed. The remaining items are already handled or minor: user documentation is queued in
`website/docs-notes.d/linux-hosts-without-lingering.md`, late refusals after 20 seconds deliberately leave the warning
and admin command visible on screen, and repeating the same degraded warning paragraph twice inside an opened host row
(`hosts/progress.rs` plus `provisioning/service.rs`) is minor clutter best tidied up as part of Q2's follow-up rather
than a separate track.

#### What the user would still run into

Until the next documentation refresh, the website docs do not mention the lingering exception, and opening a host row
after a refused linger step repeats the same warning text once on the step and once below the step list. Both are
avoidable and small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I press **Keep sessions running** on a slow container host. After 20 seconds, Farhelm tells me the host did not answer,
that it may still turn lingering on, and that if it does, the warning will disappear. Moments later the warning
disappears—so I assume my sessions are now safe—even though Farhelm actually failed to read the setting and lingering is
still off. Separately, if I leave Settings or New session open for several minutes while an unused host's SSH target
changes to another machine or account, clicking **Keep sessions running** beside the old warning silently enables
lingering on that new account without showing me the change first.

#### Decision

Plan a small follow-up for two container-lingering gaps: do not let an unreadable re-check silently clear a previously
confirmed warning (say that Farhelm could not verify it instead), and bind **Keep sessions running** to the machine and
account whose warning was shown so a changed destination asks again instead of acting silently.

#### Why

Inspecting `podman_probe.rs` confirms both gaps. First, `Lingering::On` and `Lingering::Unknown` both map to
`lingering_command: None` (lines 1340–1346). After the 20-second timeout, `enable_lingering` spawns `check_again`, whose
`read_lingering` uses a 5-second timeout; on the very slow host that just timed out, `read_lingering` can easily return
`Unknown`, erasing both the warning and the timeout message right after Farhelm promised "If it does, this warning will
disappear." Keeping an initial `Unknown` silent honors the original rule, while preserving or flagging a confirmed `Off`
that became `Unknown` prevents false reassurance (principles 4 and 5). Second, `enable_lingering` takes only
`host: HostId`, and on an unused host whose 5-minute cache expired, `claim_podman_place_with_twin` silently overwrites
`podman_place_claims` with the new machine/account and runs `enable-linger` there without re-confirming. Binding the
button to the observed check/place identity closes that gap cleanly.

#### What the user would still run into

If a destination changed to another machine or account, I must review the refreshed warning and press again; if a host
stops answering, Farhelm cannot prove whether lingering turned on (both necessary). Until the queued docs refresh runs,
website docs still omit the lingering exception, and an opened host row repeats the degraded setup text twice until Q2
tidies it up (avoidable and small).

#### Doubts

None.

#### What changed

I changed from Option A to Option B. Member B's code audit caught two concrete behaviors I missed in Round 1—most
critically that `Unknown` silently clears a confirmed `Off` warning right after Farhelm promises the warning will
disappear only if enabling succeeded. Both are small to fix and directly protect user trust.

Option: B Confidence: confident Limits: small
