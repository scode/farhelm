# Follow-ups after making settings export and import safer

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of config-transfer-is-safe
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes made exporting and importing Farhelm settings safer: quitting mid-export removes the partial export file
in the folder you chose, imports wait until Farhelm has identified this machine's local host service and strip old
remote-access settings (permissions, credential choices, and tunnels) from any imported SSH host entry matching this
machine, file chooser dialogs bring **Export & import** back into view (or post a notice if Settings already closed),
and most file-transfer errors now report real causes without internal network addresses. Six follow-up questions came to
the three-member product council from reviewing these changes:

1. **Private working copies left behind on ordinary quit:** Quitting Farhelm mid-export deletes the unfinished export
   file in the folder you picked, but Farhelm also builds a temporary working copy of your settings inside its own
   private per-user data folder (which temporarily includes saved credentials even when **Include credentials** is
   unchecked, because Farhelm copies all of your stored settings before removing excluded credentials), and uses the
   same kind of private working copy while checking or importing a configuration file. An ordinary quit during those
   operations can still leave that private working copy behind, contradicting Farhelm's documented guarantee that only a
   crash leaves it behind. Should Farhelm leave quit cleanup as it is and relax that guarantee, fix ordinary quit
   cleanup in a small follow-up, or plan a broader audit of temporary export and import working files?
2. **Forgetting a local host identity mismatch after a failed Retry:** Farhelm runs a local host service representing
   this machine alongside any remote SSH hosts you add. Once Farhelm has identified that local host and saved its
   identity, imports are still allowed during an ordinary offline outage when the local host is temporarily unreachable.
   However, if this machine's local host has never been identified—or if it reports a different identity than the one
   Farhelm saved (or an identity already claimed by another host entry, a duplicate)—Farhelm refuses configuration
   imports so an imported SSH host entry that is actually this machine cannot keep old permissions, credential choices,
   and tunnels. If this machine's local host changes identity while Farhelm is open (for example, after its local host
   data is deleted or replaced with a backup holding a different identity), Farhelm refuses imports as intended—but if
   you press **Retry** in **Hosts** and the local host does not answer, Farhelm switches to treating it as an ordinary
   unreachable outage and stops refusing imports. Should Farhelm leave this as it is, keep refusing imports across
   failed **Retry** attempts until this machine's local host connects again or the conflict is resolved (while still
   allowing imports during an ordinary offline outage with no known conflict), or redesign host connection tracking more
   broadly?
3. **Unverified SSH host entries keeping settings on import:** When importing a configuration file, Farhelm strips old
   permissions, credential choices, and tunnels from any SSH host entry whose recorded identity matches this machine. If
   the Farhelm that created the export file never connected to an SSH host—and so never recorded its identity—Farhelm
   cannot tell during the import whether that entry points to this machine or to a remote server. Should Farhelm keep
   those prepared settings on unverified SSH host entries, import them inactive and ask you to approve them after first
   contact, or always strip them on import?
4. **Cut-short file-contents copy blaming the helm:** When you copy a file's contents to the clipboard from a remote
   host and that host disconnects partway through, Farhelm reports that the connection to the helm (Farhelm's own local
   background service inside the app) was lost—even though the local helm is working normally and it was the remote host
   that dropped out. Saving a downloaded file is unaffected because the local helm receives the whole file before
   finishing the save. Should Farhelm leave the message as it is, fix the error message for an interrupted file-contents
   copy, or audit all streamed remote file transfers more broadly?
5. **Export outcomes scrolled out of view or disappearing on Discard or Save:** In **Settings → Export & import**, you
   can miss how a settings export ended in three situations: the progress and result line sits at the bottom of the page
   below the separate **Import** card (where it can sit out of view when the credentials warning is open, without
   scrolling into view), switching to another Settings page hides the result if you close Settings without returning,
   and if an export fails while Settings is asking about unsaved changes, pressing **Discard** or **Save** closes
   Settings without showing the failure. Should Farhelm leave this as it is, move export and import results into their
   own cards with auto-scroll and stop every route out of Settings from closing over an unseen export failure, or also
   post a separate window notice when an export finishes after you leave the page or close Settings?
6. **Anything else needed beyond Q1–Q5:** Considering everything included in these safer settings export and import
   changes, does anything else need a fix or follow-up?

## As the user

1. I start exporting my settings—even with **Include credentials** unchecked—or start checking an import file, and quit
   Farhelm before it finishes. I expect quitting to cancel the work and clean up after itself. Because I would never
   look inside Farhelm's private data folder, a leftover working copy would sit there indefinitely, keeping copies of
   API keys or tokens even after I later delete or replace them in Farhelm.
2. Farhelm warns me in **Hosts** that this machine's local host identity has changed (or conflicts with another entry)
   and blocks importing a configuration file. I press **Retry** to see if it clears up, and the local host does not
   answer. Nothing has verified this machine's identity, so I would not expect a failed retry to lift the block—while
   during an ordinary offline outage with no identity problem, I would still expect to be able to import my settings.
   (Reaching this state does require an unusual sequence: replacing this machine's local host data while the app is
   open, pressing **Retry** into an outage, and then importing an export from another computer that already knew this
   machine's new identity.)
3. On my old computer I add a remote server and prepare its permissions, credential choices, and tunnels before the
   server comes online, then export my settings to move to a new computer. I expect that preparation to move with me
   rather than vanish. If an unconnected entry happens to point to the computer I am importing onto, I expect Farhelm
   not to connect to this computer as an SSH host or apply those settings to it. (However, if an SSH nickname such as
   `build` already points to a different server on the new computer, keeping prepared settings active could apply them
   to that other server on first contact.)
4. I copy a file's contents to the clipboard from a remote server and the server drops its connection halfway through.
   Farhelm tells me it lost the connection to the helm, even though my other sessions are still running fine, making me
   wonder whether Farhelm itself is broken instead of realizing the remote server disconnected and I should try again.
5. I am moving to a new computer, so I check **Include credentials**, export my settings, and pick a save path. If the
   export fails while the result line is scrolled out of view below the **Import** card—or while I am looking at another
   Settings page or clicking **Discard** or **Save** on an unsaved-changes prompt—Settings gives no sign of failure and
   closes. I could leave or wipe my old computer believing I have a backup when no file was written.
6. With Q1–Q5 fixed, exporting and importing settings work reliably: file chooser dialogs bring **Export & import** into
   view, file choosers that finish after Settings has closed post a notice, refusals stay visible, transfer errors
   report real causes, and imports wait until this machine is identified. The one remaining wrinkle is choosing an
   import file and switching to another Settings page during the brief check: Farhelm cancels opening the import prompt
   (so it does not steal focus) or hits a read error, and records that only on **Export & import**, so if I close
   Settings without going back I might wonder why no import prompt appeared.

## Decision

1. **Private working copies left behind on ordinary quit — confident:** Fix ordinary quit cleanup in a small follow-up
   so quitting Farhelm removes any active export, import, or import-inspection working copy in Farhelm's private data
   folder (matching how unfinished export files in the chosen folder are cleaned up on quit), and include a test
   verifying that quitting actually runs that cleanup. Relaxing the documented guarantee to accept leftovers was turned
   down because it leaves saved credentials behind in an unseen folder after an ordinary quit. A broader audit of
   temporary files was turned down because export, import, and import inspection all create their private working copies
   through the same mechanism, so one focused fix covers all three.
   - _Limits:_ A crash or force-quit during an export, import, or file check—and any copy already left behind before
     this fix—can still remain in Farhelm's private data folder (avoidable only with a startup cleanup sweep, which was
     previously ruled out; small because it requires an abrupt termination during a brief operation and the folder is
     readable only by your account).
