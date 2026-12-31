# Which launch should Rename show after Restart with?

- Outcome: confident
- Reserved: yes, a false green shield or a reused YOLO command can weaken security
- Asked by: landing monitor for the blocked plan rename-keeps-session-warnings
- Commit: 00d30704d630e9874de64bcc4eac93c9ec5cddf2
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When a terminal session changes permissions during Rename, should Farhelm warn about a disagreement, keep the riskier
command or work out which launch is newer?

## As the user

I switch from YOLO to Guarded with Restart with. A late Rename reply can make Clone offer the old YOLO command. If I
switch the other way, a late reply can leave a green shield while the agent bypasses permission checks.

## Decision

Show the newest known launch on the shield and use it for Clone, Replace with and Restart with. Keep the new title even
if Rename describes the older launch. A warning observed during the current launch survives Rename.

Until the host reports a switch, Farhelm may still show the previous launch. It cannot know the switch succeeded sooner.
Check again promptly. If older records disagree and Farhelm cannot tell which launch came later, warn and avoid offering
the disputed defaults until it can. This can delay reuse when the host is unavailable. Updating the host along with the
helm limits this problem to older records.

An open Clone or Replace with form keeps its choices. Farhelm could warn about later changes, but this requires changing
the source session again while editing a copy. The council considered that unusual. Replacing edits automatically could
undo a deliberate choice.

## Why

A warning beside the session can be missed once the launcher opens. Keeping the riskier command could put the wrong
settings into that launcher. The supervisor already numbers each terminal launch. Extend the ordering used for direct
agents to terminal replies and both caches. This widens the plan and can require a host update.

## Where the members differed

All three agreed immediately. A and C favored a protocol bump so old hosts cannot omit the launch number. B stressed
withholding disputed defaults when order is unknown. The strongest objection is the upgrade cost for a rare race.

## Members' answers

### A, first answer

#### As the user

I switch a session from YOLO to Guarded, or back. At nearly the same moment it gets renamed, by me or by an agent.
Afterwards the shield, Clone, Replace with and Restart with should all describe the launch now running. I can barely
picture hitting this, because the two answers must cross within moments. If I did, a green shield on a YOLO session
would be a lie I'd trust. "Permission settings disagree" would puzzle me, since I only changed a name.

#### Decision

Farhelm should always know which launch an answer describes. The newest launch supplies the shield, the command and the
settings offered for reuse. An older Rename answer changes only the title.

#### Why

The conflict exists only because Farhelm can't tell which launch is newer. A, C and D manage that ignorance, and each
stays wrong in one direction. A also adds a new warning state and new wording.

The facts favor B:

- The session host already numbers every launch durably, terminal sessions included. It sends that number only for
  direct agents (`project_entry`).
- The helm already has the ordering rule and tests for both of its caches. `record_row` skips them for terminal
  sessions.

So B mostly extends an existing rule. I'd put the number on every session and bump the protocol version. Hosts on
another version are then refused, so an unnumbered record must predate the upgrade and any numbered answer beats it. The
brief's special caution for older records becomes unnecessary.

Within one launch, a late answer must not erase an observed YOLO warning. The terminal shield reads only the screen
flag, so that flag itself must be kept. The direct-agent path moves the warning elsewhere.

The blocked plan forbids protocol changes, so its scope must change. Drop #7503's "riskier launch" merge. Keep the
plan's lost-status work separate.

#### What the user would still run into

- If the host never confirms a restart, the row can show the earlier launch until a check succeeds. This is necessary,
  because Farhelm can't know whether the switch happened.
- A form opened before the switch finishes keeps the settings it opened with. This is avoidable by updating open forms,
  but changing fields under the user is worse. The settings are visible, and few people would start a clone mid-switch.
- Hosts need updating once, as with any protocol change.

#### Doubts

The race is so rare that rarity alone would justify leaving it. A false green shield and reused YOLO settings justify a
fix this contained. If B grew well beyond extending the existing rule, I'd reconsider. I read the code but ran nothing,
and I couldn't see #7503.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I switch a session from YOLO to Guarded before giving it more sensitive work. An agent helping me organize my sessions
renames it around the same time. I open Clone to start another task with the same precautions. I expect the new name,
the command I just chose and Guarded. I might change only the folder before launching.

#### Decision

Use the newest launch Farhelm knows about for both the shield and the defaults in Clone, Replace with and Restart with.
If Farhelm can't tell which launch came later, warn, check promptly and withhold conflicting defaults until it knows.

#### Why

A warning on the session row is easy to miss once I'm editing a launcher. Hosts can also allow YOLO launches without
another question. Choosing the riskier command could actively undo my precaution.

The supervisor already numbers terminal launches monotonically. Extend the ordering used for direct agents to terminal
replies and both helm caches. That expands the plan's scope, but avoids inventing a separate account of why the shield
disagrees with the command.

Keep observations from the same run, discard older runs’ observations, apply the rename and preserve lost status
separately. Retry failed checks.

#### What the user would still run into

Conflicting older records without launch numbers could delay reuse until a successful check. The missing ordering
information makes that necessary.

A Clone or Replace with draft opened before a genuine settings change keeps its original choices. Restart with already
refuses submission when its source settings change. Warning on the other drafts would require tracking their original
settings too. I'd leave that out because it requires another launch change while the draft is outstanding, and silently
replacing edits would be worse.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### C, first answer

#### As the user

I switch a terminal session from YOLO to Guarded with Restart with while a slow or concurrent Rename finishes late.
Renaming only changes a title, so I care if it flips my shield back to a warning or makes Clone, Replace with, or
Restart with quietly offer the old YOLO command. Switching from Guarded to YOLO, if Rename reports the new launch first,
I expect the shield to turn amber and the launcher to offer the new launch immediately, not stay green through failed
refreshes.

#### Decision

Have the session host identify which launch each terminal reply describes, matching direct agents, so Farhelm always
keeps the newer launch for both the shield and launcher defaults. Handle older records lacking a launch ID
conservatively until a fresh check succeeds.

#### Why

Option B fixes the cause rather than adding a new warning state to mask it. The supervisor already tracks a monotonic
`generation` on every session and sends it for direct agents (`status.rs`, `PermissionSummary::listed_generation`).
Carrying it on `SessionInfo` for all sessions lets terminal and direct sessions share one ordering rule
(`session_cache::unordered_permissions`) with no GUI changes, eliminating both false warnings and stale launcher
defaults in either direction. Option A still widens scope across caches, UI channel, and GUI while leaving both glitches
visible when refreshes fail. Option C risks reusing an old YOLO command; D and E can leave a green shield on a YOLO
session. A routine protocol bump removes mixed-version host ambiguity cleanly.

#### What the user would still run into

- Without a protocol bump, an un-updated host lacks launch IDs until updated, and a pre-upgrade cached row lacks one
  until its first refresh after reconnect. Nothing fundamental requires this: bumping the protocol removes the
  older-host gap. Typical users would rarely hit a Rename/Restart race during that window.

#### Doubts

None.

Option: B Confidence: confident Limits: small
