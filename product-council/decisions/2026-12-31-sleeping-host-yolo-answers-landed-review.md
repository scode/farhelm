# Leftovers from stopping unseen sleeping-host wakes in YOLO Restart with… and Replace with…

- Outcome: confident
- Reserved: yes, Q1 concerns waking a sleeping billed sandbox without a visible notice on screen
- Asked by: landed-plan review of sleeping-host-yolo-answers
- Commit: f92ccd8a264e355ddea86e6223422c88cef75862
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After stopping unseen sleeping-host wakes on YOLO confirmation answers in Restart with… and Replace with… (and fixing
Guarded clicks while a selected template is still waiting for the host's model list), two questions remained:

- **Q1 (Scrolled-down Restart with… / Replace with… hiding a sleeping-host notice):** In a shorter window where you
  scroll down to lower fields in Restart with… or Replace with…, the host field at the top (which displays the
  sleeping-host warning) can scroll out of view while nothing beside the Restart or Replace button at the bottom shows
  the host fell asleep (unlike New and Clone, which pin the sleeping-host label beside Launch). If a sandbox suspends
  while you are scrolled down, clicking Restart or Replace can wake a billed sandbox without a visible notice on screen.
  Should Farhelm pin the sleeping-host label beside Restart and Replace now, plan it, or leave it in the review queue?
- **Q2 (Anything else):** Does anything else from this sleeping-host change need attention?

## As the user

- **Q1:** I open Restart with… or Replace with… on a cloud sandbox, scroll down to adjust model or effort settings, and
  get pulled away long enough for the sandbox to auto-suspend. When I return, the top host field is scrolled out of
  sight and the bottom button visibly says only Restart or Replace. I click it and wake a billed sandbox without seeing
  on screen that it had gone to sleep — even though New and Clone already show a "Host: Suspended" label right next to
  Launch.
- **Q2:** If a sandbox or container falls asleep right before I answer a YOLO question in Restart with… or Replace
  with…, Farhelm discards that answer, refreshes the form to show the sleeping host and warn that launching will wake
  it, and waits for a fresh press without saving "Start YOLO sessions without asking". Clicking Guarded while a template
  waits switches to Guarded immediately and drops the waiting template with a clear notice.

## Decision

- **Q1 — Confident:** Make a small direct fix now to display the same pinned "Host: Suspended" or "Host: Stopped" label
  beside the Restart and Replace buttons in Restart with… and Replace with… that New and Clone already show beside
  Launch (keeping existing wake-consent checks intact and removing the queued review finding).
  - _Limits:_ In an unusually tiny window where the entire dialog card itself scrolls, the footer can scroll off until
    scrolled back (necessary given finite screen height), and if the host falls asleep an instant before a click, the
    user still clicks again once the notice appears (necessary so they can see and decide about waking it). Deferring
    this to a full plan or leaving it queued was turned down because the label and footer layout already exist and
    hiding it in Restart with… and Replace with… was an accidental omission.
- **Q2 — Confident:** Nothing else needs to happen beyond Q1; leave the rest as landed.
  - _Limits:_ Answering a YOLO question right as a host falls asleep requires one fresh press once the sleeping host is
    shown (necessary), and clicking Guarded while a template waits requires picking the template again if its other
    settings are still wanted (avoidable by merging the rest of the template's settings while switching to Guarded, and
    small because it behaves the same way as on already-connected hosts and shows a clear notice).

## Why

- **Q1:** Restart with… and Replace with… already treat a drawn frame showing a sleeping host as consent to wake it
  (`shown_consent`), so omitting the pinned `launcher-wake-phase` label beside the footer button undermines that
  guarantee whenever the top host field scrolls out of view. The omission came from `wake_target` in
  `crates/gui/farhelm-gui/src/launcher/view.rs` excluding `self.ends_a_run()` (for click-guard reasons) while `render()`
  reused `wake_target` to decide whether to draw `launcher-wake-phase`. Drawing the label whenever
  `self.draft.can_wake(host)` is true reuses existing layout and wording, adds no new state, keeps `shown_consent`
  intact, and resolves `review_feedback_queue/trailing-restart-replace-wake-billed-sandbox.md` with a scrolled-form test
  in `wake_tests.rs`.
- **Q2:** Commit `cab854c7f` (#7531) covers all 40 host, frame, launcher mode, and YOLO answer combinations (including
  never saving "Start YOLO sessions without asking" on a discarded answer), passes all 8,445 `farhelm-gui` tests, and
  leaves no remaining defects.

## Where the members differed

All three members agreed unanimously and confidently from Round 1 on both Q1 (Option B, small direct fix) and Q2 (Option
A, leave the rest as landed). The strongest caveat noted was that the scrolled clipping was established from source
rather than measured at common window heights, though the fix is tiny enough to do regardless.

## Members' answers

### Q1: A, first answer

#### As the user

I open Restart with… or Replace with… on a sandbox session, scroll down to change the model or effort, and get pulled
away. The sandbox suspends after 30 idle minutes, the default. When I come back, the form is still scrolled down. The
button just says "Restart", and nothing in view says the sandbox is asleep. Pressing it starts billing again.

I would usually press anyway, because restarting there needs the sandbox awake, so I wouldn't be very upset. I'd still
want to know first, and New and Clone already tell me beside the button.

#### Decision

Show the same "Host: Suspended" (or "Host: Stopped") label beside the main button in Restart with… and Replace with…
that New and Clone show. Do it now as a small direct fix.

#### Why

- **Likelihood:** The brief calls this a short window, but it lasts as long as the form stays scrolled down with the
  sandbox asleep. An interrupted edit is enough to cause it.
- **Harm:** It is modest. The wake is needed for what the user asked, and no work is lost.
- **Cost:** It is tiny. The label already exists and is deliberately hidden for these two forms. Showing it adds no
  state, and their existing press checks can stay as they are.
- **Consistency:** Those checks treat a drawn frame as proof that the user saw the sleeping host. The pinned label makes
  that true.
- **Scope:** One automated check in both forms is enough. Remove the queued finding in the same change. A separate plan
  would cost more than the fix.

#### What the user would still run into

The label could appear just before a click, too late to read. Human reaction time makes that unavoidable, and New and
Clone share it.

#### Doubts

I read the code and didn't measure how far the form scrolls at common window sizes. If the host field rarely leaves
view, this matters less, but the fix is still cheap.

Option: B Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I open Replace with… on a sandbox, scroll down to change the agent settings, then get distracted. When I come back, the
sandbox has suspended. The button still says Replace. I’d want to know that pressing it will start the sandbox’s charges
again, especially if I’m deciding whether to finish this now or tomorrow.

#### Decision

Show the same sleeping-host notice beside Restart and Replace that New and Clone already show beside Launch. Fix this
directly, including while the YOLO question is open.

#### Why

Leaving a form open across an idle timeout is entirely plausible. Once the screen updates, the current checks accept a
press even though the only visible indication of sleep may have scrolled away. That undermines the maintainer’s decision
about unseen wakes.

The footer already accommodates host status alongside the permissions warning. Reuse that display while preserving the
existing consent checks. Simply removing the mode restriction from `wake_target` would break valid mouse clicks because
Restart and Replace pass no wake target to `press_at`.

Include automated coverage that scrolls the destination away, checks the actual visible words, and verifies both mouse
and keyboard submission. This fits a direct fix.

#### What the user would still run into

In a window too short even for the fixed controls, the whole dialog scrolls. Bring a changed wake notice into view once,
as Farhelm already does for changed session warnings. The user can subsequently scroll it away. Preventing that would
require reserving more screen space or restricting scrolling, with little benefit in such a cramped window.

#### Doubts

I verified the layout and submission paths by reading the code. The clipping itself hasn’t been measured.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I open Restart with… or Replace with… on a cloud sandbox in a shorter window (or with More options expanded) and scroll
down to edit my prompt, wrapper, or permission settings. The host field at the top of the form scrolls out of sight, and
the sandbox falls asleep while I'm editing. At the bottom, the button visibly says only Restart or Replace—unlike New
and Clone, nothing beside it shows that the host is asleep. I click it and wake a billed sandbox without seeing on
screen that it had suspended. I expect the same sleeping-host label beside the button that New and Clone already
display.

#### Decision

Make a small direct fix now to show the pinned sleeping-host label (`Host: Suspended` or `Host: Stopped`) beside the
footer action button in Restart with… and Replace with…, matching New and Clone.

#### Why

Waking a billed sandbox with no visible notice on screen breaks acting on what the user saw and undercuts the
wake-consent checks Restart with… and Replace with… already run on both the main button and YOLO answers.

This omission is an accidental leftover from PR #7069: `wake_target` in `launcher/view.rs` excluded `self.ends_a_run()`
because Restart with… and Replace with… guard clicks through `shown_consent` rather than New/Clone's `press_at` check,
and `render()` happened to reuse `wake_target` to draw `launcher-wake-phase` in `footer_actions`. Meanwhile
`footer_permission_label` already renders in that footer slot across all modes and wraps cleanly beside
`launcher-wake-phase`.

Showing `launcher-wake-phase` whenever `self.draft.can_wake(host)` is true reuses existing wording and layout, adds no
state or design choices, and resolves `review_feedback_queue/trailing-restart-replace-wake-billed-sandbox.md` with a
scrolled-form test in `wake_tests.rs`. It doesn't need a full planning cycle.

#### What the user would still run into

- In an unusually tiny window where the entire dialog card scrolls, the footer can scroll out of view until scrolled
  down. Finite screen height requires this.
- If the host sleeps right before a press, the first press stops and refreshes to show the label, requiring a second
  press. This is necessary so the user sees and decides about waking it.

#### Doubts

The scrolled-off clipping was traced from source rather than reproduced live, though the form scrolls at ordinary
shorter window heights and the fix is trivial.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I answer the YOLO question just as my sandbox falls asleep. Farhelm doesn't wake it. It shows the sleeping host, says
why it stopped, and asks me to press again. If the host was already shown asleep, one answer still goes through.

If I choose Guarded while a template waits for models, permissions switch to Guarded, the template is dropped with a
notice, and nothing starts. I can pick the template again. Both match what I'd expect.

#### Decision

Nothing else needs to happen beyond the label in Q1.

#### Why

- **Behavior:** The landed change does what the maintainer adopted. It removes an exception that let Restart with… and
  Replace with… skip the sleeping-host check, and lets the Guarded edit through because that edit can't wake or launch
  anything.
- **Tests:** They cover sandboxes and containers, shown and unseen sleep, all three YOLO answers, and the Guarded case
  in all four forms. The report records the full desktop app library suite passing on the rebased code. I didn't rerun
  it.
- **Cleanup:** The finished to-do entry and the fixed review finding are gone, and the release note describes both fixes
  accurately.

#### What the user would still run into

- **An extra press** when the host falls asleep unseen. This is necessary, because the user must see the wake before
  agreeing to it.
- **Picking the template again** after choosing Guarded while it waits. This is small: it takes one action, a notice
  explains it, and connected hosts already work this way.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I’m answering a YOLO question when the sandbox goes to sleep. I want a chance to reconsider waking it. If I choose
Guarded while a template is still loading, I expect my safer choice to stick, even if the template finishes loading a
moment later.

#### Decision

Leave the rest as landed. No additional follow-up is needed beyond Q1.

#### Why

The change covers all three answers, including the one that permanently changes the host’s YOLO preference. An unseen
transition stops the launch before that preference can be saved. Once the sleeping host has been shown, a fresh answer
can proceed without another unnecessary confirmation.

The Guarded exception is appropriately narrow. While a template waits, choosing Guarded edits the setup, cancels the
pending application and returns before anything can launch.

The new tests distinguish those cases across both host types and all applicable launcher modes, including checking that
a late model-list reply cannot undo Guarded. The landing report records 8,445 passing GUI tests. I found no additional
defect in the landed change.

#### What the user would still run into

An answer interrupted by an unseen sleep must be given again. A fresh decision about waking is necessary. Retaining the
previous answer separately could save a click, but would complicate consent for an interruption that requires unusually
precise timing.

Someone who still wants a canceled template’s other settings must pick it again. Preserving selected parts would require
deciding how to merge them with subsequent edits. The template itself remains available, and Farhelm explains the
cancellation.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

In Restart with… and Replace with…, if my sandbox or container falls asleep right before I click a YOLO or Guarded
answer in the confirmation prompt, Farhelm stops without waking it, refreshes the form to show the sleeping host and
explain why, and waits for a fresh press. When the host is already shown asleep, one click still wakes and proceeds. In
any launcher mode on a sleeping host, clicking Guarded while a template waits for models switches permissions to Guarded
and drops the waiting template with a clear notice without waking or launching. Beyond Q1, nothing feels broken or
incomplete.

#### Decision

Nothing else needs to happen—leave everything else in `sleeping-host-yolo-answers` as landed.

#### Why

Commit `cab854c7f` (#7531) cleanly satisfies every acceptance criterion: `accepts_yolo_destination` and
`stale_launcher_answer` in `yolo_question.rs` apply the sleeping-host wake guard and wake message to Restart with… and
Replace with… and let `edit_only` Guarded clicks drop waiting templates on sleeping hosts. New tests in `wake_tests.rs`
cover all 40 host, frame, mode, and answer combinations. Specs (`R-XRNS6`, `R-4VP47`), `TODO.md`, the changelog fragment
(`releasing/changelog.d/sleeping-host-yolo.md`), and the resolved queue item
(`trailing-restart-replace-wake-billed-sandbox-one.md`) were all updated cleanly. Landing checks passed all 8,445
`farhelm-gui` library tests plus formatting and spec checks, and `#7529` on `main` touches separate marked-session
controls without interfering here.

#### What the user would still run into

- If a host falls asleep right before a YOLO answer, the user must press again once the sleeping host is shown; this is
  necessary so they can decide about waking it.
- Clicking Guarded while a template waits drops the template, so its other settings must be picked again. Avoiding that
  would require partial-template merge rules; this matches connected hosts and is small.

#### Doubts

None. I relied on the recorded landing test runs rather than re-running tests.

Option: A Confidence: confident Limits: small
