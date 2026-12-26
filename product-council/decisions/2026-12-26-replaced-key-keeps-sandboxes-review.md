# Follow-ups after keeping Tensorlake sandboxes across API key changes

- Outcome: tentative
- Reserved: yes, Q1 leaves credentials on forgotten sandboxes and updates security rules, and Q5 proposes revisiting an
  approved rule requiring a saved Tensorlake key to remove a failed host
- Asked by: landed-plan review of replaced-key-keeps-sandboxes
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work changed how Farhelm handles replacing a Tensorlake API key — remembering which key can see each sandbox,
build machine, and snapshot, refusing to silently drop unreachable resources, and offering an explicit **Forget**
confirmation — alongside eleven fixes for Tensorlake status checks, cleanup, and error messages. Five follow-up
questions came out of reviewing these changes:

1. **Forgotten Tensorlake sandbox keeps agent and GitHub credentials while the Forget sandbox prompt warns only about
   cost:** When you replace a Tensorlake API key and later choose **Forget sandbox** for a sandbox Farhelm can no longer
   confirm is deleted, Farhelm removes it from your host list after warning only that the sandbox and its snapshots may
   still exist and cost money. If that sandbox still exists under another Tensorlake account, it keeps the agent and
   GitHub credentials Farhelm placed on it, yet the prompt never mentions credentials or advises revoking them (unlike
   **Forget this host** for container hosts, which warns you to revoke credentials if someone else may have the
   machine). Three written rules about credentials and host connections were also updated without prior maintainer
   approval to say that a forgotten sandbox keeps its credentials. Because Farhelm connects to a Tensorlake sandbox over
   SSH using its own key rather than the Tensorlake API key, a best-effort credential wipe before forgetting is possible
   whenever the sandbox is running and reachable, though never guaranteed if it is suspended or unreachable. Should
   Farhelm accept that a forgotten sandbox keeps its credentials and leave the warning mentioning only cost, accept that
   and add a warning sentence telling you to revoke credentials if someone else may have access, or attempt a
   best-effort SSH credential wipe before forgetting while still warning whenever removal cannot be confirmed?
2. **"Delete recipe anyway?" does not warn that parts of the recipe may already have been deleted:** If you rebuild a
   Tensorlake recipe under a new API key while an old build machine from a previous key could not be confirmed deleted
   (and was set aside so rebuilds could continue), and later try to delete that recipe, Farhelm deletes the parts the
   current key can reach — including the recipe's current snapshot — before asking **Delete recipe anyway?** about the
   old build machine it cannot confirm is gone. The prompt does not say the current snapshot has already been deleted,
   so pressing **Cancel** can still leave the recipe needing a paid rebuild. Should Farhelm leave this as it is, add a
   sentence to the prompt warning that reachable parts may already be gone so cancelling may still require a rebuild, or
   reorder recipe deletion so Farhelm checks and resolves unconfirmable old build machines and obsolete leftovers before
   deleting the recipe's current snapshots?
3. **Ordinary error during recipe deletion leaves the good current snapshot set aside for deletion:** When you start
   deleting a Tensorlake recipe, Farhelm sets its current snapshot aside for deletion before trying to delete it on
   Tensorlake. If deletion then fails because of an ordinary error like a network outage, the working snapshot still
   exists on Tensorlake yet stays set aside instead of being put back on the recipe. If you decide to keep the recipe
   rather than retrying Delete, it now looks unbuilt and requires a paid rebuild — whereas Farhelm already puts
   un-deleted snapshots back when showing **Delete recipe anyway?**. Should Farhelm leave this pre-existing behavior
   alone, or restore un-deleted current snapshots back to the recipe whenever deletion fails on an ordinary error?
4. **Rare timing overlap during setup can suggest a larger recipe disk for an existing sandbox host:** If a recipe is
   rebuilt with a larger disk at the exact moment an existing sandbox host is being set up, the rebuilt snapshot is now
   too large for that existing host's fixed disk and setup fails — yet the failure message can still suggest choosing a
   larger recipe disk even though an existing host's disk cannot change. Running setup again immediately gives the right
   existing-host explanation. Should Farhelm leave this timing overlap alone, pass along whether you are setting up an
   existing host or launching a new sandbox so the message is always tailored, or reword the shared error message
   briefly so it gives accurate advice for both existing hosts and new sandboxes?
5. **Anything else needed after these Tensorlake changes:** Beyond items 1 through 4, does anything else in these
   changes need a fix, follow-up, or decision — in particular, removing a failed Tensorlake host whose sandbox was never
   created after you clear your Tensorlake API key?

## As the user

1. I leave a company project and switch Farhelm to my own Tensorlake account. Later I tidy up and tell Farhelm to
   **Forget sandbox** on an old work sandbox it can no longer delete. The warning talks about ongoing charges, so I
   think about the cloud bill — not about my personal GitHub token and agent credentials still sitting on a machine
   someone else in that account may control. I want to know those credentials stay behind before I press the button, so
   I can delete the sandbox in Tensorlake or revoke them.
2. After switching Tensorlake accounts and rebuilding a recipe while an unconfirmable old build machine was set aside, I
   click Delete on the recipe. Farhelm says it cannot confirm the old build machine is gone and asks **Delete recipe
   anyway?**. I press **Cancel** so I can switch back to the old key first or keep using the recipe — only to discover
   later that Farhelm already deleted the recipe's working snapshot and I have to pay and wait for a rebuild.
3. I start deleting a Tensorlake recipe, my network drops or Tensorlake returns an error, and Delete fails. Later I
   decide to keep the recipe after all. Its working snapshot is still sitting untouched on Tensorlake (and I am still
   paying to store it), yet Farhelm now treats the recipe as unbuilt and forces a paid rebuild.
4. I rerun setup on an existing Tensorlake sandbox host at the exact moment a rebuild of the same recipe finishes with a
   bigger disk. The new snapshot no longer fits this host's fixed disk, so setup fails — and tells me to increase the
   recipe's disk size, which I just did and cannot help an existing host. If I ignore the advice and run setup again, it
   gives the right answer, but if I follow it first I waste time editing the recipe before finding out the host itself
   cannot grow.
5. Tensorlake rejects my API key while I am setting up a new sandbox, so no sandbox is ever created. I decide to stop
   using Tensorlake, clear my API key, and delete the failed host from Hosts. Farhelm refuses and insists I save a
   Tensorlake key first, offers no way to forget it, and blocks me from deleting its recipe — even though Farhelm lets
   me forget a real sandbox that might still exist and cost money, and saving any key lets Farhelm delete this failed
   host without contacting Tensorlake at all.

## Decision

1. **Forgotten Tensorlake sandbox keeps agent and GitHub credentials while the Forget sandbox prompt warns only about
   cost — tentative (recommendation; requires maintainer sign-off):** Accept that a forgotten Tensorlake sandbox can
   keep its credentials (subject to maintainer sign-off on the three updated security rules) and add a sentence to the
   **Forget sandbox** warning explaining that credentials Farhelm placed on the sandbox stay there if it still exists
   and advising you to revoke them if someone else may have access (matching **Forget this host**). Leaving the warning
   focused only on cost was turned down because a user leaving a shared or employer account can easily miss exposed
   credentials when the prompt mentions only billing. Attempting a best-effort SSH credential wipe before forgetting
   (favored by one member, who remained unsure about its safeguards) was turned down by the 2–1 majority because
   suspended or unreachable sandboxes, tokens loaded in running agents' memory, existing snapshots, and prior exposure
   under another account cannot be cleared that way, so revoking credentials or deleting the sandbox in Tensorlake stays
   necessary either way.
   - _Limits:_ Credentials stay on a forgotten sandbox that is still running and reachable over SSH until you delete the
     sandbox in Tensorlake or revoke them (avoidable by attempting a bounded SSH wipe first; small according to the
     majority because you are warned upfront and still need to delete the sandbox to stop billing or revoke credentials
     if someone else may hold the account). Suspended or unreachable sandboxes, tokens already loaded in running agents
     or saved in snapshots, and prior account exposure cannot be cleared by Farhelm (necessary).
