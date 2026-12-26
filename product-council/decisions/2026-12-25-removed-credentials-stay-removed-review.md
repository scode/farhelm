# Follow-ups after ensuring removed credentials stay removed

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of removed-credentials-stay-removed
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm now makes sure credentials removed from sandboxes, containers, and ordinary SSH hosts actually stay removed—even
after dropped connections, restarts, interrupted writes, or taking a host over from another Farhelm—and cleans up
leftover temporary credential copies left behind by interrupted writes. Five follow-up questions came out of reviewing
what landed:

1. **Keeping Codex API credentials during a setup rerun after a failed take-over:** On sandboxes and containers, Claude
   and Codex API credentials share one credentials file used when launching sessions. When Farhelm runs setup on a
   sandbox or container (before connecting to its supervisor), setup writes Claude's credentials while preparing the
   host, whereas Codex's credentials are delivered only after connecting to the supervisor; setup therefore skips
   overwriting that shared file whenever Farhelm remembers Codex credentials were previously delivered there. Before
   attempting a confirmed take-over from another Farhelm, however, Farhelm clears its record of delivered credentials so
   the next connection cleans up any withdrawn ones. If that take-over fails and you rerun setup before the next
   connection to the supervisor succeeds, setup sees no recorded Codex credentials and overwrites the shared file
   without them—leaving new Codex sessions without their API credentials until the next connection restores them. Should
   Farhelm leave this window as is, make a small fix so clearing the record before a take-over still remembers Codex
   credentials and setup leaves the shared file alone, or plan a follow-up that tracks pending take-over cleanup
   separately?
2. **Running GitHub token changes when removing API credentials fails:** When you stop using API credentials on a
   sandbox or container, Farhelm removes them and sweeps leftover temporary copies before applying any pending GitHub
   token change on that host. If deleting a leftover temporary copy fails, Farhelm stops there with a warning and
   retries at each connection—leaving a pending GitHub token removal or change waiting behind the stuck file. Should
   Farhelm leave this stop-at-first-failure behavior as is, make a narrow fix for failed API credential removal and copy
   cleanup, or plan a follow-up that decouples API credentials and GitHub tokens so a failure with one never blocks the
   other?
3. **Explaining what happened when Farhelm cannot save its pre-take-over cleanup note:** Before sending a confirmed
   take-over, Farhelm saves a local note so it still remembers to clean up credentials if Farhelm restarts
   mid-take-over. If saving that note fails, Farhelm stops before attempting the take-over and remembers your
   confirmation so Retry will try again until Farhelm restarts—yet the error only says Farhelm could not read or record
   the host's credential delivery state, without saying the take-over did not happen or what Retry will do. Should
   Farhelm leave the generic wording as is, replace it for this case (with wording review), or plan a broader review of
   storage errors across host actions?
4. **One-time post-update sweep for leftover credential copies on ordinary SSH hosts:** After updating, Farhelm checks
   each sandbox and container once the next time it connects to remove any withdrawn credentials or leftover temporary
   copies from earlier releases, but ordinary SSH hosts do not get that one-time check. If an earlier release left a
   temporary copy behind during an interrupted write and you already removed that credential before updating, the copy
   stays on the SSH host until you assign and deliver or remove that credential there again. Should Farhelm leave
   ordinary SSH hosts without the one-time check, add the same one-time check the next time they connect, or plan a
   broader unified sweep across all host types?
5. **Anything else needed now that this has landed:** Looking at everything that landed, does anything else need a fix
   or follow-up beyond items 1–4?

## As the user

1. I try to take a cloud sandbox back from another Farhelm, the take-over fails, and I later rerun setup to repair the
   sandbox. If the follow-up connection fails to restore credentials right away, any Codex session started there
   suddenly lacks its API credentials and asks to sign in—even though I never removed them. I expect repairing a sandbox
   not to wipe credentials I already configured.
2. I remove a GitHub token from a host so agents there can no longer push, and at the same time change or remove API
   credentials—perhaps while the sandbox's disk is full or a leftover temporary copy cannot be deleted. Farhelm warns
   only about the API credentials and never mentions GitHub. I assume the GitHub token is gone, yet new sessions still
   receive it.
3. I confirm Take over on a host managed by my other laptop, and immediately see an error about reading or recording
   credential delivery state while the host still says it is managed by another Farhelm. I asked to take over a host,
   not edit credentials. I cannot tell whether the other laptop was disconnected, whether the problem is local to this
   machine, or whether clicking Retry will merely re-check ownership or actually carry out the take-over.
4. I removed a GitHub token from an ordinary SSH host in an earlier release and later update Farhelm after reading that
   it now sweeps leftover temporary copies. I expect that cleanup to cover all of my hosts, not silently skip ordinary
   SSH hosts while checking sandboxes and containers.
5. I have both Claude and Codex API tokens configured on a sandbox, and I remove Codex's token while keeping Claude's
   (or rotate a leaked GitHub token to a new one). To me, I just withdrew a secret. I expect Farhelm to sweep any
   leftover temporary copy of that old secret—and warn me and retry if cleanup fails—just as thoroughly as when I remove
   every token from that host, without behaving differently just because I still use Claude or because the host is a
   sandbox rather than an ordinary SSH host.

## Decision

1. **Preserving Codex credentials during setup after a failed take-over — confident:** Make a small fix now so that
   clearing the credential record before a take-over still remembers that Codex credentials were delivered, keeping a
   follow-up setup rerun from overwriting an existing shared credentials file without Codex's credentials while the next
   connection to the supervisor still updates or removes both agents' credentials. Tracking take-over cleanup with a
   separate marker was turned down because keeping track of whether Codex credentials were delivered while forgetting
   the rest already gives the same protection without adding new bookkeeping.
   - _Limits:_ If this Farhelm has never connected to a sandbox before and another Farhelm previously placed Codex
     credentials there, setup cannot know a shared file exists until this Farhelm connects to the sandbox's supervisor
     once (necessary, because setup runs before talking to the supervisor; the next connection applies your chosen
     credentials anyway). Running sessions also keep the credentials they started with until restarted (necessary).
2. **Decoupling API credential failures from GitHub token changes — confident:** Plan a follow-up so that any failure
   delivering or removing API credentials (whether from an undeletable temporary copy, a full disk, or another write
   error) never stops Farhelm from removing or updating a GitHub token on the same host—across sandboxes, containers,
   and ordinary SSH hosts—reporting each failure if both fail and remembering each success independently. Patching only
   failed leftover-copy cleanup during API removals was turned down because the same silent skip happens on failed API
   credential writes and on ordinary SSH hosts.
   - _Limits:_ An unreachable host, a dropped connection, or a failure affecting the entire credentials folder still
     blocks both changes until the host can perform them, and an undeletable file remains until the host allows deletion
     (necessary: Farhelm cannot confirm changes an unreachable or refusing host cannot make). Running sessions keep the
     environment they started with (necessary). If the first credential step stalls until the single shared timeout for
     updating credentials runs out, the second credential still waits for the next connection (avoidable by giving each
     credential its own timeout or running them concurrently, which the follow-up should consider if straightforward;
     small, because a host that hangs on one file usually hangs on both and Farhelm warns about the timeout).