2. **Forgetting a local host identity mismatch after a failed Retry — tentative:** Recommendation (two of three council
   members): fix this in a small follow-up so that once Farhelm sees this machine's local host report a changed or
   duplicate identity, it keeps refusing configuration imports across failed **Retry** attempts until this machine's
   local host connects again or the conflict is resolved, while still allowing imports during an ordinary offline outage
   with no known conflict. A broader redesign of host connection tracking was turned down because no other safety check
   relies on local identity across retries. One member recommends leaving this as it is, arguing that the sequence is
   too unlikely to justify extra remembered state and that an imported entry from another Farhelm installation already
   managing this machine would normally still be stopped from connecting until you explicitly use **Take over**
   (Farhelm's confirmation step for switching which Farhelm installation controls a host).
   - _Limits:_ While an unresolved identity conflict remains and this machine's local host stays unreachable, you cannot
     import settings (necessary because Farhelm cannot verify which machine it is dealing with). If you quit and restart
     Farhelm while this machine's local host stays unreachable after an identity change, the fresh process has not seen
     the mismatch and trusts the local host identity Farhelm previously recorded on disk (avoidable by saving the
     unresolved conflict to disk, at the cost of blocking imports across restarts while offline; small because
     restarting mid-conflict during an outage is very rare). After resolving the conflict, you have to choose the import
     file again (avoidable by keeping the file selected and re-checking automatically; small because it affects only
     imports attempted during an active conflict).
3. **Unverified SSH host entries keeping settings on import — tentative:** Recommendation (two of three council members,
   both confident): leave this as it is, keeping prepared permissions, credential choices, and tunnels on imported SSH
   host entries whose identity was never recorded, and relying on Farhelm's duplicate-host protection (which blocks any
   entry from connecting as soon as first contact reveals it has this machine's already-recorded identity). Always
   stripping settings from unverified entries was turned down because it would silently discard deliberate preparation
   for legitimate remote servers that were offline before export. One member (unsure) recommends importing unverified
   entries with their permissions, credential choices, and tunnels held inactive until Farhelm identifies the host on
   first contact and you explicitly approve them, to guard against a different server answering the same SSH nickname on
   the new computer; the majority turned that down because adding a new pending-approval workflow only for imported
   hosts is disproportionate when Farhelm already allows preparing settings before first contact on hosts added by hand
   and SSH's own host-key check still applies.
   - _Limits:_ If an imported unverified entry turns out to point to this machine, it still appears in **Hosts** as a
     blocked duplicate showing its old settings until you remove it, and its tunnels are counted in the import
     confirmation (necessary during import because the file does not record which machine the entry points to; small
     because duplicate protection stops it from connecting or applying those settings). Because the entry has no
     recorded identity, changing its address to another machine later—or having an SSH nickname resolve to a different
     already-trusted server on the new computer—can apply those prepared settings there (avoidable by holding imported
     unverified settings inactive until first-contact approval, or asking again whenever an address changes; small
     according to the majority because it matches how hosts added by hand already work and SSH host-key checks still
     apply, though the dissenting member considers the cross-machine nickname case worth guarding).
4. **Cut-short file-contents copy blaming the helm — confident:** Fix the error message in a small follow-up so that
   when copying a file's contents to the clipboard is cut short partway through, Farhelm says the file could not be read
   to the end, notes that the host may have disconnected, and tells you to try again—leaving the clipboard unchanged and
   keeping the existing helm-connection error when reaching the local helm itself actually fails. A broader audit of
   remote file transfers was turned down because copying a file's contents to the clipboard is the only transfer that
   streams a remote host's data straight through the local helm as it arrives.
   - _Limits:_ The message cannot distinguish a dropped host connection from a disk or read error on the remote host
     after reading begins, so both say the host "may" have disconnected (avoidable by having the local helm read the
     whole file before sending it to the app, or reporting the failure reason at the end of the stream; small because
     the message is honest and trying again is the right next step either way).
5. **Export outcomes scrolled out of view or disappearing on Discard or Save — confident:** Fix this in a small
   follow-up: place export progress and results inside the **Export** card (and import's inside the **Import** card) and
   scroll them into view when they change; mark **Export & import** in the Settings list on an unseen export failure
   (making sure an error hidden behind the unsaved-changes prompt or scrolled out of view does not count as seen); and
   make every route out of Settings—including **Close**, **Discard**, and **Save**—reveal an unseen export failure
   before closing, while still applying your Save or Discard choice to your other Settings edits independently. Adding a
   separate window notice was turned down because closing Settings already waits for a running export to finish,
   stopping close on an unseen failure guarantees you cannot miss a failed export, and popping up a window banner over
   the terminal just to announce a successful export adds noise.
   - _Limits:_ If an export succeeds while you are on another Settings page and you close Settings without returning,
     nothing announces the success (avoidable with a window notice; small because the file is where you saved it and any
     failure keeps Settings open to tell you). An unseen export failure requires one extra close after seeing the error
     (avoidable only by letting Settings close and posting a window notice instead; small because it happens only after
     a failed export). If the app loses its connection to its own local helm mid-export, Settings closes with only the
     general lost-connection notice (avoidable by reporting the interrupted export separately; small because the helm
     runs inside the app and rarely disconnects).
6. **Anything else needed beyond Q1–Q5 — tentative:** Recommendation (two of three council members, both confident):
   nothing else needs a separate follow-up beyond Q1–Q5. Previously noted issues (such as warning you before import when
   an imported SSH host entry matches this machine, and a theoretical case where reading an older configuration file
   could spill temporary data into the system temp folder) stay tracked separately, user documentation updates are
   already noted for a future documentation update, and remaining rare edge cases and minor test gaps do not warrant
   separate work. One member recommends extending Q5's visibility follow-up to also cover failed import-file checks and
   imports cancelled because you switched Settings pages (another member noted failed import-file checks could fit into
   Q5 rather than warranting separate work—though only export failures have unanimous agreement in Q5—while the third
   member noted that unlike a failed export, an import always opens a confirmation prompt before changing anything, so
   missing a cancellation or read error cannot mislead you into thinking an import succeeded).
   - _Limits:_ Switching to another Settings page during the brief check of an import file leaves the cancellation or
     read error only on **Export & import** without alerting you on close, and requires choosing the file again if you
     return (avoidable by extending Q5's unseen-failure handling to failed or cancelled import checks, or retaining the
     finished check for review; small according to the majority because the check is brief and nothing was imported
     without your confirmation, though one member recommends adding that visibility handling to Q5). After using **Take
     over** to resolve an import refusal (when another Farhelm installation was controlling this machine's local host),
     you have to choose the import file again (avoidable by refreshing the check automatically; small because it happens
     at most once per machine). In a narrow race—if an open file chooser stays active alongside Settings while a save is
     running, you click Close, pick an import file (cancelling the close), and click Close again before that save
     finishes—Settings may ask once more about an already-saved change; likewise, a save error arriving during a brief
     import check stays on its own page until you return (both avoidable with extra cross-page coordination; small
     because neither loses work). These changes were not run directly on macOS, where native file choosers can outlive
     Settings and quitting exits the app immediately (avoidable by trying them on a Mac; small because the notices for
     file choosers finishing after Settings closes work safely either way, and Q1's follow-up verifies quit cleanup).

## Why

1. Even an export without credentials first copies the full live `helm.db` (all saved credentials included) into a
   `.config-bundle-*` `TempDir` via `scratch_dir` in `crates/farhelm-helm/src/store/config_bundle.rs` before scrubbing
   excluded credentials, and `load_config_bundle` uses that exact same `scratch_dir` helper for import and inspection.
   Because GPUI quit skips Rust destructors and `on_quit` in `crates/farhelm-desktop/src/lib.rs` does not wait for
   blocking tasks, an ordinary quit leaves those directories behind permanently, contradicting `R-JVDBW`. Tracking
   `scratch_dir` with a weak-reference registry (mirroring `NativeStaging` in `crates/farhelm-helm/src/downloads.rs`),
   closing admission on quit, and invoking cleanup in `on_quit` beside `cleanup_native_downloads()` and
   `cleanup_partial_exports()` fixes export, import, and inspection in one small change, and testing that `on_quit`
   actually invokes cleanup closes the test gap without a multi-operation harness. Auditing the crate confirmed
   `scratch_dir` is the sole bundle temp-directory helper, so Option C's wider audit is unnecessary. This aligns with
   the maintainer's 2026-12-24 rulings to close rare secret gaps and keep written rules consistent with behavior.
2. In `crates/farhelm-helm/src/config_routes.rs`, `outdated_local_identity` reads
   `state.manager.state_for_registry_row(local)`, which reports `IdentityMismatch` or `Duplicate` until **Retry**
   replaces the live `HostState` with `Connecting` and then `Unreachable`. Members B and C judged that pressing
   **Retry** is the natural reaction to a host error and a failed retry should never silently lift an active trust guard
   (an imported SSH entry matching the new local identity keeps old permissions, credentials, and tunnels under
   `R-YQD2C`, and could even claim the new identity first). Storing the unresolved disputed recorded identity as one
   passive field on `HostStatus` in `manager.rs`—cleared only on a confirmed connection or identity change, and
   consulted by both inspection and import through `outdated_local_identity`—is small, leaves ordinary offline outages
   unaffected, and needs no broader redesign because auditing callers of `state_for_registry_row` shows no other guard
   depends on local identity across retries. Member A argued the full chain is too unlikely (requiring local data
   replacement while open, another Farhelm connecting under the new identity—which normally triggers the ownership/Take
   over check anyway—a failed Retry, and importing that export) to justify extra remembered state in host connections.
3. All three members verified an important code fact missing from the brief: because imports now require this machine's
   own host to hold its recorded identity first, if an imported unverified SSH entry (exported without a
   `host_identity`, so `collides_with` cannot match it) actually connects to this machine, `record_first_contact` and
   the ownership-refusal path in `manager.rs` immediately find this machine's local row holding that identity and freeze
   the imported entry as `HostState::Duplicate`. It never connects, delivers no credentials, opens no tunnels, and runs
   no sessions on this machine. Meanwhile, Farhelm deliberately allows setting permissions, credential choices, and
   tunnels on an SSH host before first contact (`hosts.rs`, `store.rs`). Always stripping them on import (Option C)
   silently destroys work for legitimate offline servers, and guessing by destination string is unreliable across SSH
   aliases, Tailscale names, and NAT. Holding imported unverified settings inactive until first-contact approval (Member
   B's Option B) protects against a different already-SSH-trusted server answering the same SSH nickname on a new
   computer, but Members A and C judged inventing a new stored pending-approval lifecycle, schema, and Hosts UI only for
   imported hosts disproportionate once `Duplicate` already blocks connecting to this machine and SSH host-key checks
   still apply.
4. Telling the user the helm connection was lost when the remote host dropped is false and sends troubleshooting to the
   wrong machine, directly matching the maintainer's 2026-12-24 ruling to fix misleading messages with the smallest
   truthful correction. Checking `crates/farhelm-helm/src/downloads.rs` and
   `crates/farhelm-helm-client/src/transfers.rs` shows `Transfers::download_bytes` (used only by
   `crates/gui/farhelm-gui/src/terminal/files/copy.rs`) is the sole transfer that streams a remote host's body after
   HTTP 200 headers—download saves finish on the helm before answering, and config exports read from the local helm
   itself—so a broader transfer-layer audit (Option C) is unnecessary. Distinguishing an interrupted body after
   `check_status` succeeds in `download_bytes` (rather than collapsing it into `TransferError::Lost` in `read_capped`)
   preserves accurate helm-disconnect errors before headers, logs the underlying diagnostic, and retires
   `review_feedback_queue/cut-short-copy-blames-helm.md`.
5. A silently missed export failure risks leaving the user thinking their settings were backed up when no file was
   written, violating the maintainer's 2026-12-24 no-silent-failures ruling. In
   `crates/gui/farhelm-gui/src/settings/transfer.rs`, `Transfer::render` currently places `status_line` below the
   separate Import card and `set_outcome` only scrolls on a failed export that stops a waiting close. Moving each
   operation's progress and result line inside its own card and scrolling it into view fixes the below-the-fold gap
   directly. Reusing `SettingsDialog::unseen_refusal` (`R-6EQWQ`) for an unseen export failure—checking it on Close,
   Discard, and Save (`finish_loop`), honoring Save or Discard independently, and ensuring an error covered by the
   unsaved-changes prompt or scrolled out of view does not count as seen—closes the other-page and unsaved-changes gaps
   consistently. Option C's extra window notice proved unnecessary because `Transfer::holds_close()` already keeps
   Settings open while an export runs (and a helm disconnect posts its own notice), while a post-close window banner for
   successful exports adds noise and conflicts with `R-V4FJX`. This retires
   `review_feedback_queue/export-result-below-fold.md`.
6. All ten triaged findings in `config-transfer-is-safe` are settled, the landing fix preventing Discard from closing
   Settings over an active export is in place, and the docs update note is filed in
   `website/docs-notes.d/import-needs-this-machine-known.md`. The remaining tracked findings
   (`import-lists-this-machine-twice` and `bundle-read-spills-to-shared-temp-dir`) already sit in
   `review_feedback_queue/` for ordinary triage, the narrow `editing.rs` mid-save re-ask race loses nothing, and
   adjacent tests already cover `outdated_local_identity` on import and `leftover_delete_active` (while Q1 covers
   verifying `on_quit`). On Member B's narrowed minority addition—extending Q5's visibility handling to failed import
   checks and imports cancelled when switching pages (`R-51X61`)—Member A already folded failed import checks into Q5,
   while Member C noted that unlike an export (which writes immediately after choosing a path), an import always opens a
   confirmation dialog before changing anything, so a cancelled or failed check cannot trick the user into thinking an
   import succeeded.

## Where the members differed

- **Q1:** In round 1, A and C chose Option B (small follow-up tracking the shared `scratch_dir` helper) while B chose
  Option C (same helper fix plus verifying real quit cleanup end to end across export, import, and inspection). In round
  2, B moved confidently to Option B once A and C confirmed `scratch_dir` is the sole bundle temp-directory helper,
  while A and C adopted testing that the real `on_quit` path invokes cleanup (A also noted that default exports without
  credentials are affected too). Result: unanimous confident decision for Option B.
- **Q2:** In round 1, A chose Option A (leave as is), B chose Option C (track unresolved identity conflicts separately
  in the connection manager), and C chose Option B (the same narrow `HostStatus` fix in `manager.rs`). In round 2, B
  moved to Option B to match C's narrow scope after confirming no other guard needs a wider audit, while A held
  confidently to Option A. Best argument against the majority's recommendation: reaching this state requires replacing
  local Farhelm data while open and importing an export from another Farhelm that already connected under the new
  identity, which would normally still be stopped by the ownership/Take over check anyway. Result: 2–1 tentative for
  Option B.
- **Q3:** In round 1, all three members independently confirmed from the code that `HostState::Duplicate` blocks any
  imported unverified SSH entry reaching this machine from connecting; A chose Option A (confident), C chose Option A
  (unsure), and B chose Option B (unsure, holding imported unverified settings inactive until first-contact approval).
  In round 2, C raised confidence to `confident` on Option A after weighing the stored-state and Hosts UI complexity of
  B's proposal, while A held confidently to Option A and B held (unsure) to Option B. Best argument against the
  majority's recommendation: moving configuration changes what an SSH nickname resolves to, so an already-SSH-trusted
  different server on the new computer could answer first and receive prepared credentials or tunnels unless held for
  approval. Result: 2–1 tentative for Option A.
- **Q4:** Agreed from the start (round 1): all three members chose Option B with confidence and no avoidable limit that
  matters, so Q4 was settled without debate.
- **Q5:** In round 1, A and C chose Option B (card placement, auto-scroll, and reusing Settings' unseen-failure guard
  across Close, Discard, and Save) while B chose Option C (the same plus a window notice when an export finishes after
  switching pages or closing Settings). In round 2, B moved confidently to Option B once persuaded that Settings already
  stays open while an export runs and that blocking every close route for unseen failures makes an extra window notice
  unnecessary; A also noted that an error covered by the unsaved-changes prompt or scrolled out of view must not count
  as seen (and folded failed import checks from B's Q6 into Q5). Result: unanimous confident decision for Option B.
- **Q6:** In round 1, A and C chose Option A (nothing else beyond Q1–Q5) while B chose Option B (adding Q5-style
  visibility for failed or cancelled import checks, warning before import when an imported host matches this machine per
  `import-lists-this-machine-twice`, and two extra tests). In round 2, B withdrew the duplicate-host wording (already
  queued) and extra tests, narrowing Option B to extending Q5's visibility handling to failed import checks and imports
  cancelled when switching Settings pages. A (who already folded failed import checks into Q5) and C held confidently to
  Option A. Best argument against the majority's recommendation: switching away during a brief import check leaves a
  failure or cancellation only on **Export & import**, so closing Settings leaves the user unsure why no import prompt
  appeared. Result: 2–1 tentative for Option A.

## Members' answers

### Q1: A, first answer

#### As the user

I export my settings with saved credentials included, then quit before it finishes. I'd assume quitting cancelled the
export and cleaned up. I would never notice a hidden copy of my credentials left in Farhelm's own folder. It matters
later: if I delete or replace a credential, the old one is still in that copy.

#### Decision

Fix it in a small follow-up. Quitting removes Farhelm's private working copy, just as it already removes the partial
file in the folder you chose. The working copy made while checking or importing a file gets the same treatment.

#### Why

- The written rule already promises that only a crash leaves this behind. The maintainer has already agreed to close
  gaps that leave secrets in place.
- The harm is modest. Farhelm's own database, in the same private folder, normally holds the same credentials.
- The fix is cheap. On a Mac the process exits right after the quit steps, so ordinary cleanup may never run. Downloads
  and partial exports already use the needed pattern: remember what is in progress, remove it on quit, and allow nothing
  new.
- Exports and import checks create their copies through one shared function, so a broad audit (C) isn't needed.
- The follow-up should also check that Quit really calls the cleanup. Today's test wouldn't notice if it stopped.

#### What the user would still run into

- A crash or force-quit during those moments can still leave a copy. Only a cleanup at startup would remove it, and the
  maintainer decided against one. A typical user won't meet this.
- A copy left by an earlier quit stays, for the same reason.

#### Doubts

The leftover was read from the code. Nobody has reproduced it on a Mac.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I export my settings and quit before it finishes. I expect nothing to be left behind. I'd be especially surprised to
learn that a leftover holds my saved credentials when I had left **Include credentials** unchecked.

#### Decision

Fix it in a small follow-up. Quitting removes Farhelm's private working copies, whether they come from an export, an
import or the check of an import file. The follow-up includes quitting the real app during such work to confirm it.

#### Why

- An export first copies the whole database and only then removes what you didn't ask for. So even a default export can
  leave credentials behind.
- The written rule already promises that only a crash does this, and the maintainer agreed to close gaps that leave
  secrets in place.
- All these copies come from one shared function, and downloads already have the right cleanup pattern. One small change
  covers everything, so there is nothing left for a broad audit to look for.
- Today's test for partial exports calls the cleanup itself, so it wouldn't notice if Quit stopped doing so. That should
  be covered too.

#### What the user would still run into

A crash or force-quit during those moments can still leave a copy, and so could an earlier quit. Only a cleanup at
startup would remove them, and the maintainer decided against one. A typical user won't meet this.

#### Doubts

The leftover was read from the code. The check matters most on a Mac, where the app exits right after its quit steps.

#### What changed

My choice didn't change. I had missed that a default export is affected too, which makes the fix more worthwhile. We all
agree on the fix. B's real quit check belongs in it, but it doesn't need C's wider audit.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I start exporting my settings before moving to another computer, then quit Farhelm because I picked the wrong
destination. I expect the unfinished export to be gone. I would be particularly surprised to find a copy containing my
saved credentials when I had left **Include credentials** unchecked.

#### Decision

Remove private working copies on ordinary quit during export, import, and inspection of an import file. Verify this by
quitting the running app during each operation.

#### Why

The export starts with a complete copy of the database. Farhelm removes credentials excluded by the user afterwards. An
interruption can therefore leave credentials behind even on a default export.

Inspection and import use the same private working-directory helper. Fixing its lifetime once covers all three
operations. The quit handler currently requests that the helm stop, without waiting for its work to finish. Relying on
normal destruction of the working directory is insufficient.

The private folder considerably reduces the exposure. It also makes these copies effectively invisible to someone
cleaning up after a move. The existing cleanup for partial downloads and exports provides a useful pattern for tracking
active work and refusing new work during quit.

#### What the user would still run into

A crash or force-quit can still leave a private copy. Cleanup cannot run after the process has been killed. Avoiding
those leftovers would require a different storage design or later recovery. The maintainer has already declined a
startup sweep, and the exposure requires an abrupt termination during a short operation in a private folder.

#### Doubts

I checked the shutdown and storage code but could not observe a real quit. That is why the follow-up should include that
check.

Option: C Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I start exporting my settings, then quit because I picked the wrong destination. I expect the unfinished export to
disappear. Finding a hidden copy of my credentials afterwards would surprise me, particularly if I had unchecked
**Include credentials**.

I'd expect the same cleanup if I quit while Farhelm was checking a file I hadn't even agreed to import yet.

#### Decision

Fix ordinary quit cleanup in a small follow-up covering export, import and inspection. Verify that quitting actually
removes active working copies.

#### Why

The export begins with a complete database snapshot, including credentials that the finished export may omit. Import and
inspection also create private database copies.

All three use the same `scratch_dir` helper. Tracking those directories while they're active, closing admission on quit
and removing the registered directories addresses the entire problem. Downloads already demonstrate this approach.

Test all three operations' participation in cleanup and exercise the actual quit path so removing its cleanup call would
break a test. There is little value in building three separate end-to-end quit harnesses for the same mechanism.

#### What the user would still run into

Earlier leftovers remain, and a crash or force-quit can still leave new ones. Later recovery could address that, but the
maintainer has declined a startup sweep. An abrupt termination must coincide with a short operation, and the copies
remain private to the account.

#### Doubts

Nobody has reproduced the ordinary quit behavior on a Mac. The code establishes enough reason to fix and verify it.

#### What changed

A and C persuaded me that B describes the scope better. The shared helper already identifies every relevant working
directory. I retain the requirement to verify that Quit actually invokes cleanup.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I start exporting my settings—even without choosing to include credentials—and quit Farhelm before it finishes. I expect
quitting to leave no leftover copy of my settings behind. I would never look inside Farhelm's private data folder, so if
an uncleaned snapshot of my database stayed there permanently, any API keys or tokens I delete later in Farhelm would
still sit on disk indefinitely without my knowing. The same applies if I quit while inspecting an import file that
contains credentials I have not even confirmed importing.

#### Decision

Fix this in a small follow-up so quitting Farhelm removes any active export or import working copy in Farhelm's private
data folder, matching how partial exports in the chosen folder are cleaned up on quit.

#### Why

Even an export without credentials first copies the entire live `helm.db` (all saved secrets included) into a
`.config-bundle-*` scratch directory before scrubbing it, and `load_config_bundle` uses the exact same `scratch_dir`
helper in `crates/farhelm-helm/src/store/config_bundle.rs` to unpack bundles on inspect and import. Because GPUI quit
skips Rust destructors and `on_quit` does not wait for blocking tasks, an ordinary quit leaves those directories behind
permanently, contradicting `R-JVDBW`.

Tracking `scratch_dir` with a process-local weak-reference registry (mirroring `NativeStaging` in
`crates/farhelm-helm/src/downloads.rs`) and calling its cleanup in `on_quit` beside `cleanup_native_downloads()` and
`cleanup_partial_exports()` fixes both export and import working copies in one small change. Checking the codebase shows
`scratch_dir` is the sole temporary directory for bundle work, so a broader audit plan (Option C) is unnecessary. This
aligns with the maintainer's 2026-12-24 rulings to close rare secret gaps and keep written rules consistent with the
app.

#### What the user would still run into

A crash or force-quit during an export or import can still leave a private working copy behind because Farhelm runs no
start-up sweep. A start-up sweep could remove it, though it would have to avoid deleting live copies from other
processes, and the maintainer has explicitly ruled against one. This is rare and contained in a per-user private folder.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I start exporting my settings—even without choosing to include credentials—and quit Farhelm before it finishes. I expect
quitting to leave no leftover copy behind. I would never look inside Farhelm's private data folder, so if an uncleaned
database snapshot stayed there permanently, any API keys or tokens I delete later would remain on disk indefinitely
without my knowing. The same applies if I quit while checking or importing a configuration file that holds credentials I
have not confirmed importing.

#### Decision

Fix this in a small follow-up so quitting Farhelm removes any active export, import, or inspection working copy in
Farhelm's private data folder, matching how partial exports in the chosen folder are cleaned up on quit, and test that
the quit path actually runs that cleanup.

#### Why

Even a default export first copies the full live `helm.db` (all saved credentials included) into a `.config-bundle-*`
directory before scrubbing it, and `load_config_bundle` uses the exact same `scratch_dir` helper in
`crates/farhelm-helm/src/store/config_bundle.rs` for import and inspection. Because GPUI quit skips destructors without
waiting for blocking tasks, an ordinary quit leaves those directories behind, contradicting `R-JVDBW`.

Tracking `scratch_dir` in a weak-reference registry (mirroring `NativeStaging` in `downloads.rs`) and calling its
cleanup from `on_quit` covers all three operations in one small change. Auditing the crate confirms `scratch_dir` is the
sole temporary directory for bundle work, so a broad audit plan (Option C) is unnecessary. Testing that `on_quit`
actually invokes the cleanup closes the gap A and B noted without requiring a full multi-operation end-to-end quit
harness.

#### What the user would still run into

A crash or force-quit during an export or import can still leave a private working copy behind because Farhelm runs no
start-up sweep. A start-up sweep could remove it, but the maintainer explicitly decided against one, and crashes during
a brief operation in a per-user private folder are rare.

#### Doubts

None.

#### What changed

Kept Option B and adopted Member A's and Member B's point that the follow-up should verify the quit path actually calls
the cleanup. Member B's choice of Option C didn't move me from B because `scratch_dir` is already confirmed to be the
only bundle temp-directory helper—fixing it covers export, import, and inspection together without needing a broader
audit plan.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I struggle to find a realistic situation. While Farhelm is open, this computer's Farhelm data would have to be deleted,
or replaced by a backup with a different identity. I'd press Retry and get no answer. Then I'd import a file from
another computer that had already connected to this one under its new identity. By then I'd be busy repairing the
installation, not importing settings.

#### Decision

Leave it as it is.

#### Why

- It needs several unlikely things in a row, and the most likely start is someone deleting Farhelm's own data.
- An ordinary backup of the same installation would normally bring back the same identity, so even a restore rarely
  leads here.
- The harm is limited. The permissions that survive are ones I gave this same computer from my other one. They don't go
  to a stranger's machine.
- Remembering the mismatch across Retry adds one more hidden state to host connections, which are already intricate.
  Restarting would lose it unless it were also saved. The larger redesign (C) is far out of proportion.
- The maintainer did agree to close rare permission gaps, but those had more plausible routes or worse results.

#### What the user would still run into

In that sequence, an imported entry for this computer keeps its permissions, credential choices and tunnels. Nothing
fundamental requires it. Removing it would take remembering the changed identity until this computer connects again. A
typical user would not run into it.

#### Doubts

If identities turn out to change in ordinary use, for example during an update or a migration, this deserves the fix. I
found no sign of that.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I still can't find a realistic situation. This computer's Farhelm data would have to be replaced while the app is open.
Another computer's Farhelm would have to connect to it afterwards and export its settings. Then I'd press Retry here,
get no answer, and import that file.

If I did get there, I'd agree that a failed Retry proves nothing. But I'd be repairing an installation, not moving
settings.

#### Decision

Leave it as it is.

#### Why

- The file can only cause this if the Farhelm that wrote it had already connected to this computer under its new
  identity. A Farhelm that connects to an unowned computer becomes its manager.
- So after the import, the entry normally wouldn't connect. Farhelm would say that another Farhelm manages the computer,
  and the kept permissions would do nothing until I chose Take over.
- Even then, they are permissions I gave this same computer.
- The proposed fix is small, but it adds remembered state to host connections, with its own rules for when it clears.
  Restarting Farhelm would lose it.
- This is a rare problem with a small consequence.

#### What the user would still run into

In that sequence, the entry keeps its permissions, credential choices and tunnels. Nothing fundamental requires it.
Removing it would take remembering the identity conflict until it is resolved. A typical user would not run into it.

#### Doubts

The Take over step might not appear if the other Farhelm had given up the computer. If the maintainer prefers the fix, B
and C describe the same small one, checked both when the file is inspected and when it is imported.

#### What changed

My answer didn't. The others' best argument is that a failed Retry shouldn't lower a guard, and that is right in
principle. Checking it led me to the ownership step, which makes the harm smaller than any of us had said.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

Farhelm tells me this computer's identity has changed. I press Retry, and the computer stops answering. I still haven't
resolved the original problem. I wouldn't expect that failed attempt to make importing old permissions safe again.

On the other hand, if my computer was already identified and simply went offline, I would expect to be able to restore
my settings.

#### Decision

Remember an unresolved identity change or duplicate across retries. Keep imports blocked until Farhelm verifies this
computer's identity again, while allowing imports during an ordinary outage with no known identity conflict.

#### Why

Retry is an attempt to get new information. A failed attempt supplies no reason to disregard the information Farhelm
already has.

The import currently infers whether the recorded identity is reliable from the connection status displayed at that
instant. The connection manager should retain whether an identity conflict remains unresolved independently of whether
it is currently connecting or unreachable. Both inspection and actual import should consult that same answer.

That is a narrow responsibility with a meaningful distinction between an ordinary outage and a known conflict. It also
avoids having each future operation that depends on identity rediscover this distinction.

#### What the user would still run into

A computer with an unresolved conflict that stays offline cannot import. Farhelm lacks the information needed to
establish which installation it is dealing with. The refusal should explain that the earlier identity change remains
unresolved.

After fixing it, the user still has to choose the file again. Retaining the selection and offering a fresh check would
remove that inconvenience. It affects only imports attempted before the conflict is resolved.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

Farhelm tells me this computer's identity has changed. I press Retry, and now the computer doesn't answer. I haven't
resolved the original problem. I'd expect Farhelm to remember that when deciding whether it can safely import my
settings.

If my computer simply went offline without any identity problem, I'd still expect to be able to import.

#### Decision

Keep imports blocked across failed retries after a known identity conflict, until Farhelm confirms the identity or the
user resolves the conflict. Preserve ordinary offline imports.

#### Why

A is persuasive about how unusual the sequence is. Restoring an ordinary backup of the same installation generally
wouldn't change its identity.

Nevertheless, once the conflict exists, Retry is an entirely reasonable next action. A failed attempt provides no
evidence that the previous identity became trustworthy again. Permissions granted from another computer also have
different consequences when imported here, particularly tunnels exposing this computer's local services.

Remember the disputed recorded identity alongside the host actor's status. Have the existing import check consult it
during inspection and replacement. This needs neither a general connection redesign nor a new persistent database
record.

#### What the user would still run into

An unresolved conflict can prevent importing while the computer stays unreachable. The missing confirmation is
fundamental.

The user must choose the import file again after resolving the conflict. Refreshing the existing question could avoid
that inconvenience, which affects only imports attempted during the conflict.

#### Doubts

None.

#### What changed

C's narrower implementation matches what I intended. I choose B because there is no demonstrated need for the broader
audit in C. A's restart concern carries less weight because the desktop already requires a suitable local-host response
before opening its window.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

While Farhelm is open, this machine's local host changes identity (for example, after its local database is wiped or
restored). Farhelm flags the mismatch in Hosts and refuses a configuration import so an SSH host entry that is actually
this machine cannot keep its old permissions, credentials, and tunnels. I press **Retry** in Hosts to see if it clears
up, and the local host does not answer. A failed retry did not verify anything—I would expect Farhelm to keep refusing
the import until this machine's host is actually verified or resolved, not silently lower the guard.

#### Decision

Fix this in a small follow-up so that once Farhelm sees this machine's host reporting a different identity, it keeps
refusing configuration imports across **Retry** attempts until this machine's host connects again or its identity change
is resolved.

#### Why

Pressing **Retry** is the most natural reaction when a host shows an error, and a failed retry should never weaken a
security guard. If the import goes through while the local host is unreachable after a mismatch, an imported SSH entry
matching the new local identity keeps its old permissions, credential choices, and tunnels and can even claim this
machine's new identity.

In `crates/farhelm-helm/src/config_routes.rs`, `outdated_local_identity` only inspects the live `HostState`, which
**Retry** replaces with `Connecting` and then `Unreachable`. Remembering the disputed recorded identity on the host
actor's status in `manager.rs` (cleared only on a confirmed connection or identity change) and checking it in
`outdated_local_identity` is a small, localized fix consistent with the maintainer's 2026-12-24 ruling on rare
permission and secret gaps. Auditing all callers of `state_for_registry_row` shows no other guard relies on local
identity across retries (`podman_probe.rs` checks barred incumbents for container place claims, and launches require a
connected host), so Option C's broader plan is unnecessary.

#### What the user would still run into

If you quit and restart Farhelm while this machine's host stays unreachable after an identity change, the fresh process
has not seen the mismatch and trusts the recorded identity on disk. Persisting the mismatch in the database would
prevent that, at the cost of blocking imports while the local host stays offline; requiring a restart while already
broken makes this small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

While Farhelm is open, this machine's local host changes identity (for example, after its local database is deleted or
restored from another machine's backup). Farhelm flags the mismatch in Hosts and refuses a configuration import so an
SSH host entry that is actually this machine cannot keep its old permissions, credentials, and tunnels. I press
**Retry** in Hosts, and the local host does not answer. A failed retry proved nothing—I would expect Farhelm to keep
refusing the import until this machine's host is actually verified or resolved, while still allowing imports during an
ordinary outage with no known identity conflict.

#### Decision

Fix this in a small follow-up so that once Farhelm sees this machine's host reporting a different or duplicate identity,
it keeps refusing configuration imports across **Retry** attempts until this machine's host connects again or its
identity change is resolved.

#### Why

Member A is right that the full sequence is rare, but pressing **Retry** is the natural response to an error, and a
failed retry silently lifting an active security guard breaks a clear invariant. Nor is the harm merely harmless
self-trust: an imported SSH entry matching the new local identity keeps old permissions, credential choices, and tunnels
(`R-YQD2C`) and can claim the new identity first, locking this machine's own local row into `Duplicate`.

Recording the unresolved identity conflict (keyed to the recorded identity) as one passive field on `HostStatus` in
`manager.rs`—cleared only on confirmed connection or identity change, and read by both inspection and import via
`outdated_local_identity`—does not complicate the retry or connection state machine and leaves ordinary outages
unaffected. That is the exact narrow fix Member B and I both describe; Option B fits better than Option C's broader plan
because no other guard relies on local identity across retries.

#### What the user would still run into

If you quit and reopen Farhelm while this machine's host remains unreachable after an identity change, the fresh process
has not seen the mismatch and trusts the recorded identity on disk. Persisting the mismatch in the database would avoid
that at the cost of blocking imports while offline, which is small given how rare restarting mid-conflict is.

#### Doubts

None.

#### What changed

Kept Option B and confirmed scope agreement with Member B's `manager.rs` fix. Member A's argument to leave it as-is
didn't persuade me: a failed Retry silently clearing a security refusal is a real invariant break whose fix is one
passive field in `HostStatus` with no impact on retry logic or ordinary outages, matching the maintainer's 2026-12-24
ruling to close rare trust gaps with their smallest fix.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

On my laptop I add my desktop as a host and choose its permissions, but never manage to connect. Later I import the
laptop's settings on the desktop. The desktop now appears twice: as this computer, and as a remote host. The second
entry is confusing. Its permissions don't worry me, because it can't be used.

More often, the unconnected host is some other server I prepared in advance. I'd want the import to keep what I set.

#### Decision

Leave it as it is. An import keeps the settings of hosts that were never connected.

#### Why

- The brief leaves out an important fact. When such an entry reaches this computer, Farhelm sees that another entry
  already holds the machine, marks it a duplicate and connects nothing. The kept permissions, credentials and tunnels
  are never used there.
- This plan makes that protection dependable, because an import now requires this computer's own identity to be known.
- Stripping these entries would quietly discard deliberate choices for every host prepared in advance, or add a question
  that rarely matters.
- Keeping them matches how Farhelm works without an import: settings made before the first connection stay with the
  entry.

#### What the user would still run into

- A useless duplicate entry for this computer. Farhelm can't recognize it during the import because the file doesn't say
  which machine it is, so that part is necessary. The entry explains itself once it connects.
- If I later point that entry at another machine, its settings apply there. This is the same for any host never
  contacted. Removing it would mean asking again on every address change, and a typical user wouldn't be bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I prepare a server's permissions, credentials and tunnels before it is ready, then move to a new laptop. I expect that
work to come along. If one of the entries turns out to be the computer I'm sitting at, I expect Farhelm not to use it.

#### Decision

Leave it as it is. An import keeps the settings of hosts that were never connected.

#### Why

- An entry that reaches this computer is marked a duplicate and connects nothing, so its settings are never used here.
- The remaining worry is that a different machine answers first. That can happen on the old computer as well: Farhelm
  lets me choose settings before the first contact, and they go to whichever machine answers. The import changes nothing
  about that.
- SSH's own check of a server's key still applies on the new laptop.
- Holding settings inactive until I approve them would treat imported hosts more strictly than identical ones I add by
  hand. If that risk deserves a review step, it belongs at first contact for every host, not in the import.
- It would also add a new "waiting for approval" state to the host list, the import question and Host settings.

#### What the user would still run into

- A useless duplicate entry for this computer. The file doesn't say which machine it is, so this part is necessary.
- Its settings apply if I later point it at another machine, as with any host never contacted. This is avoidable by
  asking again whenever an address changes, but a typical user wouldn't be bothered.

#### Doubts

A stricter person might want no unverified access to survive a move. That would be a change to how hosts work generally.

#### What changed

My answer didn't. B's concern about another machine answering first is real, but it isn't about importing. B's design is
better than simply stripping the settings, but it puts the protection in only one of the places that would need it.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I configure a development machine before it is ready, including tunnels and the credentials I want it to use. Later I
move my settings to a new laptop. I want that preparation to survive. I also don't want whichever computer answers that
address on the new laptop to inherit access automatically.

#### Decision

Import the unverified host without activating its permissions, credential choices or tunnels. Identify the affected
hosts before replacement and preserve their proposed settings for review and explicit approval once Farhelm identifies
the machine.

#### Why

The missing identity makes it impossible to establish that the destination is the intended installation. A matching
hostname would be poor evidence, particularly when moving between networks or machines with different SSH
configurations.

There is an important qualification to the brief. Farhelm already refuses a second connection to a machine whose
identity another entry holds. The imported row retaining settings does not itself mean this computer immediately
receives those permissions. The more general problem is that a different machine can answer first, including after the
user corrects the address.

These can be real settings the user deliberately prepared before first contact. Simply throwing them away makes moving
configuration less useful. Keeping them inactive until reviewed protects both interests. That requires a follow-up
covering the import summary, stored choices and subsequent host approval.

#### What the user would still run into

The first connection needs an extra review for an unverified host carrying access settings. The file cannot establish
whom those settings were intended for. An entry that proves to be this machine remains ineligible for them.

#### Doubts

Preserving inactive choices introduces a lifecycle that clearing them outright avoids. I would want to weigh that cost
against how often people prepare hosts before first contact.

Option: B Confidence: unsure Limits: necessary

### Q3: B, final answer

#### As the user

I prepare a development server on my old laptop, including its credentials and tunnels, before it comes online. I want
that preparation to survive moving to another computer.

But an SSH nickname such as `build` could already mean a different server on my new laptop. I wouldn't expect that
server to receive my prepared credentials merely because the nickname matched.

#### Decision

Keep the prepared settings, but leave their permissions, credential choices and tunnels inactive until Farhelm
identifies the host and I approve them for that machine. Explain this before importing.

#### Why

The duplicate-host check resolves the specific danger in the brief. An unidentified SSH entry that reaches this computer
cannot establish a second connection and use those permissions here.

The remaining concern is a different machine answering first. Moving configuration changes the context in which an SSH
destination is interpreted. Both computers can have perfectly valid SSH configurations and already trust their
respective servers' SSH keys. That still doesn't establish that the user meant to transfer access between those servers.

Keeping prepared settings inactive preserves the user's work. It also introduces real complexity around editing,
deleting and approving pending choices. I would scope that work to imported entries carrying access settings without a
recorded identity.

#### What the user would still run into

An unverified host carrying access settings requires an additional review. The original file cannot establish which
installation the user intended. An entry that proves to be this computer remains unusable as a duplicate.

#### Doubts

I don't know how often people prepare access settings before first contact. The additional lifecycle may be
disproportionate if almost nobody does.

#### What changed

A and C strengthen the case against automatically stripping settings. I retain B because duplicate detection cannot
protect against an entirely different, legitimately accessible server answering on the new computer.

Option: B Confidence: unsure Limits: necessary

### Q3: C, first answer

#### As the user

On my old computer I added an SSH host that was offline or never connected yet, configured its credentials, tunnels, or
permissions, and exported my configuration to move to a new machine. If that entry is a real remote server, I would
expect its settings to come with it rather than vanish silently. If that entry happens to point to the machine I am
importing onto, I expect Farhelm not to connect to this machine as an SSH host or apply those old permissions,
credentials, or tunnels to it.

#### Decision

Leave this as it is: keep the settings on imported SSH host entries whose identity was never recorded, relying on
Farhelm's duplicate-host protection to stop any entry that turns out to be this machine from connecting.

#### Why

Checking the code changes the risk picture significantly. Because imports now require this machine's own host to hold
its recorded identity first, if an imported unverified SSH entry actually reaches this machine, `record_first_contact`
(and the ownership-refusal path in `manager.rs`) immediately finds this machine's local row already claiming that
identity and freezes the SSH entry as `HostState::Duplicate`. It never connects, delivers no credentials, opens no
tunnels, and runs no sessions on this machine.

Meanwhile, Farhelm deliberately allows setting credentials and tunnels on an SSH host before first contact (`hosts.rs`,
`store.rs`). Always stripping them on import (Option C) would silently lose user-configured settings for legitimate
remote hosts that were offline before export, while guessing whether a destination string names this machine is
unreliable across SSH aliases, Tailscale names, and NAT. Adding a confirmation/strip workflow (Option B) adds complexity
for a case where `Duplicate` already blocks connection to this machine.

#### What the user would still run into

Until removed, a duplicate unverified entry still displays its old permissions, credential choices, and tunnels in Hosts
(and its tunnels are counted in the import confirmation). Also, because the entry has no pinned identity, repurposing it
by editing its address to another machine, resolving the hostname to a different machine on the new network (still gated
by SSH host-key verification), or wiping this machine's local database before removing the duplicate could let that
unpinned trust apply. Stripping trust for all unverified entries with a notice in the import dialog would avoid this, at
the cost of clearing settings on legitimate offline-configured hosts.

#### Doubts

A sensible person taking a strict "never carry unpinned trust across a configuration move" stance could reasonably
prefer Option B (strip by default and say so in the import confirmation), since configuring trust on a host you have
never connected to is uncommon.

Option: A Confidence: unsure Limits: small

### Q3: C, final answer

#### As the user

On my old computer I added a remote server, configured its credentials, tunnels, or permissions while it was offline,
and exported my configuration to move to a new machine. I expect those settings to move with it rather than vanish or
require an extra approval workflow. If an unconnected entry happens to point to the machine I am importing onto, I
expect Farhelm not to connect to this machine as an SSH host or apply those settings to it.

#### Decision

Leave this as it is: keep the settings on imported SSH host entries whose identity was never recorded, relying on
Farhelm's duplicate-host protection to stop any entry that turns out to be this machine from connecting.

#### Why

All three members confirmed the key code fact: because imports require this machine's own host to hold its recorded
identity first, any imported unverified SSH entry that reaches this machine is immediately blocked on first contact as
`HostState::Duplicate` (`record_first_contact` and the ownership-refusal path in `manager.rs`). It never connects,
delivers no credentials, opens no tunnels, and runs no sessions on this machine.

Farhelm already lets users configure permissions, credential choices, and tunnels on an SSH host before first contact
(`hosts.rs`, `store.rs`). Stripping them on import discards deliberate preparation for legitimate offline servers, while
Member B's proposal to hold them inactive pending post-first-contact approval invents a new stored lifecycle, schema,
and Hosts approval UI for a rare scenario already gated by `Duplicate` (for this machine) and SSH host-key verification
(for any other machine). Keeping the existing behavior follows Principle 7 (avoid unnecessary state complexity) and
Principle 11 (sensible, not zealous, security).

#### What the user would still run into

Until removed, a duplicate unverified entry still displays its old permissions, credential choices, and tunnels in Hosts
(and its tunnels are counted in the import confirmation). Because the entry is unpinned, repurposing it by editing its
address to another machine or resolving an ambiguous hostname to a different machine on the new network (still gated by
SSH host-key verification) could apply those settings. Holding settings inactive until first-contact approval would
avoid that, at substantial complexity cost for an uncommon case.

#### Doubts

None.

#### What changed

Kept Option A and raised confidence from `unsure` to `confident`. Member B's Option B proposal clarified the real cost
of avoiding silent data loss: preserving inactive settings until first-contact review adds an entire new stored state
and approval lifecycle, which is disproportionate once `Duplicate` already blocks connecting to this machine.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I copy a file's contents from a remote host and the host's network drops. I read "Copy failed: the connection to the
helm was lost". The helm is part of the app on my own computer, so I'd wonder whether Farhelm itself is broken and look
in the wrong place. I'd want to know that the file didn't arrive whole, that the host may be gone, and that I can try
again.

#### Decision

Fix the message in a small follow-up: "Copy failed: the file couldn't be read to the end. Its host may have
disconnected. Try again."

#### Why

- The present message is false and points at the wrong machine. The maintainer has already agreed to correct such
  messages with the smallest change that makes them true.
- It's uncommon, since a copy is at most 10 MB, but the fix is simple.
- A wider audit (C) isn't needed. Of the transfers that share this code, only copying contents passes a remote host's
  data straight through. The helm finishes saves, uploads and exports itself before it answers.
- The fix should apply only to a copy cut short after it started. A real failure to reach the helm should keep its own
  words.
- It should remove the queued finding, `cut-short-copy-blames-helm`.

#### What the user would still run into

The message says the host "may" have disconnected, so a disk error on the host reads the same. Nothing fundamental
requires that. Removing it would take passing the host's own reason along after the data has started. A typical user
wouldn't be bothered, because the next step is the same.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I copy a log from a remote machine shortly before its connection drops. Farhelm says it lost its connection to the helm,
but my other sessions are still working. I start wondering whether I need to restart Farhelm.

I want to know whether I got the complete log and whether I should try again.

#### Decision

For an interrupted contents copy, say “Copy failed. Farhelm couldn't read the whole file. The host may have
disconnected. Try again.” Leave the clipboard unchanged.

#### Why

The proposed message tells me what failed, acknowledges uncertainty about the cause and gives me something useful to do.

The helm relays the file while reading it from the host. Once it has started answering, an upstream failure can appear
to the client as an interrupted response. The client currently gives that interruption the same wording as losing the
helm connection.

The client knows that it was reading a successful contents response when the interruption occurred. That is enough to
distinguish this case without changing how files travel. Preserve the underlying diagnostic for logs and keep specific
refusals, oversized files and failures before the transfer separate.

Saving a download follows a different path and can already report the host's failure. I see no reason to commission a
broader audit for this change.

#### What the user would still run into

The message cannot always identify which connection failed. The interrupted response alone doesn't contain that
information. A successful retry may also read a newer version of a changing file, as any fresh copy would.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I click to copy a file's contents from a remote host, and halfway through the remote server drops its connection.
Farhelm shows "Copy failed: the connection to the helm was lost: …". I assume Farhelm's own local backend broke or
crashed, rather than realizing the remote server disconnected and I just need to retry once it is back.

#### Decision

Fix this in a small follow-up so that when copying a file's contents is cut short partway through, Farhelm says the file
could not be read to the end, notes that the host may have disconnected, and tells you to try again.

#### Why

Telling the user the helm connection was lost when the remote host dropped is untrue and misdirects troubleshooting,
directly matching the maintainer's 2026-12-24 ruling to fix misleading messages with the smallest truthful correction.

Checking `crates/farhelm-helm/src/downloads.rs` and `crates/farhelm-helm-client/src/transfers.rs` shows
`Transfers::download_bytes` (used only by `terminal/files/copy.rs`) is the sole transfer that streams a remote host's
body after HTTP 200 headers. Saving a download finishes on the helm before answering, and configuration exports read
from the local helm itself. Because the audit is already complete, a broader transfer-layer plan (Option C) is
unnecessary. Distinguishing a body cut short after `check_status` succeeds in `download_bytes` (rather than collapsing
it into `TransferError::Lost` in `read_capped`) preserves accurate helm-disconnect errors before headers while giving a
truthful message on mid-stream drops and logging the underlying error.

#### What the user would still run into

On a mid-copy interruption, Farhelm cannot distinguish a dropped host connection from a remote I/O error after reading
began, so it says only that the host may have disconnected. Fixing that would require buffering up to 10 MB on the helm
before answering (like download saves) or adding HTTP trailers. That is avoidable, and small because the message is
honest and retrying is the right next step either way.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I'm moving to a new computer. I check the credentials box, press Export and choose a place. The export fails, but the
message is below what I can see, so the button just becomes usable again. Or I close Settings and never hear of it. I
might wipe the old machine believing I have my settings. I'd care a lot.

#### Decision

Plan a small follow-up:

- Show export progress and results in the Export card, right under its button, and scroll them into view.
- If an export failed and you haven't seen it, mark Export & import in the Settings list.
- Closing Settings by any route, including Close, Discard and Save, first shows you that failure.

#### Why

- A silent failure here can cost someone their configuration, and the maintainer calls reporting failures a basic
  principle.
- I'd extend B to plain Close, which covers someone who was on another Settings page when the export failed. Farhelm
  already does this for page saves: a failure nobody saw gets a mark in the list and is shown before Settings closes.
  Reusing that is simpler and more consistent than a new notice.
- C's window notice adds little. Closing Settings already waits for a running export, and Farhelm's rules discourage
  notices that outlive a dialog.
- Import results should likewise sit in the Import card.

#### What the user would still run into

- If I'm on another page when an export succeeds, nothing announces it. This is avoidable with a notice, but small: the
  file is where I put it, and the result is on the page.
- If the app loses its connection to its own helm mid-export, Settings closes and the result may be lost. This is
  avoidable by letting the export outlive Settings. It's small because the helm runs inside the app, so a typical user
  is unlikely to meet it.

#### Doubts

Nobody has measured how often the line is out of view at the default window size. The unseen failure on closing
justifies the work anyway.

Option: B Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I export with credentials included, look at another Settings page, close Settings and leave for the new machine. If the
export failed, I must hear about it before I go. If I'm still on the page, I expect the result beside the button I
pressed.

#### Decision

Plan a small follow-up:

- Show export progress and results inside the Export card, and import's inside the Import card. Scroll them into view.
- If an export, or the check of an import file, failed and you haven't seen it, mark Export & import in the Settings
  list.
- Closing Settings by any route, including Discard and Save, first shows you that failure.

#### Why

- A missed failure can mean moving without your settings.
- Settings already marks unseen save failures and shows them before it closes. Using the same behavior is consistent and
  hard to miss.
- A window notice adds little. Settings stays open while an export runs, so a failure can't arrive after it has closed.
  The mark covers the time in between.
- One detail matters: today a failure counts as seen once its page is drawn. A page behind the unsaved-changes question,
  or a line out of view, must not count. Otherwise Discard would still close over the failure.

#### What the user would still run into

- An export that succeeds while I'm on another page isn't announced. A notice would fix that. It's small, because the
  file is where I put it.
- If a failure stops the close, I may have to answer the unsaved-changes question again. This is avoidable by
  remembering the answer, and small because it follows only a failed export.
- If the app loses its own helm mid-export, I get only the general lost-connection notice. This is avoidable by
  reporting the export separately, and very rare.

#### Doubts

Nobody has measured how often the line is out of view at the default window size.

#### What changed

I kept B. From member B's Q6 I added failed import checks, which fit the same mechanism. I also noticed that reusing the
existing mechanism unchanged would miss the Discard case. Member B's notice would mainly announce successes, which isn't
worth a second way of reporting.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I export my configuration with credentials included, then look at another Settings page while the file is being saved. I
close Settings and leave for the new machine. Discovering there that the export failed would be a serious inconvenience.

If I stay on the export page, I expect the result beside the button I pressed. If I leave, I expect Farhelm to tell me
how it ended without pulling me away from what I'm doing.

#### Decision

Show export progress and results inside the Export card and bring them into view there. Report completion in the window
when I've moved on, and keep Settings open for an unseen failure even when I choose Save or Discard.

#### Why

The result currently appears after the unrelated Import card. Even the existing handling for a failure that stops a
close scrolls to the Import button. The placement makes an important result unnecessarily easy to miss.

Settings already remembers some unseen save failures and stops closing to reveal them. Extend that behavior to exports,
including failures arriving under the unsaved-changes question. Honor the user's Save or Discard decision independently,
so nobody has to repeat it merely to acknowledge an export failure.

A successful export should also report where the file went and repeat the warning when credentials were included. A
notice should survive closing Settings when the result was otherwise unseen.

#### What the user would still run into

An unseen failure takes one more Close or Escape after its reason appears. A notice alone could avoid that interruption,
but the extra action is confined to a failed export whose result the user hasn't seen.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I export my settings with credentials included, then check another Settings page. When I close Settings, I want to know
if the export failed before I leave for the new computer.

If it succeeded, I can find the file where I chose to save it. I don't particularly need a separate notification while
I'm busy with another setting.

#### Decision

Put each operation's progress and result inside its own card and scroll it into view. Mark unseen export failures in the
Settings list and make every route out of Settings, including Save and Discard, reveal them before closing.

#### Why

The essential requirement is that I cannot leave believing I have an export when I don't.

Settings already waits for a running export and remembers certain unseen save failures. Extending that behavior to
exports covers the ordinary routes out without introducing another notification. Ensure an error covered by the
unsaved-changes question doesn't count as seen, and that a later operation cannot erase an unseen failure.

Honor the user's decision about saving or discarding edits independently of showing the export failure.

The existing notice for a file choice made after Settings closed should remain. That is a different situation because
the export never started.

#### What the user would still run into

A successful export completed on another page won't announce itself there. A window notice could remove that limitation.
It's small because the file exists where requested, the result remains available in Settings, and failures prevent an
unnoticed close.

#### Doubts

None.

#### What changed

A and C persuaded me that I had given too much weight to completion after closing. Ordinary closing already waits for an
active export. Once unseen failures reliably stop every close, an additional window notification buys little.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I open **Settings → Export & import**, check **Include credentials** (which opens the warning banner), click **Export
configuration…**, and pick a save path. If the export fails, the button simply becomes clickable again with no visible
error because the status line sits below the separate **Import** card, out of view in a normal or short window. Worse,
if I switch to another Settings page while an export runs—or if the export fails while Settings is asking whether to
save unsaved changes—closing Settings or pressing **Discard** or **Save** closes Settings without ever showing the
failure. I could leave thinking I have a backup when no file was written.

#### Decision

Fix this in a follow-up by placing export progress and results inside the **Export** card (and import's inside the
**Import** card), scrolling export outcomes into view when they change, and treating an unseen export failure like an
unseen save failure so closing Settings—including via **Discard**, **Save**, or from another Settings page—stays open
and shows the error.

#### Why

A silently missed export failure leaves the user believing their configuration was backed up when it was not, violating
the maintainer's 2026-12-24 no-silent-failures ruling. Moving each card's status line under its own button and
auto-scrolling fixes the below-the-fold gap immediately.

Settings already has the right pattern for failures on another page: `SettingsDialog::unseen_refusal` (`R-6EQWQ`) marks
the page in the sidebar and stops Close to reveal the error. Reusing `unseen_refusal` for a failed export—and checking
it before closing on **Discard** and in `finish_loop` on **Save**—closes both the other-page and unsaved-changes failure
gaps cleanly. Option C's extra window notice is unnecessary and fights `R-V4FJX`: an export cannot finish after Settings
closes because `Transfer::holds_close()` already keeps Settings open while an export runs (and a connection reset posts
its own notice), while a failed export on another page is better handled consistently through `unseen_refusal` than a
separate window banner.

#### What the user would still run into

If an export succeeds while you are on another Settings page and you close Settings without returning to **Export &
import**, you do not see the "Exported to …" confirmation line. Posting a window notice on success would avoid that, but
it is small because the file was saved where you chose and any failure keeps Settings open to tell you.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I open **Settings → Export & import**, check **Include credentials**, click **Export configuration…**, and pick a save
path. If the export fails, the error sits below the separate **Import** card, out of view, so it looks like nothing
happened. If I switch to another Settings page while it runs—or if it fails while Settings asks whether to save unsaved
changes—closing Settings via Close, **Discard**, or **Save** closes Settings without showing the failure, leaving me
thinking my backup succeeded.

#### Decision

Plan a small follow-up to place export progress and results inside the **Export** card (and import's inside the
**Import** card), scroll export outcomes into view when they change, and mark **Export & import** on an unseen export
failure so closing Settings by any route—Close, **Discard**, or **Save**—stays open and shows the error first.

#### Why

Moving each status line under its own button and auto-scrolling fixes the below-the-fold gap directly. Reusing
`SettingsDialog::unseen_refusal` (`R-6EQWQ`) for a failed export—and checking it before closing on **Discard** and in
`finish_loop` on **Save**—guarantees no failed export can be missed regardless of which Settings page is open or how
Settings is closed, while honoring the user's Save or Discard choice.

Member B's extra window notice (Option C) is unnecessary. An export cannot finish after Settings closes because
`Transfer::holds_close()` already keeps Settings open until it settles (and a helm disconnect posts its own notice). For
failures while on another Settings page, `unseen_refusal` already ensures the user sees the error without duplicating it
into a window banner. For a _successful_ export on another page, popping up a dismissible banner over the terminal after
closing Settings is noisy, inconsistent with every other Settings action, and conflicts with `R-V4FJX`.

#### What the user would still run into

If an export succeeds while you are on another Settings page and you close Settings without returning, you do not see
the "Exported to …" confirmation line. A window notice on success would avoid that, but it is small because the file was
written where you chose, you already saw the credentials warning before exporting, and any failure keeps Settings open.

#### Doubts

None.

#### What changed

Kept Option B and aligned with Member A's clear framing that `unseen_refusal` covers Close, Discard, and Save alike.
Member B's argument for an additional window notice (Option C) didn't persuade me because Settings already waits for
running exports on close, `unseen_refusal` prevents missing any failure, and a post-close window banner for successful
exports adds noise and conflicts with `R-V4FJX`.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I export on one computer and import on another. The import question comes up over the right page, a refusal tells me
why, and choosing a file too late gives me a notice. Beyond the earlier questions, I can't think of an ordinary step
where I'd be stuck or misled by what landed.

#### Decision

Nothing else needs to happen beyond Q1–Q5.

#### Why

I went through the report's remaining items:

- **Possible temporary data when reading an older file:** already in the review queue as
  `bundle-read-spills-to-shared-temp-dir`. No current case is known to cause it.
- **This computer listed twice after an import:** also queued, as `import-lists-this-machine-twice`.
- **The docs page missing the new refusal:** a note for the next docs refresh exists.
- **Thin tests:** the one that matters is whether Quit really runs the cleanup, and it belongs with Q1. Related tests
  cover the others.
- **Mac behavior not tried:** the late-choice notice is right whether or not macOS keeps the file window open.

#### What the user would still run into

- After Take over, I have to choose the import file again, because the open question doesn't update. This is avoidable
  by refreshing the question. It's small: it happens at most once per machine, and the question says what to do.
- In a very rare order of clicks, Settings may ask about a change that was just saved. This is avoidable by checking
  again when the save ends. It's small because nothing is lost.

#### Doubts

I read the code and the report but ran nothing. A short try on a Mac, quitting during an export and closing Settings
with the save window open, would be worthwhile when someone has one at hand.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I export on one computer and import on another. The question, any refusal and late choices are all shown where I can see
them. Beyond the earlier questions, I can't think of an ordinary step where what landed would leave me stuck or misled.

#### Decision

Nothing else needs to happen beyond Q1–Q5.

#### Why

I weighed member B's three additions:

- **Failed import checks when I switch pages:** a fair point, and now part of my Q5 answer. It doesn't need separate
  work.
- **Showing which imported hosts are this computer:** worth having, but it is older than this plan and already queued as
  `import-lists-this-machine-twice`. It raises its own questions, such as what happens to templates that name that host,
  so it should go through ordinary triage.
- **More tests:** the import refusal is tested for a changed identity, and the duplicate case uses the same check. Those
  tests can be added when someone next works there.

The other leftovers are also covered. The possible temporary data when reading an older file is queued, and the docs
page has its note.

#### What the user would still run into

- If I click elsewhere while a file is being checked, the import is cancelled and only the Export & import page says so.
  This is avoidable with a notice. It's small, because the check is brief and I'd see that no question appeared.
- After Take over, I have to choose the file again. This is avoidable by refreshing the question, and it's small because
  it happens about once per machine.
- In a very rare order of clicks, Settings may ask about a change that was just saved. This is avoidable with more
  tracking, and nothing is lost.

#### Doubts

Nothing here was tried on a Mac. The new notices are right either way.

#### What changed

My answer didn't. Member B's first point improved my Q5 answer, and the other two are either already tracked or too
small for a follow-up of their own.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I choose a configuration file and switch to another Settings page while Farhelm checks it. No import question appears.
If I close Settings, I can miss that Farhelm cancelled the import or couldn't read the file.

I also want to know before replacing my settings if one of the imported remote hosts is actually the computer I'm
sitting at and will lose its access settings.

#### Decision

Extend the outcome handling in Q5 to interrupted or failed import checks. Tell me which imported hosts Farhelm
recognizes as this computer and what it will clear, both before replacement and in the result.

#### Why

The first problem is the same visibility gap in the other direction. Moving on correctly prevents a late question from
taking focus, but the cancellation or inspection failure is recorded only on the transfer page. A window notice can
explain what happened without interrupting the user's next action.

The second is already recorded in `import-lists-this-machine-twice`. Farhelm knows which entries match, yet counts them
as ordinary imported hosts. Use that knowledge alongside Q3's warnings. Automatically deleting or redirecting the
entries would raise separate questions about templates and other references.

Add the missing actual import refusal check for a duplicate local identity and the file-choice check during an active
leftover deletion. Existing tests already cover applying an identified collision and clearing its trust. Q1 covers real
quit verification. The documentation update already has a note.

#### What the user would still run into

Moving on during inspection still requires choosing the file again. Retaining a reviewable result could save that step,
but inspection normally finishes before another action intervenes. The reported repeated close question also requires
several overlapping actions and loses no work.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I choose a configuration file, then switch Settings pages while Farhelm checks it. The import question never appears. If
the file was unreadable, I can close Settings without discovering why nothing happened.

I'd want to know that the check failed or that Farhelm cancelled the import because I moved on. I wouldn't want the
question suddenly interrupting my new work.

#### Decision

Extend Q5's visibility follow-up to failed import checks and imports cancelled because the user moved on. Leave the
already queued findings to ordinary triage and commission no additional standalone testing project.

#### Why

The import check explicitly suppresses its question after further input, appropriately protecting focus. But its
cancellation or failure is recorded only on the transfer page. A user who has switched pages can miss it completely.

This is closely related to Q5 and inexpensive to address together. Mark failed checks for the same treatment as unseen
export failures. For an unattended cancellation, leave a visible indication on the Settings page list and explain it on
return. An explicit request to close during inspection should still close without another interruption.

#### What the user would still run into

Moving on during inspection still requires selecting the file again. Retaining a reviewable inspection would avoid that,
but the interruption requires acting during a brief check.

The reported repeated close question also remains possible. Rechecking the drafts after the save completes would avoid
it, but the sequence requires several overlapping actions and loses no work.

#### Doubts

None.

#### What changed

I withdraw my separate recommendations about duplicate-host wording and the two narrower tests. The wording is already
queued, and adjacent tests exercise the important safeguards. Neither addresses the remaining unseen inspection outcome,
which is why I retain B.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

After everything that landed for safer settings export and import, file choices bring **Export & import** back into
view, late save or open windows post a clear notice if Settings closed, refusal reasons stay visible above the dialog
buttons, transfer errors show real causes without internal addresses, and imports wait until this machine's host is
identified. Aside from the specific gaps already raised in Q1–Q5, ordinary exporting, importing, and interrupting
Settings work cleanly without losing my data.

#### Decision

Nothing else needs to happen beyond Q1–Q5.

#### Why

All ten triaged findings in `config-transfer-is-safe` are settled, the landing fix preventing **Discard** from closing
Settings over an active export is in place, and the Settings documentation note is already queued in
`website/docs-notes.d/import-needs-this-machine-known.md`.

Checking the remaining items in the report confirms none warrants a separate fix:

- **Re-asking on a mid-save Close after choosing an import file:** requires closing Settings during a save, picking an
  import file from a modeless panel, and pressing Close again before that save finishes; nothing is lost and the extra
  state tracking in `editing.rs` isn't worth the complexity.
- **A save error arriving during the brief file inspection:** returning to **Export & import** honors "your last choice
  wins," the error stays on its own page, and an accepted import replaces settings anyway.
- **Three narrower tests:** each code path is already exercised by sibling tests (`outdated_local_identity` is tested
  end-to-end on `import` in the adjacent mismatch test; `on_quit` is a 10-line callback; `leftover_delete_active` is
  tested directly).
- **Queued plans and outdated references in open findings:** already tracked by the landing monitor or harmless metadata
  drift.
- **No Mac run:** none of the eight PRs added macOS-specific code.

#### What the user would still run into

In a narrow race (closing Settings mid-save, choosing an import file to cancel the close, and pressing Close again
before the save finishes), Settings can ask once more about a change. Likewise, a background Settings save failing
during the brief inspection of an import file leaves its error on the other page until you go back. Both are avoidable
with extra cross-page coordination, and small because neither loses work or hides a lasting failure.

#### Doubts

Modeless file panels outliving Settings on macOS were inferred from code rather than observed on a Mac, though the added
notices are safe either way.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

With Q1–Q5 addressed, exporting and importing settings work reliably: file choices bring **Export & import** into view,
late file windows post a clear notice if Settings closed, refusal reasons stay above the dialog buttons, transfer errors
report real causes without internal addresses, and imports wait until this machine is identified. Beyond Q1–Q5, nothing
in what landed leaves me stuck or misled.

#### Decision

Nothing else needs to happen beyond Q1–Q5.

#### Why

All ten triaged findings in `config-transfer-is-safe` are settled, the landing fix for **Discard** during an active
export is in place, and the docs update note is filed in `website/docs-notes.d/`.

Member B's three proposed additions do not warrant reopening this landed plan:

- **Interrupted or failed import checks after switching Settings pages:** Unlike an export (which starts writing
  immediately after choosing a path, so a silent failure misleads you into thinking your backup succeeded), an import
  always opens a confirmation dialog before changing anything. Moving away cancels opening that dialog (`R-51X61`), so
  the user never confirms an import and cannot be misled into thinking one happened; the explanation remains on **Export
  & import**.
- **Listing this machine twice (`import-lists-this-machine-twice`):** Already tracked in `review_feedback_queue/`
  alongside `bundle-read-spills-to-shared-temp-dir` and belongs in ordinary triage rather than being pulled into this
  plan's wrap-up.
- **Two extra tests:** Both paths share helpers already tested by sibling tests (`outdated_local_identity` is tested
  end-to-end on `import` in the adjacent mismatch test and will be tested again in Q2; `leftover_delete_active` is
  tested directly), while Q1 covers verifying quit-path cleanup.

#### What the user would still run into

Moving to another Settings page during a brief import file check leaves the "Import cancelled" or read-error line on
**Export & import** without a window notice (avoidable, small because no import dialog was confirmed so nothing
changed). The narrow mid-save re-ask race and the save-error-during-inspection edge case remain avoidable and small
because neither loses data.

#### Doubts

Modeless file panels outliving Settings on macOS remain inferred from code rather than observed on a Mac, though the
notices are safe either way.

#### What changed

Kept Option A. Member B's additions didn't change my mind: `import-lists-this-machine-twice` is already queued for
ordinary triage, an import check abandoned by moving away never risks making the user think an import succeeded (unlike
a silent export failure), and the remaining test notes cover code already exercised by sibling tests or covered by Q1
and Q2.

Option: A Confidence: confident Limits: small