2. **"Delete recipe anyway?" does not warn that parts of the recipe may already have been deleted — confident:** Plan a
   follow-up (paired with item 3) so deleting a recipe checks and resolves unconfirmable old build machines and obsolete
   leftovers before deleting the recipe's current snapshots, while checking the current snapshots without deleting them
   so a single **Delete recipe anyway?** prompt still names everything in doubt. Pressing **Cancel** then leaves the
   recipe's usable snapshots intact. Leaving it alone or only adding a warning sentence after the snapshot is gone were
   turned down because warning too late cannot save a paid build, and item 3 is already changing the same deletion flow.
   - _Limits:_ Confirming the initial Delete prompt can still cancel an active build, clean up obsolete leftovers, or
     delete container images on a recipe that uses both containers and Tensorlake before Farhelm asks about an
     unconfirmable old Tensorlake build machine (avoidable only by checking every backend before touching anything;
     small because the first Delete confirmation already authorizes cleanup and obsolete leftovers are not usable
     snapshots).
3. **Ordinary error during recipe deletion leaves the good current snapshot set aside for deletion — confident:** Plan a
   small follow-up (paired with item 2) so any ordinary error during recipe deletion puts un-deleted current snapshots
   back on the recipe instead of leaving them set aside for deletion — making sure a ready-to-use snapshot is only
   restored if the base snapshot it depends on is still there, and rechecking Tensorlake when a lost reply leaves the
   outcome uncertain. Leaving it alone was turned down because a failed deletion should not damage working builds it
   never deleted, and Farhelm already puts un-deleted snapshots back when showing **Delete recipe anyway?**.
   - _Limits:_ A snapshot Tensorlake actually deleted before an error on another item cannot be restored, and a crash, a
     failure saving Farhelm's local state, or a lost reply right as Tensorlake deletes a snapshot can leave the outcome
     uncertain until Tensorlake answers again (necessary — if a lost reply leaves the recipe looking built when
     Tensorlake actually deleted it, checking Tensorlake or reporting a clear launch error handles it; small because the
     connection must drop in that exact moment).
4. **Rare timing overlap during setup can suggest a larger recipe disk for an existing sandbox host — confident:**
   Reword the shared disk-size error message in a small follow-up (alongside item 1) so it briefly states both remedies
   accurately: rebuild the recipe's snapshot to fit an existing host (or replace the host, since its disk cannot grow),
   or increase the recipe's disk size for a new sandbox. Keep the rest of the setup flow unchanged. Leaving the
   misleading advice alone was turned down because someone who follows it first wastes effort before retrying, and
   rewording one message costs almost nothing; passing along whether an existing host or a new sandbox hit the error was
   turned down as unnecessary complexity for a rare timing overlap when ordinary setups and launches already show
   tailored messages.
   - _Limits:_ Someone who hits that exact concurrent-rebuild overlap reads one short extra clause mentioning the other
     kind of sandbox (avoidable by passing along whether an existing host or a new sandbox hit the error; small because
     the overlap is very rare and the message is now accurate).
5. **Anything else — confident (requires maintainer sign-off):** Ask the maintainer to revisit an existing approved rule
   that requires a saved Tensorlake API key before removing a failed host even when Farhelm knows no sandbox was created
   and no creation is still in progress, so users can remove such entries without a key (keeping a warning where an
   older version or crash may have lost tracking records so you know to check Tensorlake for leftovers, while keeping
   existing protections for creations that might still finish). Leave all other minor leftovers alone (not testing live
   against a second Tensorlake account, checking a new key occasionally taking a few milliseconds over its 20-second
   limit to finish saving locally, a pre-existing period-semicolon punctuation glitch in some setup errors, failing a
   build with a retry message if an old build machine takes longer than 30 seconds to shut down, and user documentation
   waiting for the next regular docs update). Leaving the no-key refusal untouched was turned down because removing such
   a host with any saved key already makes no Tensorlake request, so demanding a key strands users who cleared it after
   a failed setup and blocks deleting the host's recipe.
   - _Limits:_ After an older version or power loss that left Farhelm with no record of whether a sandbox was created,
     Farhelm cannot identify a leftover sandbox by name alone, so you still have to check Tensorlake manually (necessary
     — the identifying information is absent, and removing with a saved key has the same limit today). Minor leftovers
     remain: occasional doubled punctuation on some failed setup errors, needing to retry a build if an old build
     machine takes over 30 seconds to shut down, user documentation lagging until the next regular update, and live
     responses from a second Tensorlake account staying untested (all avoidable; small).

## Why

1. **Forget sandbox credentials:** The confirmation dialog in `crates/gui/farhelm-gui/src/environment_ui.rs`
   (`tensorlake_unconfirmed::forget_host`) warns only about ongoing Tensorlake billing, unlike "Forget this host" in
   `crates/gui/farhelm-gui/src/hosts/forget.rs`, which warns users to revoke credentials if someone else may have the
   machine. Adding the matching warning sentence closes the silent risk and aligns both forget flows. Although Farhelm
   reaches Tensorlake sandboxes over SSH using its own key (`tensorlake/ssh.rs`), `forget_host_locked` deliberately
   closes shared connections first; inserting a bounded SSH wipe adds host-identity, concurrency (preventing concurrent
   credential delivery), timeout, and partial-outcome handling while still leaving suspended/unreachable sandboxes,
   loaded agent memory, saved snapshots, and prior account exposure unaddressed — so revocation or deleting the sandbox
   in Tensorlake remains required either way. The three rule updates (`R-42X20`, `R-S8F1D`, `R-NJ35R`) document what
   happens today and are reserved for maintainer sign-off.
2. **Recipe deletion order:** In `crates/farhelm-helm/src/tensorlake/build.rs`, `sweep_for_delete` currently calls
   `Retired::take(state)` before `reconcile`, `retry_set_aside`, and `delete_retired`, retiring and deleting the
   recipe's current snapshots before discovering an unconfirmable old build machine. Because
   `recorded_tensorlake_snapshots` already protects `state.snapshot` and `state.prepared` during builder sweeps,
   sweeping old build machines and already-retired leftovers first keeps current snapshots intact; if unconsented doubts
   remain, a non-destructive `get_snapshot` probe lets the single "Delete recipe anyway?" prompt still name every
   unconfirmable item without asking twice. Since Q3 already edits `sweep_for_delete`, fixing the root cause in the same
   pass is modest and avoids warning users after their paid build is already gone.
3. **Restoring snapshots on ordinary errors:** In `crates/farhelm-helm/src/tensorlake/build.rs`, `clean_tensorlake` runs
   `self.sweep_for_delete(...).await?`, returning early on `Err(CleanupRefusal::Tensorlake(...))` without calling
   `retired.put_back(state)`. Reusing the restoration path already tested for the Forget prompt — while respecting the
   prepared-to-source snapshot dependency, keeping untouched snapshots current (via Q2), and reconciling uncertain
   outcomes after a lost response or failed local write — stops transient outages from stranding paid builds.
