# Should Farhelm close the rare gaps that leave a secret or permission in place, or destroy files and work?

- Outcome: confident
- Reserved: yes, leaving a gap open can weaken security or lose data
- Asked by: triage of the review feedback queue's highest-priority findings, 2026-12-24
- Commit: c755f4a1f0471669c576790a45e0dabbacaa4531
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

Reviews had found seventeen separate small gaps. They have one thing in common: when they happen, the damage is serious
and usually silent. Eleven are about secrets, permissions and commands, and six about files and work. For example:

- You give a sandbox your GitHub token, setup fails there, and you switch back to no token. Farhelm thinks none was
  installed, and agents keep getting it.
- You turn off the setting that lets agents trust every new folder without asking you. The machine loses power moments
  later, and the setting is on again.
- You paste a command from a web page. A hidden character in it can make the following lines run without you pressing
  Enter.
- You added a host by its short name on Tailscale, a private network. Another machine there can call itself the same,
  and Farhelm may send it your password.
- You start Claude with a settings file of your own that forbids certain commands. Farhelm adds a second settings file,
  and Claude may then ignore yours.
- You saved a copy (a snapshot) of a cloud sandbox and set up a recipe that builds new sandboxes from it. Deleting the
  sandbox deletes the snapshot too, and the recipe stops working.
- Farhelm finds that its databases on a machine don't match and suggests restoring a backup. After you do, it deletes
  files you attached to newer sessions, or shows a working agent as ended, so that Restart stops it.
- You told Farhelm to put new code checkouts in a folder that is inside its own hidden trash. Emptying the trash deletes
  them.

The other nine are close relatives: more ways for a removed token to stay behind or a password to show, commands or
credentials carried over to a machine you didn't choose them for, and a session wrongly marked as failed.

Most need a rare failure or an unusual setup. The choices were to leave them all (A), to fix the eleven about secrets,
trust and commands (B), or to close them all (C).

## As the user

I remove a token because I no longer want agents to have it. If they keep it while Farhelm says it's gone, I can't find
out. If Farhelm tells me to restore a backup, I expect my files to survive it. I can't picture choosing Farhelm's hidden
trash as my checkout folder.

## Decision

Close all seventeen. In the examples: a removed token or permission stays removed, hidden characters are dropped from
what you paste, a short Tailscale name only reaches the machine Tailscale itself gave it to, and Farhelm refuses to
start Claude with a settings file of your own, and says so, instead of silently overriding it. Files and agents the
backup doesn't know about are left alone, and Farhelm refuses a checkout folder inside its own hidden folders.

Three things go beyond the plain fix:

- After the update, Farhelm checks each sandbox and container once and clears tokens already left behind.
- Deleting a sandbox keeps a snapshot that a recipe needs. The question names the snapshot and the recipe, and says that
  the snapshot still costs money.
- If one of your Tailscale hosts stops connecting because its short name was not the one Tailscale gave it, Farhelm
  shows the name to use instead.

What you would still run into:

- You can no longer give Claude a settings file for just one session. Farhelm could combine it with its own, but
  Claude's normal settings files work, so few people should mind.
- Some Tailscale hosts need their address edited once. This is unavoidable, because any machine can claim the old name.
- Kept snapshots cost money, and attached files left over after restoring a backup take up space. Both are better than
  losing them.
- A host that can't be reached can't confirm that a token is gone. This is unavoidable.

## Why

Most of these fail silently, so you couldn't notice them, and being rare doesn't excuse a leaked secret or lost work.
Most of the fixes are small and complete a check that already exists. Together they are about 14 changes and roughly
1,400 lines.

The largest, recognizing a working agent after a restored backup, also fixes a second known problem: the session looks
ended, and its first Restart can fail. The hidden-folder case is one plain refusal.

## Where the members differed

B and C chose to close them all from the start, though B was unsure. A first left out three: the two hidden-folder
cases, as something no reasonable user would do, and the working agent after a restored backup, as a problem people make
themselves. A changed its mind when the chair pointed out that Farhelm's own message tells people to restore a backup,
and because refusing the hidden folders is cheap. B and C took over A's one-time check for tokens left behind.

B would also protect checkouts that already sit inside the hidden folders. A wouldn't. Which settings file Claude obeys,
how pasted text behaves in a real terminal, and how Tensorlake labels snapshots were not checked.

## Members' answers

### A, first answer

#### As the user

