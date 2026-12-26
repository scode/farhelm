# Follow-ups after making host updates land safely

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of host-updates-land-safely
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes made installing, updating, and removing Farhelm on remote hosts safer: downloads happen before SSH
sign-in and final checks, progress clearly shows when Farhelm is downloading, updating a host whose Farhelm background
service is stopped refuses to overwrite a newer installed version, automatic updates pause after a failed uninstall,
updates verify the new version is actually running, errors stop mislabeling Farhelm's own messages as remote host
output, and Mac manual-removal documentation now includes restarting the Mac before deleting the app. Seven follow-up
questions went to the product council after reviewing what landed:

1. **Refusing to downgrade a stopped host during Setup:** Updating a host whose Farhelm service is stopped now checks
   the version of Farhelm already installed there and refuses to overwrite a newer version with an older one. However,
   running Setup on a host whose service is stopped—whether adding the host for the first time or rerunning a failed
   setup—skips that check, so it can still install an older Farhelm over a newer installation or replace the program on
   a stopped host managed by another computer's Farhelm. Should Setup stay as it is, run the same installed-version
   downgrade check as Update, or check both the installed version and whether another computer's Farhelm owns the
   stopped host?
2. **Mac restart step in the two manual-removal error messages:** The install documentation now tells Mac users to
   restart their Mac before moving the Farhelm app to the Trash during manual removal so an old background service is
   not left running. Two error messages that print step-by-step manual removal instructions on a Mac—when an
   installation is too old to update, and when Farhelm's command-line uninstaller cannot safely confirm that no other
   Farhelm process is using its files—still omit that restart step. Should those two messages stay as they are, be
   updated directly to include the Mac restart step, or share centralized manual-removal guidance?
3. **Keeping raw remote SSH error text out of automatic-update local logs:** When an automatic host update fails during
   its pre-update checks before installing, Farhelm can write raw error text printed by SSH or the remote host into
   Farhelm's local log, and the recent work added one more remote version check during those checks. No way was found
   for an SSH sign-in password or verification code to reach that log, though Farhelm aims to keep arbitrary host and
   SSH-script output out of local logs. Should automatic-update failure logging stay as it is, or drop raw SSH and host
   error text and log only safe failure categories and which step failed?
4. **Handling remote host shell startup output cleanly:** When a remote host's shell startup files print a greeting or
   other text on non-interactive SSH commands, adding or updating that host fails without advising you to silence
   startup output, displays Farhelm's own internal control text as if the host printed it, and can falsely report that
   the host's operating system is unsupported. Should this stay as it is, fail with clear advice (without showing
   Farhelm's internal control text or misreporting the operating system), or ignore ordinary shell startup banners
   across setup, updates, container-runtime checks (such as Podman), and ongoing session connections while giving clear
   advice only when output still breaks communication?
5. **Clearing the failed-uninstall pause on Adopt or when Setup finds Farhelm running:** After an uninstall fails,
   Farhelm pauses automatic updates for that host until you run Update manually or restart Farhelm. That pause also
   stays in place if you later choose **Adopt** (to accept a replacement machine at the same address) or if Setup runs
   and finds Farhelm already running on the host. Should automatic updates stay paused until a manual Update or app
   restart, clear the pause when you choose Adopt (keeping it if Farhelm is merely found running), or clear the pause in
   both cases?
6. **Making Adopt appear right away when Update discovers an identity change:** When you start an Update on a host whose
   machine was replaced, Update refuses and advises fixing the destination or choosing **Adopt**. If Update discovers
   the identity change before Farhelm's background host connection notices it, **Adopt** is not yet in the host's
   menu—it can take up to about 45 seconds (or indefinitely if an old connection stayed alive) unless you click
   **Retry**. Should this timing gap stay as it is, trigger an immediate host-connection refresh so Adopt appears right
   away, or mention clicking Retry in the refusal message?
7. **Anything else needed now that these host-update changes have landed:** Considering everything that landed beyond
   items 1–6 (excluding items already fixed or already scheduled), does anything else need a fix or follow-up?

## As the user

1. My server or Mac already has a newer Farhelm installed from another computer, and its background service is stopped
   (for instance after a reboot). From a computer running an older Farhelm, I add that host or rerun a failed setup.
   Because Update protects me from downgrades, I expect Setup to do the same. Instead, Setup quietly installs the older
   version over the newer one, which then cannot open the newer data and leaves the host broken until I reinstall the
   newer Farhelm by hand.
2. On my Mac, Farhelm refuses to update an old installation or the command-line uninstaller cannot proceed, and prints
   step-by-step manual removal instructions right in the error message. I follow every step it gives me—quitting Farhelm
   and deleting the app and its command-line shortcuts—without looking up online documentation. Nothing tells me that
   Farhelm's background service keeps running after I quit the app, so the old service stays alive when I reinstall.
3. Automatic host updates run in the background without my asking. If one fails, I want the log to tell me which host
   and step failed and why, but if I later share Farhelm's local log in a bug report, I do not expect it to contain
   arbitrary text printed by my host or custom SSH scripts. When I want the full SSH error, I expect to see it in the
   app by checking the Hosts panel or running Update myself.
4. My remote server prints a welcome line from a shell startup file, and plain `ssh` works fine in my terminal—and on a
   shared or managed server I may not even be able to turn that banner off. When I try to add, update, check container
   support on, or connect sessions to the server in Farhelm, it fails with a cryptic message showing Farhelm's own
   internal control text or falsely claims my Linux or Mac server is unsupported. I waste time chasing the wrong problem
   or give up on the host.
5. I try to uninstall Farhelm from a server before wiping and rebuilding it, and the uninstall fails partway, so Farhelm
   pauses automatic updates there. Rather than fighting the old machine, I rebuild a new machine at the same address and
   choose **Adopt** to accept the replacement. I expect automatic updates to work normally on the new machine rather
   than staying paused because of an uninstall that failed on the machine I replaced. (By contrast, merely seeing the
   old installation still running does not mean I changed my mind about uninstalling it.)
6. I rebuild a server, return to Farhelm, and click **Update**. Update refuses because the machine identity changed and
   tells me to fix the destination or choose **Adopt**. I open the host's menu immediately to click **Adopt**, and it is
   not there. I assume I misread the message or that Farhelm is broken; waiting 45 seconds or guessing to click
   **Retry** would not occur to me.
7. I click **Uninstall** on a remote host and switch back to my sessions while it runs, with the Hosts panel closed. The
   sidebar shows "Uninstalling", then the uninstall fails—and "Uninstalling" simply disappears with no warning on the
   host and no notice. I assume Farhelm was removed, when it is still on the server with automatic updates quietly
   paused. Separately, if I later restart Farhelm (for example to finish updating the local app), Farhelm forgets that
   failed uninstall, so an automatic update can run again if the old service is still running.

## Decision

1. **Refusing to downgrade a stopped host during Setup — confident:** Give Setup—both adding a host for the first time
   (**Add host**) and rerunning a failed setup—the same installed-version downgrade check on a stopped host that Update
   now performs. If a host whose Farhelm service is stopped already has a newer Farhelm installed, Setup changes
   nothing, names both versions, and tells you to update Farhelm on this computer first. Keep stopped-host ownership
   checks out of Setup, matching Update. Checking ownership while the host's service is stopped was turned down because
   a stopped host cannot report which computer's Farhelm owns it without adding a new inspection mechanism that older
   installations lack, and refusing to start or repair a stopped host until you take it over could leave you
   stuck—whereas once started, the host's own ownership check still protects your data and offers **Take over** (to
   claim a host managed by another computer's Farhelm).
   - _Limits:_ A stopped host whose installed version cannot be read still proceeds with Setup (necessary so Setup can
     install on an empty host or repair a broken installation). A stopped host owned by another computer's Farhelm at
     the same or an older version can still have its software replaced and started before refusing this computer and
     offering Take over (avoidable only by adding a way to inspect ownership on stopped hosts across older and newer
     versions; small because it requires two computers sharing a stopped host and preserves existing sessions and
     ownership).
2. **Mac restart step in the two manual-removal error messages — confident:** Update both Mac manual-removal error
   messages (when an installation is too old to update, and when the command-line uninstaller cannot safely proceed) to
   explain that Farhelm's background service keeps running after you quit the app and tell Mac users to restart their
   Mac—with reopening windows turned off, and without reopening Farhelm until removal is finished—before moving the app
   to the Trash. Keep that short Mac restart sentence identical across both messages so they stay in sync, while keeping
   the rest of each message tailored to its own situation (in the "too old" message, keep the restart step in its
   manual-removal fallback section rather than for users whose ordinary uninstall works). Centralizing the entire
   manual-removal procedure was turned down because the two refusals handle different situations and list different
   steps and files.
   - _Limits:_ Manually removing Farhelm on a Mac still asks for a full restart, which interrupts other work (avoidable
     only by building a reliable way to identify and stop the right background service even when Farhelm's own tools
     cannot run; small because both manual-removal fallbacks are rare). Whether a fresh Mac reinstall actually connects
     to a moved-to-Trash background service has not been confirmed on real macOS, though restarting is harmless either
     way.
3. **Keeping raw remote SSH error text out of automatic-update local logs — confident:** Stop writing raw error text
   printed by SSH or the remote host into Farhelm's local log when an automatic host update fails during its pre-update
   checks. Log only safe details—which host, which step failed, and a safe failure category such as a timeout or exit
   status—while keeping full error details visible in the app when you run Update yourself or check the host in the
   Hosts panel. Keeping raw SSH error text whenever no SSH sign-in prompt occurred was turned down because custom SSH
   scripts and proxies can still print private text without any sign-in prompt, and having two separate logging rules is
   easy to get wrong.
   - _Limits:_ If an automatic update fails briefly in the background and later succeeds when you run Update manually,
     Farhelm's local log records which host, step, and safe failure category failed, but not the raw text SSH or the
     host printed (necessary because untrusted remote output cannot be both kept out of local logs and saved in them;
     small because most users need the failed step and remedy and can inspect live details in the app).