4. **Shared snapshot-preparation disk-size message:** `create_preparer` in `crates/farhelm-helm/src/tensorlake/build.rs`
   writes a shared `PrepareFailureRecord` string read by both existing-host setup and new-sandbox launches, and already
   has both disk sizes in hand. Ordinary setups and launches already hit their own tailored checks first, so only the
   rare concurrent-rebuild window sees this message. Rewording that one shared string to explain both cases removes the
   misleading advice at near-zero cost without adding structured failure fields or caller-specific branching through
   persisted preparation failures.
5. **Removing a never-created failed host without a key:** In `crates/farhelm-helm/src/tensorlake/hosts.rs`
   (`delete_binding`, lines 949–980), when `binding.sandbox_id` and `binding.pending_create_at` are both `None`,
   deleting without a saved API key returns a hard 409 refusal with no Forget offer — yet deleting with _any_ saved key
   immediately returns `SandboxDeleted::never_created(host)` with zero Tensorlake API calls. Because a rejected setup
   leaves exactly that row state, clearing the key strands the host and blocks deleting its recipe for no safety gain.
   Revising this requires maintainer approval because `R-SQ526` (`crates/farhelm-helm/src/tensorlake/INTERNALS.md:509`)
   explicitly approved the no-key refusal. All other leftovers in the report (`reach.rs` handling both 404 and 401/403
   the same way without a live second project, milliseconds past 20s for local SQLite writes in `key_check.rs`,
   pre-existing `.;` punctuation, the 30-second shutdown wait, mechanical rule notes `R-KHSX4`/`R-7X291`/`R-B0VDK`, and
   `website/docs-notes.d/replaced-tensorlake-key.md`) are settled or cosmetic.

## Where the members differed

- **Q1 (tentative, 2–1):** Members A and C chose Option B confidently across all three rounds (keep the updated rules
  and add the credential/revocation warning sentence matching "Forget this host"). Member B held Option C across all
  three rounds while remaining unsure: B's best argument is that Forget is Farhelm's last chance to remove credential
  files on a still-running sandbox and reduce future exposure if someone gains access later, though B noted real doubts
  about adding SSH cleanup safely after `forget_host_locked` closes connections (preventing concurrent credential
  delivery and verifying host identity). A and C maintained that revocation or Tensorlake deletion is required either
  way because suspended sandboxes, running-agent memory, and snapshots cannot be wiped, so the extra SSH complexity is
  not justified.
- **Q2 (confident, settled in round 2):** In round 1, Member A favored Option B (adding a warning sentence to the prompt
  bundled with Q1, arguing the sequence is rare and reordering risks asking twice), while Members B and C chose Option C
  (reordering `sweep_for_delete` to handle old build machines and retired leftovers before current snapshots). In round
  2, Member A moved to Option C after C showed that a non-destructive `get_snapshot` check keeps everything in one
  prompt and Q3 already opens `sweep_for_delete`. (The best argument against C is the small added complexity for a rare
  change-of-mind path.)
- **Q3 (confident, settled in round 1):** All three members agreed unanimously and confidently on Option B from round 1;
  no debate round was needed. Member B noted that simply calling `put_back` on every error is not enough when a lost
  reply or local write failure leaves a deletion uncertain, which is reflected in the decision alongside pairing the fix
  with Q2.
- **Q4 (confident, settled in round 3 — script comparison corrected):** In round 1, Members A and C chose Option A
  (leave the rare timing overlap alone rather than complicating shared `PrepareFailureRecord`), while Member B chose
  Option B (thread size mismatch through preparation). In round 2, A and C held Option A while Member B moved to
  `Option: other` (confident) with a simpler alternative: reword the single shared error message in `create_preparer` so
  it truthfully covers both existing hosts and new sandboxes with no new machinery. In round 3, Members A and C both
  adopted Member B's exact wording-only fix, so all three recorded `Option: other` with `confident` and `Limits: small`.
  Because the script compares option letters only and never counts `other` as agreement, it reported "no majority"; this
  record corrects that to unanimous and **confident** because all three members chose the exact same wording-only fix.
  (The best argument for leaving it alone is that retrying setup already shows the tailored message.)
- **Q5 (confident, settled in round 3):** In round 1, Members A and C chose Option A (nothing else needed), while Member
  B chose Option B (unsure) after inspecting `delete_binding` and finding that clearing the key traps a failed host row
  with neither `sandbox_id` nor `pending_create_at` even though deleting it with any key makes no Tensorlake API call.
  In round 2, A and C independently verified `delete_binding` and moved to Option B with confidence; B remained unsure
  only about whether the maintainer had an unstated reason for approving `R-SQ526`. In round 3, Member B confirmed
  Option B with confidence, agreeing that surfacing the contradiction to the maintainer is the right way to settle it.
  (The best argument against changing it is that the maintainer may have an unstated policy reason for keeping the
  approved no-key refusal even when no API call happens.)

## Members' answers

### Q1: A, first answer

#### As the user

I switch Tensorlake accounts, say from my employer's to my own. Later I tidy up and tell Farhelm to forget a sandbox it
can no longer check. The question tells me it may still cost money, so I think about the bill. It doesn't occur to me
that my GitHub token and agent key are still on that machine, in an account other people may control. I would want to
know before I press the button.

#### Decision

Accept that a forgotten sandbox can keep its credentials, and keep the updated rules. Add one sentence to the Forget
sandbox question: if the sandbox still exists, the credentials Farhelm gave it stay there, so revoke them if someone
else may have access to it.

#### Why

- **It's a danger the user can't see.** "Forget this host" already gives this warning, and the two questions should
  match.
- **The rules only state what happens.** Removing them would hide the gap.
- **C buys little.** Forgetting leaves the agents running and any code or logins of your own on the machine. A wipe can
  also fail when the sandbox is suspended, so the warning would be needed anyway. Deleting the sandbox or revoking the
  credentials is the real remedy.

#### What the user would still run into

- **Credentials stay on a sandbox that still exists.** If it can't be reached, this is necessary. If it is running, it's
  avoidable: removing them over SSH first would fix it. I call it small because the user is told, Forget comes only
  after a failed deletion, and the sandbox sits in a Tensorlake account the user has used.

#### Doubts

Someone leaving an employer may no longer be able to delete the sandbox. Revoking still works for them.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I switch Tensorlake accounts, perhaps from an employer's to my own, and later tell Farhelm to forget a sandbox it can no
longer check. The question talks about cost, so I think about the bill. It doesn't occur to me that my GitHub token and
agent key are still on that machine, in an account other people may control. I'd want to know before I press the button.

#### Decision

Accept that a forgotten sandbox can keep its credentials, and keep the updated rules. Add one sentence to the Forget
sandbox question: if the sandbox still exists, the credentials Farhelm gave it stay there, so revoke them if someone
else may have access to it.

#### Why

- **It's a danger the user can't see.** "Forget this host" already warns about it, and the two should match.
- **Revoking is what protects you.** It works whether the sandbox is running, suspended or out of reach.
- **Removing the files first adds little.** Running agents and saved snapshots keep their copies, so the advice would
  stay the same.

#### What the user would still run into

- **Credentials stay on a sandbox that still exists.** If it can't be reached, this is necessary. If it's running, it's
  avoidable by removing them over SSH first. I call it small because the user is told what to do, and would need to do
  it anyway if they don't trust whoever holds the account.

#### Doubts

Someone may read the warning and not revoke. Then a removal over SSH would have helped a little.

#### What changed

Nothing. Member B is right that someone who gets access tomorrow differs from someone who already copied the files. But
that newcomer could still find the credentials in a running agent or a snapshot, so revoking remains the only dependable
answer. The gain doesn't justify a new connection step in the middle of a deletion.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I’ve left a work project and switched Tensorlake accounts. Farhelm can’t delete an old sandbox, so I choose Forget. The
warning makes me think about the bill. It doesn’t occur to me that someone with access to that sandbox might still be
able to use my personal GitHub token or run agents at my expense.

