# When may Enter launch with higher permissions?

- Outcome: tentative
- Reserved: yes, launching with unseen permissions
- Asked by: landed-plan review of visible-yolo
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should Enter both switch tabs and start an agent? What if I pick the agent another way and immediately launch?

## As the user

I’m on Command. The Agent tab has switched to YOLO without my seeing it. I press Enter on that tab expecting to see the
agent.

## Decision

**Switching tabs (confident)** Enter on the inactive Agent or Command tab should only reveal it. Wait for the new view
to appear and require a fresh launch press. The extra press is intentional.

**Other agent choices (tentative)** Require the higher permission mode to appear before Launch after any automatic
increase, including Space, click and search. Only a premature press needs repeating. Keep ordinary launches unchanged.

## Why

One ordinary keyboard sequence can otherwise start work without showing what the agent may do. Reuse the protection
already applied to some choices.

## Where the members differed

All agreed about tabs. B initially wanted broader protection. Search followed by Enter persuaded C and then A. B found
some existing search protection and remained unsure of the timing. Nobody demonstrated the race live.

## Members' answers

### Q3: A, first answer

#### As the user

I click the Agent tab in New, then use a template shortcut that fills in a command. The form now shows Command, but the
keyboard is still on the Agent tab. I press Enter to launch what I see. Farhelm switches to Agent and launches whatever
was there, possibly in YOLO. I'd be alarmed, because I never saw that form.

#### Decision

Fix it now. If Enter lands on a tab that isn't showing, it should only show that tab. Launching takes a fresh press.
This applies in both directions and to every permission mode.

#### Why

- **It's settled:** the maintainer's rule is that what is visible is what gets launched. Here the whole form is hidden,
  not just its mode.
- **It's broader than reported:** from the code, one template can cause it, and the hidden launch needn't be YOLO. A
  YOLO-only check would leave the wrong agent launching.
- **Nothing useful is lost:** arrow keys and clicks already show a tab when they move to it. Enter reaches a hidden tab
  only when something else changed the form.
- **Cost:** a few lines. The launcher already makes Enter on an agent button wait until the new form has been shown, and
  the tabs can use the same mechanism. It also needs a rule update and tests for both directions.

#### What the user would still run into

The first Enter shows the other tab instead of launching the command on screen. Nothing fundamental requires that. It's
uncommon, visible and harmless. Removing it means moving keyboard focus whenever a template changes tabs.

#### Doubts

I read the code and didn't run it. The written rule currently says Enter on a tab launches, so it must change too.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I have keyboard focus on Agent and apply a sequence of templates. I end up looking at a command. I press Enter and
suddenly OpenCode starts in YOLO.

I might have understood every individual template when I saved it. I still wouldn't expect Enter to launch something
hidden behind the other tab, especially on a host where I've disabled confirmation.

#### Decision

When Enter would switch to a different launch tab, reveal that tab and wait for a fresh launch action after it appears.
Apply this in both directions. Keep one-press launching on the tab already shown.

#### Why

The maintainer's rule that New launches what was visible settles this case. A command's safety declaration tells me
nothing about the permissions of the agent behind it. The converse matters too, because a hidden command can run
arbitrary instructions.

The path survives #7113. That change checks direct sequences ending on an agent. A sequence ending on Command retains
its own command declaration and can leave an unseen Agent choice behind it. Keyboard focus can survive the template
change on the previously selected tab.

The correction is small. Have the launcher's tab handler distinguish revealing a different form from launching the
displayed one. Reuse the existing check that waits for presentation, including for rapid or held Enter. Cover both
directions and an unchanged selected tab.

#### What the user would still run into

An Enter that changes the displayed form takes a second press to launch. A fresh decision is necessary if the user is to
see what will run first. Ordinary arrow navigation followed by Enter remains fast.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I'm in the session launcher on a host set to skip YOLO confirmations, looking at the Command tab—none of the Agent tab's
choices are on screen. A template sequence earlier picked a YOLO-by-default agent and ended on Command, or focus
remained on the Agent tab button after switching to Command. When I press Enter on the Agent tab, I expect Farhelm to
reveal the Agent tab so I can see what's selected, not silently launch an unseen YOLO agent before a single frame of
that tab appears.

#### Decision

Fix this now: pressing Enter on a launcher tab that is not currently shown should only switch to that tab and wait for
it to appear before a fresh Enter can launch. Pressing Enter on the already-shown tab still launches immediately.

#### Why

Your Dec 26 rule already settles this: what is visible on screen must be what launches. Checking current main separately
from `#7113` confirms the gap is still live: `#7113` skips escalation when a sequence ends on Command (`escalation_from`
requires `Tab::Agent`), and an in-launcher sequence starting with no agent raises no banner either. Because `TabStrip`
keeps focus on the focused tab across programmatic tab switches (and macOS clicks), `launcher/view.rs`'s
`TabStrip::on_enter` still switches to `Agent` and immediately calls `press_after_choice`.

