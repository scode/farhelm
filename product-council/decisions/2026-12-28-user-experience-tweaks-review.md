# Which usability fixes should come next?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of user-experience-tweaks
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Should the next sitting cover keyboard navigation, folder browsing, tunnel settings or a combination?

## As the user

I need to get from the terminal to my sessions without a mouse, browse an unfamiliar host and check which way a tunnel
runs.

## Decision

**Next sitting (tentative)** Plan three focused changes together, then reassess. First let keyboard users move between
terminal and session list, mark and unmark sessions without opening them, and open Mac Settings. Then show folder
contents beneath Folder and let users browse parent and child folders until they choose Use, with hidden folders last.
Give tunnels permanent direction labels, precise errors, focus on new rows and recipe limit guidance. Path completion
and mouse-only terminal actions remain gaps.

## Why

These changes solve independent problems and can be reviewed separately. More ambitious completion or terminal
interaction changes need their own design.

## Where the members differed

A initially favored browsing and tunnels, B tunnels and C keyboard access. All settled on the same three priorities
despite the automatic comparison finding no majority. C remained unsure about how far ahead to plan.

## Members' answers

### A, first answer

#### As the user

I'm starting an agent in a project I haven't opened in Farhelm before. I press the folder button beside Folder and
nothing seems to happen, because the list appears at the bottom of the form, below the agent options. I pick "work",
hoping to look inside, and the list closes. I have to repeat this at every level, scrolling past `.cache` and `.config`.
I'd meet this in my first week and be annoyed.

Tunnels come up less often. With several, I'd struggle to remember which side "8080 → localhost : 3000" describes, or
which row has the bad port.

#### Decision

Fix folder browsing in New first. Show progress and results beside Folder, let people open folders level by level, and
list hidden folders last. In the same planning sitting, add a separate small plan for the tunnel form: permanent labels,
and errors that name the row and box.

#### Why

Choosing a folder is part of ordinary work, while long tunnel lists are unusual. I confirmed both sets of problems in
the current source, but didn't run the app.

The brief is partly out of date: the disabled Add button already explains the 32-tunnel limit (`e482cb425`). Two tunnel
fixes remain, both in a row shared with the recipe editor.

Browsing is a medium-sized change to the launcher, plus a small sorting change on the host. It still reads one folder
level per request. Tunnels are a small change, with no effect on routing. The plans can land independently.

The index still lists fixed reports, so remove those too.

#### What the user would still run into

- Folder won't complete a half-typed new path. Nothing fundamental requires this, and keyboard users would plausibly be
  bothered. Removing it means asking the host for matching folders during typing. Decide after browsing improves.
- Hosts with older Farhelm software keep the old folder order until updated. This is small.
- Other findings remain unscheduled. Some would bother typical users, but they need separate checking.

#### Doubts

People who mostly reuse recent folders may rarely browse. The maintainer may also prefer the smaller tunnel pass alone.

Option: other Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I'm in an agent's terminal and want to filter my sessions, mark three and restart them, then return to typing. Today
that takes a mouse.

Later I start work on a new server. I press Browse, see nothing happen, then find a list that closes whenever I pick a
folder. When I add a tunnel, I can't tell which box is wrong. These are separate annoyances, and fixing one wouldn't
change what I want from the others.

#### Decision

Plan three separate pieces in one sitting:

1. **Keyboard:** a shortcut from the terminal to the current session in the list, a way back, marking and unmarking, and
   Cmd+, for Settings on a Mac.
2. **Folder browsing:** progress and results beside Folder. Choosing a folder or Parent opens it, "Use" selects it, and
   hidden folders come last.
3. **Tunnels:** permanent labels, errors that identify the box, typing that starts in a new row, and the limit shown in
   recipes.

Stop there and reassess once they land.

#### Why

All three have a clear result, and the source confirms the main problems. They touch separate parts of the app, and
landing the keyboard work wouldn't teach us anything about the other two. Separate sittings would only cost the
maintainer time.

Keyboard goes first if capacity is limited. It and browsing are medium-sized; tunnels are small. Typed-path completion
stays out because it needs its own decision about asking the host during typing. Better browsing is useful either way.

#### What the user would still run into

- Folder won't complete a half-typed new path. This is avoidable and plausibly bothersome.
- Terminal links and text selection still need a mouse. This is avoidable and bothersome, but needs its own design.
- Very large folders on hosts with older Farhelm software may still show hidden folders first. This is small, and
  updating the host fixes it.
- Some forms still ignore Enter. This is small, since Save remains reachable.

#### Doubts

Three plans may be more than the maintainer wants after a series of wording fixes. Dropping browsing or tunnels wouldn't
affect the rest.