I’d want Farhelm to remove what it put there while it still can, and tell me what I need to revoke myself.

#### Decision

Try to remove Farhelm’s credentials before forgetting a sandbox whose deletion remains unconfirmed. Warn about
credentials and revocation before the user agrees, even if Farhelm expects removal to succeed.

#### Why

Forgetting gives up Farhelm’s last opportunity to clean up. Unlike a container host established to be unreachable, this
sandbox may still answer over SSH. Farhelm already has machinery for removing its credential files and temporary copies.

Make one bounded attempt against the verified host, without resuming it or delivering fresh credentials. Report failure
without trapping the user in the host list. Revise the three rules to describe that behavior and the remaining risk.

#### What the user would still run into

A suspended or unreachable sandbox can retain credentials. Even successful file removal cannot recall credentials
already copied into a running process or a snapshot. Revocation with the issuer remains necessary if someone else might
have access.

#### Doubts

The existing deletion path deliberately closes connections first. Cleanup must preserve that protection against
concurrent credential delivery and avoid acting on a different machine. I would accept B if those safeguards proved
impractical.

Option: C Confidence: unsure Limits: necessary

### Q1: B, final answer

#### As the user

I’ve left a company project and switched Tensorlake accounts. Farhelm can no longer delete my old sandbox. I’m willing
to forget it, but I would be concerned about leaving my personal GitHub token and agent credentials on a machine
somebody else might eventually control.

I’d want Farhelm to remove what it supplied wherever it still can, and tell me what I need to revoke myself.

#### Decision

Attempt to remove Farhelm’s credentials from a reachable, verified sandbox before forgetting it. Warn about retained
credentials and revocation before the user agrees, regardless of whether removal is expected to succeed.

#### Why

Someone gaining access to the sandbox tomorrow is a different risk from someone who copied my credentials yesterday.
Removing the files helps with the former.

Farhelm already has credential-removal machinery. Make one bounded attempt without resuming the sandbox or delivering
fresh credentials. Report an unsuccessful removal without preventing Forget. Update the three written rules to describe
these protections and their limits.

#### What the user would still run into

An unreachable sandbox can retain its credentials. Running processes, existing snapshots and anyone who previously
copied the credentials can retain them even after successful file removal. Revocation with the issuer remains necessary
whenever exposure is possible.

#### Doubts

The deletion path deliberately closes connections first. Safe cleanup needs to prevent concurrent credential delivery
and verify that the machine is still the intended one. Those safeguards could make B the better choice.

#### What changed

I still favor C. A and C correctly point out that the user needs the same revocation advice either way. I disagree that
this makes removing accessible credential files too little protection to pursue. Forget is Farhelm’s last opportunity to
reduce future exposure.

Option: C Confidence: unsure Limits: necessary

### Q1: C, first answer

#### As the user

I switch my Tensorlake API key to another account, or lose access to an old key, and later delete an old sandbox that
Farhelm can no longer confirm is gone. Farhelm offers "Forget sandbox" and warns me that the sandbox may still exist and
cost money. It says nothing about my agent credentials or GitHub token sitting on that sandbox. If the sandbox is in a
shared, company, or former account, I need to know those credentials are still there so I can delete the sandbox in
Tensorlake or revoke them—just like Farhelm already warns me when forgetting a container host.

#### Decision

Accept that a forgotten Tensorlake sandbox keeps its credentials (pending maintainer sign-off on the three updated
rules), and add a sentence to the "Forget sandbox" warning explaining that Farhelm-delivered credentials stay on the
sandbox if it still exists and advising the user to revoke them if someone else may have access.

#### Why

A confirmation prompt must state the real security consequences of what you agree to; leaving out credentials creates an
inconsistency with "Forget this host" (`crates/gui/farhelm-gui/src/hosts/forget.rs`), which already gives this warning.

Attempting a best-effort SSH credential wipe before forgetting (Option C) is possible because Tensorlake SSH uses
Farhelm's own key (`tensorlake/ssh.rs`) rather than the API key. However, it adds SSH dial/timeout delays and
partial-result reporting to Forget while giving weak real protection: suspended or deleted sandboxes are unreachable,
running agents retain loaded tokens in memory, and if someone else controls the Tensorlake account they could already
have read the tokens—making revocation necessary either way. Under Principle 11, warning plainly without implying that
wiping replaced revocation is safer and simpler.

#### What the user would still run into

- Credentials stay on a forgotten sandbox that is still running and reachable over SSH until deleted in Tensorlake or
  revoked (avoidable via Option C's best-effort SSH wipe; small because users must still delete the sandbox in
  Tensorlake to stop billing or revoke credentials if someone else may hold the account).
- Suspended or unreachable sandboxes, running agent memory, and prior account exposure cannot be cleared by Farhelm
  (necessary).

#### Doubts

None, though this is a reserved decision so the maintainer must explicitly approve keeping the updated security rules
(`R-42X20`, `R-S8F1D`, `R-NJ35R`).

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I switch my Tensorlake API key to another account, or lose access to an old key, and later delete an old sandbox that
Farhelm can no longer confirm is gone. Farhelm offers "Forget sandbox" and warns me about ongoing cost, without
mentioning that my agent credentials and GitHub token remain on that sandbox. If someone else may have access to that
account, I need to know those credentials stay behind so I can delete the sandbox in Tensorlake or revoke them, just as
Farhelm warns when forgetting a container host.

#### Decision

Accept that a forgotten Tensorlake sandbox keeps its credentials (pending maintainer sign-off on the three updated
rules), and add a sentence to the "Forget sandbox" prompt explaining that Farhelm-delivered credentials stay on the
sandbox if it still exists and advising revocation if someone else may have access.

#### Why

Warning plainly closes the hidden risk and matches "Forget this host" (`crates/gui/farhelm-gui/src/hosts/forget.rs`).

Although Farhelm connects to Tensorlake sandboxes over SSH using its own key (`tensorlake/ssh.rs`), attempting a
best-effort SSH wipe before forgetting (Option C) cannot reach suspended or deleted sandboxes, cannot clear running
agents' memory or snapshots, and never replaces revoking credentials if an untrusted party holds the account—or deleting
the sandbox to stop billing. Adding bounded SSH cleanup after `forget_host_locked` deliberately closes shared
connections introduces real concurrency, host-identity, timeout, and partial-outcome complexity while still needing the
exact same upfront warning (Principle 11).

#### What the user would still run into

- Credentials stay on a forgotten sandbox that is still running and SSH-reachable until deleted in Tensorlake or revoked
  (avoidable via Option C's best-effort SSH wipe; small because users must still delete the sandbox to stop billing or
  revoke credentials if someone else may hold the account).
- Suspended or unreachable sandboxes, running-agent memory, and prior account exposure cannot be cleared by Farhelm
  (necessary).

#### Doubts

None, though this is reserved so the maintainer must explicitly approve keeping the updated security rules (`R-42X20`,
`R-S8F1D`, `R-NJ35R`).

#### What changed

Held Option B. Member B's strongest point—reducing future exposure if someone only accesses the sandbox later—still does
not justify the added SSH/concurrency safeguards when revocation or Tensorlake deletion remains necessary either way and
the warning stays unchanged.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I changed Tensorlake accounts, rebuilt a recipe, and now delete it. Farhelm says it can't confirm that an old build
machine is gone, and asks whether to delete anyway. I would mostly press Delete anyway, or Cancel so I can save the old
key and delete properly. Rarely, I would cancel because I want to keep the recipe. Then I'd be surprised that it needs a
new build, because Cancel normally means nothing happened.

#### Decision