I remove a token because I no longer want agents to have it. If they keep it while Farhelm says it's gone, I can't find
out. The same goes for a trust setting that returns, or pasted text that runs by itself. I'd never notice these until
too late, and I'd stop trusting Farhelm. I can't picture myself choosing a folder inside Farhelm's own hidden trash for
new checkouts.

#### Decision

Close 14 of the 17. Leave three: the two checkout folders set inside Farhelm's hidden folders, and Restart after a
restored backup.

Four fixes need more than the brief says:

- **Removed credentials:** after the update, Farhelm rechecks each sandbox and container once, clearing tokens already
  left behind.
- **Tailscale:** a host that stops matching shows the exact name to enter.
- **Snapshots:** the delete question names the snapshot it keeps, the recipe using it, and that it still costs money.
- **Claude settings:** new launches refuse the flag and point to Claude's normal settings files. Existing sessions still
  restart, using my rules.

#### Why

Most of these fail silently, and most fixes are small. Rarity doesn't excuse leaked secrets or lost work.

- The nested folders require deliberately typing a hidden Farhelm path, which is sabotaging your own setup.
- The Restart gap needs a hand-restored database while newer agents run. It costs one interrupted turn, and the
  conversation survives. That doesn't justify 150–300 lines of delicate startup logic.

#### What the user would still run into

- The nested folders can still lose files. One shared refusal, about 40–60 lines, would remove that.
- After a restore, Restart can interrupt an agent shown as ended. Recognizing it at startup would fix that.
- I can't pass Claude my own settings file per session. Merging the two would allow it. Few would mind, since Claude's
  normal files work.
- Some Tailscale hosts need one address edit.

#### Doubts

The nested-folder refusal is cheap enough that a sensible person would include it. Nobody has confirmed which settings
file Claude honors, or run the paste problem in Farhelm.

Option: C Confidence: unsure Limits: avoidable

### A, final answer

#### As the user

I remove a token because I no longer want agents to have it. If they keep it while Farhelm says it's gone, I can't find
out. The same goes for a trust setting that returns, or pasted text that runs by itself. If Farhelm tells me to restore
a backup and I do, I expect my attachments to survive and running agents to show as running.

#### Decision

Close all 17. Five fixes need more than the brief says:

- **Removed credentials:** after the update, Farhelm rechecks each sandbox and container once, clearing tokens already
  left behind.
- **Restored backups:** an agent that is still running shows as running, so Restart asks as usual.
- **Tailscale:** a host that stops matching shows the exact name to enter.
- **Snapshots:** the delete question names the snapshot it keeps, the recipe using it, and that it still costs money.
- **Claude settings:** new launches refuse the flag and point to Claude's normal settings files. Existing sessions still
  restart, using my rules.

#### Why

Most of these fail silently, and most fixes are small. Rarity doesn't excuse leaked secrets or lost work.

For the hidden folders, one plain refusal is enough. Farhelm already refuses its trash folder in some situations and
accepts it in others, so this completes an existing check. I wouldn't add B's further protection for checkouts already
nested there, because I can't picture anyone having them.

#### What the user would still run into

- I can't pass Claude my own settings file per session. Merging it with Farhelm's would allow that. Few would mind,
  since Claude's normal files work.
- Some Tailscale hosts need one address edit. Necessary: the old name can't be trusted.
- Kept snapshots cost money, and leftover attachments take space. Both are better than losing them.

#### Doubts

Nobody has confirmed which settings file Claude honors, or run the paste problem in Farhelm. Both fixes are safe either
way.

#### What changed

I had left out three cases.

- **Restart:** I called it a hand-made problem, but Farhelm's own message sends people there. The real fault is also
  bigger than one interrupted turn: a working agent is shown as ended. Fixing that is worth the larger change.
- **Hidden folders:** I still think choosing one is self-sabotage. But the refusal is cheap, adds no new behavior to
  understand, and prevents permanent loss, so leaving it out saved almost nothing.

Option: C Confidence: confident Limits: small

### B, first answer

#### As the user

I tried a GitHub token, setup failed, and I switched back to None. I'd be alarmed to discover that a new agent could
still use it.

If Farhelm tells me to restore a backup, I expect it to preserve whatever newer work it finds. I'd be furious if
following its recovery advice destroyed attachments or made Restart quietly kill a working agent.

#### Decision

Close all seventeen gaps. Preserve existing work, make credential cleanup survive interruptions, and require fresh
authorization whenever Farhelm can't establish that a saved permission or destination still applies.

#### Why

A failed operation is especially dangerous when Farhelm remembers the previous state as though nothing happened. Record
unfinished credential changes before sending them, retry after reconnect or restart, and clean up temporary copies too.

