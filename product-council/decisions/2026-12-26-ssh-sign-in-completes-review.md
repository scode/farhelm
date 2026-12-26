# Follow-ups after fixing SSH sign-in and host setup

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of ssh-sign-in-completes
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent host-setup and SSH sign-in fixes added a Tailscale browser-check dialog, hardened jump-host and tunnel-style SSH
connections, made sure setting up or updating a Tailscale host stays on the same machine Farhelm initially checked, and
replaced raw SSH addresses with host aliases in errors. Seven follow-up questions came out of reviewing these changes:

1. **Tailscale browser-check link detection and jump hosts:** Farhelm's new Tailscale browser-check dialog was built
   from Tailscale's documented output rather than tested against a live Tailscale network, and it waits for a complete
   line ending in a line break before offering the login link. If a server sent the link without ending the line, or if
   a jump host along the way required its own browser check and OpenSSH hid the jump host's output, no dialog would open
   and sign-in would time out. Should Farhelm keep waiting for complete lines, also inspect unfinished lines after a
   short pause, or keep complete-line detection while making sure jump-host browser checks are handled too?
2. **30-second wait for a host's service after an SSH sign-in prompt:** At the end of host setup or Update, Farhelm
   waits up to 30 seconds for the host's service to connect. Farhelm's written product rules say that 30-second window
   starts once SSH sign-in finishes, but right now the timer starts as soon as the sign-in prompt closes — before SSH
   finishes authenticating. If authentication is slow after you answer the prompt, a healthy setup or Update can time
   out before the host connects. Should Farhelm keep the current timing and change the written rule to match, or plan a
   follow-up so the 30-second window starts only once SSH sign-in actually finishes?
3. **Recovering a failed setup of a new Tailscale host:** Setup and Update of a Tailscale host now verify that Farhelm
   stays on the same machine it checked. When setup of a new Tailscale host fails and you later choose Re-run or add the
   host again, Farhelm checks the current destination over SSH first and only afterwards opens its normal session
   connection to it. If that check finds Farhelm already running there — not managed by another Farhelm installation,
   and matching any host identity Farhelm already recorded for it — Farhelm marks the failed setup completed without
   comparing that machine against the one from the earlier failed run. Should Farhelm leave this recovery as it is, or
   plan a follow-up to compare against the earlier failed run's Tailscale machine too?
4. **Failed container-recipe image cleanup showing an internal host number:** When deleting a container recipe fails to
   clean up its images on a container host — for instance, because the host is offline or a container is still using the
   image — the error still identifies that machine by an internal number (such as "container host 3") instead of its
   name or alias. Should Farhelm leave the wording as it is, or plan a follow-up to show the container host's name as it
   appears in Hosts (using its alias when one is set) with a plain fallback when the host is no longer listed?
5. **Conflicting "rerun provisioning to continue" suffix on the Tailscale mismatch error:** When setup or Update stops
   because a Tailscale host reached a different machine, the error tells you to check the destination in Host settings
   and choose Retry. However, the standard failure message template used across every failed setup and Update step
   repeats the error message twice and appends "rerun provisioning to continue" — which names no button in the app (the
   host menu has both Retry and Re-run). That shared wording problem is already tracked as a high-priority issue. Should
   Farhelm leave it to be fixed together with that existing high-priority issue, schedule a separate fix right now, or
   leave the suffix as it is?
6. **Narrow timing race misreporting a Tailscale machine mismatch on failure:** If the host's service refuses a
   connection at the end of setup or Update, and in that exact split second a background reconnect starts reaching a
   different Tailscale machine before that new attempt finishes, the failed setup or Update message can blame a
   Tailscale machine mismatch instead of the original refusal — even though the host's status in Hosts still shows the
   refusal until the reconnect settles. The run fails either way, and nobody has seen the race happen. Should Farhelm
   leave this narrow race as it is, or plan a follow-up to tie each refusal specifically to the machine that refused it?
7. **Anything else needed after these changes:** Beyond the six questions above, does anything else in these landed SSH
   sign-in and host-setup changes need a fix, follow-up, or product decision?

## As the user

1. I connect to a machine on my Tailscale network — directly or through a jump host — and Tailscale asks me to confirm
   the connection in my browser. I expect Farhelm to show the full, clickable link in a dialog and wait while I approve
   it. If it works when the destination machine asks, but silently times out whenever a jump host asks for the same
   approval, I have no clue that a browser check was waiting for me.
2. I update a work host over a slow link or with phone-push authentication. I enter my password right away, the sign-in
   prompt closes, and I spend 30 or 40 seconds approving the push on my phone. SSH lets me in and the host comes online
   moments later, yet Farhelm already told me the update failed because the host's service did not connect in time. I
   did everything right and am left unsure whether the update succeeded or whether to run it again.
3. My first attempt to set up a new Tailscale host failed. I fix or rebuild that machine and choose Re-run (or add it
   again). Farhelm checks the destination I pointed to, finds Farhelm already running there, connects, and clears the
   failed setup. By choosing Re-run, I mean the machine at that destination now, and having Farhelm block a legitimate
   repair or replacement just because an earlier attempt failed would surprise me.
4. I run containers on two or three hosts that I know by name or alias. I delete a container recipe, and Farhelm tells
   me image cleanup failed on "container host 3". Farhelm never shows internal numbers anywhere in the app, so I have no
   idea which machine is switched off or still has a container using the image, and I have to check all of them.
5. Setup stops because Farhelm may have reached another Tailscale machine. The message tells me to check the destination
   in Host settings and choose Retry, and then repeats the error message twice and appends "rerun provisioning to
   continue". The host menu has both Retry and Re-run — one reconnects and the other runs setup again — so conflicting
   instructions on a security-relevant warning make me hesitate, even though the first advice is clear and names a real
   button.
6. An update fails because the host's service refused the connection, and in the exact same instant a fresh reconnect
   reaches a different Tailscale machine. The failed update message tells me Farhelm may have reached another machine,
   so I check the destination and try again. Checking the destination is actually sensible because the newest connection
   did reach another machine, the update failed either way, and retrying shows the original refusal if it persists.
7. Tailscale browser checks now open in the app, jump hosts work regardless of remote shell startup files, tunnel-style
   SSH setups connect, sign-in prompts answered near the end of their timeout still finish, Tailscale setups stay on the
   checked machine, and errors use host aliases. Beyond the six items above, the only noticeable gap is that the host
   guides do not yet mention Tailscale browser checks and still overstate how much a host alias hides an SSH address,
   which Farhelm's regular documentation update will fix.

## Decision

1. **Tailscale browser-check link detection and jump hosts — confident:** Keep waiting for complete lines before
   offering a Tailscale browser-check link; do not guess at unfinished lines after a pause. For jump hosts, add a note
   to the existing high-priority tracked issue about hidden jump-host output so that its fix forwards jump-host output
   live during sign-in, ensures the jump hop prints the browser-check link, and opens the browser-check dialog for jump
   hosts too. Inspecting unfinished lines after a pause was turned down because a network stall in the middle of an
   address looks the same as the end of an address, risking offering a cut-off link during sign-in for a format nobody
   has observed in Tailscale output. Planning a separate jump-host follow-up was turned down because it would duplicate
   the already-tracked fix for hidden jump-host output.
   - _Limits:_ Until that tracked jump-host output fix lands, a jump host that requires its own Tailscale browser check
     still times out (avoidable and already tracked; small, because it requires a jump host that itself demands browser
     checks, and signing in once from a terminal usually satisfies it for a while). A link sent without a trailing line
     break would still be missed (avoidable by adding a pause-based fallback, turned down for the risk of offering a
     cut-off link; small, because documented Tailscale output prints complete lines). Links from self-hosted Tailscale
     control servers are not shown (avoidable by adding custom control-server trust settings, already left out of scope
     by product policy; small).
2. **30-second wait for a host's service after an SSH sign-in prompt — confident:** Plan a follow-up so the 30-second
   window for the host's service to connect starts only once SSH sign-in actually finishes — including if an SSH sign-in
   was already in progress when setup reached its final connection step — matching Farhelm's written product rule, while
   keeping SSH's own sign-in deadlines and ordinary connection retry limits in place. Leaving the current timing and
   changing the written rule was turned down because after you answer a prompt, SSH can legitimately keep authenticating
   for well over a minute (the rest of the two-minute sign-in window, or at least 20 seconds after a late answer), so a
   slow but healthy sign-in alone can consume the entire 30-second window before the host's service gets a chance to
   connect.
   - _Limits:_ If SSH sign-in genuinely stalls after you answer a prompt, setup or Update will report failure later than
     today, up to SSH sign-in's own time limit (necessary, because Farhelm cannot distinguish a slow approval from a
     stalled sign-in until SSH finishes or hits its deadline; small). A host's service that still takes more than 30
     seconds after sign-in finishes will still time out (avoidable with a longer wait; small, because the service is
     already starting while sign-in runs).
3. **Recovering a failed setup of a new Tailscale host — confident:** Leave recovery on explicit Re-run and Add host as
   it is, without comparing against the earlier failed run's Tailscale machine. Pinning recovery to the earlier failed
   run was turned down because Re-run is an explicit user action targeting the current destination; Farhelm already
   checks the current destination afresh, enforces host-identity and ownership checks, and comparing against an earlier
   failed run's SSH keys or network path would falsely block legitimate repairs and rebuilds. Making the Re-run check
   wait for the normal session connection to come up was also turned down because it would add long delays and fail
   whenever that session connection needs a sign-in.
   - _Limits:_ If an earlier failed setup had not yet recorded a host identity, Re-run finds an older Farhelm service
     that is not managed by another Farhelm installation and reports no host identity, and the Tailscale hostname
     switches to a different machine right before Farhelm opens the session connection (or before Re-run itself),
     Farhelm could accept the other machine without warning (avoidable by remembering the earlier failed run's machine
     or waiting for the session connection to verify it; small, because this check installs and changes nothing on any
     machine and requires stacked rare conditions).