Add one sentence to the recipe question: parts the saved key can see may already be deleted, so the recipe may need a
rebuild even if you cancel. Do it together with the sentence from Q1.

#### Why

- **The question should say what Cancel can no longer undo.** That follows the maintainer's earlier decision that
  questions show everything you agree to.
- **It's nearly free.** It is one sentence in the same file and wording review as Q1.
- **C is better behavior but costs more than the problem deserves.** Farhelm would first have to find everything it
  can't confirm, ask, and only then touch the current snapshot. It would also have to avoid asking twice when that
  snapshot is in doubt too. The case needs an account change, a leftover machine, a rebuild, a Delete and a change of
  mind. The loss is one rebuild.

#### What the user would still run into

- **Cancel can still leave the recipe needing a paid rebuild.** This is avoidable with C. It's small because someone who
  just pressed Delete seldom wants to keep the recipe, and its settings are not lost.

#### Doubts

The question is already long, so the sentence must be short. If someone reworks the order of deletion anyway, C becomes
the better choice.

Option: B Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I changed Tensorlake accounts, rebuilt a recipe, and now delete it. Farhelm says it can't confirm that an old build
machine is gone. I press Cancel, perhaps to put the old key back and clean up properly first. Later I start another
sandbox from the recipe and learn that I have to pay for a new build. I thought Cancel had stopped the deletion.

#### Decision

Farhelm deals with old build machines and other leftovers first, and deletes the recipe's usable snapshots only when
nothing is left to ask. If I press Cancel at the question, the recipe is still ready to use. One question still names
everything in doubt.

#### Why

- **Cancel should keep what can still be kept.** Nothing forces Farhelm to delete the good snapshot before asking.
- **The code already helps.** Cleaning up a build machine spares any snapshot a recipe still has in use, so handling
  leftovers first leaves the current one alone.
- **It fits with Q3.** That fix changes the same step, and this order also prevents most of the damage Q3 repairs.

#### What the user would still run into

- **Cancel doesn't bring back a build that was stopped or leftovers that were cleaned up.** This is avoidable by
  checking everything before starting. It's small because the first question already covered that, and leftovers are of
  no use to the recipe.

#### Doubts

It remains a rare case with a small cost. If keeping everything in one question turns out to be hard, the warning
sentence is an acceptable fallback.

#### What changed

I moved from B to C. The others are right that my sentence would warn only after the snapshot is gone, when the user
can't act on it. My objection was cost. Member C's harmless check of the current snapshots answers my worry about asking
twice, and Q3 opens this code anyway.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I start deleting a recipe, then Farhelm tells me an old build machine might still be costing money. I cancel so I can
sort out the old account first. Later I need another sandbox from that recipe. Discovering that I have to pay for a
rebuild would be an unwelcome surprise.

I did agree to delete the snapshots in the first question. But the second question makes it look as though I still have
a meaningful choice about keeping the recipe.

#### Decision

Resolve the old build machines and other outstanding cleanup before deleting the recipe’s usable snapshots. If Farhelm
needs permission to forget something, keep the current snapshots usable until the user agrees.

#### Why

A warning after the snapshot is gone gives me information too late to change the outcome.

The cleanup already distinguishes current snapshots from leftovers. Keep the current ones protected while sweeping the
leftovers, including when a builder’s shutdown reveals another snapshot. Ask about unresolved entries before releasing
that protection. On confirmation, recheck what remains and obtain fresh consent for anything newly in doubt.

This also addresses part of Q3.

#### What the user would still run into

Cancel can still leave an earlier build stopped or obsolete resources cleaned up. The first confirmation explicitly
authorizes that work. Preserving everything would require checks across providers before starting cleanup and still
could not prevent failures midway through deletion. I doubt someone cancelling over an old machine would mind losing
obsolete resources.

#### Doubts

The first question explicitly authorizes deletion, so B is defensible. I favor preserving the useful result because
rebuilding costs money and the existing cleanup already needs to distinguish it.

Option: C Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I delete a recipe after switching accounts. Farhelm tells me an old build machine may still be costing money. I cancel
because I want to investigate before proceeding. Later I need that recipe again and discover I have to pay to rebuild
it.

I had agreed to delete the snapshots, but the second question gave me reason to believe I could still keep a working
recipe.

#### Decision

Resolve outstanding cleanup before deleting the recipe’s current snapshots. If Farhelm needs permission to forget
something, preserve the usable snapshots while the user decides.

#### Why

A warning after the deletion gives me no opportunity to preserve the build.

The existing cleanup already protects current snapshots during a builder sweep. Keep that protection while handling old
machines and retired snapshots. When something remains in doubt, check the current snapshots without deleting them so
the question can name everything unresolved.

This fits naturally with the agreed repair for failed deletions in Q3. Both require distinguishing usable snapshots from
resources that are genuinely expendable.

#### What the user would still run into

The initial Delete can still cancel a running build and clean up obsolete resources or container images. The first
confirmation explicitly covers those actions. Preventing every such consequence would require checking both providers
before cleanup. The remaining surprise is small because the user has already authorized cleanup and the usable
Tensorlake build survives.

#### Doubts

None.

#### What changed

A’s strongest objection is the cost of reorganizing deletion for an uncommon change of mind. That would carry more
weight if deletion were otherwise staying untouched. Given Q3, and C’s explanation of how the existing snapshot
protection can be reused, preserving the working build earns the additional work.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I replaced my Tensorlake API key, rebuilt a recipe under the new key while an old build machine from the previous key
was set aside, and later click Delete on the recipe. Farhelm asks "Delete recipe anyway?" because it cannot confirm the
old build machine is gone. I get cold feet—maybe I want to switch back to my old key first to clean up that machine—so I
press Cancel. I expect Cancel to leave my working recipe intact, not discover afterward that Farhelm already deleted its
current snapshot and forced a paid rebuild.

#### Decision

Plan a follow-up so deleting a recipe checks and attempts unconfirmable old build machines and retired leftovers before
deleting the recipe's current snapshots, keeping the current snapshots intact if the user chooses Cancel.

#### Why

Option B warns after the damage is already done; Cancel on a safety prompt should preserve the recipe's usable state
when nothing forces destroying it first (Principles 4 and 13).

In `crates/farhelm-helm/src/tensorlake/build.rs`, `sweep_for_delete` currently calls `Retired::take(state)` upfront,
moving the current `snapshot` and `prepared` snapshot into `retired_snapshots` before running `reconcile`,
`retry_set_aside`, and `delete_retired`. Because `recorded_tensorlake_snapshots` protects `state.snapshot` and
`state.prepared`, running `reconcile`, `retry_set_aside`, and cleanup of already-retired snapshots first leaves the
current snapshots untouched. If unconsented doubts remain, a non-destructive `get_snapshot` check on the current
snapshots lets the single "Delete recipe anyway?" prompt still name every unconfirmable item without destroying any
reachable current snapshot until the user confirms.

#### What the user would still run into

- Pressing Delete on the first confirmation still cancels an active build and may clean up already-retired leftovers or
  container images on a dual-provider recipe before Tensorlake asks about an unconfirmable old machine (avoidable only
  by probing both providers before deleting anything; small because the first Delete confirmation already warned and
  dual-provider recipes with switched keys are rare).

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I replaced my Tensorlake API key, rebuilt a recipe under the new key while an old build machine from the previous key
was set aside, and later click Delete on the recipe. Farhelm asks "Delete recipe anyway?" because it cannot confirm the
old build machine is gone. I press Cancel so I can sort out the old account first or keep using the recipe. I expect
Cancel to leave my working recipe intact rather than discover afterward that Farhelm already deleted its current
snapshot and forced a paid rebuild.

#### Decision