3. **Wording when Farhelm cannot save its pre-take-over cleanup note — confident:** Make a small fix (with wording
   review) for this specific failure so the message states plainly that this take-over attempt stopped before contacting
   the host because Farhelm could not save its local cleanup note, and that Retry (or another connection attempt) will
   go ahead with the take-over using your existing confirmation until Farhelm restarts. A wider audit of storage errors
   across host actions was turned down because other user-visible uses of that error happen during ordinary credential
   delivery, where the generic wording already matches what the user is doing.
   - _Limits:_ Quitting Farhelm or changing the host's connection settings drops the confirmation, so you have to
     confirm the take-over again (avoidable by saving take-over approval across restarts; small, and asking again after
     returning later is safer before disconnecting another Farhelm). Other rare local storage failures right before
     contacting the host—such as failing to read this Farhelm installation's own identifier—still show their own generic
     errors without mentioning the saved confirmation (avoidable by adding that note to every local error that happens
     before contacting the host while a take-over confirmation is pending; small, because those local reads rarely
     fail). Also, an earlier take-over attempt whose reply was lost could already have reached the host, so the wording
     should describe only this attempt rather than promising the host has never switched (necessary).
4. **One-time post-update sweep on ordinary SSH hosts — confident:** Make a small fix now to give ordinary SSH hosts the
   same one-time check the next time they connect after the update, removing any leftover temporary credential copies
   without running host setup or changing personal Git or agent settings, and retrying on reconnect if cleanup fails. A
   separate unified sweep redesign was turned down because ordinary SSH hosts already check credentials over their
   existing connection with no extra setup work.
   - _Limits:_ An SSH host that never reconnects, was removed from Farhelm, or still runs an older supervisor cannot be
     swept until it reconnects on a compatible version (necessary: Farhelm cannot clean a machine it cannot reach).
     Sweeping a copy on disk also cannot invalidate a token someone already read; that still requires revoking it at the
     provider (necessary).
5. **Anything else (failed leftover-copy cleanup during credential replacements on sandboxes and containers) —
   confident:** Plan a small follow-up (which can be done alongside item 2) so that when Farhelm replaces a credential
   file on a sandbox or container—including removing only Claude's or Codex's token while keeping the other, or rotating
   a GitHub token—it applies the new credentials, warns if an old temporary copy could not be removed, and retries
   cleanup on reconnect, matching how ordinary SSH hosts already behave. Only writing this failure to the log without
   warning you or retrying—as originally planned—was turned down because removing one agent while keeping the other is a
   plain credential removal to the user and leaves a silent leftover secret behind. Nothing else in what landed needs
   action beyond items 1–4 and this follow-up (updating the draft release notes to drop the SSH-host exception if item 4
   ships in the same release).
   - _Limits:_ A leftover copy that the host refuses to delete stays on disk until the underlying permission or
     filesystem issue is fixed, though Farhelm now installs the replacement, warns, and retries (necessary). While a
     GitHub token copy sweep keeps failing, each retry may rerun GitHub CLI's Git credential helper setup and overwrite
     a hand-configured Git credential helper in the sandbox or container (avoidable by tracking Git credential helper
     setup separately from leftover-copy cleanup; small, because it requires both a failing cleanup and a hand-edited
     helper). Because sandbox and container credentials are updated by separate remote commands rather than over the
     supervisor connection, an abandoned credential update from an earlier dropped connection could still finish
     late—leaving an unused temporary copy behind or colliding with a newer update (avoidable by ordering credential
     updates on the remote host or sending sandbox and container credentials through the supervisor connection; small,
     because the timing is very unlikely).

## Why

1. Even though the window in Q1 is narrow (only Tensorlake sandboxes rerun setup on an existing host, setup is refused
   while `OwnedElsewhere` is shown, and a clean reconnect restores Codex before publishing Connected), the fix is
   roughly ten lines and adds no new state. PRs #6149 and #6158 (`Record::forget_slot` and schema step 115) already keep
   `codex_environment` intact so `apply_agent_environment` in `DeliveryPhase::Setup` leaves a combined file alone
   (`R-WPGZ2`) while `claude_environment = None` still forces the next full connection to rewrite or remove both agents.
   PR #6159 missed that only because `forget_delivered_files` reused `FORGET_STATE_FILE_STAMPS_SQL` from identity
   adoption; keeping `codex_environment` in a take-over-specific clear restores consistency without Option C's extra
   persistent flag.
2. Stopping at the first failed credential step leaves a withdrawn GitHub token on the host while warning only about
   launch credentials, violating the maintainer's 2026-12-24 ruling that rarity does not excuse silent withdrawn-secret
   gaps. The root cause is broader than an undeletable temp copy: in `apply()`
   (`crates/farhelm-helm/src/provisioning/credential_delivery.rs`), `apply_agent_environment` returns
   `Err(DeliveryError { unfinished_from: UnfinishedFrom::LaunchEnvironment, .. })` before `apply_github_token` runs,
   affecting failed writes (such as a full disk) and ordinary SSH hosts too. Farhelm already continues to GitHub after
   an API credential lookup failure and decouples both files in `clean_up_local_host`. Extending that to delivery and
   removal requires keeping the delivery lock across a failed slot, stopping on `Replaced`, deciding timeout budgeting
   so a stalled first slot does not starve the second, reporting partial `synced` status to Settings, and updating
   `R-T15QW`—making a focused follow-up plan (Option C) cleaner than an ad-hoc patch to temp-copy removal.
3. Normally Retry on an ownership refusal is a harmless re-check, whereas when `prepare_take_over` fails to save its
   cleanup note `status.takeover` remains armed and Retry actually executes the take-over. A generic `STORAGE` error
   ("could not read or record the host's credential delivery state") misleads the user about both where the failure
   happened and what Retry will do, against the 2026-12-24 ruling that messages tell the truth. Every other user-visible
   caller of `STORAGE` is inside credential delivery itself, where the generic text already fits, so replacing only this
   one message (with the usual user-facing text review) is sufficient.
