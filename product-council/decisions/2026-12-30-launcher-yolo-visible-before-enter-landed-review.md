# When should Launch wait for the form to appear?

- Outcome: tentative
- Reserved: yes, starting a different program or using broader permissions
- Asked by: landed-plan review of launcher-yolo-visible-before-enter
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should a recent setup, a tab change through search or Undo on a permission warning have to appear before a separate
Launch?

## As the user

I fill from a recent YOLO setup and click Launch while the old form still shows Guarded. My host skips the extra
confirmation. Undo can also restore a command while the agent is still on screen.

## Decision

Recent setups (confident). Change — A separate Enter or Launch click can start a filled setup before you see it. Ignore
that press until the new form appears. Press again if needed. Direct Enter on a highlighted recent in the starting list
still launches immediately. Long details can still cut off Custom.

Agent and Command (confident). Change — Undo on a permission warning or a search pick can run the other tab before it
appears. Require a fresh Enter or Launch click once the new tab is visible, even if permissions didn’t increase.

Undo within one tab (tentative). Change — Undo can also restore another prompt or folder on the same tab. Wait for that
restored form before accepting Launch too. A very fast press may need repeating.

## Why

The row describes a direct launch. After Fill, the next press acts on the form. Farhelm already checks whether a changed
form appeared. Even a safer choice can run a different program.

## Where the members differed

A accepted separating Fill from direct Enter. B persuaded A and C about tab changes. Despite matching votes on Undo,
only B and C finally favored waiting on the same tab because Undo restores a whole draft.

## Members' answers

### Q1: A, first answer

#### As the user

I click a recent setup whose row already says YOLO, move the pointer to Launch and click. The form has long since
updated by then. To beat it, I'd have to make both clicks within a fraction of a second, or Farhelm would have to be
stuttering. Even then I'd get the setup I had just picked, with the permission its row showed. I wouldn't be surprised,
but I would be annoyed if Launch ignored me.

#### Decision

Leave it as landed. Clicking a recent setup and then Launch starts that setup.

#### Why

The original problem was different. Choosing an agent could raise permissions as a side effect the user hadn't seen. A
recent setup names its permission before it is picked, so the user has seen what they're choosing.

Pressing Enter on a highlighted recent setup already fills the form and launches in one step, by design. Making the
slower route of click, then Launch, wait for a redraw would protect less deliberate use than the shortcut allows.

The code change would be small, but it would have to leave that one-press path alone. That adds a distinction for almost
no benefit.

#### What the user would still run into

- A Launch click that beats the redraw starts the chosen setup. Nothing fundamental requires this. Waiting for the
  redraw on clicked setups would remove it. A typical user wouldn't run into it or mind.
- Undo on the permission warning has the same tiny window when it brings back the Command tab. It restores something the
  user had set up themselves.

#### Doubts

If the app froze for a second or more, the window would be wider. The user would still get the setup they picked.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

There are two ways to use a recent setup. If I highlight it with the arrows and press Enter, I'm launching that row, and
its permission is shown in full. If I click it, or pick it from search, I'm filling the form. Launch is then a second
decision about that form. If the app stutters, I could click Launch while the old form is still showing.

#### Decision

After a recent setup fills the form, ignore a separate Enter or Launch click until the filled form has appeared. Keep
Enter on a highlighted recent setup launching in one press.

#### Why

The row is enough notice for the direct Enter, because that key acts on the row itself. It is weaker notice for clicking
Launch, which acts on the form. The setup may also have changed the host, folder and agent. YOLO has its own red label
on the row, but on an unhighlighted row Custom sits in a details line that can be cut off.

Templates fill the same form and already wait. A recent setup can use the same check, with about one line and a test.
The direct Enter takes a separate path that this doesn't affect.

Normal use costs no extra click, since the form redraws long before the pointer reaches Launch.

#### What the user would still run into

- During a stutter, an early Launch click does nothing and must be repeated. This is necessary, because Farhelm can't
  honor a decision about a form the user hasn't seen.

#### Doubts

The benefit is small. I'd drop this if it grew beyond reusing the existing check.

#### What changed

I had said the fix would need a special exception for one-press launch. The code shows it doesn't. B is also right that
filling and launching are separate choices, and templates already set the precedent.

Option: B Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I'm opening a session in a folder I've used before. I recognize the folder in Recent setups, click it and immediately
click Launch. The setup says YOLO, but the form still shows Guarded when I click Launch.

I might have been looking for the folder rather than checking every saved choice. I'd appreciate seeing the permissions
I'm about to use, especially on a host where I've turned off the extra question.

#### Decision

Wait for the filled form to appear before accepting a separate Enter or Launch click after selecting a recent setup.
Keep the one-press launch from an already highlighted recent setup.