Plan a follow-up so deleting a recipe checks and resolves unconfirmable old build machines and retired leftovers before
deleting the recipe's current snapshots, keeping the current snapshots usable if the user presses Cancel.

#### Why

A post-hoc warning (Option B) tells the user after their paid snapshot is already gone and adds another caveat to an
already dense dialog. Fixing the deletion order solves the root cause (Principle 13).

In `crates/farhelm-helm/src/tensorlake/build.rs`, `sweep_for_delete` currently calls `Retired::take(state)` before
`reconcile`, `retry_set_aside`, and `delete_retired`. Because `recorded_tensorlake_snapshots` already protects
`state.snapshot` and `state.prepared`, sweeping machines and already-retired snapshots first keeps current snapshots
untouched. If unconsented doubts exist, checking current snapshots non-destructively with `get_snapshot` ensures the
single "Delete recipe anyway?" prompt still lists every unconfirmable item without asking twice. Since Q3 already
touches `sweep_for_delete` to protect snapshots on ordinary errors, reordering it in the same pass is clean and modest.

#### What the user would still run into

- Pressing Delete on the first confirmation still cancels an active build and may delete obsolete leftovers or container
  images on a dual-provider recipe before Tensorlake asks about an unconfirmable old machine (avoidable only by probing
  across providers beforehand; small because the first confirmation already warned and obsolete leftovers are not usable
  snapshots).

#### Doubts

None.

#### What changed

Held Option C. Member A's best argument—that one warning sentence bundled with Q1 is cheaper for a rare sequence—doesn't
outweigh the fact that Q3 is already changing `sweep_for_delete`, where preserving usable snapshots on Cancel is
straightforward and avoids surprising users with an avoidable paid rebuild.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I delete a recipe, my network drops, and Farhelm says the deletion failed. Usually I try again and it works. Sometimes I
leave it, and later decide to use the recipe after all. It now says it needs a build, although its snapshot was never
deleted. I pay and wait for something I already had.

#### Decision

When deleting a recipe fails, whatever wasn't deleted stays usable. If you keep the recipe, it is as ready as before,
unless its snapshot really was deleted.

#### Why

- **A failed deletion shouldn't damage what it failed to delete.** The plan already does this when the user cancels the
  new question. An outage is the more ordinary case, so handling only the rarer one is odd.
- **The fix is very small.** I checked the code: an ordinary error leaves before the existing restore step runs. That
  step already restores only snapshots not recorded as deleted.
- **It is rare with a small cost, but simple enough to be worth doing.**

#### What the user would still run into

- **A snapshot that was already deleted before the failure means a rebuild.** This is necessary, because it's gone.
- **If Tensorlake deleted the snapshot but its answer got lost, the recipe can look built when it isn't.** Farhelm could
  avoid this by looking the snapshot up before restoring it, once Tensorlake answers again. It's small because the
  connection has to drop in that one moment, and Delete or Rebuild should clear it up.

#### Doubts

I did not trace what a launch says when a recorded snapshot turns out to be missing. The follow-up should check that
this leads to a clear message.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I try to delete a recipe and the network goes down. Farhelm says deletion failed. The next morning I decide to keep it
after all. I’d expect to use the existing build if it survived, especially if Tensorlake is still charging me for it.

I’d also be frustrated if Farhelm called the recipe ready and every launch failed because the snapshot was actually
gone.

#### Decision

Keep surviving snapshots usable after a failed deletion. If Farhelm cannot tell whether a deletion succeeded, check
again before treating the affected snapshot as usable or requiring a rebuild.

#### Why

A failed attempt should cost me only what was actually lost. Today an ordinary error can leave even an untouched
snapshot scheduled for deletion by the next build.

The restoration mechanism introduced for the Forget question is useful, but simply invoking it on every error is
insufficient. A lost reply or failed local write can leave a deleted snapshot on the recorded list. Farhelm already has
a test for the latter failure.

Keep untouched snapshots current for as long as possible. Restore confirmed survivors, respecting the dependency between
the installed snapshot and its source. Reconcile uncertain results when Tensorlake answers again.

#### What the user would still run into

A snapshot Tensorlake actually deleted cannot be restored by changing Farhelm’s records. A lost response can also leave
the outcome unknown until the service is reachable again. Both limitations are inherent in deleting resources through
another service.

#### Doubts

The safe fix is somewhat larger than the brief suggests. That changes the estimate, but I would still do it alongside
Q2.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I click Delete on a Tensorlake recipe, and my network hiccups or Tensorlake returns a server error. Delete fails with an
error message. I decide to keep using the recipe instead of retrying Delete—only to find it now looks unbuilt and forces
me to wait and pay for a rebuild, even though the working snapshot is still sitting untouched on Tensorlake.

#### Decision

Plan a small follow-up so any ordinary error during recipe deletion restores un-deleted current snapshots back to the
recipe instead of leaving them stranded as retired.

#### Why

A transient network or server error during Delete should not corrupt local recipe state into requiring a paid rebuild
(Principle 1 and the 2026-12-24 ruling that one failure stays contained).

