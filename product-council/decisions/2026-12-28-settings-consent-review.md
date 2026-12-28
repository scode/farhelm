# What should count as consent in Settings?

- Outcome: confident
- Reserved: yes, accidental authorization can weaken security
- Asked by: landed-plan review of settings-consent
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should clicking an explanation flip a switch that saves immediately, or should only the switch and its short label work?
Does anything else need changing?

## As the user

I try to copy a sentence about charges or command approval and end up authorizing something.

## Decision

**Switches (confident)** Make only the switch and its short label clickable for all immediate saves in global and host
settings. Let people select the explanation. The smaller target is a minor, avoidable cost of consistent behavior.

**Other changes (confident)** Leave the rest alone. No extra confirmation is needed for an intentional click.

## Why

People should be able to read and copy help safely. A common rule avoids having to guess which explanations act as
buttons.

## Where the members differed

All agreed from the start. Keeping the larger target makes deliberate clicks easier but also makes accidental consent
easier.

## Members' answers

### Q1: A, first answer

#### As the user

I open a host's settings to understand "Run farhelm commands without asking". I click in the paragraph while reading, or
drag across it to copy a sentence. The permission turns on and saves at once. The only sign is a switch moving at the
far right. I expect text to be text, especially after learning on the agent pages that explanations are safe to click.

#### Decision

Plan a follow-up. For every switch in Settings and host settings that saves immediately, only the switch and its short
label should change it. Explanations become ordinary text you can select and copy.

#### Why

- **Harm:** a stray click can remove the question before a billed sandbox, before a YOLO start, or before agents manage
  sessions on any host. It's visible and reversible, but easy to miss and it persists.
- **Consistency:** nobody could guess why text is safe on one page and live on another.
- **One rule:** a rule for "sensitive" switches needs a list someone must maintain. The maintainer already rejected such
  a list for a related guard on these switches (2026-12-22).
- **Cost:** moderate. The rows share helpers, and the selectable text already exists. Most of the work is moving help
  out of each row, choosing one switch position and refreshing many reference screenshots.
- **Scope:** forms with their own Save button can stay as they are, since a stray click there isn't final.

#### What the user would still run into

- The click area is smaller. That follows from making the text safe, and the label still works.
- Text in forms with a Save button still toggles. Nothing requires this. A typical user would see the unsaved change
  before saving. Removing it means converting those rows too.

#### Doubts

Some people may like the large click area for harmless switches such as sounds. Nobody has measured accidental clicks.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I'm reading the explanation of what agents on a remote host can do without asking me. I select a sentence to send to a
colleague. I would be alarmed to discover that doing so could let those agents manage sessions on my other hosts and
delete launch templates.

The same goes for reading about Tensorlake charges. I expect to be able to copy the explanation without changing whether
Farhelm asks me before spending money.

#### Decision

Give switches throughout Settings and individual host settings the same behavior. Only the switch and its short label
toggle the setting. Explanatory paragraphs remain selectable and safe to click.

#### Why

Users shouldn't have to learn which paragraphs are safe to touch. The consequences can extend beyond the host they're
looking at, and reversing the setting cannot undo actions already taken.

Current main still puts the Tensorlake explanation and all five host permission explanations inside their switches.
Other affected controls include skipping host setup and removal confirmations.

The maintainer previously favored one rule for switches over maintaining a list of sensitive ones. That makes sense here
too. Reuse the existing consent layout and selection handling, preserving keyboard operation, accessible descriptions,
dynamically changing explanations and protection against settings changing during a click.

This is a small-to-medium GUI follow-up. Most of the work is adapting the different layouts and checking their behavior.

#### What the user would still run into

Someone accustomed to clicking the paragraph would have to click the adjacent label or switch instead. That smaller
target is necessary to make the paragraph safe to select.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I open Settings for Tensorlake or a host's Permissions page. I'm reading "Create Tensorlake sandboxes without asking" or
"Run farhelm commands without asking", or I drag across the Tailscale setting's explanation to copy a file path. Because
clicking anywhere in those paragraphs toggles the switch and saves immediately, an accidental click can authorize billed
cloud sandboxes, let agents manage sessions across all my hosts, or reconnect an SSH host under a different key check.
Now that folder trust and hook setup don't toggle on explanation clicks, having other switches right beside them still
do so is an unexpected trap.

#### Decision

Plan a follow-up that separates explanatory text from the toggle target across all immediate-save switches in Settings
and Host settings—not just a hand-picked sensitive list. Only the switch and its short label toggle the setting;
explanations sit outside the click target and stay selectable and accessible.

#### Why

Clicking explanatory prose should never silently grant billing authority, host permissions, or confirmation opt-outs.
Applying one rule to every immediate-save switch avoids maintaining a fragile "sensitive" list that drifts as switches
are added, matching the earlier decision to guard all immediate-save switches together.