#### Why

The recent row already identifies YOLO, which makes this less concerning than silently inheriting a more permissive
agent default. But clicking a row fills the form, and clicking Launch acts on that form. Those are two distinct choices.

The launcher already distinguishes applying a setup from deliberately launching the highlighted row. It also has a
shared check for whether the changed form has appeared. Reusing that check for setup fills from both the recent list and
search is inexpensive.

The later change keeping alternative recent setups visible makes it particularly useful to know which setup the form
actually contains.

#### What the user would still run into

Someone clicking through faster than the screen updates would occasionally need another click or Enter. Avoiding that
would mean accepting an action on the previous display or requiring a separate launch control on each recent row.
Neither seems worthwhile.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I pick a recent setup because I recognize the project and agent, then click Launch. The row says YOLO, but the form
still says Guarded. I'd want the form to show what I'm about to launch, especially on a host where I've turned off YOLO
confirmation.

When I deliberately highlight a recent setup and press Enter to launch it directly, the row itself is what I'm acting
on. Its permission label is sufficient notice there.

#### Decision

Wait for the filled form to appear before accepting a separate Enter or Launch click after choosing a recent setup.
Preserve direct one-press launch from the highlighted recent list.

#### Why

The two routes already promise different things. One fills a form for review and editing. The other launches the
highlighted setup.

The existing launch display check can cover recent fills from both the side column and search. Direct Enter already
checks the highlighted choice before filling and follows a separate launch path, so preserving that shortcut requires no
new state.

#### What the user would still run into

An unusually fast second input may be ignored, requiring another press. Normal pointer movement between the row and
Launch gives the form time to update. Removing the wait would allow the launch to proceed against the old display again.

#### Doubts

None.

#### What changed

A makes a fair point that the YOLO row already discloses the risk. That persuades me that direct Enter needs no further
protection. C's observation about the separate launch path confirms that protecting the form-based route is inexpensive
and preserves the shortcut.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I open the launcher on a host set to skip YOLO confirmations. I search for a recent setup—or click one in the left
list—to fill the form. A YOLO setup already wears a red YOLO badge on its row, though a Custom setup's mode sits in the
smaller details line where it can get cut off. If I misclick a setup or accidentally double-tap Enter in search results
(which say Fill, not Launch) before the filled form appears, I expect Farhelm to wait until the form and its red footer
permission label are on screen before Launch can start an unrestricted agent.

#### Decision

Wait for the filled form to appear on screen before a Launch click or fresh Enter can start a session after picking a
recent setup, while keeping single-Enter launch from the empty start list working as today.

#### Why

Templates, tab switches, and agent picks that raise permissions all already wait for the updated form to appear. Recent
setups fill the exact same form—often changing host, folder, tab, and permissions together—so letting a fast Launch
click or double-Enter beat the redraw is an inconsistent gap, especially when Custom permissions can truncate on the
row.

In normal mouse use there is no extra click, because the form paints in one frame well before the pointer reaches
Launch. The fix is trivial: bump the existing `launch_revision` in `recents.rs::take_recent` (matching `apply_batch` for
templates) with one test and no new state. Empty-pane Enter in `search/start.rs::take_start_row` calls `press_at`
directly after its pre-fill check, so one-press launch there stays untouched.

#### What the user would still run into

- A Launch click or second Enter arriving during a brief UI stall before the filled setup paints is ignored and requires
  a fresh press. That is fundamental to waiting for the updated form to appear.
- Pressing Enter once on a highlighted recent setup in the empty start list still launches immediately; for Custom
  permissions, the word "Custom" can truncate in the row's details line. Showing a dedicated Custom badge or waiting
  there too would avoid it, which is avoidable and small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I open the launcher on a host that skips YOLO confirmations. I spot a familiar folder in Recent setups—or search for one
where the row explicitly says Fill—and click it to load the form, then click Launch or press Enter. A YOLO row does wear
a red badge, but someone scanning by folder can miss it or misclick an adjacent row, and a Custom setup's mode sits in
the smaller details line where it can be cut off. Clicking a row to fill the form and then launching are two separate
actions; if Launch fires before the filled form and its footer permission label appear, I launched a form I never saw.

#### Decision

Wait for the filled form to appear on screen before a separate Launch click or Enter can start a session after filling
from a recent setup, while keeping single-Enter launch from a highlighted row in the empty start list working as today.

#### Why

Direct Enter in the empty start list is an explicit one-step shortcut on a row that advertises immediate launch.
Clicking a recent row or pressing Enter on a typed-search recent row only fills the form, and the subsequent Launch acts
on the form—just like templates, which already wait for presentation.