Making Enter on _any_ inactive tab reveal-only—symmetrically covering Command → Agent (unseen YOLO agent) and Agent →
Command (unseen YOLO command)—is simpler and matches the rule cleanly. Ordinary keyboard use isn't slowed down: Tab
lands on the active tab (one Enter still launches), and Left/Right already switch and draw the other tab. The fix is
small: bump `launch_revision` in `switch_tab` when the tab changes, return early in `launcher/view.rs`'s tab `on_enter`
when the tab changed, update `R-YPHS5`/`R-FD7CR`, and add tests.

#### What the user would still run into

- Switching tabs with Left/Right and pressing Enter before the new tab paints (or pressing Enter twice rapidly on an
  inactive tab) waits for a fresh Enter once the tab is visible. That is necessary so Farhelm never launches an unseen
  tab.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I move to OpenCode and press Enter. The form now shows YOLO and waits. I press Enter again to launch, or change the
mode. Switching between two Guarded agents still takes one Enter. That's what I want.

#### Decision

Nothing more is needed beyond the tab fix in Q3.

#### Why

- **The behavior matches the decision:** the check compares what was shown with what would launch. It covers a first
  agent choice, custom agents and coming from a shell, where no red warning appears.
- **Fast repeats are safe:** a held Enter, or a second press before the new mode appears, launches nothing.
- **Recent setups are a different case:** Enter there launches at once, but the setup's own details include its
  permission mode.