#### What changed

The order and the three plans stay the same. B and C are right that recent folders make browsing less frequent. That
affects its priority, but doesn't make its design less settled.

I adopted C's idea of having the app sort complete folder lists, so most older hosts benefit immediately. I also added
B's recipe limit guidance.

Option: other Confidence: confident Limits: avoidable

### B, first answer

#### As the user

I set up a tunnel so an agent on my development server can reach a web app on my laptop. Weeks later I reopen settings
and see `8080 → localhost : 3000`. I have to remember whose localhost that is. If I add another tunnel and Save tells me
ports must be between 1 and 65535, I want it to show me which box I missed.

#### Decision

Continue with one focused pass on tunnel settings and recipes. Keep the direction and field labels visible, and have
Save identify and bring the offending field into view without changing how tunnels work.

#### Why

Even one valid row can point to the wrong service if I misunderstand the direction. That matters because other programs
on the remote machine can use the tunnel too.

Both editors still rely on disappearing hints and share the generic port error. They share the row control, so fix both
together. Keep the existing field names and explain that the destination is reached from this computer. Number the rows
visibly and identify both rows for duplicate listening ports.

This takes more than the previous wording fixes. The shared validation needs to retain which field failed, including for
recipes, without duplicating the rules.

The host’s Add button already explains the 32-tunnel limit and pending saves. Retire that report. Show the limit
alongside Add in recipes, where it currently comes up only on Save.

#### What the user would still run into

Several mistakes can require several saves. Showing every error together would require collecting and maintaining
multiple diagnoses. I’d keep the first-error approach because each correction becomes straightforward and ordinary
single-row edits involve only three fields.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

I want to leave my terminal, mark several sessions for Restart and return to work without reaching for the mouse. On a
new host, I want to browse into a project without reopening the folder list at every level. When I revisit a tunnel, I
want to know which machine each port belongs to before changing it.

#### Decision

Plan three independent passes together, in priority order, then reassess.

1. **Keyboard navigation** — Reach the session list from the terminal and return without clearing marks. Support
   keyboard marking and unmarking, and add Settings to the Mac menu with Cmd+,.
2. **Folder browsing** — Show progress, errors and results beside Folder. Keep browsing through parent and child folders
   until Use confirms the choice. List hidden folders last.
3. **Tunnel guidance** — Keep direction labels visible, identify and reveal invalid fields, focus newly added rows and
   explain the recipe limit.

#### Why

Keyboard navigation unlocks otherwise inaccessible work. Browsing affects ordinary project discovery. Tunnel mistakes
can expose an unintended service.

The first two are medium-sized changes. Tunnels are smaller and share controls across both editors. None depends on
learning how the others turn out. Reconcile the 67 completed reports with the index and refresh the brief in the same
sitting.

#### What the user would still run into

Partially typed unfamiliar paths still lack completion. This would bother keyboard users who know only part of a folder
name. Addressing it requires matching folders on the target host and reconciling that behavior with recent-folder
suggestions. Raise the existing specification discrepancy separately.

#### Doubts

None about the planning horizon.

#### What changed

A persuaded me to include browsing. C’s concern about completion is valid, but explicit browsing already has a separate
request and interaction. Its improvements stand independently. The effort guidance also makes the human cost of
unnecessary planning sittings explicit. Stop before broader form changes or terminal interaction redesign.

Option: other Confidence: confident Limits: avoidable

### C, first answer

#### As the user

I run Farhelm from the keyboard all day. Opening a session drops focus into its terminal, and from there no key reaches
the session list, filters, Stop or Restart, Hosts, or Settings—not even Cmd+, on a Mac. After a host reboots, I cannot
mark sessions without a mouse to restart them together. By contrast, I rarely set up several outbound tunnels on one
host, and Host settings' Add tunnel button already explains the 32-tunnel limit.

#### Decision