The cause is `card::switch_copy` placing help text inside `Checkbox::content` across Tensorlake, Host settings (five
permission switches and Tailscale), Checkouts (prepared checkouts), Terminal (tunnels), App updates, and all preference
switches in `settings/choices.rs` (including Skip session confirmations and host setup/removal opt-outs). Because this
spans both Settings and Host settings, requires deciding whether right-aligned switches keep their title-row layout or
move to `inline_primary`, needs Mac Edit-menu Copy wired in Host settings too, and updates goldens across those pages,
it fits a focused follow-up plan (C) rather than an ad-hoc patch (B).

#### What the user would still run into

- Checkboxes in forms with an explicit Save button (such as ntfy or custom agents) still keep their inline hints inside
  the control unless changed too. Nothing fundamental requires this, but nothing saves on click, so typical users won't
  be bothered.
- If right-aligned rows keep the full title line clickable while moving paragraphs below it, clicking empty space on the
  title line still toggles; using left-aligned switches avoids that at the cost of re-laying out every page. Both are
  small.

#### Doubts

Whether to keep switches right-aligned on the title line (smaller visual change, fits sound preview buttons cleanly) or
standardize on left-aligned switches like trust and hooks is a design choice for the plan.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I turn hook setup off, select the path of the file to delete, copy it and paste it in a terminal. That now works and
nothing switches back on. I might notice that the switch sits left of its label here and on the right elsewhere. I
wouldn't care much.

#### Decision

Nothing more is needed for folder trust and hook setup. The follow-up in Q1 covers the remaining switches and should
settle on one switch position.

#### Why

- **The request is met:** the explanations sit outside the click target, the text can be selected and the label still
  toggles.
- **The copy problem was fixed:** the landing found that copying while a question was open above Settings skipped the
  protection against an older file copy. It fixed that and added a test.
- **The untested Mac Edit menu isn't worth a manual pass:** the code is shared across platforms, and tests send its Copy
  command on Linux.

#### What the user would still run into

The switch position differs between these rows and other Settings rows, even within one agent's page. Nothing
fundamental requires it. A typical user wouldn't be bothered. Removing it means choosing one layout, which belongs in
Q1's follow-up.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I've turned off conversation hooks and want to copy the path of the file I need to remove. I might do that while Farhelm
is still saving, or after a question about unsaved settings appears. I expect the path to reach my clipboard and the
switch to stay off.

#### Decision

Keep the landed behavior for folder trust and hook setup. No additional work beyond extending the same convention in Q1.

#### Why

The change covers the consequential interactions. Clicking the explanation leaves the setting alone, the short label
still works, and Space still operates the focused switch. The explanation remains available while Farhelm reads or saves
the setting.

The landing also addressed a genuine secondary problem. A slower copy of a remote file could otherwise overwrite the
path I had just copied. Selected text now goes through the shared clipboard handling even when another question has
taken focus.

The existing automated checks cover clicking, dragging, copying, keyboard activation and the save requests. They also
exercise the action used by the Mac Edit menu. The absence of a native Mac menu run doesn't establish a remaining
product problem.

#### What the user would still run into

Turning off hook setup still leaves previously installed hooks in place. The explanation identifies what to remove. That
is an existing, deliberate feature behavior, independent of whether copying the instructions changes the switch.

#### Doubts

None about the change under review.

Option: A Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

On the Settings pages for Claude, Codex, Muse, Pi, Antigravity, and Grok, I can read, highlight, and copy the
folder-trust caveats or hook removal paths without accidentally flipping either switch—even while Settings is waiting on
a save, and without an older file copy overwriting my clipboard. Clicking the switch or its short label still toggles
it, and Space works from the keyboard.

#### Decision

Leave the folder-trust and hook-setup change as landed, apart from the follow-up for the other switches in Q1.

#### Why

All five folder-trust switches and both hook-setup switches now keep their explanations and removal paths outside the
toggle target, with refreshed reference screenshots and targeted tests covering clicks, selection, keyboard copy, and
save states. The landing review caught that copying selected text while a question dialog sat above Settings bypassed
clipboard-write tracking, and fixed it in `#6888` by handling Kit's Copy at `root.rs`. The only other executor leftover
is that the Mac's native Edit menu wasn't exercised live on macOS; the shared `CopyTerminalSelection` action is covered
by automated tests on Linux, so no manual test pass is warranted.

#### What the user would still run into

- If you select explanation text in Settings, a confirmation dialog opens above Settings, and on macOS you click Edit →
  Copy in the menu bar instead of pressing Cmd+C, the menu item won't copy the selection under the upper dialog (Cmd+C
  still works). Nothing fundamental requires this—handling `CopyTerminalSelection` at the root layer would avoid it, and
  Q1's follow-up can pick it up for Host settings too—but typical users won't hit this sequence.
- The remaining immediate-save switches are handled under Q1.

#### Doubts

None.

Option: A Confidence: confident Limits: small