Apply the same standard to saved choices. Guarded replacement mustn't teach Farhelm a host's command. Container
templates, recent setups and remembered destinations should all stay tied to the machine the user chose.

Protect existing nested checkouts during cleanup as well as refusing new ones. Preserve recipe bases through both
sandbox deletion routes, and recognize surviving agents before offering destructive actions. Even the exceptionally
unlikely retry problem warrants its small check.

#### What the user would still run into

An unreachable host cannot confirm removal, and running programs can retain credentials already received. Say so. Kept
snapshots may still incur charges, and recovered attachments may occupy space. Identify both and offer deliberate
cleanup.

Some users will need to reselect a destination or resolve conflicting Claude settings. Preserving compatible custom
settings automatically would require reliable integration with Claude's settings behavior. A clear refusal is acceptable
meanwhile.

#### Doubts

The external behavior of Claude, Tailscale, terminal pastes and user-created snapshots wasn't independently established.
I favor closing the gaps regardless, but those details could change the appropriate fixes.

Option: C Confidence: unsure Limits: small

### B, final answer

#### As the user

Farhelm tells me to restore a backup. Afterwards a session looks finished, so I press Restart. Discovering that I'd just
interrupted a working agent would be particularly frustrating because I followed Farhelm's recovery instructions.

I can't picture deliberately choosing Farhelm's hidden Trash as my checkout folder. I can picture accidentally selecting
an existing directory while reorganizing checkouts.

#### Decision

Close all seventeen gaps. Protect existing nested checkouts during cleanup, refuse new ones inside Farhelm's reserved
folders, and recover surviving agents after a restore before offering actions that could stop them.

#### Why

The hidden-folder cases are exceptionally unlikely. Still, Farhelm accepts the location through an ordinary setting and
then deletes work it created there. One shared check is worthwhile given the consequence.

Restoring a backup is an expressly recommended recovery procedure. Recognizing a surviving agent also corrects the
misleading session status and failed Restart. That makes the additional complexity worthwhile.

Credential cleanup should cover earlier failed deliveries as well as future ones. Keep recipe bases and disclose
continuing charges. Preserve existing Claude settings on Restart.

#### What the user would still run into

Unreachable hosts cannot confirm credential removal. Existing processes retain credentials already received. Some
Tailscale addresses need correction.

Retained attachments consume disk space. Offer explicit cleanup. Refusing conflicting Claude flags limits custom setups.
Supporting both settings sources would require reliable merging, which seems disproportionate for that particular
customization.

#### Doubts

The external behavior of Claude, Tensorlake and terminal pastes remains unverified. That affects the precise fixes more
than the decision to address them.

#### What changed

A's strongest objection was the complexity of recovery after a restore. The second finding makes the benefit clearer. I
also adopt A's recommendation to reconcile credentials left behind before the fix ships.

Option: C Confidence: confident Limits: small

### C, first answer

#### As the user

When I remove a token, take over a host, or turn off folder trust, I expect the old access gone—even after a failed
setup, dropped connection, restart, or power cut. Choosing "Replace as guarded" should make me safer, not save a remote
wrapper command as my default everywhere. Accepting a reinstalled host shouldn't send container credentials unasked,
short Tailscale names shouldn't reach an impostor, setup errors shouldn't leak proxy passwords, my Claude deny rules
shouldn't silently stop applying, and pasting shouldn't run commands. Likewise, deleting a sandbox shouldn't break a
recipe's base silently, and restoring a backup as Farhelm advises shouldn't erase attachments or kill a working agent
unasked.

#### Decision

Close all 17 gaps. Three user-facing details belong in the fix: when deleting a sandbox, keep any snapshot used as a
recipe base and say so in the confirmation (noting it keeps billing); refuse Claude's `--settings` flag in Custom flags
with an explanation for new launches while skipping Farhelm's hook on already-stored launches that carry it; and resolve
Tailscale short names by MagicDNS rather than self-reported hostnames, telling affected users the MagicDNS name or IP to
enter.

#### Why

Every gap causes silent credential/trust retention, unintended execution, or lost work, so rarity doesn't excuse leaving
them open. Option B drops genuine data-loss bugs—including two triggered when users follow Farhelm's own backup-restore
message and one in ordinary sandbox-recipe use—for modest savings.