First remove the 67 finished items from the effort's index and update its outdated starting note. Then continue with
keyboard navigation (excluding screen-reader-only work and Farhelm's actively changing built-in agent view): escaping a
focused terminal, Cmd+, for Settings, keyboard session marking, and basic focus and Enter handling in forms, verifying
each report first.

#### Why

One of the brief's three tunnel-settings items (`tunnel-limit-greys-add-button.md`) already landed in `e482cb425`
(`hosts/settings/tunnels.rs`). Only two low-frequency multi-row form issues remain
(`tunnel-row-boxes-lose-their-labels.md`, `tunnel-save-error-names-no-row.md`), and renaming "Host" touches `R-35CEX`.

Keyboard flow is a core promise (principle 3) that affects everyday work. Taking the non-screen-reader keyboard items
from `Keyboard and accessibility` (per principle 16), plus `mac-menu-lacks-settings.md` and form focus/Enter gaps
(`added-form-rows-start-unfocused.md`, `settings-fields-ignore-enter.md`, `template-editor-ignores-enter.md`), avoids
colliding with `direct-agent-experience`. Cost is medium and GUI-only: 1–2 plans (2–4 PRs) adding a few actions,
shortcuts, focus targets, and small contract updates, with no helm, supervisor, or protocol changes.

#### What the user would still run into

- Terminals still jump to the bottom on resize, text-size change, reconnect, or session switch, and scrolled-back
  terminals show no sign of new output. Avoidable (needs saving and restoring reading position across redraws and
  reconnects), and typical users hit it often.
- Unfolding agent work in Farhelm's own agent view stays mouse-only until that view's active work settles (avoidable,
  bothersome to keyboard users there), and the two multi-row tunnel-form rough edges stay unscheduled (avoidable,
  small).

#### Doubts

The maintainer limited the first seven plans to tiny wording tweaks. Pausing to reconsider after pruning the index
(Option C), or tackling terminal scrollback and links next, is also reasonable while the built-in agent view and
existing TODOs finish.

Option: B Confidence: unsure Limits: avoidable

### C, final answer

#### As the user

I work from the keyboard inside a terminal session and have no shortcut to leave it for the session list, filters, Stop
or Restart, Hosts, or Settings—not even Cmd+, on a Mac—nor any way to mark sessions for bulk restart after a host
reboots. On a new host, Browse looks dead, hides results below the form, closes on every folder click, and puts hidden
folders first. In outbound tunnel settings, disappearing labels and vague port errors make it easy to misread direction
or miss a broken row.

#### Decision

First clear the 67 finished items from the effort index and update its stale starting note. In one planning sitting,
plan three separate, independent passes, then stop and reassess:

1. **Keyboard navigation:** a discoverable shortcut from a terminal to the open session in the list and back, Cmd+, and
   a Mac menu item for Settings, and keyboard session marking without opening rows.
2. **Folder browsing:** progress and results right under Folder, level-by-level browsing with Use closing and returning
   focus safely, and hidden folders sorted last.
3. **Tunnel settings:** persistent direction labels in both host settings and recipes, validation errors naming and
   revealing the bad row and field, focus on newly added rows, and the 32-tunnel limit shown in recipes.

#### Why

All three are verified in source (`actions.rs`, `desktop/menu.rs`, `session_list/`, `launcher/view/browse.rs`,
`components/tunnel.rs`, `hosts/settings/tunnels.rs`, `settings/recipes/editor.rs`), touch disjoint code, and will not go
stale before landing. Planning them as three separate plans in one sitting avoids extra synchronous planning waits
(`efforts/AGENTS.md`).

- **Keyboard** (medium, GUI-only) must pick a shortcut that works even under macOS's default Tab behavior and preserve
  marks across returns, filters, and sorts. Dropping unrelated form Enter/focus keeps it tight.
- **Browse** (medium, launcher + supervisor sort, plus GUI fallback sort for older hosts) fixes an immediately broken
  flow while leaving live typed path completion separate.
- **Tunnels** (small, GUI + `check_tunnels`, no routing changes) addresses single-row shared-host exposure risk and
  keeps `R-35CEX` field names intact.

**Stopping point:** stop after these three. Remaining areas are unverified, overlap `direct-agent-experience`, are
deferred screen-reader-only work (principle 16), or need separate design.

#### What the user would still run into

- Terminals still jump to the bottom on resize, text-size step, reconnect, or session switch with no scrolled-back
  new-output cue, and terminal links/selection still need a mouse. Avoidable and plausibly bothersome.
- Folder still won't autocomplete half-typed new paths (avoidable; needs live host queries while typing), and unfolding
  work in Farhelm's own agent view stays mouse-only until that view settles (avoidable).
- Some Settings and template forms still ignore Enter (avoidable, small).

#### Doubts

After pruning the index, unverified everyday issues like terminal scrollback loss or raw missing-agent errors could
outrank Browse or Tunnels, and the maintainer may prefer planning only keyboard navigation first (Member B's caution) to
pace behavioral changes.

#### What changed

I tightened Keyboard navigation by dropping unrelated form shortcuts (following both A and B) and added Folder browsing
as a third separate plan in the same sitting (matching A), keeping Tunnel settings with Add-tunnel focus included. All
three are verified and independent, so splitting them across extra planning sittings adds wait time without reducing
uncertainty, while Member B's caution on overall pacing keeps me `unsure`.

Option: other Confidence: unsure Limits: avoidable

## Maintainer review

No reason given.