4. Ordinary SSH hosts gained credential delivery in v0.47.0 and use temporary files during writes. Although an
   interrupted write followed by removal before updating is rare, adding a one-time sweep mirrors schema step 115 in ~10
   lines of SQL for `ORDINARY_SSH_ROW_SQL` (clearing `claude_environment` and `github`). Unlike sandboxes and
   containers, SSH hosts deliver over the already-open supervisor connection (`DeliveryTransport::Supervisor`), run no
   setup, never touch `~/.claude`, `~/.codex`, or `~/.gitconfig`, and never rerun `gh auth setup-git`—costing only two
   fast `SyncCredentialFile` checks on each SSH host's next connection.
5. Because Claude and Codex share `agent-credentials`, removing only one agent while keeping the other takes the write
   branch (`install_bytes` / `install_source`) on sandboxes and containers, where `cleanup_orphaned_temporaries` logs
   sweep failures and still marks the slot settled (`R-42X20`). Ordinary SSH hosts (`credential_files.rs`) already treat
   failed copy cleanup as unfinished on writes too (`done.and(swept)`). Surfacing the sweep failure after installing the
   replacement credentials on sandboxes and containers (~30–50 lines plus updating `R-42X20`) closes a silent
   withdrawn-secret gap and aligns both host types. Members also checked the other open items in the landing report
   (abandoned provisioning writes finishing late, no live sandbox test alongside container and shell tests, and
   overlapping removed-retry test coverage) and confirmed none warrant further work—noting that removal now sweeps the
   staged temporary copy a late rename would need, so a late upload is much less likely to restore an active credential.

## Where the members differed

- **Q1:** In round 1, A chose Option A (confident) viewing the window as too narrow to justify extra state, B chose
  Option B (unsure, doubting a user could hit the window through the UI), and C chose Option B (confident) after
  pointing out that `forget_delivered_files` only needed to keep `codex_environment` intact like `Record::forget_slot`
  and schema 115 already do. In round 2, once verified that Option B adds zero new state, A moved from A to B
  (confident) and B became confident on B, making Option B unanimous. The strongest argument against changing it is that
  the failure window requires an uncommon chain (failed take-over, a Tensorlake sandbox setup rerun, and a failed
  post-setup credential delivery).