4. **Failed container-recipe image cleanup showing an internal host number — confident:** Plan a follow-up so failed
   container-recipe image cleanup names the container host the way it appears in Hosts — using its alias when one is set
   so it never exposes the underlying SSH address — and uses plain wording such as "a removed container host" when that
   host is no longer in your list. Leaving the internal number was turned down because the error asks you to act on a
   specific machine (such as stopping a container or turning on an offline host), and an internal number gives you no
   way to tell which machine needs attention.
   - _Limits:_ If the container host was already removed from your host list before the cleanup error appears, Farhelm
     cannot name which former host it was, and failures from multiple removed hosts look alike (avoidable only by
     keeping permanent records of removed host names; small, because Farhelm guards removal of hosts with pending
     cleanup and there is no host row left to inspect).
5. **Conflicting "rerun provisioning to continue" suffix on the Tailscale mismatch error — confident:** Leave the
   standard setup and Update error wording to be fixed together under the existing high-priority tracked issue, and add
   a note there that failures already naming a specific action (such as Retry) must not also receive a conflicting
   generic Re-run suffix (and where two actions are genuinely needed, the message should explain the order). Scheduling
   a separate follow-up right now was turned down to avoid duplicating an already-tracked high-priority fix or adding a
   one-off exception for one error. Leaving the suffix for good was turned down because every failed setup and Update
   step currently ends with words that name no button in the app.
   - _Limits:_ Until that tracked high-priority issue is fixed, failed setup and Update errors — including this
     Tailscale mismatch error — keep the doubled error message and "rerun provisioning to continue" suffix (avoidable by
     fixing the tracked issue right away; small for this specific error because reaching another machine during setup is
     rare and the right action, Retry, appears clearly first).
6. **Narrow timing race misreporting a Tailscale machine mismatch on failure — confident:** Leave this narrow timing
   race as it is. Tying each refusal specifically to the machine that refused it was turned down because triggering the
   race requires a refusal and a background reconnect starting to reach a different Tailscale machine in that exact
   split second — and when the warning does appear, the latest connection genuinely reached a different Tailscale
   machine (so checking the destination is still accurate advice), while the host's status in Hosts keeps showing the
   real refusal until the reconnect settles.
   - _Limits:_ In that vanishingly rare timing window, a failed run could report the latest connection's Tailscale
     machine change instead of the earlier refusal — or, in the mirror case, if a reconnect starts reaching the checked
     machine right after a different machine refused, report that refusal without mentioning the machine change
     (avoidable by tying each refusal to the machine that refused it; small, because the window is virtually
     unreachable, the run fails either way, and retrying shows the current state).
7. **Anything else needed after these changes — confident:** Nothing else needs a follow-up or product decision beyond
   the six items above; let the next regular documentation update refresh the host guides. Adding extra tracking to stop
   a slow, older connection from finishing right as setup or Update begins its final check was turned down because
   Farhelm already resets any earlier connection when it starts that final check (unless it is waiting for you to sign
   in), verifies that the answering machine matches the checked Tailscale machine, and during an Update rejects an older
   version of the host's service. Editing the host guides right away was turned down because host-guide updates are
   handled together in the regular documentation update.
   - _Limits:_ Until the next documentation update, the host guides omit Tailscale browser checks and overstate where an
     alias hides a host's address (avoidable by editing them now; small, because the browser-check dialog explains
     itself). In a brief instant right as setup or Update begins its final check, a pre-existing connection to the
     checked machine could finish and satisfy setup before a fresh connection is made (avoidable by requiring that final
     check to wait specifically for a newly started connection; small, because real installs take seconds rather than
     finishing instantaneously, an Update still rejects an older host service, and the Tailscale machine check still
     runs). Approving a Tailscale browser link in the final seconds of its two-minute window can still time out
     (necessary, because unlike a typed sign-in prompt, Farhelm cannot see when you click approve in your browser).

## Why

1. Published Tailscale SSH output terminates its browser-check lines with `\r\n`, and `SshObservation::observe_chunk` /
   `tailscale_link` (`crates/farhelm-helm/src/transport.rs`, `crates/farhelm-helm/src/ssh_sign_in.rs`) split on `\n` and
   strip `\r` cleanly. Adding a timer and partial-buffer state to `SignInOutput::read` solves an unobserved format while
   introducing a real hazard: a mid-URL stall across reads would surface a truncated link during sign-in. Meanwhile,
   OpenSSH's `sshconnect.c` redirects a proxy or jump command's stderr to `/dev/null` under `ControlMaster=auto` +
   `ControlPath` + `ControlPersist=60`, which is the exact root cause already queued in
   `review_feedback_queue/jump-host-errors-discarded.md` (`high` bucket). Adding a note there avoids duplicate work
   while ensuring its fix streams jump-host stderr live into sign-in's reader (not only after SSH exits) and passes
   `LogLevel=INFO` through `run_askpass_jump` so a jump host's own Tailscale browser check opens the dialog too.
2. `R-SWJ9D` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`) already specifies that attach uses its 30-second
   window once sign-in finishes. Today `attach_supervisor` (`crates/farhelm-helm/src/provisioning/service.rs`) pauses
   `ATTACH_TIMEOUT` only while `ConnectionStage::WaitingForSignIn`, which `on_question(false)` ends the instant the user
   answers. Because `ssh_sign_in.rs` sets `deadline = deadline.max(Instant::now() + connect_timeout)` — preserving the
   remainder of the two-minute question window when longer than 20 seconds — and then runs `check_master`, a slow but
   healthy authentication can exhaust all 30 seconds before the supervisor has any chance to attach. Keeping the UI
   stage moving to `ConnectingToHost` while exposing an internal sign-in-in-flight flag on host status until
   `transport.sign_in` returns (mirroring `deadlined_attempt`'s `asked` lifecycle in `manager.rs`, including for a
   sign-in already underway when attach begins) is small, remains bounded by sign-in's own deadlines, and aligns the
   code with `R-SWJ9D` (consistent with the 2026-12-24 ruling on wrong written rules).
3. Reading `crates/farhelm-helm/src/provisioning/service.rs` corrected a key premise in the brief:
   `resolve_failed_add_discovery` is never triggered by an automatic background probe. Its only caller is
   `register_discovered`, which runs only on explicit user **Re-run**, **Add host**, or takeover confirmation, after
   `probe_owned` resolves and checks the current Tailscale destination. Pinning a failed run's Tailscale peer
   (`same_peer`, which includes Tailscale network path and SSH keys) across a later **Re-run** would falsely refuse
   legitimate repairs, reinstalls, or path changes and require new retained state and a "start fresh" flow. Existing
   checks (`ProbeObservation::OwnedSupervisor` and `IdentityMismatch`, plus `register()` recording any reported identity
   before dialing sessions) already guard managed or identity-bearing installations. Calling
   `sessions_reach_checked_peer` inside `register_discovered` would block `POST /api/hosts/probe` for up to 30 seconds
   (past its 20-second reply bound) and fail discovery whenever sessions needs sign-in, all for a split-second
   identity-less gap that modifies nothing on any machine.
4. Users identify container hosts by alias or address in Hosts, never by internal SQLite row IDs (matching recent commit
   `e1e44a9c8` / `#6700` for checkout settings). In `crates/farhelm-helm/src/environment/podman/build.rs`,
   `self.0.store.list_hosts()` is already available, just like `crates/farhelm-helm/src/environment/podman.rs` already
   uses when listing leftover containers. Updating both places to share one display-name lookup — using the alias when
   set so no SSH destination leaks, preserving the cleanup error if lookup fails, and falling back to
   `"a removed container host"` rather than `"container host {place}"` — is about ten lines and removes the internal ID
   consistently.
5. The `"rerun provisioning to continue"` suffix, doubled text, internal step labels (`attach-supervisor`), and
   misleading first-step attribution all come from the shared `fail_action` wrapper (`provisioning/service.rs`) and
   `run_section`, affecting every failed setup and Update step. That pattern is already tracked in
   `review_feedback_queue/failed-setup-text-doubled-and-coded.md` (`high` bucket). Routing this through ordinary triage
   of that item avoids duplicate tracking and fixes the pattern rather than special-casing `unchecked_sessions_peer`.
   Adding a note there prevents the finding's proposed `"Choose Re-run in the host's menu"` replacement from
   contradicting errors that specifically direct the user to **Retry** (and clarifies that when both actions are needed,
   the message should explain the order).
6. In `attach_supervisor` (`provisioning/service.rs`) and `dial_once` (`manager.rs`),
   `on_checked_peer(status.dialed_peer.as_deref(), target)` returns `false` only when the newer connection actually
   reached a different Tailscale peer (address, keys, or network path) — never on a healthy same-machine reconnect. Thus
   whenever the mismatch warning appears, checking the destination is accurate advice for the newest connection, while
   `status.state` on the host row continues to show the original refusal and the run fails either way. Triggering the
   race requires a refusal, a fresh dial opening its transport inside the 20 ms polling gap despite refusal backoff, and
   a simultaneous Tailscale peer change; plumbing `refusal_peer` alongside `refusal_attempt` through `ActorStatus`,
   `HostStatus`, and `publish_refresh` adds state complexity for an unobserved, harmless edge case. (Members A and B
   also noted that the cited `product-council/decisions/2026-12-24-rare-harmless-glitches.md` is marked `not reviewed`,
   so this decision rests on the council's principles directly rather than treating it as a maintainer ruling.)
7. Across the plan, report, landing notes, and all eight landed commits (`b6bc939b5`, `0aaa5b58a`, `4062c3892`,
   `183f3b167`, `5d00c45d6`, `5454151dd`, `438916b3c`, `ebd5d94e6`), no other defects warrant a follow-up plan. The two
   host guides (`website/src/content/docs/docs/using/add-a-remote-host.mdx` and `manage-hosts.mdx`) are updated by the
   regular docs refresh, which already reads `CONTRACT/` (`R-REZPK`, `R-SD8RV`) and `releasing/changelog.d/`
   (`tailscale-browser-check.md`, `alias-in-errors.md`). The pre-install connection incarnation overlap spotted in a
   test (`5d00c45d6`, `provisioning.rs`) arose from pairing an already-running fake supervisor with a zero-millisecond
   `FakeBackend::absent` install; in production, setup interrupts an in-progress non-sign-in attempt when entering its
   final wait, real installs take seconds, `on_checked_peer` still verifies the answering peer, and Update's
   `old_build_answered` rejects older builds. The OpenSSH 8.7 floor covers supported systems and is in the release note,
   minor summary omissions in `R-NDRWS` and `R-2A0B1` are already covered by their detail rules, and Member C's
   `run_askpass_jump` `LogLevel=INFO` observation is folded into Q1's note.

## Where the members differed

- **Q1:** In round 1, all three members rejected an idle-pause parser for unfinished lines, but split on jump-host
  browser checks: C chose Option A (leave everything as is), A chose `other` (confident: add a note to
  `review_feedback_queue/jump-host-errors-discarded.md`), and B chose `other` (unsure: plan a separate jump-host
  follow-up). In round 2, both B and C adopted A's proposal (`other`, confident, incorporating C's round-1 Q7
  observation that `run_askpass_jump` also needs `LogLevel=INFO`), making it unanimous and confident. _Script comparison
  correction:_ `scripts/product-council.ts` compares option letters only and never treats `other` as agreement, so it
  reported round 2 as `no majority (compare the other answers yourself)`; reading all three final answers confirms they
  agreed on the exact same decision, so Q1's outcome is **confident**. The best argument against adding the jump-host
  note was C's round-1 view that hidden jump-host stderr is an external OpenSSH limit, which C dropped after seeing
  OpenSSH discards stderr specifically under Farhelm's connection-sharing flags and that the cause is already queued at
  `high` priority.
