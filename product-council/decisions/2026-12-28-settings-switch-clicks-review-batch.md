# What does “Already covered” mean in Host settings?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of settings-switch-clicks
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

What does “Already covered” mean in Host settings?

## As the user

You’re deciding whether an agent can manage sessions. The switch says “Already covered” because you’ve allowed commands
on that host. It’s easy to read that as covering every action.

## Decision

**Change — spell out what the permission covers (confident).** Today “Already covered” leaves the scope implicit. Say
that running commands covers session management on that host. Broader grants can reach other hosts and launch templates.
Host changes and Codex resumes with an active or uncertain goal still require approval. Permissions stay the same.

**Leave as landed — no follow-up (confident).** Keep the switch and short label clickable and the explanation
selectable. Leave folder trust wording alone. A longer label might explain more but would make the setting harder to
scan.

## Why

People can decide what to grant without guessing or changing a setting to find out. Only the explanation needs editing.

## Where the members differed

All agreed from the start on the narrower explanation and keeping the switch behavior.

## Members' answers

### Q1: A, first answer

#### As the user

I'm deciding how much to trust the agents on a machine. Under "Manage sessions on this host without asking", I read what
still needs approval. That includes other hosts, host changes and Codex conversations with an active goal. Right after
that comes "(Already covered when 'Run farhelm commands without asking' is on.)" It sounds as if the broader switch also
removes the approvals I just read about. It doesn't. I'd want the sentence to say what is covered.

#### Decision

Replace the bracketed remark with a plain sentence, such as: "'Run farhelm commands without asking' also lets agents
manage sessions on this host." Fix it now as a small wording change. No permission changes.

#### Why

People read this page to decide what to allow, so an ambiguous "covered" is worth one sentence. The limits themselves
are already stated. Both switches say host changes need approval, and once either is on, both mention the Codex goal
check. With the broader switch on, the bracket disappears and the text is accurate. Longer help is therefore
unnecessary.

The cost is one string and a few test expectations, with no plan. "Other hosts and launch templates still ask" is clear
enough to leave.

#### What the user would still run into

The help for these two switches doesn't say that YOLO launches follow their own switch. That switch is at the top of the
same page and explains itself. Nothing fundamental requires the omission, and one more sentence would remove it. A
typical user is unlikely to be bothered, because Farhelm names the setting when it refuses an agent's YOLO launch.

#### Doubts

Someone could fairly leave this alone, because the text corrects itself once the broader switch is on. The fix is cheap
enough that I'd still make it.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I want agents on my development machine to manage sessions there. Before I turn on the broader permission, I want to
know whether that also lets them delete sessions on my other machines or change templates I use elsewhere. Finding out
after I grant permission is too late.

#### Decision

Clarify the broader switch’s reach while it is still off. Keep the existing permissions and approval requirements
unchanged.

#### Why

The current help already explains more than the report suggests. When either permission is enabled, both explanations
mention the separate approval for resuming a Codex (Farhelm) conversation whose goal is active or unknown. Host changes
are covered too.

The remaining problem is what I see before granting access. The broader switch explicitly says “any host” only once
enabled. Its tooltip also omits that distinction. The narrower switch’s “Already covered” aside is especially easy to
misread when both switches are off.

Make the broader grant explicit before the click, replace the aside with a direct sentence about the overlap, and retain
the existing exceptions. Avoid implying that every template edit bypasses approval, since templates carrying wrapper
commands can still require it.

This merits a small wording fix now, with assertions for all four combinations of the switches. No permission change or
separate design plan is needed.

#### What the user would still run into

Slightly more help to read. Replacing the ambiguous wording should keep the increase small. Hiding the explanation
behind another interaction would make an important consequence easier to miss.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I open Host settings to decide whether agents on a machine may manage sessions there or run Farhelm commands anywhere
without asking. Under “Manage sessions on this host without asking”, the help explains what still needs approval—other
hosts, launch templates, host changes, and (when enabled) resuming a Codex (Farhelm) conversation while a goal is
active—and then ends with `(Already covered when "Run farhelm commands without asking" is on.)`. Reading straight
through, that parenthetical sounds like turning on the commands switch below would cover host changes and the
active-goal check too, even though it does not.

#### Decision

Clarify the permission help in place so it explicitly states that managing sessions on this host—not host changes or the
Codex active-goal check—is what “Run farhelm commands without asking” covers, and fix it directly as a tiny wording
change rather than a separate plan. While there, tighten “Other hosts and launch templates still ask” below it to “still
need your approval.”