- **Template sequences are handled:** a later change (#7113) makes a sequence started outside New stop and show an
  increase when it ends on an agent.

#### What the user would still run into

One extra Enter when an agent raises permissions. This is necessary: you can't approve a mode before you've seen it.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q4: A, final answer

#### As the user

I search for OpenCode, press Enter to pick it, and press Enter again to launch. On a host that skips the YOLO question,
I want YOLO on screen before that second Enter counts. I'd expect the same whether I picked the agent from search, with
Space or with a click. Usually the form has updated by then and I'd notice nothing.

#### Decision

Whenever choosing an agent automatically raises permissions, Launch should wait until the new mode has appeared, however
the agent was chosen. Do this together with Q3's tab fix.

#### Why

- **Confirmed in the code:** the form can be redrawn internally for the next key before the screen shows it. The
  launcher holds a launch for an unseen change only after a template, or after Enter on an agent button. Search, Space
  and clicks don't set that hold, so an early Enter would be accepted.
- **Not measured:** nobody has seen a real early launch. On a responsive machine the gap is about one screen update, so
  it should be rare.
- **Why fix something rare:** the result is an agent running without safety prompts, and the fix is very simple. It
  moves an existing hold from one button to the permission increase itself, with no new question.
- **It fits the accepted rule:** the maintainer accepted that very early input _may_ act. That doesn't stop us from
  holding it where the protection already exists.
- **Tests:** cover search, Space and click, with an Enter before and after the new mode appears.

#### What the user would still run into

An Enter pressed before the new mode appears must be repeated. Necessary, because you can't agree to a mode you haven't
seen.

#### Doubts

If the change turned out to need more than moving the existing hold, I'd leave the gap alone.

#### What changed

I moved from A to B. Member C's search example matters most: Enter to pick, then Enter to launch, is an ordinary
keyboard habit. Templates already have this protection too, so the unprotected paths look like an omission. I had relied
on the accepted early-input rule, but it permits such input without requiring it.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I use Space to choose OpenCode and immediately press Enter to launch. On a busy machine I might still be looking at
Guarded when both keystrokes land. I'd want the same opportunity to see YOLO that I get when choosing OpenCode with
Enter alone.

#### Decision

Require the higher permission mode to appear before accepting a launch whenever an agent choice automatically raises
permissions, including choices made with Space or a click. Keep ordinary launches and deliberate permission choices
fast.

#### Why

The original Enter correction works, including the first agent choice, a choice after a shell and a second Enter before
the new mode appears.

There is a narrower timing gap outside that handler. The current code marks the new permissions as awaiting presentation
specifically when Enter chooses the agent. Space and clicks use the same agent selection logic but skip that step. A
redraw for the next key can consequently see YOLO before the user does.

This is worth addressing alongside Q3. Move the existing presentation requirement to the automatic increase itself,
using the same comparison against the previously displayed mode. Cover rapid Space then Enter and click then Enter with
confirmation disabled. This should be a modest change without a new confirmation dialog.

#### What the user would still run into

A launch pressed before the new mode actually appears would need repeating. That is necessary to ensure the decision
follows the disclosure. Once it appears, the next press should work immediately.

#### Doubts

I found this timing gap by inspection. I couldn't reproduce the precise event ordering under the read-only review
constraints.

Option: B Confidence: unsure Limits: necessary

### Q4: B, final answer

#### As the user

I select OpenCode with Space and immediately press Enter. I expect it to launch, provided I've had a chance to see that
my previous Guarded choice has become YOLO. I wouldn't want the answer to depend on how quickly my computer updated the
screen.

#### Decision

Extend the existing protection to automatic permission increases from Space and clicks. Keep the existing search
protection and ordinary one-press launches.

#### Why

The distinction between redrawing and presenting matters here. The launcher can process another key using the newly
drawn permission before that permission reaches the screen. Only Enter on an agent button currently advances the launch
revision specifically for that increase.

Search has an additional protection that C overlooked. Taking a search result empties the field, and Enter on the empty
field requires its new action to have been presented. The ordinary search double-Enter example therefore doesn't
establish another gap.

The October decision accepts some early input but preserves explicitly named guards. The December decision specifically
protects against unseen permission increases. Extending that protection when the agent choice changes is a modest
correction, with no additional delay once the higher mode has appeared.

#### What the user would still run into

A launch pressed too early needs repeating. That is necessary to ensure the higher permissions were visible first.

#### Doubts

The difference between the handlers is confirmed by inspection. An actual premature launch after Space or a click
remains unmeasured. A controlled presentation test should establish that path before changing it.

#### What changed

A supplied relevant precedent that narrows the original requirement. C persuaded me to examine search separately, where
I found an existing presentation check. I still favor protecting the remaining paths.

Option: B Confidence: unsure Limits: necessary

### Q4: C, first answer

#### As the user

In the session launcher, pressing Enter on an agent that would raise permissions above what is shown—including on my
first pick or after a shell—selects the agent, shows the new mode, and waits for a fresh launch press. Switching to
another Guarded agent still launches in one press, and held Enter never launches.

#### Decision

Leave the rest of the agent-selection Enter behavior as landed, once Q3's tab-Enter fix is applied.

#### Why

Agent-chip Enter gating is complete, cleanly combined with checkout-bound YOLO answers (`#6930`) and invisible-character
Undo (`#6936`), and covered by the launcher tests and golden checks. The only leftover in the report was the
inactive-tab Enter path addressed in Q3. Not running a manual pass on a Mac or with live agents is appropriate here
since the change is shared keyboard dispatch and frame-presentation gating already verified by automated tests.

#### What the user would still run into

- Pressing Enter on an agent that raises permissions takes a second Enter after the new mode appears; this is necessary
  to show the increase first.
- Moving onto a YOLO agent chip with an arrow key and pressing Enter within the same frame before it paints can still
  launch before presentation (`choose_harness` doesn't bump `launch_revision`), and pressing Enter on a Guarded agent
  chip can load its remembered wrapper prefix (folded under More options) without pausing. Both are avoidable with extra
  pauses/revision bumps, but arrow-plus-same-frame-Enter is the accepted early-input window and pausing for remembered
  wrappers would slow regular wrapper users, so both are small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

On a host that skips YOLO confirmations, I open New and type `opencode`, then press Enter twice in my normal
muscle-memory rhythm—or I click or press Space on OpenCode and immediately hit Enter. On a busy machine (or a fast
double-tap), my second press can land before YOLO and the warning banner actually appear on screen. Since Farhelm
already waits for YOLO to appear before letting a second Enter launch from an agent button, I'd expect the same
protection when I pick the agent via search, Space, or a click.

#### Decision

Extend the existing presentation wait to every agent selection that automatically raises permissions—including Space,
clicks, and picking an agent or another agent's model from search. Once the higher mode has appeared on screen, the next
Launch press works immediately; ordinary launches and direct permission picks are unaffected.

#### Why

**Confirmed code path:** `choices.rs` increments `launch_revision` only in the harness chip's `on_enter` handler, not in
`choose_harness`, `choose_custom_agent`, or search/model-field cross-agent picks. (Agent chips use
`Role::GenericContainer`, so arrow keys don't select them.) Because GPUI redraws a dirty window before dispatching the
next key (`launcher/view.rs`, `R-TS3VJ`), an immediate Enter after Space, click, or search `Enter` sees the
redrawn-but-unpresented YOLO state while `last_frame_shows_launch()` still passes.

**Unmeasured timing window:** Read-only review did not measure how often live keystrokes beat one ~16 ms frame
presentation.

Even though the window is narrow on an idle machine, Farhelm already rejected relying on `R-5NHH8` for permission
increases (`view_tests.rs::enter_shows_the_higher_permission_before_launch` explicitly blocks a fast second Enter
between redraw and presentation, and `apply_now` does the same for templates). Search `opencode` + `Enter` + `Enter` is
a primary keyboard launch habit, and moving `launch_revision += 1` to the automatic permission increase itself is ~10
lines alongside Q3 with zero extra keypresses once YOLO is visible.

#### What the user would still run into

- Pressing Launch in the brief moment before the higher permission mode appears on screen requires a fresh press once it
  is visible. That is necessary so Farhelm never launches unseen permissions.

#### Doubts

None.

#### What changed

Held Option B (`confident`, `necessary`) against Member A's appeal to `R-5NHH8`. Farhelm already overrides `R-5NHH8` for
permission increases on chip `Enter` and templates via `launch_revision`, and search `Enter`+`Enter` is a routine
keyboard flow rather than an exotic coincidence. Closing all selection paths together is ~10 lines with no cost once the
frame is on screen.

Option: B Confidence: confident Limits: necessary