Member A's worry about adding a special distinction doesn't cost extra logic: `search/start.rs::take_start_row` already
separates the two paths, checking `last_frame_shows_launch()` before `take_recent` and calling `press_at` directly for
empty-pane Enter. Bumping `self.launch_revision += 1` inside `take_recent` is one line plus a test, leaves empty-pane
Enter untouched, and adds zero clicks in normal mouse use because one frame renders long before the pointer reaches
Launch.

#### What the user would still run into

- A Launch click or second Enter arriving during a brief UI stall before the filled form paints is ignored and takes one
  more press. That is fundamental to waiting for the updated form.
- Direct Enter on a highlighted recent setup in the empty start list still launches in one press, and "Custom" can
  truncate in its details line. Adding a Custom badge or requiring a fill step there would avoid it; avoidable and
  small.

#### Doubts

None.

#### What changed

Held Option B. Member A's best point—that the row already displays YOLO and empty-pane Enter launches directly—doesn't
cover Fill-then-Launch, where the user expects Launch to act on the filled form, Custom can truncate on the row, and
`take_start_row` already cleanly separates the two gestures without extra branching.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I pick an agent that defaults to YOLO, and Launch waits until I can see that. In a short window, the red label stays
beside Cancel. A second press starts the session. When YOLO is my remembered choice, it is visible from the start and
one Enter still works. Nothing here leaves me stuck.

#### Decision

No other work. The wait and the visible label together solve the problem that was reported.

#### Why

Both approved parts landed: waiting for the display on any agent pick, and a permission label that stays in view. The
current code still has the wait for agent picks, model picks that raise permissions, and tab switches.

The remaining cases are setups the user chose explicitly, or a search pick that raises no permissions. This has only
just landed, and I found no ordinary situation where someone would be hurt by what is left.

#### What the user would still run into

- The split-second cases in Q1. These are avoidable in principle by extending the wait, but a typical user wouldn't
  notice them.
- A very fast Enter right after a pick that raises permissions is ignored, so they press again. This is necessary,
  because consent to something not yet on screen isn't consent.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

Undo can do two different things. If I came from Command, it swaps the agent form for my command, so an early Enter
would run a different kind of thing than I was looking at. If I was on the Agent tab all along, it puts back the agent
settings I had moments ago. I just asked for those, and they're never more permissive than what I'm undoing.

#### Decision

Wait for the display whenever Undo or a search choice switches between Command and Agent, whatever happens to
permissions. Same-tab Undo needs no change.

#### Why

The rule should be easy to state: Launch waits when the tab changes, when an agent choice raises permissions, or when a
template or recent setup fills the form. Direct tab switches already work this way, so the indirect ones should too.

Same-tab Undo fits none of those. Other same-tab choices that don't raise permissions don't wait either, and Undo
returns to a form the user has already seen.

The cost is the existing check in two more places, with tests. It belongs with the Q1 correction.

#### What the user would still run into

- An Enter that beats an indirect tab switch must be repeated. This is necessary, because the user has to see what will
  run.
- A same-tab Undo followed by an instant Enter can launch the restored settings before they reappear. Making Undo always
  wait would remove this. A typical user wouldn't hit it or mind it.

#### Doubts

If always waiting after Undo turns out to be the simpler code, that would be harmless.

#### What changed

I had said Undo should always wait because it restores the whole form, as a template does. That comparison was weak. A
template brings in settings the user may not have seen, while Undo returns ones they have.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I have a command ready to run, look up an agent in the launcher, then decide against it and click Undo. I hit Enter
while the agent form is still on screen. My command runs.

Even if I wrote that command myself, I'd be surprised that Enter ran something I couldn't see. I'd expect the same
protection I get when switching tabs directly.

#### Decision

Apply the existing wait whenever a choice or Undo switches between Agent and Command, including when permissions stay
the same or become safer. Keep ordinary choices on the current tab fast.

#### Why

The important change here is which program Launch will start. A command and an agent can have completely different
effects even when neither has YOLO permissions.

Undo restores the whole earlier draft without invalidating the previous launch display. Selecting an agent or model
through search can also reveal the Agent tab without requesting a new display when permissions don't increase. Direct
tab switches already handle this correctly.

This is a small correction to the existing launch check. Compare the active tab before and after the edit, and cover
both directions with automated tests. No additional dialog or waiting period is needed.

#### What the user would still run into

A quick second Enter after an indirect tab change may do nothing. The user can press it again when the new form appears.
Removing that inconvenience would sacrifice the opportunity to see what will run.

Directly choosing YOLO and launching in one press remains available, as intended.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I try another agent, change the initial prompt, then undo the permission change. Even if I stay on the Agent tab, Undo
can bring back a different agent, folder and prompt. If I immediately press Enter, I want to see which instructions I'm
sending and where.