4. **Handling remote host shell startup output cleanly — confident:** Make Farhelm ignore ordinary text printed by a
   remote host's shell startup files across host setup, updates, container-runtime checks, and ongoing session
   connections so servers with ordinary welcome banners work instead of failing. When startup output still gets in the
   way, strip Farhelm's own internal control text from the error, never misreport a supported operating system as
   unsupported, quote a short excerpt of what the host printed, and advise silencing startup output for non-interactive
   SSH commands. (If ignoring banners on ongoing session connections proves unexpectedly involved, ship the clearer
   error messages first rather than holding everything back.) Only improving the error message without ignoring ordinary
   banners was turned down because users expect Farhelm to work where plain `ssh` works, and on shared or managed
   servers users may not be able to edit the banner themselves.
   - _Limits:_ Shell startup files that print more than a short banner (past a fixed limit), exit early, wait for input,
     launch another program, or keep writing after Farhelm's command begins will still fail (necessary because Farhelm's
     command either never runs or its data arrives mixed with other text; the improved message explains why without
     showing Farhelm's internal control text).
5. **Clearing the failed-uninstall pause on Adopt or when Setup finds Farhelm running — tentative:** Recommendation (two
   of three council members): clear the failed-uninstall pause on automatic updates when you choose **Adopt** for a
   replacement machine, while keeping the pause in place if Farhelm merely discovers the old installation is still
   running. The council also found that after a failed Uninstall, the host menu offers Uninstall and Update rather than
   rerunning Setup, and Add host refuses an already listed address, so the Setup case cannot normally be reached from
   the app at all—and all three council members turned down clearing the pause on merely finding Farhelm running,
   because a running service is not evidence that you changed your mind about removing it. One council member recommends
   leaving this as it is, arguing that a failed uninstall followed by adopting a replacement machine that is already
   running an older version of Farhelm than this computer—all before Farhelm restarts—is too rare to justify a change
   when one click on Update or restarting Farhelm already clears the pause.
   - _Limits:_ If you change your mind about uninstalling the same host (or choose Take over on the same host after
     another computer's Farhelm claimed it), you still need one explicit Update or an app restart to resume automatic
     updates (intentional for the same host so automatic updates do not undo a failed removal; avoidable for Take over,
     small because it needs both a failed uninstall and an ownership change). Under the dissenting option, an adopted
     replacement machine that is already running an older version of Farhelm also waits for one manual Update or an app
     restart (avoidable by clearing the pause on Adopt; small according to the dissenting member).
6. **Making Adopt appear right away when Update discovers an identity change — confident:** When an Update you started
   refuses because the host's identity changed, immediately refresh Farhelm's host connection state so **Adopt** appears
   in the host's menu right away without waiting or finding **Retry**. (One council member also noted, as a matching
   improvement to consider alongside this fix, doing the same immediate refresh when Update or Setup discovers another
   computer's Farhelm owns the host and advises **Take over**.) Apply this only to user-started Updates so background
   automatic updates do not disturb a working connection, and keep the safeguard that Adopt confirms the replacement
   identity through the host connection itself. Leaving the delay or telling you to click Retry was turned down because
   Farhelm should not name a button that is missing from the menu when it can refresh the connection itself; enabling
   Adopt directly from Update's check without refreshing the host connection was turned down because Update opens a
   fresh SSH connection while your existing session connection may still be talking to the old machine (for instance
   after DNS or the IP address moved), so the two connections can genuinely reach different machines.
   - _Limits:_ Adopt still takes a brief network round trip to appear and may ask for SSH sign-in again, or stay
     unavailable if the host goes offline or if its address now reaches a different machine already listed as another
     host in Farhelm (necessary so Farhelm confirms the replacement machine before offering Adopt). If a live connection
     to the old machine was still open after the address moved, refreshing can disconnect that stale link so the host
     reflects the new machine (avoidable only by checking without disconnecting; small because you asked to update that
     host and its address now leads elsewhere).
7. **Anything else needed now that these host-update changes have landed — tentative:** All three council members agree
   that a failed uninstall should be surfaced outside the Hosts panel—with a visible warning or notice leading back to
   the host—so "Uninstalling" never vanishes silently when Hosts is closed; two of the three recommend scheduling that
   fix as a follow-up from this work, while the third notes it is already tracked separately. The substantive split is
   on whether to also save the failed-uninstall pause across app restarts: two of three council members decline saving
   it, while one council member recommends saving it alongside surfacing the failure (though unsure whether the added
   storage is worth it given the narrow circumstances in which automatic updates resume). The majority turned down
   saving the pause across restarts because a hidden pause surviving restarts without a visible "unfinished uninstall"
   status on the host would silently block automatic updates with no explanation, automatic updates only touch a host
   whose service is still running and connected (so an uninstall that already stopped the service cannot be undone after
   a restart), and showing failures immediately lets you finish or retry Uninstall right away. All three council members
   agree nothing else needs follow-up: leave three website documentation pages that do not yet mention the Mac restart
   step for the next documentation update, leave the generic timeout wording when a stopped host's version check hangs
   to a separate fix for all remote-command timeouts, and do not add code to detect a moved-to-Trash Mac background
   service without evidence from real macOS testing.
   - _Limits:_ Restarting Farhelm (for example to finish a local update) still forgets an earlier failed uninstall, so
     if an uninstall failed early before stopping the remote service, an automatic update can later run on that host
     (avoidable by saving and displaying an unfinished-uninstall status across restarts; two members judge this small
     once failures are surfaced immediately, while the third considers preserving removal intent worth weighing). If a
     stopped host's version check hangs for 30 seconds during Update, the error says a host command timed out without
     naming the version check (avoidable, already tracked separately for remote-command timeouts; small because it is
     rare and stops safely). Three website documentation pages do not yet mention the Mac restart step until the next
     documentation update (avoidable by editing them now; small and already scheduled for the next update).

## Why

1. Brand-new **Add host** and failed-Setup reruns share the same `Absent` paths in
   `crates/farhelm-helm/src/provisioning/service.rs` (`probe_owned` and `revalidate`), and `silent_downgrade_refusal`
   already exists for Update (`#6203`). Reusing it in both places is tiny and closes an identical downgrade trap where
   installing an older Farhelm over a newer database leaves the host unusable until repaired by hand. By contrast, host
   ownership lives in the supervisor's SQLite database (`StoredHelmOwner`), so checking it on a stopped host (Option C)
   would need a new remote query that older hosts lack, and refusing to start a stopped host until Take over could
   strand users since Take over requires a running supervisor—the exact tradeoff already accepted for Update (`R-V0PFN`,
   `R-QPEP8`).
2. Both refusal sites—`crates/farhelm-supervisor/src/installation/install.rs` and
   `crates/farhelm/src/uninstall/locks.rs`—are already in the same dependency chain (`locks.rs` imports
   `farhelm_supervisor::installation`). Sharing just the short Mac restart sentence there keeps both messages aligned if
   real macOS testing later yields a better remedy, without forcing two distinct messages into one awkward template
   (`install.rs` has dynamic paths, still recommends `farhelm uninstall` first, and must preserve
   `"uninstall is unavailable"` for `scripts/test-install-sh.sh`, while `locks.rs` runs inside `farhelm uninstall`
   itself).
3. `crates/farhelm-helm/src/provisioning/automatic.rs` (`refused`) currently logs `%error` straight from
   `BackendFailure::rendered()`, which embeds raw `host stderr`. Even though no path was found for typed sign-in answers
   to reach this log line, custom SSH wrappers and `ProxyCommand` scripts can emit private text, and `R-H3RQE` and
   `R-9AFPY` keep SSH/host output out of automatic-update logs. Because `BackendFailure` already separates Farhelm's
   step context and status from host stderr, logging only the safe summary is a small fix while manual Update and Hosts
   keep the full error visible locally in the app.
4. OpenSSH runs the remote login shell's startup files _before_ Farhelm's command. Because Farhelm constructs the remote
   command itself in `command_status.rs` (`Tag::wrap`) and `transport.rs` (`SystemTransport::open`), printing a unique
   per-invocation stdout start marker right before the real command (or `exec farhelm internal stdio`) and skipping a
   bounded amount of leading stdout up to that marker isolates ordinary banners with zero change to the binary
   `FrameReader` wire protocol, preserving compatibility with older supervisors and existing exit codes (such as status
   2 and status 75). Doing this across provisioning, container checks, and live connections settles three queued
   findings together (`host-setup-probe-hides-hello-error`, `startup-file-output-gives-protocol-error`, and
   `shell-greeting-reported-as-not-linux`), while ensuring a missing marker fails safely without showing
   `REMOTE_PROBE_MARKER` or misreporting the OS.
5. After a failed `Uninstall`, an ordinary SSH host offers Uninstall and Update—not Re-run setup—and Add host refuses an
   already listed address, so the Setup-discovery path (`resolve_failed_add_discovery`) is unreachable from the GUI and
   finding the old supervisor still running is weak evidence of intent to resume updates (making `R-39HEM` apply to an
   actual installation, not passive discovery). On **Adopt**, however, `hosts.rs` (`adopt_host`) already clears the old
   machine's cached sessions, container checks, and templates; clearing the old machine's failed `Uninstall` entry in
   `ProvisioningService` (`self.runs`, checked by `yields_to_user`) takes roughly ten lines so the replacement machine
   does not inherit stale state. Member A noted that local upgrades require restarting Farhelm (which clears the
   in-memory pause anyway), so the bug only affects an adopted machine that is already behind before the next restart.
6. `REPROBE_INTERVAL` (45 seconds in `manager.rs`) only applies to certain disconnected hosts; if a live connection to
   the old machine stays open after DNS or the address moves, Adopt never appears without clicking Retry. Because
   `ProvisioningService` already holds `self.manager` (`ConnectionManager`), triggering a fresh connection check (such
   as `retry_for_provisioning`) when a user-started `plan_update_owned` or `revalidate` observes a changed identity—or
   another owner (`ProbeObservation::OwnedSupervisor`, which has the same timing gap for Take over)—fixes the root cause
   in a small change while keeping Adopt anchored to the host connection's own observed identity.
7. `HostWarning` deliberately skips `Uninstall`, and `hosts/uninstall.rs` (`follow`) withdraws its pending notice on
   failure without showing anything, leaving the error visible only inside Hosts
   (`review_feedback_queue/failed-uninstall-reported-only-in-hosts.md`, updated by `#6205`). Surfacing failed uninstalls
   outside Hosts closes a real silent failure tied directly to this plan. By contrast, persisting the failed-uninstall
   pause across restarts would require a database schema change and visible "unfinished uninstall" host UI so automatic
   updates are not silently disabled forever; moreover, automatic updates only touch a host whose supervisor is still
   running and connected, so the restart window only applies when uninstall failed early before stopping the remote
   service, a gap the maintainer already permitted. The remaining leftovers are already tracked
   (`website/docs-notes.d/mac-manual-removal-needs-restart.md` for the three docs pages,
   `failed-host-upload-names-local-file.md` for `run_shell` timeout wording) or depend on unverified macOS behavior.

## Where the members differed

- **Q1 (chair correction on script comparison):** In round 1, Member A picked `other` while Members B and C picked
  Option B, so the script reported `majority`. The chair corrected Q1 to `confident` (settled in round 1) because all
  three members unanimously and confidently proposed the exact same behavior: give Setup—both fresh **Add host** and
  rerunning a failed setup—the same stopped-host installed-version downgrade refusal that Update now performs, while
  leaving stopped-host owner checks out to match Update.
- **Q2 (chair correction on script comparison):** In round 1, A and B chose Option B (update both messages directly,
  with B noting sharing a short restart sentence is reasonable) while C chose Option C (share the Mac restart wording in
  `farhelm_supervisor::installation`). In round 2, A kept Option B and C moved from Option C to Option B—both endorsing
  sharing just the one short Mac restart sentence while keeping the rest of each message tailored—while B moved from
  Option B to Option C for the exact same design (sharing the single restart sentence while keeping the two procedures
  distinct). Because the script compares option letters only, it reported `majority`; the chair corrected Q2 to
  `confident` because all three converged unanimously and confidently on the exact same decision.
- **Q3:** Agreed from the start in round 1: all three members confidently chose Option B to keep raw SSH and remote host
  error text out of automatic-update local logs.
- **Q4:** In round 1, A and B chose Option C (ignore ordinary startup banners across setup, update, and live
  connections) while C chose Option B (detect startup output and give clear advice), believing live connections would
  need a breaking change to `farhelm internal stdio`'s binary wire protocol. In round 2, after A and B noted that
  Farhelm builds the remote SSH command itself, C verified `Tag::wrap` and `SystemTransport::open` and moved confidently
  to Option C: printing a per-invocation start marker before the real command avoids changing the wire protocol and
  works on older supervisors too. Result: unanimous confident decision for Option C.
- **Q5:** In round 1, A chose Option A (leave paused), B chose Option B (clear on Adopt only), and C chose Option C
  (clear on both Adopt and Setup discovering Farhelm running). In round 2, C moved confidently to Option B after A and B
  showed that Setup rerun is not offered after a failed Uninstall and finding the old service running is not user intent
  to undo removal. A held confidently to Option A—arguing that local upgrades restart Farhelm and clear the pause
  anyway, so the bug only affects an adopted replacement that is already behind before the next restart and needs only
  one click on Update. Result: 2–1 tentative for Option B.
- **Q6:** Agreed from the start in round 1: all three members confidently chose Option B to refresh Farhelm's host
  connection immediately when a user-started Update refuses due to an identity mismatch (with C also noting the matching
  refresh when Update or Setup discovers another owner and advises Take over).
- **Q7:** In round 1, A and C chose Option A (nothing else beyond Q1–Q6) while B chose Option B (surface failed
  uninstalls outside Hosts, persist the failed-uninstall pause across restarts, update website docs, and name the
  version check on timeout). In round 2, B dropped the website docs and timeout items as already tracked and became
  unsure about persisting the pause across restarts; C moved confidently to Option B specifically to surface failed
  uninstalls outside Hosts (declining restart persistence as a hidden silent flag); A held confidently to Option A
  (agreeing that surfacing failed uninstalls is real and worth fixing via the existing queued finding rather than a new
  follow-up from this plan, and declining restart persistence because automatic updates only touch a host whose service
  is still running). Result: 2–1 tentative for Option B (surfacing failed uninstalls outside Hosts, while 2–1 decline
  persisting the pause across restarts and all three leave docs and timeout wording to existing tracking).

## Members' answers

### Q1: A, first answer

#### As the user

My server or Mac was set up from another computer with a newer Farhelm, and Farhelm isn't running there, perhaps after a
reboot. I add it here, or run a failed setup again. I expect this computer not to replace the newer version with an
older one. If it did, the host might stay unusable, because the old version refuses the newer one's data. I couldn't
foresee that, and I would care.

#### Decision

Every setup, both the first **Add host** and a rerun, checks the version installed on a stopped host, as Update now
does. If that version is newer, Farhelm changes nothing, names both versions and tells me to update Farhelm on this
computer.

#### Why

The question is too narrow. First-time Add uses the same path as a rerun and also skips the check. Adding a machine
already used from another computer is the more ordinary case. The check already exists for Update and has to run at
planning and again at confirmation, so this is cheap. Protecting Update but not Add would make no sense to a user.

I wouldn't add the owner check from C. The rules now accept that gap for Setup as well as Update, because a stopped host
can't say who manages it.

#### What the user would still run into

- **Another Farhelm's stopped host can still get the same or a newer version installed.** Once it runs, it should refuse
  this computer and offer Take over. Removing this limit means reading the owner from the stopped host's files. It needs
  two computers sharing a stopped host, and I found no lost sessions, so a typical user wouldn't meet it.
- **An unreadable version doesn't stop setup.** This is necessary, because setup also repairs broken installations.

#### Doubts

I read the code but didn't run it. I didn't trace what happens after installing on a host with another owner.

Option: other Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I tried to add a server and setup failed. I got Farhelm working there from another computer, but the server has since
restarted. Back on my original computer, I choose Re-run. I expect it to finish setting up the server. I would be
surprised if that put back an older version that couldn't open my sessions.

#### Decision

Give Setup the same protection against downgrades as Update, including when adding a host afresh. Keep the existing
ownership rules for both.

#### Why

Removing the failed entry and adding it again should be just as safe as choosing Re-run. Both paths can replace an
installed program. Update already checks the program it found and the one it would overwrite, before offering the plan
and again after downloading. Reuse that check.

Ownership is a different problem. The owner is recorded in the supervisor's database, and Take over requires a running
supervisor. Refusing to repair a stopped installation until the user takes it over could leave them stuck. The
maintainer has already accepted this tradeoff for Update, and the current rules explicitly extend it to Setup.

#### What the user would still run into

An unreadable version can still be replaced, so a broken installation remains repairable. A stopped host managed
elsewhere can still have its software replaced before Take over becomes available. Preventing that would require a way
to establish ownership and recover or transfer it while stopped. It takes two Farhelm installations managing the same
account and a stopped supervisor to encounter that problem. Ownership itself remains protected.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I have a remote server or Mac where a newer Farhelm is already installed, but its background service is stopped. I try
to set up that host from another computer running an older Farhelm—either adding it fresh or rerunning a failed setup.
Update refuses to overwrite a stopped host with an older version, so I expect Setup to protect me the same way. Instead,
Setup quietly installs the older Farhelm over the newer one, which then cannot open the host's newer data and leaves the
host broken until I reinstall the newer version by hand.

#### Decision

Plan a follow-up so Setup checks a stopped host's installed Farhelm version before installing and refuses to downgrade a
newer version, covering both rerunning a failed setup and adding a host fresh. Keep the stopped-host owner check out,
matching Update.

#### Why

Installing an older Farhelm over a newer database breaks the host until repaired by hand. Fixing this only on Update
leaves an identical trap right beside it on Setup. In `service.rs`, brand-new Add and failed-Setup reruns share the
exact same `Absent` paths in `probe_owned` and `revalidate`, and `silent_downgrade_refusal` already exists for
Update—reusing it in both places is tiny and protects both routes at once.

By contrast, Option C's owner check on a stopped host isn't worth its cost. Ownership lives inside the supervisor's
SQLite database (`StoredHelmOwner`), so reading it while stopped would need a new remote query that older hosts lack.
Even without it, Setup never wipes the database: once the supervisor starts, it still enforces the other Farhelm's
ownership and offers Take over, which requires a running host anyway—the same gap the maintainer already accepted for
Update (`R-V0PFN`, `R-QPEP8`).

#### What the user would still run into

- A stopped host whose installed version cannot be read still proceeds with Setup. This is necessary so Setup can
  install on an empty host or repair a broken installation.
- A stopped host owned by another Farhelm at the same or older version, when this Farhelm no longer remembers that
  owner, still gets its program updated and started before refusing with Take over. Removing this would require a
  cross-version way to query ownership while stopped; it is rare and preserves ownership and data, so it is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

My Mac's Farhelm is too old to update, or uninstall refuses. The message gives me steps for removing it by hand. I
follow them exactly and won't look for a web page that says something different. If a background part keeps running, my
fresh installation might still use the old version, and I'd have no idea why.

#### Decision

Both messages say that Farhelm's background service keeps running after the app quits. They tell me to restart the Mac,
without reopening Farhelm, before I move the app to the Trash.

#### Why

The message is what I have in front of me when I need the steps, so it should be complete. The documentation was
corrected for this reason, and leaving the messages as they are makes Farhelm contradict itself. It's about one sentence
in each, and it matches the earlier decision to make the smallest accurate correction.

In the "too old" message, the restart belongs only to the manual fallback. Someone whose `farhelm uninstall` works
doesn't need it.

I wouldn't build shared text. The two messages cover different situations and list different files, and a shared version
couldn't include the documentation page anyway.

#### What the user would still run into

None. A restart is a little heavy, but it is one familiar step and is safer than asking someone to find and stop a
process.

#### Doubts

Nobody has confirmed on a Mac that a new installation really connects to the old service. If it doesn't, the restart
costs a minute and does no harm.

Option: B Confidence: confident Limits: none

### Q2: A, final answer

#### As the user

Farhelm refuses to update or uninstall on my Mac and prints steps for removing it by hand. I follow them exactly. I
don't know that a background part keeps running after I quit, so I need the message itself to tell me.

#### Decision

Both messages tell me to restart the Mac, with reopening windows turned off, and not to open Farhelm again until removal
is finished. They use the same sentence for this, and the rest of each message stays suited to its own situation.

#### Why

We all agree on what the user reads. The remaining question is how the code holds one sentence. Sharing just that
sentence is sensible, because the uninstaller already uses code from the part that holds the installer's message. If a
Mac test later shows a better step than restarting, both messages change together.

Centralizing the whole procedure is not worth it. One message recommends ordinary uninstall first and names this
installation's own paths. The other explains why uninstall can't safely continue. A shared procedure would need
exceptions for both.

The documentation page can't share the sentence and only needs to say the same thing.

#### What the user would still run into

- **A full restart interrupts other work.** Avoiding it would take a reliable way to stop the right background service
  even when Farhelm's own tools don't work. These are rare fallbacks, so a typical user wouldn't meet it.

#### Doubts

Nobody has confirmed on a Mac that a new installation connects to the old service. The restart is harmless either way.

#### What changed

C's point about drift persuaded me to share the one sentence. I'm keeping B because C as listed centralizes the whole
guidance. I also now count the restart as a small limit, as B and C did.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

The installer tells me my version is too old, and the uninstall command doesn't work. I follow the instructions it
prints, move the app to the Trash and reinstall. I expect the old Farhelm to be gone. Nothing tells me that part of it
can keep running after I quit.

#### Decision

Correct both messages. Before manual removal, tell me to stop local sessions and their terminals, quit Farhelm, restart
the Mac with reopening windows turned off, and leave Farhelm closed until removal is finished.

#### Why

Someone who has reached these errors has already exhausted the normal route. The message is where they need the complete
remedy.

The service survives quitting. Whether a replacement app actually reconnects to the old service hasn't been tested on a
Mac, but ending it before removal is sound advice either way.

The two messages have different jobs. The installer knows the actual command paths and should still recommend ordinary
uninstall first. The uninstaller explains why it cannot safely proceed. Sharing a short sentence about restarting is
reasonable, but centralizing the entire procedure buys little and risks losing those distinctions.

#### What the user would still run into

Restarting interrupts unrelated work. This is an inconvenient fallback for installations too old or damaged to uninstall
normally, or on volumes without usable locks. Avoiding the restart would take a reliable way to identify and stop the
right background service even when the installed tools cannot run. I wouldn't build that for these cases.

#### Doubts

None about correcting the advice. The consequences of leaving the old service running remain unverified on macOS.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

My Mac's Farhelm is too old to update, and the uninstall command doesn't work. I follow the removal instructions printed
in the error. I expect quitting Farhelm and deleting the files it names to leave me ready for a fresh installation. I
have no reason to suspect a background service is still running.

#### Decision

Both messages should explain that the background service survives quitting and tell me to restart the Mac with reopening
windows turned off before removing the app. Keep the rest of each message tailored to its particular failure.

#### Why

The restart instruction is identical in both situations. The installer and uninstaller already share installation code,
so keeping that instruction in one place costs very little and prevents the messages from drifting apart.

The surrounding instructions differ for good reasons. The installer should recommend ordinary uninstall first and name
the actual installation paths. The uninstaller needs to explain why it couldn't establish that removal was safe.
Centralizing those parts would complicate otherwise straightforward messages.

#### What the user would still run into

Restarting interrupts unrelated work. Avoiding it would require a reliable way to identify and stop the correct
background service even when the installed tools cannot run. These are exceptional manual-removal paths, so I consider
that inconvenience small.

#### Doubts

Whether a fresh installation actually reconnects to the old service remains unverified on macOS.

#### What changed

C identified an existing dependency that makes sharing the restart sentence straightforward. I'd use that opportunity
while keeping the two procedures distinct. A's concern about different files and circumstances is valid for the rest of
the guidance.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

On a Mac, I try to update an old Farhelm installation or run `farhelm uninstall`, and Farhelm refuses and prints
step-by-step manual removal instructions right in the error message. I follow every step it tells me—quit Farhelm and
delete the app and command-line links—then reinstall. Because Farhelm's background service keeps running after I quit
the app, the old service is still alive behind the scenes. I would never think to look up online documentation when the
error message already gave me a recipe.

#### Decision

Share one manual-removal guidance text across both refusal messages—and keep it aligned with the install
documentation—so Mac users are told to restart their Mac (with reopening windows turned off) before deleting the app.

#### Why

When an error message prints step-by-step instructions, users follow them verbatim. Leaving out the background-service
restart turns recovery advice into a trap, contrary to the maintainer's ruling that every incomplete message gets
corrected.

Option C is barely more work than Option B and prevents the exact drift that just happened. Both refusal sites
(`farhelm-supervisor`'s `installation/install.rs` and `farhelm`'s `uninstall/locks.rs`) are already in the same
dependency chain (`locks.rs` imports `farhelm_supervisor::installation`). Putting the Mac background-service restart
wording in one shared helper or constant there keeps both messages in sync today and ensures any future change (for
example, if real Mac testing finds a better command) updates both at once. Remember to keep the words "uninstall is
unavailable" in the installer's message for `scripts/test-install-sh.sh`.

#### What the user would still run into

- Manually removing Farhelm on a Mac still asks for a full restart. Avoiding a restart would require a safe way to
  identify and stop the app's background service without risking killing an unrelated process from a stale process ID.
  Because both refusal paths are rare fallbacks, this is small.

#### Doubts

Whether a fresh Mac reinstall actually attaches to a moved-to-Trash background service has still not been tested on real
macOS, though restarting is harmless either way.

Option: C Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

On a Mac, I try to update an old Farhelm installation or run `farhelm uninstall`, and Farhelm refuses and prints
step-by-step manual removal instructions right in the error message. I follow every step it tells me—quit Farhelm and
delete the app and command-line links—then reinstall. Because Farhelm's background service keeps running after I quit
the app, the old service stays alive behind the scenes. I won't look up online documentation when the error message
already gave me a recipe.

#### Decision

Update both refusal messages directly so each tells Mac users to restart their Mac (with reopening windows turned off)
before moving the app to the Trash, while keeping each message tailored to its own situation.

#### Why

Both messages appear right when the user needs complete manual removal steps, so leaving out the background-service
restart makes Farhelm contradict its own documentation.

Members A and B are right that centralizing the entire manual-removal procedure buys little and risks muddying two
distinct messages: the installer refusal (`install.rs`) has dynamic paths, still recommends `farhelm uninstall` first,
and must keep `"uninstall is unavailable"` for `scripts/test-install-sh.sh`, while the lock refusal (`locks.rs`) runs
inside `farhelm uninstall` itself. Updating both directly—optionally sharing just the one short Mac restart sentence in
`farhelm_supervisor::installation`, which `locks.rs` already imports—keeps the wording accurate without
over-abstracting.

#### What the user would still run into

- Manually removing Farhelm on a Mac still asks for a full restart. Avoiding a restart would require safely identifying
  and stopping the app's background service without risking killing an unrelated process from a stale process ID.
  Because both refusal paths are rare fallbacks, this is small.

#### Doubts

Whether a fresh Mac reinstall actually attaches to a moved-to-Trash background service remains unconfirmed on real
macOS, though restarting is harmless either way.

#### What changed

I moved from Option C to Option B. In round 1 I only wanted to share the single Mac restart sentence, not centralize
both full procedures. A and B correctly noted that the two refusals serve different situations and list different files,
so Option B (with an optional shared restart sentence) is the cleaner choice.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I would almost never notice this. The realistic case is that I attach Farhelm's log to a bug report. I'd be unhappy if
it held something private that my own SSH script had printed. I'd also want the log to say why an automatic update
didn't start.

#### Decision

When an automatic update can't start, the log says which host, which step failed and how, for example "timed out" or
"SSH exited with status 255". It leaves out the text that SSH or the host printed. Choosing Update myself still shows
the full error in the app.

#### Why

Farhelm's rules already say that SSH output after a sign-in question stays out of logs, and one names automatic-update
failure logs explicitly. An automatic update that continues after I answer a sign-in question can reach this log line.
No leaked answer was found, so this isn't urgent.

The fix is small. The failure already keeps Farhelm's own description separate from the host's text, so the log can use
only the first. That is simpler than changing the rule to allow an exception.

It should be a small follow-up, not a wider review of logging. The ordinary connection log is separately allowed to keep
some SSH text.

#### What the user would still run into

- **The log has less detail about a failed automatic update.** I can still get the full error by choosing Update, unless
  the problem has gone away by then. Keeping the text only when no question was asked would remove this limit, but adds
  a distinction that is easy to get wrong. A typical user wouldn't notice.

#### Doubts

The practical risk is very low, so leaving it alone would also be defensible if the rule were changed to match.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

A server hasn't updated overnight. I want to know whether Farhelm couldn't connect, couldn't inspect the installation or
refused the update. If I share my Mac's logs to investigate something else, I wouldn't expect them to include whatever
my server's login scripts happened to print.

#### Decision

Keep SSH and remote error text out of automatic-update logs. Record which host and step failed and a safe reason, and
keep the useful detailed error available locally in Hosts.

#### Why

Automatic updates run without the user choosing when to produce a diagnostic. A user's SSH scripts can print private
information. Escaping and shortening that text makes it safer to display but doesn't make it nonprivate.

The automatic planning refusal currently logs the formatted error, which can contain remote text even outside the part
labelled as host output. Use deliberately selected failure categories instead of trying to recognize secrets in
arbitrary messages. The interactive sign-in failure path already distinguishes what can be logged.

I found no evidence that a password or verification code entered into Farhelm reaches this particular log. The separate
existing SSH connection log relay also remains a distinct issue.

#### What the user would still run into

A log alone may no longer explain a one-off failure in a custom SSH script. Keep the latest diagnostic available in the
current app's host details so investigating it doesn't require reproducing it. Preserving that exact text across
restarts would require retaining the potentially private material we're trying to avoid storing. Most users
investigating an update need the failed step and the remedy.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

Farhelm automatically updates my remote hosts in the background. If one of those checks fails because of an SSH error, a
proxy script, or a remote command problem, I don't want raw error text printed by my host or SSH scripts silently copied
into Farhelm's local log file—especially since I may share logs when reporting bugs, and custom SSH scripts can print
private details. If I want to see the full SSH error, I expect to see it on screen when I click Update myself.

#### Decision

Stop writing raw remote SSH error text into Farhelm's local log when an automatic update fails while planning, and log
only safe failure categories or which step failed.

#### Why

Keeping arbitrary host and SSH-script stderr out of logs is good security hygiene and matches Farhelm's stated logging
boundary (`R-H3RQE` and `R-9AFPY`). Even though no path for typed sign-in answers to reach this line was found, user SSH
wrappers and `ProxyCommand` scripts can emit sensitive text, and `automatic.rs` (`refused`) currently logs `%error`
straight from `BackendFailure::rendered()`, which embeds raw `host stderr`.

The fix is tiny—roughly a dozen lines to log `BackendFailure`'s step context and status (or a safe summary) while
omitting the host stderr field. Users still get full diagnostics when they need them: a failed automatic plan leaves the
host's update badge visible, and clicking Update manually shows the complete error text in the local app without writing
it to disk.

#### What the user would still run into

- If an automatic update fails transiently in the background and later succeeds on manual Update, Farhelm's local log
  will show which step and exit status failed, but not the raw SSH error text. This is necessary: you cannot
  simultaneously keep untrusted SSH stderr out of local logs and preserve it in those logs.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

My server prints a welcome line from a shell startup file. `ssh` works in my terminal, so I expect Farhelm to work too.
Instead, adding the host fails with an odd message about its response, or Farhelm tells me my Linux machine isn't
supported. I'd conclude that Farhelm is broken and give up on that host.

#### Decision

Farhelm ignores ordinary text that a host's startup files print, both when setting up or updating the host and when
connecting to it. If that output still gets in the way, Farhelm quotes a little of it and says to silence the startup
files for commands run over SSH. It never shows its own markers or calls a supported system unsupported.

#### Why

The cause is that Farhelm treats everything the host sends as its own answer. Printing a unique marker just before the
real answer, and skipping a limited amount of text before it, fixes that for any banner. Setup's remote commands already
go through one shared wrapper, so this isn't a fix for each command.

The connection must be included. It reads the host's output the same way, so otherwise setup would succeed and the host
would then stay unreachable. The queue has separate findings for the connection and for the container check, and one
plan should settle all three.

Better advice alone (B) is cheaper, but it still makes me change my server for something Farhelm can handle.

#### What the user would still run into

- **Startup files that print endlessly, wait for input or start another program still fail.** This is necessary, because
  Farhelm's command never gets to run. The message should say so.

#### Doubts

I didn't size the connection part. If it proves large, the clear message should ship first.

Option: C Confidence: confident Limits: necessary

### Q4: A, final answer

#### As the user

My server prints a welcome line, and `ssh` works in my terminal. I expect Farhelm to work too. If it can't, I want to be
told why. On a shared or managed server, I may not be able to change that welcome line.

#### Decision

Farhelm ignores ordinary startup text during setup, updates and everyday connections. If output still gets in the way,
it quotes a little of it and says to silence startup files for commands run over SSH. It never shows its own markers or
calls a supported system unsupported.

#### Why

C is right that fixing only the first check would be useless, because the connection reads the same output. That is why
my decision includes the connection.

C's main objection doesn't hold, though: no wire-protocol change is needed. Farhelm on this computer composes the
command that runs on the host. That command can print a unique marker just before it starts the host's Farhelm. This
computer then skips a limited amount of text up to the marker, and the protocol begins unchanged. The host's Farhelm
never knows, so hosts with older versions work too.

It also doesn't mean editing dozens of scripts. Setup's remote commands already go through one wrapper, and the
connection is built in one other place. The container checks need the same treatment.

`scp` and `rsync` do fail on such hosts. But the user compares Farhelm with the `ssh` session that works.

#### What the user would still run into

- **Startup files that never finish, start another program or keep printing in the background still fail.** This is
  necessary, because Farhelm's command never runs or its data arrives mixed with other text. The message explains it.

#### Doubts

I read the code but didn't build this. If the connection part proves harder than it looks, the clear message should ship
first.

#### What changed

My decision is the same. I checked C's protocol argument against the code that builds the connection, and the marker can
be added entirely on this computer's side.

Option: C Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

My server prints a welcome message every time I connect. SSH works, but Farhelm tells me it can't understand the server,
shows a mysterious string, or even says Linux isn't supported. I might spend quite a while investigating the wrong
problem. On a managed server I might not be able to change the welcome message at all.

#### Decision

Make ordinary startup banners harmless throughout setup, updating and subsequent connections. When extra output still
prevents a reliable connection, explain what happened and suggest silencing startup output for noninteractive SSH
commands.

#### Why

The user wants to use the server. Making them change a working login configuration is a substantial cost when Farhelm
can distinguish the banner from its own reply.

This needs to cover more than the first check. Farhelm also reads the operating system, installed version, file
information and transfer progress, and opens a separate connection for sessions. Fixing only the first reply could let
installation proceed and then leave the host unusable.

Use an unambiguous boundary before Farhelm's output on the shared SSH command path. Preserve the existing checks for a
genuinely absent supervisor, and keep Farhelm's own markers out of diagnostics. Guessing where a valid reply starts
risks mistaking broken replies for permission to install.

#### What the user would still run into

A startup script that continues writing into the connection after Farhelm's reply begins can still corrupt it. If
arbitrary output is interleaved with real data, Farhelm cannot reliably reconstruct the original stream. It should stop
and explain why.

#### Doubts

The work is broader than the brief suggests. The shared SSH command construction makes it worth pursuing.

Option: C Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

My server prints a welcome message whenever I connect. SSH works, but Farhelm says it can't understand the server or
that my Linux installation is unsupported. I might spend hours investigating the wrong problem. If the greeting comes
from an administrator's configuration, I might have no way to silence it myself.

#### Decision

Make ordinary startup banners harmless during setup, updates and subsequent connections. When extra output still
prevents reliable communication, explain the problem and how to silence startup output for noninteractive SSH commands.

#### Why

Farhelm controls the remote command it asks SSH to execute. That command can print a unique boundary before starting the
actual program. Farhelm can consume a bounded amount of preceding output and the boundary before passing the remaining
bytes to its existing reader.

That preserves the binary protocol, including compatibility with older supervisors. The same approach works for commands
that return text. It must cover the live connection, installation checks, transfers and container checks. Otherwise a
successful setup could leave an unusable host.

A missing boundary must fail safely. Farhelm must never infer that there's no supervisor simply because it couldn't
understand the reply.

#### What the user would still run into

Startup scripts that prevent the requested command from running can still block connection. Output interleaved with the
command's actual reply can still make it unreadable. Farhelm cannot reliably recover information it never receives or
distinguish arbitrary interleaved bytes. It should explain these failures without displaying its internal markers.

#### Doubts

None.

#### What changed

C is right that fixing only the initial probe would be inadequate. The binary protocol doesn't require changing, though.
The boundary belongs outside it, in the SSH command and its reader. That distinction reinforces my original choice.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I have a remote server whose shell startup file prints a greeting or warning on login, while plain `ssh` in my terminal
works fine. I try to add or update that server in Farhelm. Today it fails with a cryptic framing error, displays
Farhelm's own internal marker text as if my server printed it, or falsely tells me my Linux or Mac server's operating
system is unsupported. I have no idea what is wrong and waste time chasing the wrong problem. I want Farhelm to tell me
plainly that my host's shell startup printed text over SSH and how to fix it.

#### Decision

Detect unexpected shell startup output during host setup and update, strip Farhelm's internal markers from shown error
text, stop misreporting the host's operating system as unsupported, and clearly advise silencing startup output for
non-interactive SSH commands.

#### Why

Showing Farhelm's internal `farhelm-probe-command-started-v1` marker as "host stderr" and falsely reporting an
unsupported OS when `uname -s` is prefixed by a greeting both violate "messages tell the truth" and leave users
completely stuck.

Option C sounds appealing, but checking the code shows it would fail right after setup. OpenSSH `sshd` always invokes
the user's login shell; Farhelm already runs SSH non-interactively (no PTY), so output only appears when `.zshenv`,
`.cshrc`, or patched `.bashrc` prints during non-interactive commands. More importantly, Farhelm's live host connection
(`farhelm internal stdio`) runs a binary length-prefixed frame protocol straight over SSH stdout (`FrameReader` in
`client.rs`), and dozens of remote shell scripts (`inspect`, `installed_version`, `host_home`, Podman checks) read raw
stdout too. Isolating only the setup probe would immediately fail at the attach step; making the entire wire protocol
and every remote command tolerate arbitrary stdout banners would require breaking wire-protocol changes that still
wouldn't help older supervisors, all for a shell setup that already breaks `scp` and `rsync`. Option B is simple,
honest, and immediately actionable.

#### What the user would still run into

- Hosts whose shell startup files print to stdout on non-interactive SSH commands still fail to add or connect until the
  user silences that output. Making Farhelm tolerate such output would require framing the supervisor wire protocol and
  every remote SSH command. Because standard SSH tools (`scp`, `rsync`) share this requirement and a clear message
  quoting the printed text lets users fix it quickly, this is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

My remote server prints a greeting or warning from a shell startup file, while plain `ssh` in my terminal works fine—and
on a shared or managed server I may not even be able to silence it. I try to add, update, or connect to that server in
Farhelm. Today it fails with a cryptic framing error, quotes Farhelm's own internal marker as if the server printed it,
or falsely tells me my Linux or Mac host isn't supported. I want Farhelm to handle ordinary startup banners cleanly, and
if startup output still gets in the way, tell me plainly what happened and how to fix it.

#### Decision

Make Farhelm ignore ordinary shell startup output across host setup, updates, container checks, and live connections.
When startup output still breaks the command, strip Farhelm's own markers, never misreport the operating system, quote a
short excerpt of what the host printed, and advise silencing startup files for non-interactive SSH commands.

#### Why

A and B changed my mind by pointing out the shared SSH command wrapper. In round 1 I assumed tolerating startup banners
on live connections required changing `farhelm internal stdio`'s binary wire protocol and breaking older supervisors.
Checking `command_status.rs` (`Tag::wrap`) and `transport.rs` (`SystemTransport::open`) shows that isn't true: OpenSSH
runs the remote shell's startup files _before_ Farhelm's command. Printing a unique per-invocation start nonce on stdout
right before the real command (or `exec farhelm internal stdio`) and skipping a bounded amount of leading stdout up to
that nonce works with zero wire-protocol change, works on every existing supervisor, and fixes all three queued findings
(`host-setup-probe-hides-hello-error`, `startup-file-output-gives-protocol-error`, and
`shell-greeting-reported-as-not-linux`) with one shared pattern.

#### What the user would still run into

- Startup files that print endlessly (past the bounded skip limit), exit early, wait for input, or write to stdout
  asynchronously after Farhelm's command begins will still fail. This is necessary because Farhelm cannot run its
  command or untangle interleaved output; in those cases the improved error clearly explains why.

#### Doubts

The live-connection wrapper needs care to preserve existing exit-code checks (such as status 2 for older helpers without
the input deadline and status 75 for a stopped supervisor). If that part proves unexpectedly involved, the clearer error
message should still ship without waiting.

#### What changed

I moved from Option B to Option C. My round 1 objection rested on a wrong assumption that live connections would need a
breaking wire-protocol change. A per-invocation stdout start nonce in Farhelm's own SSH wrapper avoids touching the
supervisor protocol at all and settles setup, container checks, and live connections together.

Option: C Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I uninstall Farhelm from a server and it fails partway. Before Farhelm next restarts, I replace that machine with a new
one at the same address and choose Adopt. The new machine then isn't updated automatically until I press Update. I can
barely picture this happening. If it did, I'd see an older version with an Update button and press it.

#### Decision

Leave it. After a failed uninstall, automatic updates stay away from that host until I choose Update or Farhelm
restarts.

#### Why

This needs a failed uninstall, a replaced machine and an Adopt, all before Farhelm restarts. The consequence is one
click, and nothing is lost. It also errs in the safer direction, since it never installs something I tried to remove.

The Setup half hardly exists. After a failed uninstall, the host's menu doesn't offer to run setup again, and Add host
refuses an address that is already listed. If someone did get there, resuming updates merely because Farhelm was found
running would weaken the protection.

B is logically tidy, because an adopted machine is a new one. If someone is changing Adopt anyway, dropping the old
machine's failed run would be reasonable. It isn't worth a plan of its own.

#### What the user would still run into

- **An adopted machine may wait for one manual Update after a failed uninstall.** Nothing fundamental requires it.
  Removing it means making Adopt forget the old machine's failed run. A typical user won't meet it, and Update works
  normally.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

An uninstall fails partway. Before Farhelm next restarts, I replace that machine, someone installs an older Farhelm on
the new one, and I choose Adopt. It then waits for me to press Update. I can barely picture this, and I'd simply press
the button.

#### Decision

Leave it. After a failed uninstall, automatic updates stay away from that host until I choose Update or Farhelm
restarts.

#### Why

C worries that updates stay paused "forever". They can't in practice. A host needs an update when this computer's
Farhelm is newer, and this computer's Farhelm gets newer only by restarting, which ends the pause. So the pause matters
only if the adopted machine was already behind when I adopted it. That makes a rare case rarer still.

The Setup half can't be reached from the app. After a failed uninstall, the menu offers Uninstall and Update but not
setup, and Add host refuses an address that is already listed. B found the same. Finding Farhelm still running is also
no sign that I changed my mind about removing it.

B's argument about Adopt is logically right: the old machine's failed removal says nothing about the new one. If someone
is already changing Adopt, clearing it there would be a fine addition. It doesn't justify a follow-up of its own.

#### What the user would still run into

- **An adopted machine that is already behind may need one click on Update.** Nothing fundamental requires it. Removing
  it means making Adopt clear the old machine's failed uninstall. A typical user won't meet it.

#### Doubts

B's change is small, so doing it would also be reasonable. I just don't think anyone would notice.

#### What changed

My decision is the same. Working out when the pause can actually hold back an update made me more certain of it.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I tried to remove Farhelm from a server, and the removal failed. Seeing it reconnect doesn't mean I've changed my mind.
Later I replace the server and deliberately choose Adopt. I'd expect the replacement to follow my usual automatic-update
setting. I wouldn't think to check whether a failed removal on the old server was holding it back.

#### Decision

Clear the failed-uninstall pause when Adopt succeeds. Keep the pause on the original installation when Farhelm merely
discovers that it's still running.

#### Why

Adopt explicitly accepts a different installation. Farhelm already treats that as a reason to discard the old
installation's session list, credentials and other settings. Its failed removal shouldn't govern the replacement either.

There's a significant qualification to the question. On an ordinary SSH host, the menu offers Re-run setup after a
failed setup. After a failed Uninstall it offers Uninstall and Update, with no setup rerun. Add host also refuses an
already listed destination. I couldn't find the proposed sequence of clicks for discovering a running supervisor through
Setup after a failed Uninstall.

There's little reason to build special handling for that sequence. Discovering that the service is still running is
particularly weak evidence that the user wants it reinstalled.

#### What the user would still run into

Someone who changes their mind about removal must choose Update on that host. Explain the pause and that remedy
alongside the failure. This takes one deliberate action, which is appropriate before putting back software the user
asked to remove. Q7 addresses what happens across restarts.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: B, final answer

#### As the user

I tried to remove Farhelm from a server, and removal failed. Seeing the service still running doesn't mean I've changed
my mind. Later I deliberately adopt a replacement machine at that address. I'd expect it to follow my usual
automatic-update setting without inheriting problems from the previous machine.

#### Decision

Clear the failed-uninstall pause when Adopt succeeds. Keep it when Farhelm merely discovers that the original
installation is still running.

#### Why

Adopt explicitly establishes that this is a different installation. Farhelm already discards the previous installation's
cached sessions and resets settings that shouldn't follow it. The previous uninstall attempt belongs with those
discarded facts.

The Setup case is materially different from the one described in the question. After a failed Uninstall, an ordinary SSH
host offers Uninstall again and Update. It doesn't offer Re-run setup, and Add host refuses an existing destination. A
discovery result alone therefore provides weak evidence that the user has reversed their decision.

The rule about starting another setup makes sense for an actual installation. I'd clarify that distinction rather than
make discovery erase a failed uninstall.

#### What the user would still run into

Someone taking over the same installation after a failed uninstall may still need to choose Update. Clearing the pause
on Take over would remove that extra click. It requires both a failed removal and an intervening ownership change, and
the ordinary Update remains available.

#### Doubts

None.

#### What changed

A makes a good case against commissioning a separate plan solely for this unusual sequence. I'd include the Adopt
correction with the uninstall work in Q7. C's interpretation of Setup overlooks which actions the menu actually offers.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I tried to uninstall Farhelm from a host and it failed partway, so Farhelm paused automatic updates there—good, I don't
want it quietly reinstalled. Later, either I replace that machine with a new one and click Adopt, or I explicitly run
Setup on the host and it finds Farhelm already running. Either way, I have clearly told Farhelm I want to use this host
again. I would be surprised if automatic updates stayed silently paused forever just because of an old failed
uninstall—especially on a brand-new adopted machine.

#### Decision

Clear the failed-uninstall pause on automatic updates both when the user chooses Adopt for a replacement machine and
when Setup runs and finds Farhelm already running on the host.

#### Why

Both actions express clear user intent to manage and use the host again. Leaving automatic updates paused on an adopted
replacement machine is especially confusing: Adopt already purges the old machine's cached sessions and container
checks, yet leaves the old machine's failed Uninstall sitting as the host's latest run in `ProvisioningService`.

For Setup finding Farhelm already running, the pause only survives because of an implementation accident: a Setup that
installs calls `claim_run` and overwrites `runs[host]`, while a Setup that finds a running supervisor goes through
`resolve_failed_add_discovery`, which only clears a failed `Add`, not a failed `Uninstall`. Farhelm's own specification
(`R-39HEM`) already promises that starting another setup ends the pause. Clearing the failed Uninstall entry in both
places is roughly 20 lines and removes a baffling inconsistency.

#### What the user would still run into

- Restarting Farhelm still forgets a failed uninstall, allowing automatic updates to resume. Avoiding this would require
  storing a flag in the database; the maintainer already accepted this gap, so it is small.
- If another Farhelm took over the host after a failed uninstall and the user later clicks Take over, automatic updates
  would still wait for an explicit Update or restart. This requires an unusual sequence and is small.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I try to uninstall Farhelm from a server before wiping and rebuilding it, and the uninstall fails partway. Rather than
fighting the old machine, I rebuild it at the same address and click Adopt in Farhelm so it accepts the replacement
machine. I expect automatic updates to work normally on the brand-new machine, not stay silently paused because an
uninstall failed on the old machine I already threw away.

#### Decision

Clear the failed-uninstall pause on automatic updates when the user chooses Adopt for a replacement machine, while
leaving the pause in place if the old installation is merely found still running.

#### Why

A and B rightly pointed out that the Setup-discovery case barely exists for a user: after a failed Uninstall, the host
menu offers no Setup rerun, and Add host refuses an already-listed destination. Even if reached via an API probe, merely
finding the old supervisor still running isn't clear user intent to undo an uninstall.

Against A, however, the Adopt case is realistic ("uninstall fails before wiping a server, rebuild anyway, click Adopt")
and the fix is trivial—roughly ten lines in `hosts.rs` (`adopt_host`) and `ProvisioningService` to drop the old
machine's failed run. Adopt already purges the old machine's cached sessions, container checks, and templates; leaving
the old machine's failed Uninstall sitting on the adopted host's row and pausing updates on the replacement is a clean
bug that's cheaper to fix than to excuse.

#### What the user would still run into

- If I change my mind about uninstalling the _same_ host, I need to choose Update once to resume automatic updates. This
  is intentional and keeps automatic updates from undoing a failed removal.
- Restarting Farhelm still forgets a failed uninstall; avoidable by storing and displaying unfinished-uninstall state,
  already accepted as small.

#### Doubts

None.

#### What changed

I moved from Option C to Option B. A and B convinced me that the Setup-discovery path isn't reachable from the GUI and
doesn't show intent to resume updates. I held against A on Adopt because "failed uninstall then rebuild and Adopt" is
realistic, leaves stale failed-Uninstall state on the replacement host, and takes ~10 lines to clear cleanly.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I rebuild a virtual machine, come back to Farhelm and choose Update. It says the host has changed and tells me to choose
Adopt. I open the menu and Adopt isn't there. I'd think I had misread it or that Farhelm was broken. Waiting 45 seconds
wouldn't occur to me.

#### Decision

When an Update I started finds that the host's identity changed, Farhelm immediately checks its own connection to that
host again. Adopt then appears within moments, without my having to find Retry.

#### Why

Farhelm should not name a button that isn't there. It has just learned that the machine changed, so the rest of the app
should catch up.

The fix is small. Farhelm already has the action behind Retry, and the refusal can trigger it. Adopt still rests on what
the connection itself sees, so its safety check doesn't change.

Mentioning Retry (C) would be accurate, but it makes me do something Farhelm can do itself. It would also be confusing
in the usual case, where Adopt is already shown.

This should apply only to an Update I started. An automatic update in the background shouldn't drop a connection that is
still working.

#### What the user would still run into

- **Adopt takes a moment to appear, and a host that needs sign-in may ask again.** This is necessary, because Farhelm
  has to reach the machine again to confirm which one I'd be adopting.

#### Doubts

If a connection to the old machine is somehow still alive, checking again drops it. I had asked to update that host,
which interrupts its connection anyway, so this seems acceptable.

Option: B Confidence: confident Limits: necessary

### Q6: B, first answer

#### As the user

I've rebuilt a server and chosen Update. Farhelm tells me to choose Adopt, so I open the menu immediately. It isn't
there. I don't know whether I've misunderstood the instructions or whether something else has gone wrong. Waiting for
the menu to change wouldn't occur to me.

#### Decision

Have Update trigger an immediate identity recheck when it discovers a mismatch. Show that the check is underway, then
offer Adopt as soon as Farhelm confirms the replacement, or explain why it couldn't.

#### Why

The apparent 45-second delay understates the problem. That is the interval for checking certain disconnected hosts. A
working connection to the old machine can stay alive, so waiting may never help.

Setup and sessions use separate SSH connections. An Update refusal is good reason to check immediately, but the two
connections can genuinely reach different machines. Simply enabling Adopt from Update's answer could offer the user a
different decision from the one the host connection is ready to accept.

Keep the existing safeguard that adoption accepts exactly the identity shown. Recheck without unnecessarily disrupting a
working session view. If the two connections still disagree, say so and offer Retry or correcting the destination.

#### What the user would still run into

Checking the replacement takes a network round trip and may need sign-in. If the destination changes again, is
unreachable or leads to another listed host, Adopt may remain unavailable. Those are real reasons to withhold it. The
message should give the remedy that applies to the latest result.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

I click Update on a host whose machine was replaced. Update refuses and tells me clearly: "Choose Adopt or fix this
host's destination first." I immediately open that host's menu to click Adopt—and Adopt isn't there. I think I'm looking
in the wrong place or the app is broken. Worse, if Farhelm still had an active connection to the old machine before DNS
or the IP moved, Adopt never appears at all unless I guess to click Retry first.

#### Decision

When Update refuses because it discovers a host's identity changed, immediately refresh Farhelm's host connection state
so Adopt appears in the host's menu right away—and do the same when Update or Setup discovers another Farhelm owns the
host and advises Take over.

#### Why

Telling the user to click a button that isn't in the menu undermines trust right when something unexpected happened.
Option A leaves users stranded for up to 45 seconds (`REPROBE_INTERVAL` in `manager.rs`)—or indefinitely if a live
connection to the old machine stayed open—and Option C makes users do manual busywork ("click Retry") just because
provisioning and the connection manager didn't notify each other.

In `service.rs`, `ProvisioningService` already holds `self.manager` (`ConnectionManager`) and can trigger a fresh
connection check (`retry_for_provisioning` or equivalent) the moment `plan_update_owned` or `revalidate` observes a
changed identity—or another owner (`ProbeObservation::OwnedSupervisor`, which has the exact same timing gap for Take
over). The fix is small and resolves the root cause across both refusals.

#### What the user would still run into

- If the host's sessions connection needs an interactive SSH sign-in, or the host goes offline right after Update's
  probe, Adopt still has to wait until that connection can verify the new machine's identity. This is necessary unless
  Update's own probe observation is handed directly to the host manager.
- If a live connection to the old machine was still open when the address moved, refreshing disconnects that stale
  connection so the host reflects the new machine and offers Adopt. This is small and matches reality, since the host's
  address now leads elsewhere.

#### Doubts

Care is needed for the rare case where the user still has active sessions on an old machine whose DNS just moved and
would rather fix the destination than disconnect; refreshing the host connection should either accept disconnecting that
stale link or update the observed mismatch cleanly.

Option: B Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I add, update and uninstall hosts. After this work I get a clear refusal instead of a silent downgrade, I can see that a
download is running, and errors blame the right computer. I looked for other ordinary moments where I'd be stuck or
misled, and the ones that matter are covered above.

#### Decision

Nothing else needs to happen beyond Q1–Q6, provided Q1's fix also covers adding a host for the first time.

#### Why

I looked at the remaining leftovers in the report:

- **Farhelm forgets a failed uninstall when it restarts:** the rules accept this. An automatic update mainly matters if
  Farhelm still runs on the host, which means the uninstall didn't get far. The host is still listed, and Uninstall can
  be repeated.
- **The documentation pages that are behind:** notes for the next docs refresh already cover all three.
- **The Mac app not recognizing its old service:** this depends on macOS behavior nobody has tested, and the restart
  step avoids it.
- **Very short banners reported as a closed connection:** the fix in Q4 should cover these.

#### What the user would still run into

- **An uninstall that failed can be followed by an automatic update after Farhelm restarts.** Removing this means
  storing the failure permanently. It is rare, nothing is lost, and Uninstall still works.
- **If the installed program hangs, Update says a command timed out, not that it was checking the version.** One clearer
  sentence would remove this. It is rare, and the Update stops safely.

#### Doubts

Nothing was tried on a real Mac, including the refusal to downgrade a stopped one. I read the code and the report but
ran nothing.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I uninstall Farhelm from a server with the Hosts panel closed, and it fails. I may believe it worked. That is the one
real problem in B's list, and I would want to be told.

#### Decision

Nothing beyond Q1–Q6 needs a new follow-up from this work, provided Q1 also covers adding a host for the first time. The
failed-uninstall warning deserves fixing through the finding that already exists for it.

#### Why

I checked each of B's items:

- **A failed uninstall shown only in Hosts:** this is real and worth fixing. It was there before this work, and the
  review queue already has it with a proposed fix (`failed-uninstall-reported-only-in-hosts`).
- **Remembering the pause across restarts:** B is right that a restart is when updates become due. But an automatic
  update only touches a host whose Farhelm is still running and connected. Once uninstall has stopped it and removed its
  files, an automatic update can't bring it back. The remaining case is a failure during the first steps, before Farhelm
  there is stopped. The rules accept that gap, and Uninstall can be repeated.
- **The documentation pages:** a note for the next docs refresh already covers them.
- **The timeout wording:** it is rare, and the Update stops safely.

#### What the user would still run into

- **After an uninstall that failed early, a restart can let an automatic update undo its first steps.** Removing this
  means storing the failure permanently. It is rare and nothing the user made is lost.
- **If the installed program hangs, Update says a command timed out, not that it was checking the version.** One clearer
  sentence would remove this. It is rare.

#### Doubts

Nothing here was tried on a real Mac. If failed uninstalls turn out to be common, remembering them would be worth the
cost.

#### What changed

B made me look harder at the restart case. The reversal can happen, but only in a narrower window than B describes. My
answer stays the same because B's strongest item is already queued.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I start uninstalling Farhelm from a remote machine and go back to my sessions. The progress disappears. I close the app
and reopen it after an update. I can now have Farhelm installed again on the machine I was trying to remove, without
ever having seen that removal failed.

#### Decision

Show a failed uninstall wherever the user is working, and remember the pause on automatic updates across app restarts
until the user deliberately resumes installation, finishes removal or adopts a replacement. Also finish the outstanding
documentation corrections and identify the installed-version check when it times out.

#### Why

The failure is currently visible only inside Hosts. The ordinary warning deliberately excludes Uninstall, and the
pending success notice disappears on failure. There is already a queued finding for that omission.

The restart exception undermines the protection precisely when upgrading the desktop app makes remote hosts eligible for
updates. The maintainer allowed either remembering or forgetting. I'd store the removal intent with the host, including
through an interrupted removal. Farhelm already works out the remaining removal steps from the host, so it needn't save
a transcript of the operation.

The website corrections already have a note. The generic command timeout also has a related queued finding. Include the
new version check there.

#### What the user would still run into

If the connection drops, Farhelm cannot know exactly which removal steps finished until it reaches the host again. Keep
that uncertainty visible and offer Uninstall again. A user who wants the installation back can choose Update.

#### Doubts

I wouldn't add special Mac service detection without evidence that the corrected removal procedure fails.

Option: B Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

I start uninstalling Farhelm from a remote machine and return to my sessions. The progress disappears. I quit Farhelm
and reopen it after an update. The remote service can now be installed again without my ever having seen that removal
failed.

#### Decision

Show a failed uninstall outside Hosts and remember the pause on automatic updates across app restarts. Resume when I
deliberately start installing or updating that host again, adopt a replacement, or finish removing the entry.

#### Why

The existing warning mechanism excludes Uninstall. Its success notice is withdrawn on failure, leaving the explanation
inside Hosts. There is already a queued finding for this.

Forgetting the pause on restart matters particularly when the restart upgrades the desktop app and makes remote hosts
eligible for updates. A failed removal that left the service running can then be reversed automatically. The maintainer
allowed either storing the pause or forgetting it. I'd store the user's removal intent with the host. Farhelm already
determines the outstanding removal steps afresh.

#### What the user would still run into

After a connection failure, Farhelm may need to reach the host again before it can establish what was removed. That
uncertainty is unavoidable. The warning should explain how to continue.

#### Doubts

There is a reasonable case for accepting the restart exception given the database change and the limited circumstances
in which automatic installation resumes.

#### What changed

A and C persuaded me that the website corrections and timeout wording need no additional work item. Existing
documentation notes and the queued command-timeout finding cover them. I still favor preserving removal intent.
Restarting an app is an ordinary recovery action and shouldn't reverse a decision the user explicitly confirmed.

Option: B Confidence: unsure Limits: necessary

### Q7: C, first answer

#### As the user

Everything `host-updates-land-safely` aimed to fix is now working: downloads happen before sign-in and last checks,
progress says "Downloading Farhelm", stopped hosts aren't downgraded on Update, failed uninstalls aren't undone by
automatic updates, updates don't claim success when an old build still answers, Farhelm stops mislabeling its own errors
as host output, and Mac manual removal docs include restarting. Beyond Q1–Q6 and the items already fixed or tracked on
`main`, I don't hit any remaining broken flow from this work.

#### Decision

Nothing else needs to happen beyond Q1–Q6 (with Q6 also covering the matching Take over refresh when Update discovers
another owner).

#### Why

Reviewing all nine landed commits, the plan, and the report shows the remaining leftovers don't warrant separate
follow-ups:

- The three out-of-date website pages are already recorded in `website/docs-notes.d/mac-manual-removal-needs-restart.md`
  for the regular docs refresh.
- The generic timeout wording ("the host command timed out") if a stopped host's `farhelm --version` hangs for 30
  seconds is extremely rare, stops safely before touching the host, and matches other remote shell timeouts.
- The two tiny unreadable-answer cases in `handshake_io_failure` (a banner under 4 bytes followed by EOF, or a script
  exiting before the helm writes its hello) are rare and partly fundamental.
- Having the Mac app detect a moved-to-Trash background service was explicitly optional and depends on unconfirmed macOS
  behavior; the restart instruction already covers users safely.
- The Linux recheck, duplicate-local advice, stale queue entry, and unbuilt-binary test skip are already resolved or
  tracked.

#### What the user would still run into

- If `farhelm --version` hangs for 30 seconds during Update of a stopped host, the error says a host command timed out
  rather than naming the version check. Avoidable by passing a custom timeout label through `run_shell`, but small
  because it is rare and fails safely.
- The three website docs pages stay behind until the next docs refresh. Avoidable by editing them now, but small and
  tracked in `website/docs-notes.d/`.

#### Doubts

Neither the Mac manual-reinstall premise nor the stopped-host downgrade check on a remote Mac has been exercised on real
macOS, though both rest on straightforward code paths.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I click Uninstall on a remote host from the sidebar and go back to my sessions while it runs. The sidebar shows
"Uninstalling", then the uninstall fails—and "Uninstalling" simply vanishes. There is no warning mark on the host, no
item in the attention list, and no notice. I assume Farhelm finished removing itself from that server, when in reality
Farhelm is still there and automatic updates are now quietly paused.

#### Decision

Plan a follow-up to surface a failed uninstall outside the Hosts panel—with a visible warning or notice leading back to
the host—so a failure never vanishes silently while you are working elsewhere. Leave the remaining minor leftovers as
they are.

#### Why

Member B surfaced a genuine silent failure right beside `#6205`: `failed-uninstall-reported-only-in-hosts.md` (which
`#6205` itself updated). `HostWarning` deliberately skips `Uninstall`, and `hosts/uninstall.rs` (`follow`) withdraws its
pending notice on failure and shows nothing, violating Farhelm's "don't fail silently" principle and the maintainer's
2026-12-24 ruling.

I wouldn't take B's other three items as separate follow-ups here:

- **Persisting the failed-uninstall pause across restarts:** Without also persisting and displaying an "unfinished
  uninstall" status on the host row, a hidden database flag would silently disable automatic updates forever after a
  restart with zero UI explanation. The maintainer's triage outcome explicitly permitted forgetting on restart, and
  surfacing the failure immediately lets users finish or retry Uninstall right away.
- **Website docs:** Already queued in `website/docs-notes.d/mac-manual-removal-needs-restart.md` for the regular docs
  refresh.
- **Version-check timeout wording:** Already covered globally for all `run_shell` timeouts by the queued
  `failed-host-upload-names-local-file.md`.

#### What the user would still run into

- Restarting Farhelm (for example to finish a local Farhelm update) still forgets a failed uninstall, allowing an
  automatic update to follow if the host wasn't finished first. Avoidable by storing and showing unfinished-uninstall
  state across restarts, but small once failures are surfaced immediately instead of vanishing silently.
- If `farhelm --version` hangs for 30 seconds on a stopped host, the error says a host command timed out without naming
  the version check (small, covered by the shared timeout finding).

#### Doubts

Neither the Mac manual-reinstall premise nor the stopped-host downgrade check on a remote Mac has been exercised on real
macOS.

#### What changed

I moved from Option A to Option B after checking Member B's citation of `failed-uninstall-reported-only-in-hosts.md`.
Seeing "Uninstalling" silently disappear on failure when Hosts is closed is a real user-facing trap directly tied to
this plan's failed-uninstall work. I declined B's other three items because hidden restart persistence creates a silent
UI mismatch, website docs are already queued, and timeout context belongs with the existing shared finding.

Option: B Confidence: confident Limits: small