In `crates/farhelm-helm/src/tensorlake/build.rs`, `clean_tensorlake` calls `self.sweep_for_delete(...).await?`, which
returns early on `Err(CleanupRefusal::Tensorlake(...))` and drops `retired` without calling `retired.put_back(state)`.
The restoration mechanism (`Retired::put_back`) already exists and is tested for the Forget prompt path; calling it on
error (and pairing with Q2's reordering so early failures never retire current snapshots at all) is a tiny,
self-contained fix with no new complexity.

#### What the user would still run into

- If the helm crashes or loses power mid-delete, if local storage fails while restoring, or if Tensorlake already
  deleted the base snapshot before an error occurred on another item, the snapshot cannot be restored (necessary).

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I'm setting up a sandbox again while its recipe is being rebuilt with a bigger disk. Setup fails and tells me to
increase the recipe's disk size or rebuild its snapshot. Increasing the size doesn't help this host. I run setup again
and get the right explanation. I can barely picture this happening to me, and I would lose a minute or two.

#### Decision

Leave it as it is.

#### Why

- **It needs two things at nearly the same moment.** The larger snapshot has to be finished after setup has checked the
  size and before preparation starts.
- **It corrects itself.** The next try gives the right advice, and nothing is lost.
- **The same message is right elsewhere.** Launches that create a new sandbox share it, and there a larger recipe disk
  does help. A fix would have to tell the two cases apart and be tested, for something hardly anyone will see. The
  maintainer has a council recommendation on record to leave glitches of this kind.

#### What the user would still run into

- **One piece of wrong advice in that overlap.** This is avoidable by passing along whether the host already exists.
  It's small because it needs exact timing and the next attempt puts it right.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I'm setting up an existing sandbox host again just as a rebuild of its recipe finishes with a bigger disk. Setup fails
and tells me to increase the recipe's disk size. That can't help this host. It will hardly ever happen to me, but if it
does, I'd like the message to be right.

#### Decision

Reword the one shared message so that it is true in both situations: rebuild the snapshot with a disk that fits, or, for
a new sandbox only, increase the recipe's disk size. Change nothing else.

#### Why

- **It's a wording change to one message.** It already states both sizes, and I found no other copy of the text and no
  test that quotes it. It can share the wording review that Q1 needs.
- **It follows the maintainer's earlier decision.** Wrong advice gets the smallest correction that makes it true.
- **Passing along which case applies still isn't worth it.** That would complicate a step shared with launches, for a
  very rare overlap.

#### What the user would still run into

- **The message mentions a case that may not be yours.** This is avoidable by telling the two apart. It's small because
  it is one short clause in a message almost nobody sees.

#### Doubts

If the wording gets long or confusing, leaving the message alone is fine too.

#### What changed

I moved from leaving it alone. I had objected to the added machinery, and Member B's new proposal has none. My other
argument, that a retry corrects the advice, is weaker than a message that is right the first time.

Option: other Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I increase a recipe’s disk size and rebuild it while another host is being set up. Setup says the disk is too small and
suggests increasing the recipe’s disk size. I’ve just done that. I might increase it again and pay for another build
before discovering that the host itself cannot grow.

I’d want the message to tell me which disk is too small and what I can actually change.

#### Decision

Give the existing-host explanation whenever setup encounters a snapshot too large for that host. Keep the advice about
increasing the recipe’s disk size where it actually works.

#### Why

Retrying corrects the message only if I ignore its advice first. The maintainer previously agreed to correct misleading
recovery instructions even in unusual circumstances.

The remaining case is in snapshot preparation, which checks the source again after a rebuild may have replaced it. The
ordinary setup checks already have the right explanation. Carry the size mismatch through preparation so each caller can
give advice appropriate to its own host. Preparation is shared with launches, so changing its message unconditionally
would introduce another misleading case.

#### What the user would still run into

An existing host still cannot acquire a larger disk through a recipe edit. The user must build a snapshot that fits or
replace the host. That is the underlying constraint the message needs to explain.

#### Doubts

The overlap is narrow, and a shared preparation can have callers with different disk sizes. If preserving that
distinction requires substantial new machinery, a neutral message stating the two sizes would be enough. I couldn't find
the cited rare-glitches decision in this checkout.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I’m setting up an existing host just as a rebuild finishes with a larger disk. Setup fails and suggests increasing the
recipe’s disk size. I’ve just done that, and following the advice again won’t help.

I’d want to know which disk is too small and what I can actually change.

#### Decision

Reword the shared error message to explain both remedies briefly. For a new sandbox, increase the recipe’s disk size.
For an existing host, rebuild a smaller snapshot or replace the host.

#### Why

The overlap is unusual, and editing the disk size alone doesn’t incur another build charge. That makes this a minor
problem worth a minor correction.

The shared preparation failure already includes both disk sizes. Conditional wording can explain what works in each
situation without adding fields to the stored failure, distinguishing callers or changing how preparation runs.

The ordinary setup checks can retain their more specific existing-host explanation.

#### What the user would still run into

Someone encountering this overlap would read one extra clause about the other kind of sandbox. Removing that clause
would require carrying caller-specific information through shared preparation. The overlap requires a larger rebuild to
finish between two checks of the same recipe, so few users would encounter the longer message.

#### Doubts

None.

#### What changed

I retain the wording-only proposal. A and C persuaded me earlier that structured failure handling would be
disproportionate. Their strongest remaining argument is that retrying immediately corrects the advice. That still leaves
someone who follows the first message doing unnecessary work, and a small wording change prevents it.

Option: other Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I am rerunning setup on an existing Tensorlake sandbox host at the exact moment a rebuild of the same recipe finishes
with a larger disk. Setup fails and suggests increasing the recipe's disk size or rebuilding its snapshot, even though
an existing host's disk cannot grow. If I run setup again, it immediately shows the exact right message explaining the
host's fixed disk size.

#### Decision

Leave this timing edge case as it is.

#### Why

Hitting this requires two simultaneous operations on the same recipe landing inside the narrow gap between
`ensure_snapshot` finishing and `create_preparer` acquiring the source lock. The consequence is minor: no data is lost,
no billed sandbox is created, half of the advice ("rebuild its snapshot") still works, and retrying setup immediately
shows `SnapshotTooLarge` with the exact existing-host guidance.

Unifying it cleanly in `crates/farhelm-helm/src/tensorlake/build.rs` is awkward because `create_preparer` writes a
shared `PrepareFailureRecord` string consumed by both existing-host setup and session launches (where increasing the
recipe disk _is_ valid advice). Under Principle 8, this does not earn adding structured failure fields or
caller-specific branching through the shared preparation path.

#### What the user would still run into

- In that exact concurrent-rebuild window, one failure message mentions increasing the recipe's disk size before
  self-correcting on retry (avoidable by carrying structured disk sizes in `PrepareFailureRecord` or re-checking
  `usable()` on failure in `prepared_tensorlake_steps`; small because a typical user is very unlikely to hit the overlap
  and retry fixes it).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I am rerunning setup on an existing Tensorlake sandbox host at the exact moment a concurrent rebuild of the same recipe
finishes with a larger disk. Setup fails and tells me to increase the recipe's disk size or rebuild its snapshot, even
though an existing host's disk cannot grow. I would rather the message tell me accurately what works for an existing
host versus a new sandbox, so I do not waste time editing the recipe's disk size first.

#### Decision

Reword the shared snapshot-preparation disk-size error message in a one-line follow-up (bundled with the other
Tensorlake follow-up wording pass) so it briefly covers both cases: rebuild the recipe's snapshot with a smaller disk,
or increase the recipe's disk size for a new sandbox (noting an existing host's disk cannot change).

#### Why

Member B's wording-only fix eliminates the entire complexity objection that kept me on Option A: `create_preparer` in
`crates/farhelm-helm/src/tensorlake/build.rs` (line 2438) already knows both disk sizes, so rewording its single message
string requires no structured `PrepareFailureRecord`, no caller-specific branching, and no shared-task ownership
changes.

Ordinary existing-host setups and ordinary session launches already hit their own tailored checks first; only this rare
concurrent-rebuild race ever sees `create_preparer`'s message. Making that one string truthful for both callers
satisfies Principle 8's "unless the fix is extremely simple" clause and the 2026-12-24 ruling to correct misleading
advice with the smallest accurate fix, at near-zero cost alongside Q1–Q3.

#### What the user would still run into

- In that rare concurrent-rebuild overlap, the user reads one brief extra clause mentioning the other kind of sandbox
  (avoidable by threading caller identity through shared preparation failures; small because the overlap is rare and the
  message is now accurate).

#### Doubts

None.

#### What changed

