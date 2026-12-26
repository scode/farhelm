# What must a host change say about what disappears and what stays?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `import-erases-remote-session-groups.md`, `adopt-drops-sessions-without-asking.md`,
  `take-over-deletes-delivered-credentials.md`, `remove-host-hides-lost-settings.md`,
  `uninstall-hides-lost-settings-and-sessions.md`, `uninstall-leaves-tokens-unmentioned.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

What must a host change say about what disappears and what stays? Dec 24’s “Always show it or say so” favored full
disclosure. You also required takeover credential cleanup to survive restart. Both options retain cleanup.

## As the user

Import or removal can erase local organization. Taking over can remove credentials while uninstalling can leave them on
a machine being handed back.

## Decision

Preserve local groups, pins, mutes and read marks on import for verified returning hosts. Confirm Adopt and Take over.
Remove delivered credentials during Uninstall and allow retry on failure. Explain retained history and what ordinary
Remove leaves behind.

## Why

Warnings alone cannot recover organization. Removing and adding again or moving to a new computer can still lose it.
Uninstall cleanup would change the current retention policy.

## Where the members differed

Two initially favored keeping credentials with the data. All three converged on deleting delivered copies while keeping
history, despite choosing an unlisted alternative. The remaining loss of organization kept this tentative. The
maintainer's options were expanded after debate to include Clear on uninstall.

## Members' answers

### A, first answer

#### As the user

I import last week's export to undo a settings change. My servers come back, but the groups and pins I arranged are
gone. I'd be annoyed: those are the same servers.

A host misbehaves, so I remove it and add it again, because the question says I can "anytime". Its tunnels, permissions
and groups are gone.

I uninstall Farhelm from a server before handing it back. "Data kept" doesn't tell me my GitHub token is still there.
I'd want it gone.

#### Decision

Option B, plus one change: Uninstall deletes the tokens Farhelm put on the host, and its plan says so.

- **Import:** hosts that return keep their groups, pins, mutes and read marks. The question names what other hosts lose.
- **Remove and Uninstall:** the question names the settings and organization that go. Remove also says that delivered
  tokens stay on the host, and how to clear them first.
- **Adopt and Take over:** both always ask, starting on Cancel. Adopt says the old sessions leave the list, and to
  correct the address if this is another machine. Take over says credentials left by the other Farhelm are deleted.

#### Why

A warning doesn't justify a loss Farhelm can avoid. Both the export and the current list record each host's identity, so
import can update the existing entry instead of deleting it. I saw no need for a data migration.

Keeping tokens after Uninstall helps nobody. By the written rules, a re-added host starts with no credentials chosen,
and its first connection removes the files. Uninstall already works over SSH, so this is one more step. It changes an
accepted gap (R-S8F1D).

The rest is mostly wording, and you already ruled that questions must show what you agree to.

#### What the user would still run into

- **Remove, then add again:** settings and organization are still lost, though now announced. Nothing fundamental
  requires it. Avoiding it means remembering removed hosts by identity.
- **Remove leaves tokens on the host:** necessary if it is unreachable. Otherwise Farhelm could clear them, but Remove
  promises to leave the host alone.
- **Take over can delete the last copy of a token:** Farhelm could keep it, but would then use credentials you never
  chose here. You can issue a new one.
- **Take over can't say beforehand which credentials exist:** I believe this is necessary, because the other Farhelm
  still owns the host.

#### Doubts

I read the code but ran nothing. Import must still replace the host's own settings while keeping the organization, which
needs careful tests.

Option: other Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I import last week's export to undo a settings change. My servers come back, but the groups and pins I arranged are
gone. Those are the same servers, so I'd be annoyed.

When I uninstall Farhelm from a server before handing it back, I'd expect my GitHub token to go too.

#### Decision

Option B, plus Uninstall deletes the tokens Farhelm put on the host.

- **Import:** returning hosts keep groups, pins and their order, mutes and read marks. The question says what other
  hosts lose.
- **Uninstall:** its plan lists the token removal and the settings and organization that go. It says the kept folder
  holds session history, and to delete it before handing the machine over. If removing a token fails, the host stays
  listed and Uninstall can be retried.
- **Remove:** stays a clean break. The question names what is lost, says tokens stay and how to clear them first, and
  points to Host settings if only the address changed.
- **Adopt and Take over:** always ask, starting on Cancel, and name what goes.

#### Why

Both the export and the current list record a host's identity, so this loss is avoidable. Tokens aren't history, and
keeping them after Uninstall helps nobody. The accepted gap in R-S8F1D should end for Uninstall only.

The removal belongs after Farhelm is stopped there and before the host leaves the list. A file that is already gone
counts as done, so a retry works without a connection to Farhelm there.

#### What the user would still run into

- **Remove, then add again:** settings and organization are lost. Remembering removed hosts would avoid it, but someone
  who removes a host may want it forgotten.
- **Moving to a new computer:** groups and pins don't travel. Exporting them would fix it.
- **Remove leaves tokens:** necessary if the host is unreachable, otherwise a choice to leave the host alone.
- **Take over can delete a token's last copy:** you may need to issue a new one.

#### Doubts

I ran nothing. Import needs careful tests.

#### What changed

The decision holds, and all three of us now agree on it. B's retry point made me spell out the order and what a failure
does. I don't share C's `small`: rebuilding groups by hand would bother people, even when announced.

Option: other Confidence: confident Limits: avoidable

### B, first answer

#### As the user

I import yesterday’s settings to undo a change. My servers reconnect and the sessions are there, but the groups I spent
an afternoon arranging are gone. I’d expect that arrangement to survive. Later, when I uninstall Farhelm before handing
back a server, I’d want to know whether my tokens are still on it.

#### Decision

Preserve session organization when importing a verified returning host. Before every host change, explain what
disappears here, what remains on the machine and how to remove delivered credentials, with explicit confirmation for
Adopt and both routes to Take over.

#### Why

A warning cannot recover an afternoon’s work. Exports omit session organization but carry host identities, so matching
returning installations justifies the extra work. Preserve groups, pin order, mutes and read marks without carrying
permissions across identities.

Adopt should name the disappearing listings, reset permissions, cleared credential choices and tunnels, and offer
correcting the address instead. The old machine may still have running sessions and credentials.

Take over should explain that this Farhelm’s choices replace the previous installation’s delivered credentials. Choosing
none can erase the last copies. Keep cleanup effective across restarts.

Remove and Uninstall should name the permanent loss of host settings and organization. Remove leaves sessions running.
Uninstall removes ended sessions from view but retains their history and potentially GitHub and API tokens. Explain how
to clear credentials while connected and when to revoke them.

#### What the user would still run into

Removing and re-adding a host still loses organization. Recovering it would require retaining forgotten hosts’
arrangements or exporting them. I’d keep deliberate removal a clean break, with that consequence visible even when
enabling automatic confirmation.

#### Doubts

I wouldn’t promise exactly which sessions a reinstall will show.

Option: B Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I restore yesterday’s configuration and expect my servers’ sessions to keep their groups and pins. If I remove a server
to fix a connection problem, I’d want to know what adding it again won’t recover. If I uninstall before handing it back,
I’d expect my tokens gone and want to know what personal history remains.

#### Decision

Preserve groups, pin order, mutes and read marks on import for verified returning installations. Disclose each action’s
losses and retained data, always confirm Adopt and Take over, and make removing delivered credentials a required
Uninstall step.

#### Why

Import can preserve organization independently of replacing configuration. Name the losses for unmatched hosts.

Adopt should explain that old listings disappear, permissions reset, credential choices and tunnels clear, and the old
machine may retain sessions and credentials. Offer correcting the address. Both Take over routes should explain the
previous installation loses access and its delivered credentials may be replaced or deleted.

Remove should explain that sessions and delivered credentials stay remotely, how to clear credentials first, and which
local settings and organization disappear.

Revise the accepted retention rule for Uninstall. Remove Farhelm’s delivered credentials and temporary copies, preserve
session history, and name its location. Failed cleanup must leave Uninstall incomplete and retryable, including after
restart without a running supervisor.

#### What the user would still run into

Remove and re-add loses local work. Avoiding that requires remembering forgotten arrangements. Moving computers requires
exporting them. Retained history still needs separate deletion before handing over a machine. Offer explicit
instructions rather than automatically destroying it.

#### Doubts

None.

#### What changed

I agree with A that disclosed loss remains significant. C’s deliberate clean break explains the choice, but cannot make
lost user-created arrangements a small consequence.

Option: other Confidence: confident Limits: avoidable

### C, first answer

#### As the user

I re-import a backup on the same computer; my remote hosts reconnect, yet every group, pin, mute, and read mark on their
sessions is gone while local sessions kept theirs. One click on Adopt wipes a host's listed sessions, tunnels, and
settings without saying sessions disappear. Taking over a host silently deletes the GitHub token and API credentials my
old Farhelm delivered. Removing a host implies I can just reconnect later while permanently deleting its settings,
tunnels, pins, and groups. Uninstalling says "data kept" without warning that ended sessions leave the list or that my
GitHub token and API keys remain on that machine.

#### Decision

Choose Option B. Name every local loss and any credentials left on or removed from the host, explain how to remove
retained credentials, confirm both Adopt (starting on Cancel) and Take over on both Add host and the host menu, and
preserve session groups, pins, mutes, and read marks on import for hosts returning with the same verified identity.

#### Why

Confirmations only work when they disclose the full consequence, matching the maintainer's ruling against false
agreement. Wiping organization for returning remote hosts on import while keeping it for the local host is purely an
artifact of `apply_contents` deleting and reinserting SSH rows. Re-pointing the viewer-state tables (`session_pins`,
`session_group_members`, `session_mutes`, `session_seen`, `session_notification_marks`) to the new host ID inside that
same transaction preserves hand-made organization without changing actor teardown or fresh `entry_uuid` lifecycles. Take
over keeps its credential cleanup as previously decided, now disclosed on both routes.

#### What the user would still run into

- Uninstall still leaves delivered tokens in the kept data folder unless cleared in Host settings first or the folder is
  deleted. Removing those two files during uninstall would avoid this, though handing over a machine already requires
  deleting that folder for session history, and the warning ends the silent exposure (small).
- Exporting to a brand-new machine still omits session groups, pins, and mutes (avoidable by exporting them, small).
- Take over still clears credentials the other Farhelm delivered until re-entered (necessary: this Farhelm cannot leave
  invisible credentials active while showing None).

#### Doubts

If re-importing onto a machine with organized remote hosts is judged too rare for the migration, Option A is a sensible
fallback.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

I re-import a backup on the same computer; my servers reconnect, yet every group, pin, pin order, mute, and read mark I
arranged is gone while local sessions kept theirs. One click on Adopt wipes a host's listed sessions, tunnels, and
settings without saying the sessions disappear. Taking over silently deletes credentials my old Farhelm delivered.
Removing implies I can just reconnect anytime while permanently deleting settings, tunnels, pins, and groups.
Uninstalling says "data kept" without warning that ended sessions leave the list or that my GitHub token and API keys
remain on that machine.

#### Decision

Option B, plus Uninstall deletes the GitHub token and API credentials Farhelm delivered as a named step in its plan
while keeping session history in the data folder. Across all host actions, clearly name every local loss and any
credentials left on or deleted from the host; confirm both Adopt (starting on Cancel) and Take over from both Add host
and the host menu; and preserve session groups, pins, pin order, mutes, and read marks on import for verified returning
hosts.

#### Why

Import can preserve viewer state cleanly inside `apply_contents`'s transaction by re-pointing the viewer-state tables to
the newly inserted host ID before deleting the old row, keeping fresh `entry_uuid`s and actor teardown intact.

Revising `R-S8F1D` so Uninstall removes `agent-credentials`, `github-token`, and their temp copies over SSH (refusing
symlinks) helps every user and hurts none: Uninstall already stops sessions, and re-adding the host removes those files
on first connect anyway (`R-HK5RP`). Running that step over SSH before `ForgetHost` means it works on offline retries
when the supervisor is already stopped, and any failure stops Uninstall so retrying finishes cleanup.

#### What the user would still run into

- **Moving to a new computer:** exports omit groups, pins, pin order, and mutes, so rebuilding hand-made organization is
  still needed; including viewer state in exports would avoid this (avoidable).
- **Remove, then add again:** deliberate Remove stays a clean break that forgets local settings and organization and
  leaves the remote host (and its delivered credentials) untouched. Remembering deleted hosts or mutating the host on
  Remove would conflict with what Remove promises; clear wording and pointing to Host settings for address changes make
  this small.
- **Uninstall retry and retained history:** session history stays in the named data folder for reinstall recovery, so
  decommissioning a machine still requires deleting that folder by hand (small). If a user abandons an unreachable host
  after a failed Uninstall by choosing Remove, credentials can remain until revoked (necessary).
- **Take over:** still deletes the other Farhelm's credentials without listing them beforehand (necessary: the other
  Farhelm owns the host, and this one cannot keep invisible credentials active).

#### Doubts

None beyond ensuring Uninstall's SSH credential-removal step matches existing symlink checks on both Linux and macOS.

#### What changed

Held `other` and `confident`, and changed `Limits` from `small` to `avoidable` because moving to a new computer via
Export/Import still drops hand-made groups and pins (losing user-made arrangement isn't small), while clarifying that
deliberate Remove being a clean break and Uninstall keeping session history are intended once disclosed, and that
running Uninstall's credential cleanup over SSH before `ForgetHost` covers offline retries and failure recovery cleanly.

Option: other Confidence: confident Limits: avoidable