The same applies when Undo brings back a command I had prepared earlier.

#### Decision

Wait for the restored form to appear after every Undo on the permission warning. Also wait whenever search switches
between Agent and Command. Keep ordinary same-tab choices that don't raise permissions fast.

#### Why

Undo restores the entire earlier draft. It can undo several subsequent edits along with the permission change. That
makes it much closer to applying a template than choosing an individual agent or model.

The launcher already waits after applying a template. Extending that check to every permission Undo is simpler than
deciding which restored fields changed enough to matter. Search still needs the additional check only when it switches
tabs.

#### What the user would still run into

A very fast Enter or Launch click after Undo may need repeating, even when the restored choices are exactly what the
user expected. Avoiding that interruption would require selectively comparing drafts or accepting the launch before the
restored form appears. Neither seems worthwhile.

#### Doubts

None.

#### What changed

A persuaded me to include same-tab Undo. I had focused on the distinction between launching a command and an agent.
Restoring an earlier prompt or destination can matter just as much, and guarding every Undo is simpler than
distinguishing among those changes.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I pick agents by click, Space, Enter, or model search, or switch between Agent and Command tabs. Whenever that switches
tabs or moves to higher permissions, a quick Enter or Launch click waits until the new state is on screen. Even in a
short window or a long list of custom agents where the Permissions row scrolls out of sight, the red YOLO or Custom
label stays visible beside Cancel.

#### Decision

No other work beyond Q1.

#### Why

PRs 7240 and 7259 cleanly deliver the maintainer's decisions across all launcher modes, custom agents, remembered YOLO
before the first pick, direct Enter on the YOLO segment, and short/scrolled windows, and compose cleanly with held-click
protection on Launch.

The only other leftovers noted at landing are Undo on the permission warning restoring the Command tab and a search pick
moving from Command to Agent without raising permissions. Neither increases permissions: Undo always returns to a safer
draft the user was already viewing, and a non-escalating search pick stays in the same or safer group. Leaving both
alone fits our principle against chasing rare, low-consequence leftovers after landing.

#### What the user would still run into

- Clicking Undo on the permission warning when it restores the Command tab, or picking a non-YOLO agent or model from
  search while on Command, does not wait for the new tab to appear before an immediate Enter or Launch click. Bumping
  `launch_revision` on any tab change in `undo_escalation` and `switch_agent` would avoid this, so it is avoidable and
  small: neither raises permissions and a typical user will not hit or mind it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I have a shell command ready on the Command tab, explore an agent choice, then click Undo on the permission warning and
press Enter while the agent form is still showing—my command runs unseen. Even on the Agent tab alone, Undo replaces the
entire form (agent, model, folder, and any template fields) back to what I had before the switch; clicking Undo is a
"take me back" action, not a launch gesture, so I want to see the restored form before Enter can launch it. Likewise,
picking a non-YOLO agent or model from search while on Command switches what will run from a shell command to an agent.

#### Decision

Wait for the updated form to appear whenever Undo restores an earlier draft (whether switching tabs or staying on the
same tab) and whenever a search pick switches between the Agent and Command tabs, regardless of whether permissions
increase; leave ordinary same-tab non-escalating choices fast.

#### Why

What program runs matters independently of permission level, which is why direct tab switches
(`hook_question.rs::switch_tab`) already bump `launch_revision` unconditionally.

Distinguishing same-tab Undo from cross-tab Undo: even on the same tab, `escalation.rs::undo_escalation` replaces the
whole `LaunchDraft` (agent, model, wrapper, permissions, and any template-filled destination or prompt) and moves focus
to search where Enter launches. Unconditionally bumping `self.launch_revision += 1` in `undo_escalation` matches
templates (`apply_batch`) and recent setups (`take_recent`), costs zero clicks in normal mouse use, and is actually
simpler than checking whether the tab changed. For search picks (`draft.rs::switch_agent` / `reveal_model_owner`),
waiting whenever `before.tab != Tab::Agent` covers indirect tab switches while keeping same-tab non-escalating picks
one-press fast.

#### What the user would still run into

- A fast Enter or Launch click that beats the redraw after Undo or a tab-switching search pick is ignored and requires a
  fresh press. That is fundamental to ensuring the user sees what will run before launching.

#### Doubts

None.

#### What changed

Kept Option B (`confident`, `Limits: necessary`) and adopted Member A's point on same-tab Undo: because Undo replaces
the entire draft like a template or recent setup rather than making an ordinary choice, waiting unconditionally in
`undo_escalation` is both safer and simpler than guarding cross-tab Undo alone.

Option: B Confidence: confident Limits: necessary