Changed from Option A to `other` (adopting Member B's wording-only proposal). I had rejected Option B only because
threading caller-specific state through shared persisted preparation failures wasn't worth the complexity; fixing the
single shared string directly costs almost nothing and removes the false advice completely.

Option: other Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I replace my Tensorlake key, and Farhelm warns me about what the new key can't see. My old sandboxes stay listed, and I
can forget them knowingly. The rest of what the report mentions I would hardly notice: a check that takes slightly over
20 seconds, or a message with a period and a semicolon in a row.

#### Decision

Nothing else needs to happen beyond Q1 to Q3.

#### Why

I went through the report and its leftovers, and looked at the deletion code:

- **What Tensorlake answers for another account's sandbox is untested.** The design doesn't depend on it, because
  neither "not found" nor a refusal removes a record made under another key. A manual test with a second account isn't
  worth it.
- **A build can now fail if a leftover machine takes over 30 seconds to shut down.** The user is told and can start
  again. Not waiting could leave a snapshot that costs money unnoticed.
- **Three other rules changed outside the approved list.** The report describes them as details that follow from what
  was approved, and I saw nothing in it that needs a decision.
- **The ".;" in a failed setup's message** is older than this plan and only untidy.

#### What the user would still run into

- **An occasional ".;" in an error message.** This is avoidable by trimming the period. It's small because the message
  still reads clearly.
- **A build that has to be started again after a slow shutdown.** This is avoidable with a longer wait. It's small
  because it is rare and reported.

#### Doubts

I read the main deletion paths, not every line of eight commits.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

Tensorlake rejects my key while I set up a sandbox, so nothing is ever created there. I give up on Tensorlake and clear
the key. The failed host stays in my list. When I delete it, Farhelm says it needs a Tensorlake key, and it doesn't
offer to forget it. I also can't delete the recipe while that host uses it. There is nothing to delete, and I no longer
have a key.

#### Decision

Ask the maintainer to reconsider one approved rule. A failed host should be removable without a Tensorlake key when
Farhelm has no sandbox and no open request recorded for it. Everything else in the report can stay as it is.

#### Why

- **The key does nothing here.** With any key saved, Farhelm removes such a host without contacting Tensorlake. The key
  isn't even checked at that point.
- **An ordinary failure leads there.** The tests show that a rejected key during setup leaves exactly this kind of host.
- **It clashes with the rest of the plan.** Farhelm lets you forget a sandbox that may still cost money, but not one
  that was never created.
- **The change looks small.** It means checking for "nothing recorded" before asking for a key. The maintainer approved
  the current wording, so it's their decision.

#### What the user would still run into

- **After an old version or a power loss, a sandbox could exist that Farhelm has no record of.** This is necessary,
  because the information is gone. Removing such a host with a key has the same gap today.

#### Doubts

The maintainer may have had a reason to require the key, but the plan gives none for this case.

#### What changed

Nothing since the last round. I confirm option B with confidence. Member B's remaining doubt is about a reason nobody
has found, and asking the maintainer is the way to settle that.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

Tensorlake rejects my attempt to create a sandbox. I give up on that account, clear its key, and later tidy up Hosts.
Farhelm insists that I save a key before it will remove the failed setup. There’s no offer to forget it.

That’s especially puzzling if it lets me forget another sandbox that might actually exist. The failed host can also stop
me deleting its recipe.

#### Decision

Revisit the requirement to save a Tensorlake key before removing a failed host for which Farhelm has neither a sandbox
ID nor an outstanding creation request. Let the user remove that entry without a key, with a warning if an older
installation might have left a sandbox behind.

#### Why

This is an explicitly approved exception in R-SQ526, so changing it needs a decision. I think the consequences warrant
revisiting it.

The setup tests establish that a definite creation refusal leaves a registered host with no pending request. With a
saved key, deletion of such a host makes no Tensorlake call. Without one, the same operation refuses indefinitely.
Supplying a key establishes nothing in this case.

Keep the existing protections for creations that might still finish. I found no further reason to change the polling,
shutdown wait, key checks or other reported leftovers.

#### What the user would still run into

An old installation that lost its ownership records cannot safely identify a sandbox by name alone. The user would still
need to check Tensorlake for leftovers. That uncertainty is inherent in the missing information.

#### Doubts

The maintainer expressly approved the current exception. I may be missing a reason to require a key even when Farhelm
never uses it.

Option: B Confidence: unsure Limits: necessary

### Q5: B, final answer

#### As the user

Tensorlake rejects my attempt to create a sandbox. I give up on the account and clear its key. Later I try to remove the
failed setup from Hosts. Farhelm insists I save a key first, and I cannot delete the recipe while that host uses it.

I can forget a sandbox that might still exist, yet I’m stuck with one that was never created.

#### Decision

Ask the maintainer to reconsider the approved requirement for a saved Tensorlake key when removing a host with neither a
recorded sandbox nor an outstanding creation request. Allow removal without a key, with a warning where missing
historical information could conceal a leftover sandbox.

#### Why

The setup tests establish that an ordinary creation refusal can leave exactly this kind of host. With any key saved,
deletion removes the entry without contacting Tensorlake. Requiring the key establishes nothing about ownership, access
or whether the sandbox exists.

The existing protection against deleting an unrelated sandbox by name should remain. This changes the expressly approved
R-SQ526 exception, so the maintainer should decide whether to accept it.

I found no other outstanding issue that merits a follow-up.

#### What the user would still run into

An older installation that lost its ownership records cannot safely identify a sandbox by name alone. The user may still
need to check Tensorlake for leftovers. Saving a key does not resolve that uncertainty today either.

#### Doubts

None about bringing this decision back to the maintainer.

#### What changed

I’m now confident. My previous reservation concerned the reason for the approved exception. The independent checks
confirm that the requirement performs no verification, and an ordinary setup failure demonstrates the practical
consequence. That is enough to warrant reconsideration even if the maintainer ultimately retains the rule.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

After replacing a Tensorlake key, Farhelm now checks what the new key can see before saving, keeps unreachable sandboxes
and snapshots from being silently forgotten, lets recipes keep building beside old build machines, survives single
dropped status checks, and gives accurate next steps on failed setups. Aside from Q1–Q4, nothing else from this change
gets in my way.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

Reviewing the plan, report, and landed commits shows every other leftover is settled or negligible:

- What Tensorlake returns for another project's ID remains untested without a second project, but `reach.rs` treats both
  `NotFound` (with non-matching fingerprint) and `Auth` (401/403) as unconfirmed, so behavior holds either way.
- Key checks can exceed 20 seconds by a few milliseconds for local SQLite fingerprint writes after the 20-second network
  timeout (`key_check.rs`), which is harmless.
- The `.; run setup again to continue` punctuation glitch on certain Tensorlake error strings is pre-existing and purely
  cosmetic.
- The three other unlisted rule edits (`R-KHSX4`, `R-7X291`, `R-B0VDK`) document mechanical consequences of approved
  behavior, and `website/docs-notes.d/replaced-tensorlake-key.md` is already filed for the next docs refresh.

#### What the user would still run into

- Occasional `.;` punctuation in a failed setup message when Tensorlake's error ends with a period, and user docs
  lagging until the next refresh (both avoidable; small).
- Live responses from a second Tensorlake project remain untested (avoidable with a second project; small because both
  404 and 401/403 take the same safe path).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

My attempt to create a Tensorlake sandbox fails cleanly, so no sandbox was ever created. I decide to stop using
Tensorlake, clear my API key, and delete the failed host from Hosts. Farhelm refuses and insists I save an API key
first—with no offer to forget it—even though Farhelm lets me forget a real sandbox that might still exist and cost
money, and even though saving any dummy key lets Farhelm delete the failed host without contacting Tensorlake at all.
Meanwhile, that stuck host row also blocks me from deleting its recipe.

#### Decision

Ask the maintainer to reconsider the approved rule requiring a saved Tensorlake API key before removing a host entry
that records neither a sandbox ID nor an outstanding creation request, so users can remove such entries without a key
(keeping a warning where an older installation or crash may have left an untracked sandbox behind).

#### Why

In `crates/farhelm-helm/src/tensorlake/hosts.rs` (`delete_binding`, lines 949–980), when `sandbox_id` and
`pending_create_at` are both `None`, deleting without a saved key returns a hard 409 refusal with no Forget offer—yet
deleting with _any_ saved key string immediately returns `SandboxDeleted::never_created(host)` with zero Tensorlake API
calls.

That leaves users who cleared their key after a rejected setup permanently stuck with an undeletable host and a blocked
recipe. Because `R-SQ526` explicitly approved this exception, revisiting it requires a maintainer decision. Nothing else
in `replaced-key-keeps-sandboxes` needs follow-up beyond Q1–Q4.

#### What the user would still run into

- After a legacy version or power loss that lost both records, Farhelm cannot identify a leftover sandbox by name alone,
  so the user still has to check Tensorlake manually (necessary: the identifying records are absent, and removing with a
  key has the same gap today).

#### Doubts

None about surfacing this to the maintainer; if the maintainer had an unstated policy reason for requiring a key even
when no API call runs, they can decline the change.

#### What changed

Held Option B and `confident`, now aligned with both Member A and Member B on flagging `R-SQ526` for the maintainer.

Option: B Confidence: confident Limits: necessary