- **Q2:** All three members wanted the same product behavior from round 1—decoupling all API-credential failures from
  GitHub token changes across sandboxes, containers, and ordinary SSH hosts—though the script saw a split because A
  chose Option B ("fix it now") while widening its scope to match C, whereas B and C chose Option C ("plan a
  follow-up"). In round 2, A moved to Option C, agreeing that handling locking, partial Settings reporting, and timeout
  care merits a focused follow-up plan. The only minor difference left within Option C was whether to require separate
  per-slot time budgets (B) or treat sharing the delivery timeout as a small limit unless budgeting is simple (A and C).
- **Q3:** All three members agreed unanimously and confidently on Option B from round 1.
- **Q4:** All three members agreed unanimously and confidently on Option B from round 1.
- **Q5:** In round 1, A and C chose Option A (confident), noting the report's remaining items were accepted by design or
  low risk, while B chose Option B (confident), spotting that removing one of Claude or Codex while keeping the other
  writes the shared file on sandboxes and containers and therefore only logs a failed leftover-copy sweep instead of
  warning and retrying like SSH hosts do. In round 2, both A and C moved to Option B (confident), persuaded that
  single-agent removal is an ordinary secret withdrawal to the user and the fix is small. Within Option B, A and B
  preferred keeping GitHub copy-cleanup retry separate from rerunning `gh auth setup-git` if simple, whereas C noted
  reusing the existing one-time GitHub setup retry rule avoids extra state. The strongest argument against doing it is
  that it requires a prior interrupted write followed by copy cleanup failing right before a write succeeds in the same
  directory, and changes a choice `R-42X20` had accepted.

## Members' answers

### Q1: A, first answer

#### As the user

I press Take over on a sandbox that another Farhelm manages, and it doesn't go through. For this to affect me, I'd then
have to rerun that sandbox's setup, and a Codex session would have to start before the sandbox reconnects. I can't
picture a realistic case where I'd notice. If it did happen, I'd want Codex working on the next connection without doing
anything, and that is what happens.

#### Decision

Leave it as it is. My own new Codex sessions get their API credentials back before the sandbox shows as connected, or a
warning says they couldn't be delivered.

#### Why

The brief makes the window sound wider than it is:

- Setup runs only when a sandbox or container is first created or its setup is rerun. An ordinary reconnect or Update
  doesn't run it.
- Farhelm refuses to rerun setup while it knows another Farhelm manages the host.
- After setup, the next connection resends the full credentials file before the host is published as connected. My
  Farhelm can't start a session in between.

That leaves mainly the other Farhelm starting a Codex session there in that moment. It needs several unlikely things at
once and repairs itself. Tracking "cleanup due" separately (C) adds another state to subtle code for almost no benefit.

#### What the user would still run into

A Codex session started from the other Farhelm in that short window could lack its API credentials. Nothing fundamental
requires this. Removing it would take a separate cleanup marker. A typical user wouldn't run into it, because it needs a
failed take-over, a setup rerun and a second active Farhelm.

#### Doubts

I read the code and didn't reproduce it.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I try to take a sandbox back from another Farhelm, it fails, and I rerun the sandbox's setup to repair it. I'd expect
Codex to still have the API credentials I chose. I still can't picture an ordinary way to notice the gap, because
Farhelm resends the credentials before it shows the sandbox as connected. The likeliest case is that this resend also
fails. Codex would then have lost credentials that were working, because of a repair I ran.

#### Decision

Make the small fix. After a failed take-over, setup leaves the existing credentials file alone, and the next full
connection updates it.

#### Why

The user benefit is small, but so is the fix. Farhelm already has this protection for a lost reply and for the one-time
check after the update. The take-over step missed it because it reuses a broader "forget everything" step meant for a
replaced machine.

Forgetting only the Claude and GitHub records still forces the next connection to rewrite or remove both files, so the
take-over cleanup loses nothing. It adds no new state, which makes C unnecessary.

#### What the user would still run into

If this Farhelm has never delivered the full credentials file to a sandbox, setup can't know that another Farhelm left
Codex credentials there. This is necessary, because setup runs before Farhelm can talk to that sandbox's supervisor. The
next connection applies the user's own choices anyway.

#### Doubts

Nobody has reproduced the problem. If the change turned out to need more than its own version of that one step plus a
test, I'd leave it.

#### What changed

I turned down a fix because I thought it needed a separate marker. That is true of C but not of B. B follows a
distinction the same plan already uses elsewhere, so my cost argument was wrong. My view that users will hardly ever
meet this hasn't changed.

Option: B Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I tried to take a sandbox back from another Farhelm, and it didn't work. If I manage to get it running again, I expect
Codex to use the API endpoint I chose. Being asked to sign in instead would make me wonder whether I'd lost my settings.

I couldn't find an ordinary way to start a session in the window the question describes.

#### Decision

Keep setup from replacing previously delivered Codex credentials after a failed take-over. Leave the next full
connection responsible for applying the current choices.

#### Why

The window is narrower than the brief suggests. Hosts offers no setup rerun for containers, and a sandbox showing
another owner refuses setup. Farhelm also attempts credential delivery before showing the host as connected.

Still, setup already protects a combined credentials file after a lost reply. The same protection should apply here.
Forgetting Claude's delivery record alone makes the whole file due for replacement, while retaining Codex's record tells
setup to leave it alone. The one-time upgrade check already uses this distinction. There's little reason to introduce
another persistent flag.

#### What the user would still run into

Changes to the combined credentials wait for a compatible connection. Setup can't establish which format the supervisor
understands. Running sessions retain the credentials they started with.

#### Doubts

I couldn't establish that a user can encounter the reported interruption through the ordinary interface. I'd still make
the small change because it preserves an existing rule at little cost.

Option: B Confidence: unsure Limits: necessary

### Q1: B, final answer

#### As the user

I tried to take a sandbox back from another Farhelm, and it didn't work. If I eventually rerun setup, I expect Codex to
keep using the API endpoint I chose.

I can't see an ordinary way to start a session from this Farhelm before it reconnects. I'd notice the problem if the
connection succeeded but restoring the credentials failed.

#### Decision

Keep setup from overwriting previously delivered Codex credentials after a failed take-over. Let the next full
connection apply the current choices.

#### Why

The window is narrow. Containers have no setup rerun, and a sandbox showing another owner refuses setup. A successful
credential delivery also closes the window before the host appears connected.

Nevertheless, the fix is unusually simple. Retaining the Codex delivery record while clearing Claude's makes setup leave
the combined file alone and forces the next connection to refresh it. Farhelm already does exactly this after a lost
delivery reply and during the one-time upgrade check.

Take-over should use that same distinction. Identity adoption can keep its existing behavior.

#### What the user would still run into

A sandbox this Farhelm has never delivered Codex credentials to might still contain credentials another Farhelm
supplied. Protecting those too would require distinguishing a previous owner's installation from a fresh setup. I
wouldn't add that complexity for a situation requiring an unsuccessful take-over and an intervening setup rerun.

#### Doubts

None.

#### What changed

A established how narrow the window is. C established that closing it requires no additional persistent state. That
resolves my reservation about whether the fix is worthwhile.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I have a cloud sandbox configured with Codex API credentials. Another Farhelm owns it, so I confirm Take over, but the
take-over fails—say the connection drops or the sandbox becomes unreachable, and after restarting Farhelm I run setup
again to repair it. If setup's subsequent connection hits a warning or setup fails partway, any Codex session I start
there suddenly lacks its API credentials even though I never removed them.

#### Decision

Fix this now in a small change so a failed take-over never causes a follow-up setup pass to overwrite a sandbox's launch
credentials file without its Codex credentials.

#### Why

Even though the window is narrow (only Tensorlake sandboxes rerun setup on an existing host, and a clean reconnect after
setup immediately restores Codex), the fix is tiny and closes a self-inflicted inconsistency. PRs #6149 and #6158
already keep `codex_environment` intact when forgetting launch credentials (`Record::forget_slot` and schema 115)
specifically so setup leaves a combined file alone per R-WPGZ2 while `claude_environment = None` forces the next full
connection to rewrite or remove both agents' credentials. PR #6159 broke that pattern only because
`forget_delivered_files` reused `FORGET_STATE_FILE_STAMPS_SQL` from identity adoption, which also drops
`codex_environment`. Dropping only `claude_environment` and `github` on take-over needs ~10 lines, zero new state, and
no separate tracking field (making Option C unnecessary complexity).

#### What the user would still run into

If another Farhelm placed Codex credentials on a sandbox that this Farhelm has never connected to before, setup cannot
know a combined file exists there until this Farhelm connects once. This is necessary, because setup runs before talking
to the supervisor.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I have a cloud sandbox configured with Codex API credentials. Another Farhelm owns it, so I confirm Take over, and the
take-over fails—say the connection drops, Farhelm restarts, and I rerun setup to repair the sandbox. If setup's
follow-up connection hits a warning or setup fails partway, any Codex session started there suddenly lacks its API
credentials even though I never removed them.

#### Decision

Fix this now in a small change so a failed take-over never causes a follow-up setup pass to overwrite a sandbox's launch
credentials file without its Codex credentials.

#### Why

The window is narrow—only Tensorlake sandboxes rerun setup on an existing host, setup is refused while `OwnedElsewhere`
is shown, and a clean reconnect after setup restores Codex before publishing Connected. Even so, the fix is trivial and
adds zero new state. PRs #6149 and #6158 (`Record::forget_slot` and schema 115) already keep `codex_environment` intact
so setup leaves a combined file alone (R-WPGZ2) while `claude_environment = None` forces the next full connection to
sync both agents. PR #6159 broke that pattern only because `forget_delivered_files` reused
`FORGET_STATE_FILE_STAMPS_SQL` from identity adoption. Dropping only `claude_environment` and `github` on take-over is
~10 lines and restores consistency across all three places.

#### What the user would still run into

If another Farhelm placed Codex credentials on a sandbox this Farhelm has never connected to before, setup cannot know a
combined file exists there until this Farhelm connects once. This is necessary, because setup runs before talking to the
supervisor.

#### Doubts

None.

#### What changed

Held Option B (`confident`). Member A's strongest argument—that the window is narrow and does not warrant a separate
cleanup marker—rests on assuming Option C's extra state is needed. Keeping `codex_environment` intact requires no new
state at all and matches the exact mechanism PRs #6149 and #6158 already use.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

My sandbox's disk is full. I replaced an API token, and Farhelm warns that it couldn't install the launch credentials. I
also set GitHub to None because agents there shouldn't push any more. The warning mentions only the launch credentials,
so I assume the GitHub token is gone. New sessions still get it. I'd want each removal to happen whether or not the
other one worked.

#### Decision

Fix it now, and more broadly than option B says. Any failure to write or remove API credentials should no longer stop
Farhelm from removing or updating the GitHub token on that host. If both fail, the warning names both.

#### Why

An undeletable leftover file is very unlikely, and alone it wouldn't justify work. The cause is wider: Farhelm stops at
the first failed step, whatever failed. A full disk can block writing API credentials while deleting the GitHub token
would still work. The warning also doesn't say that the GitHub change never ran, so a withdrawn token stays without the
user knowing. The maintainer already ruled that rarity doesn't excuse that.

The two files are independent, and Farhelm already continues to GitHub when an API credential can't be looked up. The
change is contained: keep the host's lock after the first failure, try GitHub, and combine the messages. Ordinary SSH
hosts share this code and benefit too. It should still stop when a newer connection has taken over.

#### What the user would still run into

- If the host stops answering, both changes wait for a later connection. This is necessary, because an unreachable host
  can't confirm a removal.
- If the API step hangs until the shared time limit, GitHub waits too. Separate time limits would fix that. It's small,
  because a host that hangs on one file usually hangs on both, and the user sees a timeout warning.

#### Doubts

The full-disk case comes from reading the code, not from a test.

Option: B Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

My sandbox's disk is full. Farhelm warns that it couldn't install the launch credentials. I've also set GitHub to None
because agents there shouldn't push any more. The warning doesn't mention GitHub, so I assume that token is gone, but
new sessions still get it.

#### Decision

Plan a follow-up so that a failure with the API credentials never stops a GitHub token from being removed or updated. It
should cover sandboxes, containers and ordinary SSH hosts, and writing as well as removing. If both fail, the warning
names both.

#### Why

A withdrawn token shouldn't wait behind an unrelated file, least of all without the user being told. An undeletable
leftover copy is only one way to get there. A failed write has the same effect, and SSH hosts share the same sequence.

Farhelm already continues to GitHub when an API credential can't be looked up. This extends that to failed file
operations. It needs care in three places: keeping the host locked across both steps, stopping when a newer connection
has taken over, and telling Settings which part succeeded. That is a small plan, not a quick patch to the cleanup step.

#### What the user would still run into

- If the host can't be reached, both changes wait. This is necessary, because an unreachable host can't confirm
  anything.
- If the API step hangs until the shared time limit, GitHub waits for the next connection. Reserving some time for
  GitHub would remove this, and the plan should do it if it's simple. It's small, because a host that hangs on one file
  usually hangs on the other, and the user sees a timeout warning.

#### Doubts

It shouldn't sit in the backlog for long, since it concerns withdrawn credentials.

#### What changed

Only the letter. I had picked B and then widened it to every API credential failure, which is what C describes. All
three of us want the same behavior.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I remove the API credentials and GitHub token from a recipe before giving the sandbox different work. When it
reconnects, Farhelm warns that it couldn't remove the API credentials. I'd have no reason to think new sessions could
still use the GitHub token too.

Retrying won't help if the same file keeps getting in the way.

#### Decision

Make GitHub changes independent of failures specific to the API credentials on every host that supports both. Attempt
both, remember each success, and tell me which changes failed.

#### Why

A warning about one credential doesn't explain why another remains available. The problem also occurs when installing
API credentials fails, and ordinary SSH hosts share the same delivery sequence. Fixing just the newly added cleanup step
would leave those cases behind.

Farhelm already proceeds to GitHub after an API credential lookup fails. Extend that principle to file operations. Keep
the existing protections against delivering over a superseded connection, and ensure one slow operation cannot consume
the entire opportunity to attempt the other.

That requires some care with timeout handling, reporting partial success to Settings, and preserving the order of
changes. I'd plan the work together.

#### What the user would still run into

An unreachable host, a lost connection, or a failure affecting the whole credentials folder can still prevent both
changes. Farhelm cannot confirm a change the host cannot perform. Running processes retain their existing environment.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I remove a GitHub token and change my API credentials. Farhelm warns that it couldn't install the API credentials. I'd
assume the GitHub removal worked, especially if the warning never mentions GitHub. New sessions could still have access
I deliberately withdrew.

#### Decision

Plan a follow-up so failures specific to one credential file do not prevent changes to the other on sandboxes,
containers or ordinary SSH hosts. Report each failure and remember each success independently.

#### Why

A's full-disk example makes the case particularly well. Writing a replacement can fail while deleting a different file
would succeed.

The shared delivery path already continues to GitHub after an API credential lookup fails. Extend that behavior to file
operations, while retaining the protections against sending on a superseded connection.

I'd also ensure that one stalled operation cannot consume the entire opportunity to attempt the other. Farhelm already
handles that distinction during local take-over cleanup. Applying it to ordinary delivery requires care because
successful changes must be recorded independently and Settings must accurately report which changes reached the host.

That warrants a focused follow-up covering the whole behavior together.

#### What the user would still run into

An unreachable host or a failure affecting the entire credentials folder can prevent both changes. Farhelm cannot
confirm a removal the host cannot perform. Existing processes retain their credentials.

#### Doubts

None.

#### What changed

A convinced me that the problem extends to ordinary failures beyond leftover copies. I still prefer C because simply
continuing after an error leaves the shared-timeout problem. A bounded overall wait doesn't require giving the first
operation all of it.

Option: C Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I stop using API credentials and also remove a GitHub token on a sandbox, container, or SSH host—for example, to revoke
access there. Farhelm hits an error trying to delete a leftover temporary copy of the API credentials, shows a warning
about launch credentials, and never even tries to remove my GitHub token. The warning does not mention GitHub at all, so
a secret I removed stays on the host while I think only the API credentials failed.

#### Decision

Plan a follow-up so a failure delivering or removing API credentials never blocks a pending GitHub token removal or
update on the same host (and vice versa), reporting both failures if both fail.

#### Why

Withdrawing a secret should not be silently held up behind an unrelated credential file, matching the maintainer's
2026-12-24 rulings on secret gaps and containing failures. Option B only patches API-credential removals and leftover
copies, leaving the same flaw when an API-credential write fails or on ordinary SSH hosts. Decoupling
`apply_agent_environment` and `apply_github_token` in `apply()` fixes the actual cause across all managed hosts: keep
the delivery lock across both slots on non-`Replaced` errors, run GitHub within the same shared timeout, and report
per-slot failures cleanly (updating `R-T15QW`). Local take-over cleanup (`clean_up_local_host`) and
lookup/legacy-cleanup warnings already treat the two files as independent; full decoupling is moderate (~100 lines) with
low inherent complexity.

#### What the user would still run into

If the host is unreachable or the first slot consumes the entire delivery timeout, the second credential still waits for
the next connection (necessary: an unreachable host cannot be updated, and delivery must stay bounded). An undeletable
temporary copy itself stays until the host allows deleting it, with a warning and retry (necessary).

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: C, final answer

#### As the user

I stop using API credentials—or my sandbox's disk fills up while updating them—and I also remove a GitHub token on that
host so agents there can no longer push. Farhelm warns only about the launch credentials and never even tries to remove
my GitHub token. I assume the GitHub token is gone, yet new sessions still receive it.

#### Decision

Plan a follow-up to decouple API credentials and GitHub tokens during delivery and removal on every managed host, so a
failure on one never blocks delivering or removing the other, and report both failures when both fail.

#### Why

A warning about one credential never tells the user that an unrelated secret removal was skipped, and a full disk or
stuck temp copy on API credentials should never leave a withdrawn GitHub token behind—on sandboxes, containers, or
ordinary SSH hosts. Decoupling `apply_agent_environment` and `apply_github_token` in `apply()` fixes the root cause
rather than special-casing temp-copy removal (Option B's narrow wording). Planning it as a dedicated follow-up (Option
C) fits the actual scope cleanly: keeping the delivery lock across a failed slot, stopping only on `Replaced` or
timeout, updating `R-T15QW` and `UnfinishedFrom`, and preserving accurate per-slot reporting and partial `synced`
confirmation in Settings.

#### What the user would still run into

An unreachable host cannot confirm either change until it reconnects, and an undeletable file stays until the host
allows deletion (both necessary). If the first slot hangs until the shared delivery timeout expires, the second slot
still waits for the next connection; giving slots separate time budgets or running them concurrently would avoid this,
which is small because a host hanging on one file usually hangs on both and shows a timeout warning.

#### Doubts

None.

#### What changed

Held Option C (`confident`) and changed `Limits` from `necessary` to `small` to incorporate Member A's point about a
stalled first slot consuming the shared timeout. All three members want the same broad decoupling; Option C matches that
scope (including the `R-T15QW` spec change and lock/reporting plumbing) better than an ad-hoc small patch.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I confirm Take over, and the host still says "Managed by another Farhelm". Its error says Farhelm couldn't read or
record "the host's credential delivery state". I asked about managing a host, not credentials, so I'd suspect the other
machine. The real problem is that Farhelm couldn't save its own data, perhaps because the disk is full where it runs.
I'd want to know that nothing changed on the host, where the problem is, and what to press.

#### Decision

Fix the wording now, for this case only. It should say that the take-over wasn't attempted because Farhelm couldn't save
its own data, and that Retry will go ahead with it.

#### Why

This is rare and harmless, but the fix is one sentence at the one place where the take-over is stopped. The current
message points at the wrong thing at the moment the user needs direction. The maintainer has agreed that messages should
say what really happened, including rare ones.

The other uses of this message are ordinary delivery failures, where "credential delivery" is at least the right
subject. A wider review (C) isn't justified.

The message shouldn't promise that the confirmation is kept forever. Restarting Farhelm drops it, and so can editing the
host. "Retry will go ahead with it" is true while the message is showing. The new wording needs the usual wording
review.

#### What the user would still run into

After restarting Farhelm, they have to confirm the take-over again. Saving the confirmation would remove this, but
asking again after a restart is reasonable and costs one click.

#### Doubts

For some hosts Farhelm puts its own connection details in front of the error. The new sentence should be checked in
place, so that it doesn't read as an SSH failure.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm moving a host with running sessions from my other laptop. I confirm Take over, then see an error about credential
delivery. Did the other laptop lose its connection? If I click Retry, am I just checking the connection or actually
moving the host?

That distinction matters because the other laptop could still be in use.

#### Decision

Tell me that this attempt stopped before asking the host to switch, why it stopped, and that another attempt, including
Retry, can use my existing confirmation. Make clear that quitting Farhelm ends that confirmation.

#### Why

Retry can carry out an action that disconnects the other Farhelm. A generic storage error gives me too little
information to decide whether to press it.

The connection manager knows exactly where this attempt stopped. Give that failure its own reviewed wording where it
occurs. Keep the generic storage error for operations where those facts don't apply.

I'd avoid promising that the host has never switched. An earlier attempt might have reached it and lost the reply. I'd
also avoid implying that Farhelm necessarily waits for a click, since a connection attempt can retry automatically.

#### What the user would still run into

After quitting or changing the host's connection settings, I may have to confirm again. Remembering approval across
restarts is possible, but I'd prefer a fresh decision before displacing another Farhelm after returning later. The extra
confirmation affects only an interrupted take-over.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I see a host managed by another Farhelm, click Take over, and confirm. A local storage error stops Farhelm before it
sends the take-over. The host stays on the "managed by another Farhelm" screen with an error saying Farhelm could not
read or record the host's credential delivery state. I cannot tell whether the take-over happened, and I would not
expect Retry—which normally only re-checks ownership—to actually execute the take-over using my earlier confirmation.

#### Decision

Fix this in a small follow-up (with wording review) so the error states plainly that the take-over was not attempted
because Farhelm could not save its credential-cleanup note, and that Retry will attempt the take-over using your
confirmation until Farhelm restarts.

#### Why

Normally Retry on an ownership refusal is a safe re-check; here `status.takeover` stays armed and Retry executes the
take-over, so the message needs to tell the truth about both what happened and what Retry will do (matching the
2026-12-24 messages ruling). The executor only fell back to generic `STORAGE` because the wording-review tool was signed
out on that machine. Option C is unnecessary: checking every caller of `STORAGE` shows `prepare_take_over` is the only
host action outside credential delivery itself that surfaces that error to the user; every other user-visible use is
inside delivery, where the generic wording already fits.

#### What the user would still run into

Other rare local storage errors right before the take-over hello (such as failing to read the helm's own identity or
check for duplicate host identities) still show their own generic errors without mentioning that take-over was not
attempted or that Retry reuses confirmation. Wrapping all pre-hello local errors when a take-over is armed would remove
this; it is small because those reads rarely fail.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I removed a GitHub token from an SSH host some time ago. I update Farhelm and read that it now removes leftover copies.
I'd assume that covers all my hosts. I'd never notice a copy still sitting on one of them, and I couldn't guess that
sandboxes were checked and SSH hosts weren't.

#### Decision

Give ordinary SSH hosts the same one-time check at their next connection after the update, ideally in the same stable
release. The release note can then drop its exception.

#### Why

The chance of harm is small. SSH hosts could first receive credentials in v0.47.0, less than two weeks ago. A copy is
left only if a write was cut off at the wrong instant. New sessions don't use it, though an agent running as the same
user could read it.

The fix is also extremely simple, which makes it worth doing. It is one more database upgrade step that forgets what was
delivered to SSH hosts, much like the one for sandboxes. An earlier upgrade already did this for some SSH hosts. The
next connection sends two small requests per host. It runs no host setup and doesn't touch the user's Git or agent
settings, so C's concern about unnecessary setup work doesn't apply.

Without it, a removed credential is really gone on one kind of host and perhaps not on another, for a reason no user
could guess.

#### What the user would still run into

- A host that never reconnects keeps its copy. This is necessary, because Farhelm can't reach it. Revoking the token
  with its provider makes the copy useless.
- A host you removed from Farhelm isn't checked unless you add it again. This is necessary too, because Farhelm no
  longer has a connection to it.

#### Doubts

The exposure is small enough that leaving it would be defensible. I chose the fix because it costs so little.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I removed a GitHub token from my SSH work machine months ago. I still use that token elsewhere. After updating Farhelm,
I'd expect it to clean up any copies it accidentally left on that machine. I wouldn't think to assign the token again to
make that happen.

#### Decision

Check ordinary SSH hosts once at their next compatible connection too. Remove Farhelm's leftover copies, preserve
current credential choices and personal Git settings, and retry failed cleanup on reconnect.

#### Why

The previous stable release supported credentials on ordinary SSH hosts and used the temporary files in question. A host
showing no credentials today could have had them removed yesterday. Its current choices cannot establish that there's
nothing to clean up.

Every ordinary SSH host already goes through credential delivery when connecting, including unconfigured hosts. The
updated supervisor cleans up copies during both writes and removals. A one-time refresh can use those operations without
running setup, editing Git configuration, or adding a separate scanning service.

The extra cost is a pair of file operations once per host. That's proportionate to removing a potentially live secret.

#### What the user would still run into

A disconnected host must reconnect, and an incompatible supervisor must be updated first. Farhelm cannot clean a machine
it cannot reach. Removing copies also cannot invalidate a token someone already obtained. That requires revocation at
the provider.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I use Farhelm with ordinary SSH hosts and update to a release that fixes leftover temporary credential copies. If an
earlier release had an interrupted credential write on one of my SSH hosts and I already removed that credential before
updating, I expect the update to clean up Farhelm's leftover secret copy when I next connect—just like it does for
sandboxes and containers—rather than leaving a retired token sitting in Farhelm's folder indefinitely.

#### Decision

Add a one-time post-update sweep for ordinary SSH hosts too, so each SSH host removes any leftover temporary credential
copies at its next ordinary connection.

#### Why

Even though the precondition is rare, rarity does not excuse leaving a retired secret on disk when the fix is trivial
and carries zero user-facing downside. Unlike sandboxes and containers (which had to accept rerunning
`gh auth setup-git` once), an ordinary SSH host's delivery runs over the already-open supervisor connection
(`DeliveryTransport::Supervisor`) and never touches `~/.claude`, `~/.codex`, or `~/.gitconfig`, never runs `gh` setup,
and never opens a second SSH session. A small schema step (~10 lines of SQL, mirroring schema 115 for
`ORDINARY_SSH_ROW_SQL`) clears `claude_environment` and `github` once, causing two millisecond `SyncCredentialFile`
checks on each SSH host's next ordinary connection—so Option C's concern about triggering unnecessary setup work on
unconfigured SSH hosts does not actually apply.

#### What the user would still run into

An SSH host you already removed from Farhelm or never reconnect to cannot be swept, and a compromised token still needs
to be revoked at its provider. Both are necessary: Farhelm cannot clean up a machine it does not reach.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I remove a token and expect it to be gone, including after a dropped connection, a crash or a take-over. With this work
and the fixes above, that holds in the situations I can picture. I can't think of another ordinary situation where this
work would leave me stuck or misled.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

I looked at what else the report leaves open:

- **A write Farhelm gave up on finishes after a later removal.** On a sandbox or container this could put a removed
  credential back. The old command would have to survive its dropped connection and then finish after a newer connection
  had done the removal. These writes normally take moments. It existed before this work, and the written rules
  acknowledge it.
- **No test against a real sandbox.** At landing, credentials were delivered to a real container. The cleanup command
  was also run in a real shell, including its failure cases. If cleanup fails on a real sandbox, the user gets a warning
  and Farhelm tries again, so it wouldn't fail silently.
- **Two cases with less test coverage.** The retry those tests covered no longer exists, and reviewers found no bug
  there.
- **GitHub CLI setup runs once more.** This can replace a Git credential helper someone set by hand in a sandbox. The
  draft release note says so.

#### What the user would still run into

The late write above could bring back a removed credential without a warning. Nothing fundamental requires it. Removing
it would take an ordering check on sandboxes and containers like the one SSH hosts have. A typical user wouldn't run
into it, because the timing is so unlikely.

#### Doubts

The late write is silent and involves a secret. If anyone ever sees it happen, it should be fixed.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I stop using Codex's API token on a sandbox but keep Claude's. I expect the Codex token to be cleaned up as thoroughly
as if I'd removed both. If an old copy couldn't be deleted, I'd want to be told, whether or not I still use Claude.

#### Decision

Do one more small follow-up, together with Q2. When Farhelm writes new credentials to a sandbox or container and can't
clean up an old temporary copy, the new credentials still take effect, but Farhelm warns and tries again at the next
connection. SSH hosts already work this way.

#### Why

Claude and Codex share one file, so removing just one of them counts as a write. On a sandbox or container, a failed
cleanup during a write is only logged. The user has withdrawn a token, a copy may remain, and nothing says so.

It is rare: an earlier write must have been cut off, and the cleanup must then fail while the write works. New sessions
don't use the copy either. But the fix is simple, because the strict cleanup used for removals already exists and can
also run for writes. It also removes a difference between kinds of hosts that no user could guess.

#### What the user would still run into

- A copy that the host refuses to delete stays, now with a warning. This is necessary.
- While a GitHub token's cleanup keeps failing, each retry may set up the GitHub CLI's Git helper again and replace one
  the user set by hand. Remembering that step separately would avoid it. It's small, because it needs both a failing
  cleanup and a hand-made helper.
- An upload Farhelm gave up on could finish late and leave an unused copy until the next change. An ordering check on
  the host would prevent it. It's small, because the timing is very unlikely.

#### Doubts

The plan and the written rule accept log-only cleanup for writes, so this changes a recorded choice. I couldn't tell
whether the maintainer had considered the case of removing only one agent.

#### What changed

B's example changed my mind. I had missed that removing only one agent's credentials counts as a write. By the reasoning
I used for SSH hosts in Q4, a cheap fix for a silent leftover is worth making here too. C is right that it's rare, but
that argues for keeping the fix small, not for skipping it.

B was also right to doubt the late-write claim. I had said a late write could bring back a removed credential. Removal
now deletes the temporary file that the final step of such a write needs, so that step would fail. The realistic
leftover is an unused copy.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I stop using Codex's API token but keep Claude's on the same sandbox. I'd expect the old Codex token to be cleaned up
just as thoroughly as if I'd removed both. I wouldn't expect the difference to depend on whether I still use Claude.

I'd also want to know if changing a token left a copy of its previous value behind.

#### Decision

Follow up on failed cleanup during credential replacements on sandboxes and containers. Apply the new credentials, warn
if an old copy couldn't be removed, and retry the cleanup on reconnect.

#### Why

The plan explicitly accepts logging alone when a file is written. That includes removing one agent's credentials while
keeping the other's, because they share a file. A successful replacement can then leave an old copy indefinitely, with
no warning and no further attempt until another change. Ordinary SSH hosts already treat failed cleanup as unfinished
even when the replacement succeeds.

Keep that cleanup separate from whether GitHub's setup succeeded, so retrying it doesn't unnecessarily overwrite a
user's Git helper.

I'd also investigate the report's claim about late writes before commissioning a wider redesign. The new removal sweeps
the temporary file needed for an earlier upload's final rename. I couldn't establish that the reported sequence still
restores an active credential after successful cleanup.

#### What the user would still run into

A host that refuses deletion can retain a copy until the underlying problem is resolved. Farhelm should make that
visible while allowing the replacement to work.

#### Doubts

The plan deliberately accepted this exception. I'd revisit it because removing just one agent exposes the same problem
as removing both.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I remove Codex's API token from a sandbox but keep Claude's. I expect Farhelm to clean up copies of the withdrawn token
just as thoroughly as if I'd removed both. I wouldn't know that keeping Claude changes whether Farhelm tells me cleanup
failed.

#### Decision

Follow up on failed cleanup during credential replacements on sandboxes and containers. Apply the new credentials, warn
if an old copy couldn't be removed, and retry cleanup on reconnect.

#### Why

Removing one agent's credentials while retaining the other's writes their shared file. On that path, a failed cleanup is
logged, and a successful replacement can prevent another attempt indefinitely. Ordinary SSH hosts already warn and retry
in this situation.

The written rules explicitly accept the difference. I'd change that decision. The user has withdrawn a secret in either
case, and Farhelm already knows when cleanup failed.

Keep cleanup failure distinct from successful GitHub configuration so retrying it doesn't unnecessarily replace a user's
Git helper.

#### What the user would still run into

A host that refuses deletion can retain a copy until the underlying problem is resolved.

An abandoned remote command could also finish late. Preventing that generally would require ordering changes on the
host. I'd leave that separate issue alone for now, given the timing required and the new removal of staged copies.

#### Doubts

The frequency of a failed cleanup alongside a successful replacement is unknown.

#### What changed

C correctly points out that the two operations usually depend on the same directory permissions. But inspecting a
directory can fail while creating or replacing a file succeeds. Farhelm already detects that failure. Given the
consequence and the existing SSH precedent, I wouldn't silently discard it.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Looking across all five landed fixes—durable retried removals on SSH hosts, GitHub token removal after failed setup,
resending after lost replies, sweeping leftover temporary copies with the one-time check, and surviving restarts during
take-over—everything works cleanly for ordinary use once Q1–Q4 are addressed.

#### Decision

Nothing else needs to happen beyond Q1–Q4 (with any accepted Q1–Q4 follow-up updating the relevant changelog fragments
where needed, such as removing the SSH-host exclusion if Q4 is adopted).

#### Why

Inspecting all five commits (`8bda0348a`, `0ab74c6e0`, `c14649d52`, `5ece02f30`, `da85be032`), the supervisor removal
durability (`remove_durably`), pre-send stamp clearing, Codex stamp preservation on lost replies, narrow UUID-matched
temp-copy sweeps (`remove_staged_copies` and `orphan_cleanup_script`), and pre-hello take-over recording plus local host
retry loop are sound and well-tested. The remaining items noted in the landing report are either already accepted by
design (an abandoned provisioning command on a sandbox/container finishing late has no supervisor-side fence, R-0FYHC)
or minor test-coverage overlaps where the underlying code paths remain tested by sibling tests.

#### What the user would still run into

On a sandbox or container, if you rotate a credential or remove only one of Claude/Codex (so the file is written rather
than removed) and the pre-write cleanup of an earlier leftover temporary copy fails while the write itself succeeds, the
failure is only logged rather than retried until the next change (explicitly accepted in R-42X20). Making
`install_bytes` fail on copy-cleanup errors for credentials would remove this, but hitting a failed sweep right before a
succeeding write in the same directory is small. An abandoned provisioning command finishing late on a sandbox/container
is also possible (avoiding it would require moving sandbox/container delivery onto the supervisor connection; small).

#### Doubts

A strict reader could argue that failing sandbox/container credential _rotations_ when temp-copy cleanup fails (matching
ordinary SSH hosts) belongs in a follow-up, though it requires an interrupted prior write plus copy cleanup failing
right before a write succeeds in the same directory.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I have both Claude and Codex API tokens configured on a sandbox, and I remove Codex's token while keeping Claude's—or I
rotate a leaked GitHub token to a new one. To me, I just withdrew a secret. I expect Farhelm to clean up any leftover
temporary copy of that old secret—and warn me and retry if it cannot—just as thoroughly as when I remove every token
from that host.

#### Decision

Plan a small follow-up so that when Farhelm replaces a credential file on a sandbox or container (including removing
only one of Claude or Codex while keeping the other), a failed cleanup of old temporary copies warns the user and
retries on reconnect instead of only being logged.

#### Why

Because Claude and Codex share `agent-credentials`, removing one agent while keeping the other takes the write branch
(`install_bytes`) rather than the removal branch on sandboxes and containers. Today `install_source` runs
`cleanup_orphaned_temporaries` and swallows failures to the log, marking the slot settled with no warning and no
retry—even though removing _both_ agents warns and retries, and ordinary SSH hosts (`credential_files.rs`) already warn
and retry failed copy cleanup on writes too (`done.and(swept)`). Surfacing the sweep failure for credential installs
after the new file is in place (~30–50 lines plus updating `R-42X20`) closes a silent withdrawn-secret gap that users
could never guess. Retrying a failed GitHub copy sweep can follow `R-GEKT5`'s existing rule (allowing
`gh auth setup-git` to rerun once rather than adding a new marker).

#### What the user would still run into

An undeletable leftover copy still stays on disk until the host allows deleting it, though Farhelm now installs the new
credential, warns, and retries (necessary). An abandoned provisioning command finishing after a later removal on a
sandbox or container can still restore an old file (accepted in `R-0FYHC`; avoiding it would require moving
sandbox/container delivery onto the supervisor connection, which is small given the rare timing).

#### Doubts

None.

#### What changed

Changed from Option A to Option B (`confident`). Member B's framing of removing one of Claude or Codex while keeping the
other exposed that this is not merely a theoretical rotation edge case—from the user's point of view it is a plain
credential removal that behaves inconsistently between single-agent vs both-agent removal and between
sandboxes/containers vs ordinary SSH hosts, with a small fix.

Option: B Confidence: confident Limits: small