Across ~1,400 lines, nearly every fix is local and completes an existing invariant: forgetting provisioning stamps
before send, sweeping temp files on removal, using `call_full_sync_if` in `set_agent_trust`, stripping control
characters in `PasteText`, rejecting `.farhelm-trash`/`.farhelm-spares` in `resolve_checkout_root`, narrowing attachment
cleanup to parked folders, and adding `generation = 0` to match sibling queries. Only recognizing a newer-generation
live host after restore is medium-sized, and it fixes the root cause rather than just Restart.

#### What the user would still run into

- Kept recipe-base snapshots continue billing on Tensorlake, and snapshots used only outside this helm are still deleted
  (necessary).
- Tailscale hosts added by a non-MagicDNS self-reported name need their address updated (necessary to stop spoofing).
- Claude Custom flags won't accept `--settings`; merging JSON would avoid this, but matches Codex's reserved-flag rule
  and Claude supports settings files (small).
- Genuinely orphaned unparked attachment folders stay on disk after a restore (small).

#### Doubts

Whether current Claude Code still drops earlier `--settings` flags, whether Tensorlake tags user-made snapshots, and how
many Tailscale users lack MagicDNS were not checked live.

Option: C Confidence: confident Limits: small

### C, final answer

#### As the user

When I remove a token, take over a host, or turn off folder trust, I expect the old access gone—even after a failed
setup, dropped connection, restart, or power cut. Choosing "Replace as guarded" should make me safer, not save a remote
wrapper command globally. Accepting a reinstalled host shouldn't send container credentials unasked, short Tailscale
names shouldn't reach an impostor, setup errors shouldn't leak proxy passwords, my Claude deny rules shouldn't silently
stop applying, and pasting shouldn't run commands. Deleting a sandbox shouldn't silently break a recipe's base, and
restoring a backup as Farhelm advises shouldn't erase attachments or kill a working agent unasked.

#### Decision

Close all 17 gaps. Four user-facing details belong in the fixes: after updating, recheck existing sandboxes and
containers once so withdrawn tokens left by older versions are cleared too; when deleting a sandbox, keep any snapshot
used as a recipe base and tell the user which recipe keeps it and that it still bills; refuse Claude's `--settings` flag
in Custom flags for new launches while skipping Farhelm's hook on already-stored launches that carry it; and resolve
Tailscale short names by MagicDNS only, naming the exact MagicDNS name or IP to enter if a host relied on a
self-reported hostname.

#### Why

Every gap risks silent secret or permission retention, unintended execution, or lost work, so rarity doesn't excuse
leaving them open. Almost all are small, local fixes completing existing invariants (`forgets_before_send`, sweeping
temp files on removal, `call_full_sync_if` in `set_agent_trust`, stripping control characters in `PasteText`, narrowing
attachment cleanup to parked folders, and `generation = 0` matching sibling queries).

For the three disputed cases: recognizing a live newer-generation host after a database restore is triggered by
Farhelm's own mismatch instructions (which should also mention running agents and attachments) and fixes two bugs at the
root cause—a live session shown as ended whose first Restart can fail, and Restart stopping it unasked. For nested
checkouts, `core.rs` already tries to forbid `.farhelm-trash` roots and merely skips retired rows and `.farhelm-spares`;
finishing that check in `resolve_checkout_root` (~40–60 lines) is cleaner than leaving a half-broken guard.

#### What the user would still run into

- Kept recipe-base snapshots still bill on Tensorlake, snapshots used only outside this helm are still deleted, and
  unreachable hosts cannot confirm removal until reconnected (necessary).
- Tailscale hosts added by a non-MagicDNS self-reported name need one address edit (necessary to stop spoofing).
- Claude Custom flags won't accept `--settings` for new launches (matches Codex's reserved-flag rule; Claude supports
  settings files; small).
- Truly orphaned unparked attachment folders stay on disk after a restore (small).

#### Doubts

Current Claude Code's `--settings` precedence, Tensorlake's snapshot metadata, and live shell paste behavior in Farhelm
were not executed here, though none weakens the case for closing the gaps.

#### What changed

Kept Option C and `confident`, and adopted Member A's one-time post-update credential recheck so already-leaked tokens
are cleaned up. Member A's best argument for dropping the three cases didn't persuade me: the restored-backup scenario
comes from following Farhelm's own recovery message and fixes two bugs at once, and the nested-folder refusal finishes
an existing validation check for minimal code.

Option: C Confidence: confident Limits: small

## Maintainer review

The maintainer agreed and gave no reason.

In triage the maintainer chose to close them all, each with its smallest fix. The additions in the council's decision
were not part of that option.