#### Why

Misleading wording on a permission switch can cause a user to misjudge what they are authorizing, and matches the
maintainer’s 2026-12-24 ruling to fix untrue messages. In `hosts/settings.rs` (`Permission::help`),
`(Already covered when "Run farhelm commands without asking" is on.)` is appended after the host-changes and Codex
active-goal exceptions, leaving its antecedent wrong. Rewording it to “Managing sessions on this host is already covered
when ‘Run farhelm commands without asking’ is on.” (and placing it before the exceptions) adds only a few words—not
noticeably longer help—and costs ~15 lines in `hosts/settings.rs` and `hosts/settings/tests.rs` with no permission,
behavior, or spec changes.

#### What the user would still run into

None. Both switches accurately state what they allow and what still requires approval without bloating the page.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

I want to copy a warning about charges or permissions to ask a colleague about it. I drag over the text and copy it, and
nothing changes. To change the setting, I click the switch or its name, or press Space. That's what I'd expect.

#### Decision

Nothing more. The switches now behave as they should in both Settings and Host settings.

#### Why

The change covers every switch that saves immediately in both dialogs, so I don't have to learn which ones are safe to
click near. It also fixed two related problems. Copy could pick up a previously selected address, and a stale click
could undo a keyboard change to the app's update switch.

Forms with a Save button work differently, and a stray click there isn't saved until I press Save. The one wording
problem worth fixing is in Q1. The suggestion to say "folder trust" for Muse and Antigravity is a matter of preference
and doesn't need its own task.

#### What the user would still run into

The click target is smaller, so clicking the explanation or the blank space beside it no longer flips the switch. This
is necessary, because the same drag or click can't both select text and change a setting. The short label is still a
comfortable target.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I want to copy a warning about charges or permissions to discuss it before deciding. I would be alarmed if dragging over
the warning changed the setting immediately. I also expect Copy to give me the warning I just highlighted, even if I
previously selected a host address.

#### Decision

No further work on switch interaction. Keep the switch and short label clickable, the explanation selectable, and the
existing keyboard controls and confirmations.

#### Why

The change addresses both the accidental activation and the possibility of copying an earlier selection. The shared
control separates the explanation from the switch, including while saving. The changes also cover switches with their
own save paths, including automatic updates and sandbox creation.

The interaction tests cover clicks on the switch, label and empty space, selection during a save, clipboard precedence,
and clicks interrupted by keyboard changes. Sound previews remain independent, and enabling Mac tunnels still gets its
warning.

There is no reason to add another confirmation to deliberate clicks. The wording suggestions about folder trust are
independent of whether selecting text is safe. I found no comparable reason to change those labels here.

#### What the user would still run into

Someone accustomed to clicking anywhere in a row must aim at the smaller control or its label. Restoring the wider
target would require distinguishing selection from activation or adding confirmation. Neither seems worth the
inconvenience. Forms that require Save still behave differently, but the immediate consequence that justified this
change is absent there.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I open Settings or Host settings to read a warning about charges, folder trust, or permissions and highlight part of it
to copy. Clicking or dragging on the explanation leaves the switch alone, even while a save is running, and Copy takes
the warning I highlighted instead of an earlier selected host address. Clicking the switch or its short label still
toggles it, Play remains separate on sound switches, and the Mac tunnel warning still appears.

#### Decision

No other work is needed after this change, beyond the Host settings permission wording fix in Q1.

#### Why

Auditing `settings/` and `hosts/` confirms every immediate-save switch in Settings and Host settings now uses the safe
click-target layout (`card::switch_group`, `switch_with_preview`, or `consent_heading`), and `UnselectFieldText` clears
competing field selections on drag-selection across both dialogs. The landing comment fixes are already in. The wording
reviewer’s other suggestion—changing Muse and Antigravity’s “workspace trust” labels to “folder trust”—is purely
stylistic: `agent_trust.rs` intentionally matches each agent’s own term, Settings search already matches “folder trust”
for both, and the docs match the current labels.

#### What the user would still run into

Switches and checkboxes inside forms with an explicit Save button (such as notifications or custom agents) still toggle
when clicking their description, and Muse and Antigravity say “workspace trust” while their hint switches say “folder
trust.” Both are avoidable, but small: form switches do not save immediately on an accidental click, and search finds
both trust terms.

#### Doubts

None.

Option: A Confidence: confident Limits: small