- **Q2:** In round 1, B and C chose Option B (confident) while A chose Option A (confident), assuming SSH gets at most
  20 seconds after a prompt answer and always leaves at least 10 seconds for attach. After the chair confirmed in round
  2 that `ssh_sign_in.rs` keeps the remainder of the two-minute question window whenever it exceeds 20 seconds (plus
  `check_master`), A moved to Option B (confident), making it unanimous and confident. The best argument against B was
  A's round-1 concern about adding another timing state to a delicate wait when the service starts during sign-in, which
  fell away once slow authentication alone could consume the entire 30-second window.
- **Q3:** In round 1, A and C chose Option A (confident), correcting the brief's premise that discovery is an automatic
  background probe, while B chose Option B (confident: store the failed run's Tailscale peer and require explicit
  confirmation if it changed). In round 2, B moved to Option A (confident), persuaded that explicit **Re-run** / **Add
  host** establishes a fresh user-chosen reference and pinning to the earlier failed run would hinder legitimate repairs
  or replacements. The best argument against A was B's round-1 point that a first encounter with an unowned replacement
  has no prior installation identity to compare, which is outweighed by Re-run being user-initiated, discovery changing
  nothing on the machine, and ownership and identity checks covering managed installations.
- **Q4:** All three members agreed unanimously and confidently on Option B from round 1, so Q4 did not go to debate.
- **Q5:** In round 1, A and C chose Option A (confident; A proposing the note so `"Choose Re-run"` does not contradict
  `"choose Retry"`), while B chose Option B (confident: schedule the existing high-priority queue item immediately). In
  round 2, B moved to Option A (confident) and C explicitly adopted A's note, making it unanimous and confident. The
  best argument against A was B's round-1 point that high-priority triage carries no guaranteed schedule while the
  confusing suffix affects every failed setup and Update step.
- **Q6:** In round 1, A and C chose Option A (confident) while B chose Option B (unsure: publish the answering peer
  alongside the refusal so a mismatch warning never blames a version refusal). In round 2, B moved to Option A
  (confident) after A's code check showed the warning fires only when the newer connection actually reached a different
  Tailscale peer — making the advice valid rather than a false alarm — making Option A unanimous and confident. The best
  argument against A was B's point (and A's observation of the mirror case) that storing peer and refusal together
  prevents any misattribution at modest cost, though all three judged the extra state unjustified for a virtually
  unreachable race.
- **Q7:** In round 1, A and C chose Option A (confident; C noting `run_askpass_jump`'s log level as a small limit) while
  B chose Option B (unsure, avoidable limit), proposing updating the two host guides at the next docs refresh and
  tightening `attach_supervisor`'s incarnation check against a late pre-install connection seen in a test. In round 2, B
  moved to Option A (confident) after verifying the regular docs refresh already reads the landed rules and changelog
  entries, and after A and C showed the incarnation race is gated by connection interruption, `on_checked_peer`, and
  real install durations, making Option A unanimous and confident. (C's jump-host log-level point was folded into Q1's
  note.) The best argument against A was B's round-1 point that matching successful connects by attempt number would
  close even the tiny post-interrupt publication window.

## Members' answers

### Q1: A, first answer

#### As the user

I add a machine on my Tailscale network, and Tailscale wants me to confirm in the browser. Tailscale's starter policy
reportedly asks for this, so it's an ordinary first experience. I want the link on screen, whole and clickable. If the
machine that asks is a jump host on the way, I want the same. I couldn't guess why one works and the other times out.

#### Decision

Leave link detection as it is and don't act on unfinished lines. For jump hosts, add this case to the existing queued
finding about hidden jump-host errors, so that its fix also makes the jump host's Tailscale link open the dialog.

#### Why

Published captures show Tailscale's next message starting on its own line, so the link's line does end. Tailscale's
server code passes the message on unchanged. Guessing after a pause risks offering a cut-off link, to solve something
nobody has seen.

The jump-host gap has a different cause. By published accounts of its source, OpenSSH discards a jump's output under the
connection sharing Farhelm uses. `jump-host-errors-discarded.md` (suggested `high`) already covers that cause. If its
fix passes the output on live, the existing detection should work.

#### What the user would still run into

- Until that fix, a jump host's own check times out. Signing in once from a terminal usually helps for a while.
  Avoidable and already queued. It needs a jump host that itself uses Tailscale's check, so most users won't meet it.
- Links from self-hosted Tailscale servers aren't shown. Avoidable, but the maintainer approved that rule.

#### Doubts

I didn't run OpenSSH or a live Tailscale check. The queued fix could report errors only after a failure, which wouldn't
show the link in time. That's why the note is needed.

Option: other Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I reach my work machine through a gateway that is on Tailscale. Now and then the gateway wants me to approve the
connection in my browser. Farhelm says it's connecting, then gives up, and never says that something is waiting for me.
When the machine itself asks, I get a link. I couldn't guess why one works and the other doesn't.

#### Decision

Keep offering only links from finished lines. Add the jump-host case to the queued finding about hidden jump-host
errors, so that its fix also shows a jump host's Tailscale link while the check is still waiting.

#### Why

All three of us reject guessing at unfinished lines. The jump-host gap is a different problem with a known cause,
already queued as `jump-host-errors-discarded.md` (suggested `high`).

A separate follow-up would work on the same hidden output twice. The note must say two things, or the fix could miss
this case:

- The output has to arrive during sign-in, not only after a failure.
- The jump's own SSH needs a log level that prints the link, as member C noticed under Q7.

#### What the user would still run into

- Until that fix, a jump host's own check times out. Avoidable and queued. It needs a jump host that uses Tailscale's
  check, so a typical user won't meet it.
- Links from self-hosted Tailscale servers aren't shown. Avoidable, but the maintainer accepted it.

#### Doubts

I don't know how common such jump hosts are, or how much work live forwarding is.

#### What changed

My position is the same, with firmer facts. I checked OpenSSH's source: it discards a jump's output under the connection
sharing that Farhelm turns on. Member C calls that limit necessary. It isn't, because Farhelm chooses those settings and
normally puts its own helper in the jump. Member B is right about the gap, but one fix should cover it.

Option: other Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I normally sign in through a company gateway. Sometimes Tailscale asks me to approve the connection in my browser. If
Farhelm just says it's connecting and eventually gives up, I have no clue that someone is waiting for me to do
something.

I'd also expect the link Farhelm offers to be the whole link the host sent.

#### Decision

Keep waiting for a complete line. Plan a separate follow-up to show browser checks requested by a jump host.

#### Why

A pause in the middle of an address is indistinguishable from the end of an address. Opening a shortened link is
particularly undesirable during sign-in. The existing tests exercise split output, and I found no evidence that the
ordinary Tailscale check needs a different parser.

The jump-host problem is more concrete than the brief suggests.
[OpenSSH's proxy implementation](https://github.com/openssh/openssh-portable/blob/master/sshconnect.c#L281-L287)
discards the proxy's error output under the connection-sharing settings Farhelm uses. An idle timer cannot recover those
bytes. Farhelm already supplies a helper for jump hosts. Investigate carrying complete browser-check notices from there
through the existing sign-in machinery.

#### What the user would still run into

A link without a line ending would still be missed. Reliably recognizing one would require another indication that the
address is complete. I found no evidence of this in ordinary use.

Self-hosted control servers remain outside the supported set. Supporting them would require a way to establish which
additional login sites to offer.

#### Doubts

I couldn't establish how frequently Tailscale browser checks occur on jump hosts or how involved forwarding their
notices would be. That could change whether the follow-up is worthwhile.

Option: other Confidence: unsure Limits: small

### Q1: B, final answer

#### As the user

I connect to a work machine through a jump host. Tailscale occasionally asks me to approve the connection in my browser.
I'd expect Farhelm to show me that request whichever machine along the way needs it.

If Farhelm silently times out, I have no reason to suspect that a browser approval was waiting.

#### Decision

Keep waiting for complete lines. Add the jump host's browser check to the existing finding about hidden jump-host
errors, so its fix delivers the link while sign-in is still waiting.

#### Why

A pause in the middle of an address is indistinguishable from the end of an address. Nobody has established that
ordinary Tailscale output needs that guess.

The jump-host problem has an established cause. OpenSSH discards the jump's error output under Farhelm's
connection-sharing settings. The existing `jump-host-errors-discarded.md` finding already identifies that cause and
possible remedies.

The distinction worth recording is timing. Recovering an error after SSH exits would help diagnose a failed connection,
but a browser check needs to reach the dialog while SSH is waiting. The jump client's own log level matters too.

#### What the user would still run into

Until that work lands, a jump host requiring its own browser check can still time out. Most users won't encounter that
combination.

Self-hosted control servers remain unsupported. Recognizing their links would require deciding which additional login
sites to accept. The maintainer has already accepted that limitation.

#### Doubts

None.

#### What changed

A identified an existing finding that covers the underlying problem. I checked it and agree that adding the
live-delivery requirement there is better than commissioning separate work.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I connect to a host on my Tailscale network that requires a browser check to finish signing in. I expect Farhelm to spot
the link Tailscale sends, show it in a dialog with an **Open link** button, and wait while I approve it in my browser.
If Tailscale sent that link without ending the line, Farhelm would show nothing and the sign-in would time out—but
published Tailscale output prints complete lines, so in practice I expect the dialog to open normally.

#### Decision

Leave the line-based detection as it is unless real-world Tailscale output actually omits the trailing newline.

#### Why

Tailscale SSH prints its browser-check notice as complete lines ending in `\r\n`, and OpenSSH relays the server banner
to stderr (guaranteed visible now that sign-in sets `LogLevel=INFO`). `SshObservation::observe_chunk` emits lines on
`\n`, and `tailscale_link` splits on ASCII whitespace, which cleanly strips `\r`.

Option B adds timer and partial-buffer state to `SignInOutput::read` for a format nobody has observed, while introducing
a real failure mode: if output stalls mid-URL across reads, an idle-pause parser can surface a truncated URL and then
swap it when the remaining bytes arrive. An idle parser also cannot help when OpenSSH hides a jump host's stderr. Per
Principle 15, we should rely on the existing automated tests rather than scheduling a manual live-Tailscale check.

#### What the user would still run into

- If Tailscale ever changed its output to omit the trailing newline, the dialog would not open and sign-in would time
  out. Avoidable by adding an idle-pause fallback, but small because published Tailscale output terminates lines with a
  newline.
- A jump host requiring its own Tailscale browser check may still time out if OpenSSH discards the jump process's output
  (necessary where OpenSSH hides it).
- Self-hosted Tailscale control servers are not recognized (avoidable, already accepted, small).

#### Doubts

None, unless real-world Tailscale usage surfaces a different output format.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I connect to a host on my Tailscale network that wants a browser check to finish signing in. I expect Farhelm to show
the full link with an **Open link** button and wait while I approve it—whether the check comes from the destination host
or from a jump host on the way. I would not expect one to work and the other to silently time out.

#### Decision

Keep line-based link detection as it is without acting on unfinished lines. For jump hosts, note this case on the
existing high-priority queued finding about hidden jump-host output so its fix forwards jump-host output live during
sign-in and opens the browser-check dialog too.

#### Why

All three of us agree that Tailscale SSH prints complete lines ending in `\r\n` and that an idle-pause parser risks
offering a truncated link during a mid-chunk stall.

Member A caught that the jump-host gap shares the exact root cause already tracked in
`review_feedback_queue/jump-host-errors-discarded.md` (`high` bucket): OpenSSH sends a jump or proxy command's stderr to
`/dev/null` under `ControlMaster=auto` + `ControlPath` + `ControlPersist=60`. Unlike Member B's separate follow-up,
adding a note to `jump-host-errors-discarded.md` avoids duplicating that work while ensuring its fix streams jump-host
stderr live into sign-in's reader (and passes `LogLevel=INFO` through `run_askpass_jump`) rather than only reporting
errors after failure.

#### What the user would still run into

- Until `jump-host-errors-discarded.md` is fixed, a jump host's own Tailscale browser check still times out (avoidable,
  already queued, small because it requires a jump host that itself demands browser checks).
- A link sent without a trailing newline would still be missed (avoidable, small with no real-world evidence).
- Self-hosted Tailscale control servers remain unrecognized (avoidable, already accepted, small).

#### Doubts

None.

#### What changed

Changed from Option A to `other`, adopting Member A's proposal. Checking
`review_feedback_queue/jump-host-errors-discarded.md` confirmed that jump-host output loss is already a queued
`high`-priority issue, and noting live forwarding there solves jump-host browser checks at the root cause without a
separate follow-up.

Option: other Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I update a host, type my password, and approve a push on my phone. SSH takes maybe 15 seconds to let me in. I expect the
update to finish. If it said "failed" while the host then connected, I'd be puzzled and choose Re-run.

#### Decision

Keep the timing, and correct the written rule to say that the 30 seconds start when the sign-in question closes.

#### Why

I'd almost never see this. After my last answer, SSH gets at most 20 seconds, so at least 10 of the 30 remain. The
host's service was also started before the question appeared. It has been starting up while I typed and while SSH signed
me in. To fail, a healthy host would have to be slow through all of that and then another 10 seconds.

If I'm asked a second question, such as a code after the password, the 30 seconds start again.

Changing the timer is probably small, but it adds another timing state to a delicate wait for almost no gain. The
maintainer has agreed to correct written rules that are wrong, and this one describes a precision that nobody needs.

#### What the user would still run into

A host with both a slow sign-in and a very slow start can be reported as failed although it connects moments later.
Avoidable, by adding SSH's own time to the wait. A typical user won't meet it. Nothing is lost, and Re-run recovers.

#### Doubts

A very overloaded host could need longer. A flat 30 seconds after sign-in might not be enough for it either.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I update a work machine and type my password. The server then sends a push to my phone, and I take 40 seconds to find it
and approve. SSH lets me in, but Farhelm has already said the update failed. A moment later the host is connected. I did
everything right, and now I don't know whether to run it again.

#### Decision

Give the host its full 30 seconds after SSH has finished signing in, as the written rule already says.

#### Why

A sign-in that needs a push approval is ordinary at work. SSH can wait for it without asking Farhelm another question,
so the 30 seconds run while I'm still signing in.

The wait stays limited, because sign-in has its own time limit. Farhelm already knows when sign-in ends, so setup and
Update only need to be told. That must include a sign-in that was already under way when they started waiting.

#### What the user would still run into

- If sign-in stalls after my answer, the failure is reported later than today, up to sign-in's own limit. This is
  necessary, because Farhelm can't tell a slow approval from a stalled one.
- A host that needs more than 30 seconds after sign-in is still reported as failed. Avoidable with a longer wait, but
  its service has been starting during sign-in too, so few would meet it.

#### Doubts

None that would change the decision.

#### What changed

I was wrong on a fact that my answer depended on. I said SSH gets at most 20 seconds after the last answer, which would
leave at least 10. The code gives it 20 seconds or the rest of the question's two minutes, whichever is longer. After a
prompt answer that is well over a minute, so sign-in alone can use up the whole wait. Members B and C are right.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm updating a remote host over a slow connection. I answer the verification question promptly, wait, and get a message
saying Farhelm couldn't connect to the service. A little later the host comes online.

I'd wonder whether the update succeeded and whether I should run it again.

#### Decision

Give the host its full 30 seconds to come online after SSH finishes signing in. Keep SSH's own time limits and report a
failed sign-in separately.

#### Why

The argument for leaving this alone understates the problem. After an answer, SSH gets at least 20 seconds, **or the
remainder of the question's two minutes if that's longer**. Farhelm also checks that the authenticated connection is
usable afterward. A slow sign-in alone can therefore exhaust the entire attach window.

The connection manager already knows when sign-in settles. Have it make that distinction available to setup and Update,
including for a sign-in already underway when they start waiting. Keep the overall wait bounded across ordinary
connection retries.

The written rule describes the behavior I'd want. Changing it would preserve a misleading failure and an unnecessary
second attempt.

#### What the user would still run into

A stalled sign-in can leave setup waiting longer than today. That's the cost of allowing a slow but successful sign-in
to finish. SSH still has a deadline, and a host that never comes online still needs a cutoff.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I'm updating a host. I enter my password immediately, then spend half a minute approving the login on my phone. Farhelm
reports that the host's service failed to connect even though I'm still finishing sign-in.

I'd wonder whether I should interrupt the approval, try again or wait for the host to appear.

#### Decision

Give the host its full 30 seconds to connect once SSH has finished signing in. Keep SSH's own deadlines.

#### Why

A makes a useful point that the service can start while I'm answering the question. But the service can be completely
ready and still be unreachable until SSH finishes.

After an early answer, SSH retains the remainder of the question's two minutes when that's longer than 20 seconds.
Farhelm also checks that the authenticated connection works. A slow sign-in alone can consume the entire attach window.

The connection manager already knows when authentication finishes. Let setup use that information while keeping the
visible prompt state accurate and ordinary connection retries bounded. This also covers an authentication attempt
already underway when setup reaches its final step.

The written rule describes useful behavior. Correcting it to match today's timer would preserve a misleading failure.

#### What the user would still run into

A genuinely stalled authentication can take longer to report than today. Allowing a slow but successful authentication
to finish requires waiting. Both authentication and the subsequent connection still have deadlines.

#### Doubts

None.

#### What changed

The chair confirmed that 20 seconds is a minimum allowance after an answer. That rules out A's argument that a healthy
service always has at least ten seconds left to connect.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I am setting up or updating a host over a slow link, a jump host, or slow multi-factor authentication. Farhelm prompts
me to sign in, I enter my answer, and the prompt closes. SSH takes 15–20 seconds to finish authenticating, and then the
newly started Farhelm service on the host needs 12–15 seconds to come up and connect. Setup fails with a connection
timeout even though both SSH and the host were completely healthy.

#### Decision

Plan a follow-up so the 30-second window for the host to connect starts only after SSH sign-in actually finishes, not
when the sign-in prompt closes.

#### Why

Farhelm's written rule (`R-SWJ9D`) already promises the full 30-second attach window once sign-in finishes, and PR 1
(`b6bc939b5`) just gave SSH up to 20 seconds after an answer so slow authentication completes. Today `attach_supervisor`
(`provisioning/service.rs`) clears its deadline only while `ConnectionStage::WaitingForSignIn`, which
`on_question(false)` ends the instant the answer is sent—letting those 20 seconds of post-answer SSH authentication eat
two-thirds of the 30-second attach budget.

The fix is small and safe: keep the UI stage moving from `WaitingForSignIn` to `ConnectingToHost` when the prompt
closes, while tracking an internal flag on host status (mirroring `deadlined_attempt`'s `asked` lifecycle in
`manager.rs`) until `transport.sign_in` actually returns. Because `sign_in` enforces its own bounded deadlines, attach
cannot hang. Consistent with the 2026-12-24 ruling on wrong written rules, when code and spec disagree and the spec
describes the right product behavior, we should fix the code.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: C, final answer

#### As the user

I am setting up or updating a host over a slow link, a jump host, or slow multi-factor authentication. I answer the SSH
sign-in prompt quickly, the prompt closes, and SSH takes 25–35 seconds to finish authenticating. Setup times out saying
it could not connect to the host's service—even though the service is healthy and connects moments later—leaving me
wondering whether the update succeeded and tempted to re-run it needlessly.

#### Decision

Plan a follow-up so the 30-second window for the host's service to connect starts only once SSH sign-in actually
finishes, not as soon as the sign-in prompt closes.

#### Why

Member A's argument for Option A rests on a mistaken bound: after an answer, `ssh_sign_in.rs` sets
`deadline = deadline.max(Instant::now() + connect_timeout)`, leaving up to the remainder of the two-minute question
window (over 100 seconds after a quick answer), plus the final `check_master` check. A slow sign-in alone can therefore
exhaust the entire 30-second `ATTACH_TIMEOUT` before the host's service even gets a chance to attach.

Meanwhile, `R-SWJ9D` already specifies the right behavior, and the fix is small: keep the UI stage moving to
`ConnectingToHost` when the prompt closes while exposing an internal flag on host status until `transport.sign_in`
returns (mirroring `deadlined_attempt`'s `asked` lifecycle in `manager.rs`). Because `sign_in` enforces its own
deadlines, attach remains bounded.

#### What the user would still run into

A stalled sign-in will make setup or Update wait longer before failing than it does today. That is necessary: Farhelm
cannot distinguish a slow healthy sign-in from one that will fail until SSH finishes or hits its own deadline.

#### Doubts

None.

#### What changed

Held Option B and updated `Limits` from `none` to `necessary` following Member B's point about the inherent wait cutoff.
Member A's main argument does not hold once `deadline.max(...)` is accounted for: post-answer SSH authentication is not
capped at 20 seconds and can consume the whole 30-second attach window.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

Setting up a new Tailscale machine failed near the end. I choose Re-run, or add it again. Farhelm finds itself running
there and says setup is complete. That's what I want. I'd care only if it had quietly connected me to some other
machine.

#### Decision

Leave it as it is.

#### Why

The brief calls this an automatic discovery. In the code it happens only when I choose Re-run or add the host again.
That press looks up the Tailscale machine afresh and checks that one before marking the setup completed. Farhelm is
therefore accepting a machine it has just checked, at the destination I gave.

Comparing with the machine from the earlier failed attempt would be wrong in ordinary cases. If I had replaced the
machine or corrected the name, Re-run should use the new one.

What remains is the few seconds between that check and the sessions connection. The name would have to move to another
machine in that time. If the discovered Farhelm reported its identity, the mismatch is still caught. Closing the rest
would make adding a running host wait for the sessions connection, and sometimes fail, for a case nobody has reported.

#### What the user would still run into

If the name moves within those seconds, and the Farhelm found there is too old to give a usable identity, the host could
be connected to another machine without a warning. Avoidable, by reusing the check that setup runs already have. It
needs two unlikely things at once, and nothing is installed or changed by it.

#### Doubts

The maintainer cares about acting only on checked machines, and may want the same check everywhere for consistency.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

Setup of `build` failed. I fix or replace the machine and choose **Re-run**. Farhelm finds itself running there and
clears the failure. By choosing Re-run I meant the machine that `build` leads to now, so that's the result I want.

#### Decision

Leave it as it is.

#### Why

Re-run always means the current destination. If Farhelm isn't running there, Re-run checks that machine and plans a
setup for it, without comparing it with the failed attempt. It would be odd to object only when Farhelm is already
running there.

The machine isn't unchecked either. Re-run looks it up afresh and contacts it before it accepts anything.

Member B's comparison would also raise false alarms. Farhelm treats a changed SSH key or network path as a possible
different machine. Reinstalling a broken machine and choosing Re-run would then lead to an extra question about
something I did on purpose.

#### What the user would still run into

The name could move to another machine in the moments between that check and the sessions connection. If the Farhelm
that was found gave no usable identity, I'd get no warning. Avoidable, by checking the sessions connection afterwards.
It needs two unlikely things at once, and nothing is installed or changed, so a typical user won't meet it.

#### Doubts

The maintainer may want one same-machine check everywhere, for consistency.

#### What changed

Nothing. Member B's best point is that a first encounter with a replacement has no recorded identity to compare. That's
true, but a replacement that already runs Farhelm is either managed by another Farhelm, which is refused or needs Take
over, or is a machine I set up to use. In the second case, connecting to it is what I asked for.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I tried to set up a machine called `build`, and setup failed. Later I choose **Re-run**. In the meantime someone has
replaced that machine and given its name to the replacement.

If Farhelm now says the original setup completed, I'd assume I was back on the machine I checked. I might start work
there without looking any further.

#### Decision

Only mark the failed setup completed when Farhelm can establish that recovery reached the machine checked for that
setup. If the machine changed, explain that and let me explicitly start fresh against the current destination.

#### Why

The recovery path I found is triggered by another discovery request, including **Re-run**. An ordinary background
reconnect alone doesn't perform this reconciliation.

That distinction makes the problem less frequent, but it doesn't make the completion truthful. Discovery can register
connection details and fill in a previously unknown installation identity before it changes the failed run to completed.
An existing identity protects some cases. It cannot protect the first encounter with a replacement.

Keep the checked machine with the retained failed run and compare it before accepting recovery. A fresh, deliberate
setup must remain possible after a legitimate replacement.

#### What the user would still run into

A changed network path or SSH key can require a fresh check even when the hardware hasn't changed. Farhelm cannot
establish continuity from the name alone. The user should be able to proceed after reviewing the new destination without
removing the host or losing its settings.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I tried setting up a machine and it failed. I've since repaired or replaced it. I choose **Re-run**, and Farhelm finds
an installation already running at the destination I selected.

I'd expect it to use that installation if it passes the usual checks. Having to remove the host or approve the
replacement again solely because an earlier setup failed would surprise me.

#### Decision

Keep discovery recovery as it is. Treat **Re-run** as a fresh check of the selected destination, subject to the existing
installation identity checks.

#### Why

The premise that a background discovery silently converts an old failure to success is wrong. The recovery path follows
an explicit discovery request. It resolves and checks the current Tailscale machine before accepting the installation.

The earlier failed run is therefore the wrong reference for deciding whether this new request reached the intended
machine. Preserving that earlier machine as a requirement would make legitimate recovery harder.

There is a separate gap between fresh discovery and the sessions connection. Closing it would require waiting for that
connection or arranging another verification afterward. Waiting can interfere with discovery's own deadline and
introduce a sign-in requirement where discovery currently succeeds.

#### What the user would still run into

If the discovered installation supplies no usable identity and its Tailscale name changes machines before the sessions
connection arrives, Farhelm could accept the other machine without warning. Avoiding that requires checking the sessions
connection against the fresh discovery.

That combination is unusual, and discovery installs nothing. I would leave it.

#### Doubts

None.

#### What changed

A and C persuaded me that the user's fresh request establishes a new point of reference. My earlier proposal protected
the previous attempt at the expense of deliberately recovering a replaced machine.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

My first attempt to set up a new Tailscale host failed. Later, after fixing the host or letting it finish starting, I
click **Re-run** (or try adding it again). Farhelm checks the host, finds Farhelm already running there, connects to it,
and clears the old failed setup. Nothing is installed or changed on any machine during that check, and if Farhelm had
already recorded an installation identity for that host, a different installation is still caught.

#### Decision

Leave discovery recovery as it is, without adding a Tailscale machine check before marking a prior failed setup
completed.

#### Why

Checking `provisioning/service.rs` corrects an important premise in the brief: `resolve_failed_add_discovery` is not
triggered by an automatic background probe. Its only caller is `register_discovered`, which runs only when the user
explicitly initiates a probe (**Re-run** or **Add host**) or confirms a takeover.

Comparing a fresh **Re-run** against an earlier failed run's Tailscale peer would actually hurt users who rebuilt or
replaced a broken Tailscale node and clicked **Re-run** to finish setup. As for the window between `probe_owned`'s check
and the sessions connection that follows `register_discovered`, `register()` already records any reported installation
identity before dialing sessions, so a machine switch is caught for modern supervisors. The only remaining gap requires
a failed identity-less setup, a Re-run discovering a version-skewed or identity-less supervisor, _and_ the Tailscale
name moving in the split second before sessions dials—with no files changed on either machine. Calling
`sessions_reach_checked_peer` inside `register_discovered` would block `POST /api/hosts/probe` for up to 30 seconds
(past its 20-second reply bound) and fail discovery whenever sessions needs a sign-in.

#### What the user would still run into

If a prior failed setup recorded no identity, **Re-run** discovers an older or identity-less Farhelm, and the Tailscale
name moves to another machine right before the sessions connection dials, the old failed setup flips to completed
without checking that sessions reached the same peer. Avoiding this would require blocking discovery on the sessions
connection or adding async post-discovery verification; small because it needs stacked rare conditions and changes
nothing on either machine.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

My first attempt to set up a new Tailscale host failed. After fixing or rebuilding that machine, I click **Re-run** (or
try adding it again). Farhelm checks the destination now, finds Farhelm already running there, connects, and clears the
old failed setup. Nothing is installed or changed on any machine during that check, and if Farhelm already knew the
host's installation identity—or if another Farhelm owns that machine—it still stops and asks.

#### Decision

Leave discovery recovery as it is, without adding a Tailscale machine check before marking a prior failed setup
completed.

#### Why

Member B's scenario—replacing a machine after a failed setup and clicking **Re-run**—is less risky than it sounds and
costly to guard. First, `resolve_failed_add_discovery` runs only on an explicit user probe (**Re-run** or **Add host**),
and discovery modifies nothing on any machine. Second, a replacement already managed by another Farhelm triggers
`ProbeObservation::OwnedSupervisor` (refusal or explicit takeover confirmation), and a row that already recorded an
installation identity triggers `IdentityMismatch`.

Pinning a _failed_ run's Tailscale peer across a later **Re-run** would also misfire in ordinary recovery: `same_peer`
includes Tailscale's network path and SSH keys, so rebuilding a broken host or changing its network path before clicking
**Re-run** would be refused and require new retained state plus a new "start fresh" confirmation flow. As for the brief
gap between `probe_owned` and the background sessions dial, `register()` records any reported identity first; blocking
`POST /api/hosts/probe` up to 30 seconds for an identity-less or version-skewed supervisor switching machines in those
milliseconds is not worth the latency and sign-in failures.

#### What the user would still run into

If a prior failed setup recorded no identity, **Re-run** discovers an unowned older or identity-less Farhelm, and the
Tailscale name switches machines right before the sessions connection dials (or before **Re-run**), the failed setup
clears without comparing Tailscale peers. Avoidable by storing failed-run peers or blocking discovery on the sessions
dial, but small because it needs stacked rare conditions and changes nothing on any machine.

#### Doubts

None.

#### What changed

Held Option A. Member B's case for remembering the failed run's Tailscale peer does not outweigh the false refusals on
legitimate rebuilds or Tailscale path changes, given that **Re-run** is user-initiated, changes nothing on the machine,
and already checks recorded installation identities and other-helm ownership.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I have two machines that run containers. I delete a recipe, and Farhelm says it couldn't clean up on "container host 3".
One of them may be switched off, or may still have a container using the image. I need to know which. The app shows me
names, so "3" tells me nothing, and I'd have to check both.

#### Decision

Show the container host's name as it appears in Hosts. If it's no longer listed, say "a container host that is no longer
in your list".

#### Why

The message asks me to do something on a particular machine and then doesn't identify it. A switched-off machine or an
image still in use are ordinary reasons for this failure, so it isn't an exotic error.

The fix is very simple. The container listing already looks up the same name in the same way, and falls back to the
number only when the host is gone. Farhelm also just made checkout settings show host names beside numbers for the same
reason. One shared way of naming a container host would cover both places and stop the number from coming back.

The alias must be used where there is one, so that this doesn't start showing the SSH address the alias replaces.

#### What the user would still run into

If the host was removed from the list, the message can't say which one it was. Avoidable only by keeping the names of
removed hosts. A typical user won't meet it, because it needs leftover images on a host they already removed.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I'm deleting a recipe I used on several machines. Farhelm says it couldn't remove an image from “container host 3”. I
know those machines as `work`, `build` and `test`. I have no idea which one needs attention.

If the image is still in use, I need to know where to look before I can finish deleting the recipe.

#### Decision

Use the name shown in Hosts, including its alias, for each container host whose cleanup failed. Say “a removed container
host” when the entry is gone.

#### Why

The useful information here is which machine I can go and fix. Whether the message exposes an SSH address is beside the
point.

The cleanup code already reports failures separately by host. Nearby code that lists leftover containers already looks
up the corresponding display names. Use the same convention, and preserve the original cleanup error even if looking up
a name fails.

This is a small change to an error someone actually needs to act on. It doesn't justify keeping permanent records of
removed machines.

#### What the user would still run into

If several removed hosts produce failures, their descriptions may be indistinguishable. Retaining their former names
would solve that.

This seems small. Ordinary removal protects hosts with outstanding cleanup, and a record that only describes a past
failure normally requires no remote cleanup. A missing entry also gives the user no corresponding row to act on.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I delete a container recipe, and cleaning up its images fails on one of my container hosts—for instance, because a
container is still using the image or that host is unreachable. The error tells me cleanup failed on "container host 3."
Farhelm never shows host numbers in the app, so if I have more than one container host, I am left guessing which machine
to inspect.

#### Decision

Plan a follow-up so failed recipe image cleanup names the container host by its alias or name when it is still in your
host list, and falls back to plain wording such as "a removed container host" when it is no longer listed.

#### Why

Users know their hosts by alias or address, never by internal SQLite row IDs; commit `e1e44a9c8` just applied this same
principle to checkout settings. The fix in `environment/podman/build.rs` is about ten lines: `self.0.store.list_hosts()`
is already available there, matching what `environment/podman.rs:1087–1095` already does when listing leftover
containers. While touching this, `environment/podman.rs:1091` can adopt the same plain removed-host fallback instead of
`container host {place}` so both places follow one standard.

#### What the user would still run into

If the container host has already been removed from your host list before the cleanup error is formatted, Farhelm cannot
name which former host it was and shows "a removed container host" instead. That is necessary because Farhelm deletes
the host's stored name when you remove it.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

Setup stopped because Farhelm may have reached another machine. The message tells me to check the destination and choose
Retry, and then ends with "rerun provisioning to continue". I'd wonder whether that's a third thing to do, and I'd look
for a button with that name. I'd probably still follow the first advice, which is clear.

#### Decision

Fix it with the queued finding, for all setup and Update errors together. Add a note there that an error with its own
advice must not also get the general advice.

#### Why

The odd ending appears on every failed setup and Update step, so removing it from one message fixes the instance and not
the pattern. The queued finding already covers the whole problem, including the code-like step names and the text shown
twice, and it suggests the `high` bucket. A second plan would duplicate it.

The note matters. The finding proposes replacing the ending with "Choose Re-run in the host's menu". Added to this
error, that would name a real button that contradicts "choose Retry". A reader could then run setup again before
checking the destination.

#### What the user would still run into

Until the queued finding is fixed, failed setups and Updates end with words that name no button. Avoidable, and the fix
is already queued. For this error it's a small annoyance, because the correct advice comes first and Retry is in the
host's menu.

#### Doubts

If that finding would otherwise sit for a long time, it should move up, because failed first setups are where users most
need clear text.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I'm told to check the destination and choose **Retry**, and then to "rerun provisioning". The menu has both **Retry**
and **Re-run**, so I'd hesitate. I'd probably follow the first advice, because it's specific and names a real button.

#### Decision

Fix it through the queued finding, for all setup and Update errors together. Add a note there that an error with its own
advice must not also get the general one.

#### Why

All three of us want the same single fix. The only disagreement is whether this review should move it ahead of the other
high-priority findings.

I don't think it has grounds to. This plan added one rare error to a problem that every failed setup already had. The
reasons for doing it soon are in the finding already, and triage can weigh them against its neighbors. This review
hasn't looked at those.

The note is what this review can add. The finding suggests ending these errors with "Choose Re-run in the host's menu".
On this error, that would name a real button that contradicts **Retry**, which is worse than today's vague words.

#### What the user would still run into

Until then, this error ends with words that name no button. Avoidable by doing the queued fix now. A typical user won't
meet this particular error, and its correct advice comes first. The same ending on other failed setups is more common,
but it's older than this plan and already queued.

#### Doubts

Member B is right that nothing says when the finding will be handled. If it would wait for months, doing it now would be
better.

#### What changed

Nothing in the decision. Member B's example of two real buttons side by side makes the note more important. It doesn't
show that this should go before other high-priority work.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

Setup tells me that my sessions may be connected to another machine. It says to check the destination and choose
**Retry**, then tells me to “rerun provisioning”. The menu has both **Retry** and **Re-run**.

I'd hesitate. One reconnects the host and the other can start installation again. This is a particularly bad time to
leave me guessing which one I should use.

#### Decision

Schedule the existing high-priority finding for a shared fix now. Give each failure one explanation and the appropriate
next action, using the names of the controls I can actually choose.

#### Why

The queued finding covers more than an awkward suffix. The same message appears twice, includes an internal step name,
and can blame a step that never started. The new machine warning illustrates why generic recovery advice is actively
confusing.

The shared failure formatter knows the operation, and the specific failure is where Farhelm knows whether reconnecting,
signing in or repeating setup would help. Preserve that information through to the progress display.

There's no reason to create a second queue item or make a Tailscale-only exception. I would bring the existing work
forward because it affects every failed setup and Update.

#### What the user would still run into

Some repairs really do require two actions. For example, signing in can restore the connection while the failed setup
still needs **Re-run**. Farhelm should explain the sequence when both are needed.

#### Doubts

Ordinary triage would achieve the same result if this item is already about to be scheduled. I found its priority, but
no commitment to when it will be handled.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

Farhelm warns that it may have reached another machine. It tells me to check the destination and choose **Retry**, then
adds “rerun provisioning to continue”.

The menu has both **Retry** and **Re-run**. I'd hesitate because reconnecting and repeating an installation are
different actions.

#### Decision

Leave the shared fix with the existing high-priority finding. Add a note that failures giving specific recovery
instructions must not acquire contradictory general advice.

#### Why

The existing finding already covers the repeated message, internal step names, misleading first-step failures and
generic ending. Those problems should be addressed together.

Its suggested replacement needs one qualification. Appending “Choose Re-run” to every failure would make this particular
message more confusing by explicitly naming two different controls.

The correct remedy depends on what failed. A failure that already tells me how to reconnect should keep that advice.
Where reconnecting and repeating setup are both needed, explain the order.

The new mismatch message supplies a useful example for the existing work, but it doesn't establish a separate scheduling
priority.

#### What the user would still run into

Until the queued fix lands, failed setup and Update steps retain the confusing ending. Bringing the finding forward
would shorten that period. For this particular warning, the intended action is already stated clearly first, and
reaching a different machine during setup is unusual.

#### Doubts

None.

#### What changed

I previously favored scheduling the shared fix immediately. A's observation about the proposed replacement identifies
what this review can usefully add. The finding is already high priority, and I found no evidence that ordinary triage
would leave it unattended.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Setup or Update stops because a Tailscale host resolved to a different machine. The error tells me to check the host's
destination in Host settings and choose **Retry**, and then immediately contradicts itself by adding "rerun provisioning
to continue"—naming a button that does not exist—while printing the whole message twice.

#### Decision

Leave this to ordinary triage of the existing high-priority review-queue item so the shared error wrapper is fixed once
across all setup and Update failures.

#### Why

The misleading suffix, internal step labels (`attach-supervisor`), and doubled text all come from the shared
`fail_action` wrapper (`provisioning/service.rs`) and `run_section` in the app, affecting every failed setup and Update
step—not just the new Tailscale mismatch message. That broader problem is already tracked with a clear diagnosis and fix
in `review_feedback_queue/failed-setup-text-doubled-and-coded.md` in the `high` bucket.

Planning a separate follow-up here would either duplicate that queue item or invite a one-off special case on
`unchecked_sessions_peer`, against "fix the pattern, not the instance." When the queued item is worked, it should ensure
failures that already supply their own specific remedy (such as **Retry**) do not have a conflicting **Re-run**
instruction appended.

#### What the user would still run into

Until `failed-setup-text-doubled-and-coded.md` is triaged and fixed, failed setup and Update errors—including this
Tailscale mismatch error—keep the doubled wording and "rerun provisioning to continue" suffix. Removing that interim
period would mean fixing the queued item right now; for this rare Tailscale mismatch message specifically, waiting for
ordinary triage of an already-high-priority item is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

Setup or Update stops because a Tailscale host may have reached another machine. The error tells me to check the
destination in Host settings and choose **Retry**, then immediately adds "rerun provisioning to continue"—naming no
button in the app—while showing the whole message twice.

#### Decision

Leave this to ordinary triage of the existing high-priority review-queue item so the shared error wrapper is fixed once
across all setup and Update failures, and add a note there that an error carrying its own specific remedy must not also
get a conflicting **Re-run** suffix.

#### Why

All three of us agree on fixing the shared `fail_action` / `run_section` wrapper rather than patching
`unchecked_sessions_peer` alone. The only difference is whether to route it through the existing `high`-bucket finding
`review_feedback_queue/failed-setup-text-doubled-and-coded.md` (Option A) or schedule a separate follow-up from this
review now (Option B).

Because `failed-setup-text-doubled-and-coded.md` already covers the full pre-existing pattern—duplicated text, code-like
step names, wrong first-step attribution, and the "rerun provisioning" suffix—at `high` priority, leaving it in that
queue item avoids duplicate tracking and lets triage prioritize it alongside other `high` findings. Adding Member A's
note prevents its proposed `"Choose Re-run in the host's menu"` replacement from contradicting errors that specifically
tell the user to choose **Retry**.

#### What the user would still run into

Until `failed-setup-text-doubled-and-coded.md` is triaged and fixed, failed setup and Update errors keep the doubled
wording and "rerun provisioning to continue" suffix. Removing that wait would mean scheduling the queued item
immediately; for this rare Tailscale mismatch case, leaving it to ordinary `high`-bucket triage is small.

#### Doubts

None.

#### What changed

Held Option A and explicitly adopted Member A's note on `failed-setup-text-doubled-and-coded.md` so specific remedies
like **Retry** never get a conflicting **Re-run** suffix. Member B's argument for scheduling now does not justify
duplicating or bypassing an already-queued `high`-priority item.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I can't come up with a realistic situation. An update fails, and in that same instant Farhelm reconnects and reaches a
different machine. I'd read that it may have reached another machine, check the destination, and try again. I'd have
tried again in any case.

#### Decision

Leave it as it is.

#### Why

The case is even narrower than the brief says. Reconnecting at the wrong instant isn't enough. The message appears only
if the newer connection also reached a different Tailscale machine, or the same one with changed keys or a changed
connection method. If it reached the same machine as before, the real failure is shown.

So when the message does appear, it's true of the newest connection, and checking the destination is useful advice. Only
the first cause goes unmentioned. The run failed either way, and nothing is lost.

Recording a machine for every attempt would add state to a part that's already hard to reason about, to improve one
sentence in a race nobody has seen.

One correction to the evidence: the cited decision on rare, harmless glitches is marked "not reviewed", so it isn't a
maintainer ruling. The council's principles lead to the same answer without it.

#### What the user would still run into

A failed run could, extremely rarely, name the changed machine and not the first cause. Avoidable, by remembering which
machine answered each attempt. A typical user will never see it, and trying again shows the real cause if it persists.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I can't come up with a realistic situation. The update would have to fail, and in the same instant the host would have
to reconnect to what looks like a different machine. I'd be told to check the destination, which would be sensible
advice at that point.

#### Decision

Leave it as it is.

#### Why

Member B worries that a plain version problem could be reported as a wrong machine and send me in the wrong direction. A
reconnect alone can't cause that. The warning appears only if the newest connection reached a machine whose address,
keys or network path differ from the ones checked. If it reached the same machine, I see the real reason.

So the warning is based on something real, even when it isn't what ended the run. The run failed either way, and nothing
is lost.

Keeping the machine together with each result is a reasonable design and probably modest work. It still adds state to a
delicate part, for a race nobody has seen.

#### What the user would still run into

- Extremely rarely, a failed run names the changed machine and not the first cause.
- The reverse could happen too: a refusal from another machine could be shown as if it came from the checked one.

Both are avoidable by storing the machine with each result. A typical user will never see either, and trying again shows
the current state.

#### Doubts

None.

#### What changed

Nothing in the decision. Member B's description of how the remembered machine and the result can come apart is correct,
and it made me notice the reverse case. That case needs the same rare timing, so it doesn't tip the balance.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

An update fails just as the host reconnects. Farhelm warns that it may have reached another machine. I'd stop using that
host and investigate its address and keys. If the real problem was simply an incompatible Farhelm version, that warning
would send me in entirely the wrong direction.

#### Decision

Keep the machine that answered together with the result of that connection attempt. Report a mismatch only on the
evidence from that attempt.

#### Why

A wrong-machine warning carries more weight than an ordinary connection error. I want to be able to take it seriously
every time.

The connection manager currently replaces the remembered machine when a transport opens, before the new result arrives.
A background connection can leave the previous refusal visible during that interval. Reading the host's state in one
operation therefore doesn't guarantee the two facts belong together.

Publishing the answering machine alongside the refusal would address this without keeping a history of every attempt.
The setup path that finds Farhelm already running should also use that same result when deciding whether a refusal came
from the checked machine.

The cited rare-glitches decision is marked unreviewed in the available commit. The reviewed decision about truthful
messages is more persuasive here.

#### What the user would still run into

The host can reconnect successfully after the failed attempt. The earlier failure and the current connection can
legitimately differ. Farhelm cannot make an earlier attempt succeed retroactively.

#### Doubts

The timing is narrow and no occurrence is documented. I'd reconsider if keeping the facts together required substantial
additional connection-management state.

Option: B Confidence: unsure Limits: necessary

### Q6: B, final answer

#### As the user

An update fails and Farhelm says the connection may have reached another machine. I'd check the destination before
trying again. If the host also showed an incompatible version, I might wonder which problem actually stopped the update.

I struggle to picture encountering both problems at precisely the same time.

#### Decision

Leave this narrow timing race as it is.

#### Why

The timing alone doesn't produce a false mismatch. A new connection must also reach a different Tailscale address, key
set or network path before setup reads the earlier refusal.

When that happens, the warning describes a real change in how Farhelm is reaching the host. Checking the destination is
reasonable advice even if an earlier refusal was what stopped the run. No installation step is redirected, and the run
still reports failure.

Keeping the answering machine and refusal together would be cleaner. It would also require maintaining that association
through connection changes and refusal publication. I don't think this particular diagnostic improvement justifies that
additional work.

The cited rare-glitches opinion is marked unreviewed, so I haven't treated it as a maintainer ruling.

#### What the user would still run into

An unusually timed reconnect to a changed destination can obscure the original reason for failure. Recording the machine
with the refusal would prevent that. The overlap requires both a fresh refusal and a different connection arriving
before setup processes it. A typical user is unlikely to encounter it.

#### Doubts

None.

#### What changed

A's strongest point is that the newer connection really has changed. My earlier answer treated the warning as entirely
unfounded. The attribution can be wrong while the advice remains useful, substantially reducing the consequence.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

Setup or Update fails because the host's Farhelm service refused the connection (for example, because of a version
mismatch or another owner). In an unobserved split-second race, the failed run message could blame a Tailscale machine
mismatch instead of the real refusal—though the run fails either way and the host row itself still shows the actual
refusal.

#### Decision

Leave this narrow timing race as it is.

#### Why

In `attach_supervisor` (`provisioning/service.rs`) and `dial_once` (`manager.rs`), triggering this requires three
unlikely events at once: a post-setup refusal on the checked Tailscale machine, a fresh reconnect opening its transport
inside the 20-millisecond polling gap before `attach_supervisor` reads status (despite refusal backoff), and the
Tailscale hostname resolving to a different peer in that exact instant. The run fails either way, and `status.state` on
the host card continues to show the true refusal.

Option B requires plumbing an extra `refusal_peer` field alongside `refusal_attempt` through `ActorStatus`,
`HostStatus`, and `publish_refresh`. That added state complexity is not justified for a vanishingly rare, unobserved
race with harmless fallout.

#### What the user would still run into

In that narrow timing window, a failed setup or Update could misreport a refusal as a Tailscale machine mismatch while
still failing the run and displaying the real state on the host row. Recording the peer per refusal would avoid it, so
it is avoidable in principle, but small because it is virtually unreachable and causes no harm.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

Setup or Update fails because the host's service refused the connection. In an unobserved split-second race where
Farhelm reconnects in that exact instant and actually reaches a different Tailscale machine, the failed run message
would warn about the machine mismatch rather than the first refusal—though the run fails either way and the host row
still shows the refusal.

#### Decision

Leave this narrow race as it is.

#### Why

Member B raises a fair concern—a wrong-machine warning should be trustworthy—but Member A's check of `attach_supervisor`
(`provisioning/service.rs`) answers it decisively. `on_checked_peer(status.dialed_peer.as_deref(), target)` returns
`false` _only_ if the newer connection genuinely reached a different Tailscale peer (address, keys, or network path). If
the reconnect reached the same machine, the original refusal is shown.

So the warning never fires on a healthy same-machine reconnect: when it appears, the destination really did resolve to a
different Tailscale peer on the latest connection, making "check this host's destination" accurate advice rather than a
false alarm. Triggering the race also requires a refusal, a fresh dial completing transport open within the
20-millisecond polling window despite refusal backoff, and a simultaneous Tailscale peer change. Plumbing a per-refusal
peer through `ActorStatus`, `HostStatus`, and `publish_refresh` is unnecessary state complexity for an unobserved,
harmless edge case.

#### What the user would still run into

In that vanishingly narrow window, a failed run could report the real Tailscale peer change on the newest dial instead
of the earlier refusal, while still failing the run and showing the refusal on the host card. Avoidable by storing the
peer with each refusal, but small because it is virtually unreachable and the warning is true of the latest connection.

#### Doubts

None.

#### What changed

Held Option A, incorporating Member A's key factual rebuttal to Member B: the mismatch warning only triggers when the
newer connection actually reached a different Tailscale peer, so it is not a misleading false alarm.

Option: A Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I'd judge this work by whether my hosts connect, whether prompts appear where I'm looking, and whether errors tell me
what to do. Beyond the points above, I found nothing in the report or in the code I read that would leave me stuck.

#### Decision

Nothing else needs a plan or a decision.

#### Why

I looked at the report's remaining items:

- **Help pages:** two pages don't mention Tailscale's browser check yet. The docs refresh reads everything that landed
  and the release notes, and this change has a release note. It needs no separate task.
- **Advice in the mismatch error:** it says to choose Retry, and I checked that the host menu offers Retry on a
  connected host too.
- **Newer OpenSSH requirement:** the release note says so, and the report says that every supported system has it.
- **Two written rules that could say slightly more:** the report describes them as incomplete, not wrong, and other
  rules cover the details.
- **Untried real Tailscale check:** the principles advise against asking for a manual test. The detection has automated
  tests, and published output supports it.

The two notes on queued findings that I ask for in Q1 and Q5 belong to those questions.

#### What the user would still run into

- Until the next docs refresh, the help pages don't list the browser check. Avoidable by editing them now. The dialog
  explains itself, so few would notice.
- Approving the Tailscale link in the last seconds of the two minutes can be too late, and I'd have to press Sign in
  again. This one is necessary, because Farhelm can't see when the link was approved.

#### Doubts

I read the plan, its report and the main code paths, but not every line of all eight commits.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I'd notice that the guide doesn't mention the browser link, but the dialog explains itself. I'd never notice the timing
problem that member B describes. Setup would say it finished, and I'd be connected to the right machine.

#### Decision

Nothing else needs a plan or a decision.

#### Why

**The guides:** the next docs refresh covers everything that landed, and this change has release notes. Member B asks
for the same timing, so we don't really disagree.

**The early success:** I looked at whether a slow earlier connection could make this more likely, as member B suggests.
It mostly can't. When setup starts its final wait, it interrupts a connection attempt that is still in progress, unless
that attempt is asking me to sign in. An older attempt therefore has to finish within the instant between those two
steps.

Even then, setup accepts it only if it reached the checked machine. For harm, the name would also have to move to
another machine right afterwards.

**The jump host's log level:** member C's point is real, and I've put it in the note under Q1.

#### What the user would still run into

- Until the next refresh, the guides leave out the browser check and overstate where an alias replaces the address.
  Avoidable by editing them now. Few would be bothered.
- In that instant, setup could finish without checking the next connection. Avoidable with a stricter check. It needs
  two rare things at once.
- Approving the link in the last seconds can be too late. This is necessary, because Farhelm can't see the approval.

#### Doubts

I read the timing in the code and didn't run it.

#### What changed

Nothing in the decision. Member B's race made me check the code, and it turned out to be narrower than described.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I'm adding my first Tailscale host. The guide tells me which SSH questions to expect, but the app offers a browser link
that the guide never mentions. I'd want to know whether this is normal and what I should check before approving it.

I might also give a host an alias before sharing my screen because the guide says its address is otherwise confined to
Details. Expanding the navigation rail would surprise me.

#### Decision

Correct the two host guides at the next documentation refresh. Also make setup wait for the connection intended to
verify its result, even when an earlier connection finishes unusually late.

#### Why

Both **Add a remote host** and **Manage hosts** omit browser checks and overstate what aliases hide. Explain that the
host supplied the link, what approval to look for, and that an alias is a display name with no promise of concealment.

The landing report also describes a test that had to hold installation until an earlier connection finished. The
production success check accepts a changed connection incarnation, whereas refusals already have a more precise attempt
check. An earlier connection finishing late can therefore satisfy setup. Real installations generally take longer, but
the earlier connection can itself be slow. Address this alongside Q6 using the same attempt information.

I'd clarify the two short written rules about initial keyboard focus and the local host's name when next editing them.
Their detailed behavior is already correct.

#### What the user would still run into

The final connection can genuinely reach a different machine. The approved behavior keeps it connected and reports the
failed setup. Preventing that would require changing the separate sessions connection and its first identity
registration.

#### Doubts

The premature success appeared in a stand-in installation. I couldn't establish its frequency with real hosts.

Option: B Confidence: unsure Limits: avoidable

### Q7: B, final answer

#### As the user

I'm adding my first Tailscale host. The guide doesn't mention the browser check that Farhelm shows me. It also suggests
that giving the host an alias hides its address outside Details, although expanding the navigation rail reveals it.

I'd want the guide corrected, especially before sharing my screen.

#### Decision

Let the regular documentation refresh correct the host guides. No additional plan or product decision is needed beyond
Q1–Q6.

#### Why

The documentation refresh explicitly reads the landed changes, product rules and release fragments. Those sources
describe the browser check and where addresses remain visible. A separate tracking item adds little.

I reconsidered the earlier connection that can satisfy setup's final check. A slow earlier connection is possible, but
the connection manager ordinarily interrupts it when setup requests a fresh attempt. An earlier success must get through
the remaining publication window, and setup still compares the connected machine with the checked machine. The test
makes that overlap much easier by completing installation almost instantly.

A later connection could change again, but that possibility exists after any successful setup. I found insufficient
evidence that the extra attempt bookkeeping would materially improve ordinary use.

#### What the user would still run into

The guides remain inaccurate until their refresh. Editing them sooner would remove that temporary gap.

An earlier connection to the checked machine could very occasionally satisfy setup. Requiring the successful connection
to carry the requested attempt number would eliminate that ambiguity.

A browser approval in the final seconds can still expire because Farhelm receives no separate indication of when
approval happened.

#### Doubts

None.

#### What changed

I verified the documentation refresh's inputs and reconsidered the connection manager's interruption behavior. C goes
too far in saying the timing overlap is impossible, but the remaining case doesn't justify a separate fix.

Option: A Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

All ten SSH sign-in and host-setup problems in this plan are now resolved: Tailscale browser checks open in the app,
jump hosts work regardless of shell startup files, tunnel-style SSH configs connect, late answers finish, Tailscale
setup and Update stay on one machine, and errors name hosts by alias. Beyond Q1–Q6, the only noticeable leftover is that
the user guide has not been updated yet for browser checks and alias exceptions.

#### Decision

Nothing else needs a follow-up from `ssh-sign-in-completes` beyond the decisions made in Q1–Q6.

#### Why

Inspecting the plan, delivery report, landing notes, and all eight landed commits (`b6bc939b5`, `0aaa5b58a`,
`4062c3892`, `183f3b167`, `5d00c45d6`, `5454151dd`, `438916b3c`, `ebd5d94e6`) turns up no other defects or regressions
needing a new plan:

- **Docs pages** (`website/src/content/docs/docs/using/manage-hosts.mdx`): `releasing/changelog.d/` and `CONTRACT/`
  already record the browser-check notice, OpenSSH 8.7 floor, and alias exceptions, so the next routine docs refresh
  will pick them up automatically (`website/docs-notes.d/README.md`).
- **Rule text additions**: `R-REZPK`'s shared two-minute cap across repeated links prevents an unbounded sign-in hold,
  and `R-SD8RV`'s extra listed places and stale-error note accurately document existing behavior without weakening what
  the maintainer approved.
- **Minor leftovers**: the millisecond stale-incarnation window on an instant install cannot occur in real SSH installs,
  `sessions_reach_checked_peer` already shares `attach_supervisor`'s tested `SignInNeeded` handling, and small summary
  omissions in `R-NDRWS` (which points to its complete detail) and `R-2A0B1` (governed for notices by `R-DJG9G`) do not
  warrant standalone work.

#### What the user would still run into

- The user guide temporarily omits Tailscale browser checks and still overstates where aliases hide addresses until the
  next routine docs refresh (avoidable by running a docs refresh now, small).
- If a user sets a quiet SSH log level specifically for a Tailscale jump host, `run_askpass_jump` does not pass
  `LogLevel=INFO` to the jump hop (avoidable in a few lines, small because jump-host checks are already subject to
  OpenSSH's stderr handling).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

All ten SSH sign-in and host-setup fixes from this plan are working as intended. Beyond the choices in Q1–Q6, the only
noticeable gap is that the user guides do not yet mention Tailscale browser checks or refine what aliases hide, which
Farhelm's regular documentation refresh will update.

#### Decision

Nothing else needs a follow-up from `ssh-sign-in-completes` beyond the decisions made in Q1–Q6.

#### Why

Neither of Member B's two additions warrants a follow-up from this plan:

- **Host guides** (`add-a-remote-host.mdx`, `manage-hosts.mdx`): regular plans never edit docs pages, and Farhelm's
  routine docs refresh reads `git log`, `CONTRACT/` (`R-REZPK`, `R-SD8RV`), and `releasing/changelog.d/` (where
  `tailscale-browser-check.md` and `alias-in-errors.md` already document both changes). No separate follow-up is needed.
- **Late pre-install connection in `attach_supervisor`**: checking commit `5d00c45d6` (`provisioning.rs`) shows why that
  race appeared in the test—the fixture paired an already-running fake supervisor with a zero-millisecond fake install
  (`FakeBackend::absent`) that mutated the peer mid-install. In real production, an installation uploads and starts a
  service over seconds (with no supervisor running beforehand during setup), `on_checked_peer` still verifies the
  Tailscale peer of whichever connection answers, and Update's `old_build_answered` rejects an older supervisor.
  Tracking attempt numbers for successful connects adds state to `manager.rs` for a test-fixture artifact.

#### What the user would still run into

- The two host guides omit Tailscale browser checks and overstate alias hiding until the next routine docs refresh
  (avoidable by running a docs refresh now, small because the dialog explains itself).
- Approving a Tailscale browser check in the final seconds of its two-minute window can still expire because Farhelm
  cannot observe browser approval (necessary).

#### Doubts

None.

#### What changed

Held Option A after checking commit `5d00c45d6` and the docs-refresh rules against Member B's two proposals: the guides
are already covered by the routine docs refresh via `CONTRACT/` and changelog fragments, and the incarnation race is a
zero-millisecond fake-install artifact that real installs and `on_checked_peer` / `old_build_answered` already protect
against.

Option: A Confidence: confident Limits: small
