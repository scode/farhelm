### Since the last delivery

The stack was delivered once, and the landing monitor stopped its landing before merging anything. Since then it went
through two more blocks (after the earlier one on stale deliveries, described below), both answered by the monitor on
your behalf (each recorded in TODO.md's "Plan decisions to revisit"). Neither changed any code: both PRs' code is the
code that was delivered, and only spec text (the rules and the spec's own change log) and docs text changed. Both PRs
changed for that text; neither was added or dropped.

The first block: Take over of this machine's local host removes credential files another Farhelm delivered there, and
only a module rule said so. The answer: state it as a product rule, approve a sentence the stack had added to the
credential removal rule, and keep the code as built.

The second block came from the spec review of that round, which found two product rule wordings no approval covered. The
answers, both as recommended:

- **How a managed checkout clone gets the GitHub token (R-TJCEE): the stack's rewording is approved as written.** Before
  this work the rule said Farhelm manages no credentials for the clone, which was already untrue: the GitHub token rule
  (R-865TB) says managed checkout clones see the delivered token. It now says the clone uses the host's ordinary Git
  credentials, Farhelm adds no credentials to the URL or Git's configuration, and a Farhelm-managed GitHub token reaches
  the clone only as `GH_TOKEN`, on environment hosts through the `gh` helper. So on an ordinary SSH host a private clone
  uses that token only where the host's own Git is already set up to use `gh`.
- **A failed removal at Take over of the local host stays silent, and the rule now says so (R-QXX9C).** When the removal
  fails (the local supervisor does not answer in time, or a file cannot be removed), the helm logs it and nothing else:
  no warning, no retry, and the other installation's tokens keep reaching sessions on this machine until someone deletes
  the files by hand. R-QXX9C's detail now says exactly: "A removal that fails or does not finish is logged on the helm
  and leaves the file in place; nothing shows it, since the local host has no credentials of its own for a warning to
  describe." Showing the failure instead is a follow-up (see "Open questions and possible follow-ups").

What the first block's answer added:

- A new product rule, R-QXX9C, beside the credential removal rule (R-42X20) in the environment credentials part, with
  the approved text: "Taking over this machine's local host, where Farhelm delivers no credentials, removes the GitHub
  token and API endpoint files another Farhelm delivered there, so sessions started there afterwards no longer get them;
  the removal is best effort."
- The Take over rule (R-T95MM) points to it, and so does the credentials module's own Take over rule (R-VFXDK).
- R-42X20's added detail sentence (a host Farhelm no longer reaches keeps the delivered files until a helm connects to
  it again) is approved as written and unchanged.
- The Manage hosts docs page's Take over section gained a paragraph saying the same in product terms.
- The spec review of that round asked for wording fixes in module rules, all now made, none changing what a rule
  requires: the credentials module's summaries of when delivery happens, of the accepted gap for removed hosts and of
  delivery ordering; the store's rule on an unreadable credentials choice (delivery keeps the files it last delivered);
  and the protocol rule on which connection may send a credential file. The agent hook injection docs page now says an
  SSH host's own Codex endpoint choice overrides Codex's settings, as a recipe's does.
- This round's spec review asked for one more module wording fix, now made: the credentials module's summary of a host's
  first delivery pass said it removes both files, while the code writes the chosen files and removes both only when
  nothing is chosen.
- Both PRs were rebased onto current main, which had gained only TODO.md entries (among them the decisions to revisit
  above) and plan bookkeeping.

### What this was about

Saved credentials in Settings → Credentials (GitHub tokens and API endpoint tokens) could only reach environments,
through their recipes. An ordinary SSH host had no way to use them: someone who wanted Claude Code or Codex on an SSH
host to go through an API endpoint, or `gh` there to be signed in, had to set that up on the host by hand.

The plan adds a **Credentials** section to Host settings for ordinary SSH hosts (never the local host or environment
hosts): a GitHub token (None or a saved token) and, for Claude Code and Codex each, None or an API endpoint with a base
URL and an optional saved endpoint token, kept with **Save credentials**. The helm sends the two private files Farhelm
already uses for environments (the agent credentials file and the GitHub token file, in the supervisor's state
directory) over the helm's existing connection to that host's supervisor. That connection works after an interactive SSH
sign-in and on servers that allow one SSH session, which a second SSH command would not. Nothing touches the user's own
`~/.claude`, `~/.codex`, `~/.claude.json` or `~/.gitconfig`, and on SSH hosts the GitHub token reaches agents as
`GH_TOKEN` only; Farhelm never runs `gh auth setup-git` there.

Around that:

- Settings → Credentials shows which SSH hosts use each credential, beside the environments, and refuses to delete one
  still in use by either.
- A failed delivery is a warning, not an error: in the host's details, on its rail avatar, and as a **Credentials not
  delivered** row in the attention list.
- Adopting a new host identity resets the host's credential choices to None and forgets what was delivered, the same way
  it resets host permissions.
- Changing a saved token in Settings → Credentials re-delivers it to the connected SSH hosts that use it.
- The wire protocol version was bumped for the new delivery message.

All of this follows your planning answers: delivery over the existing supervisor connection; on SSH hosts the GitHub
token reaches agents only as `GH_TOKEN`, with no `gh auth setup-git`; clearing a credential on a connected host removes
it within 20 seconds; adopting a new identity clears the choices; and the approved rule changes behind each of these.

### Things you should know

- **Every connect now runs a delivery pass on ordinary SSH hosts, not only on hosts with credentials chosen.** The
  plan's outline expected zero extra work on connect. A host that was removed and added again, or whose supervisor kept
  files from another helm, could otherwise keep credentials nobody shows. So a host's first connect after this release
  sends two small removals (one per file) and records that nothing is delivered. Later connects with nothing changed
  send nothing. The pass runs before the host counts as connected, so that first connect takes slightly longer. If that
  first removal fails, a host whose credentials nobody configured shows **Credentials not delivered** until a later
  connect succeeds.
- **Adoption keeps some recorded facts that the plan said to clear (a departure from acceptance criterion 5).** The plan
  says adoption resets the host's delivery record to empty. Instead, adoption removes only the three "what this helm
  delivered" entries from it. It keeps the facts about the login home that later setup relies on (where the home is,
  whether Claude's onboarding was seeded), because those describe the user's account, not this machine's installation. A
  host with no record keeps none. This reset applies to every host kind, environment hosts included. Before this work
  adoption left the record alone, so the helm assumed the new install already held files it had never received. Now an
  environment host's next connect after an adoption resends both files and runs the recipe's GitHub setup again. That is
  deliberate: a new identity means a machine this helm has never written to.
- **Take over now settles credential files too.** When this helm takes a host over from another helm, it forgets what it
  believes it delivered there and resends on the same connect. On the local host, where this helm manages no
  credentials, Take over removes both files, so that credentials another helm left behind do not reach this helm's local
  sessions unseen. Environment hosts resend both files and re-run the recipe's GitHub setup after a Take over. The
  changelog entry mentions the local host case, and the new product rule R-QXX9C states it (see "Since the last
  delivery"). If that removal fails, nothing shows it, as R-QXX9C now says.
- **A stale delivery can no longer undo a newer one.** This plan blocked on whether a delivery left unread on a dropped
  connection could land after a newer one and leave a removed token in place. The landing monitor answered on your
  behalf (recorded in TODO.md's "Plan decisions to revisit"): close the gap with an order per host and file, without
  changing the product rule on credential removal (R-42X20: a removal that fails is reported, and the host catches up at
  its next connect). So every delivery to an ordinary SSH host now carries an order the helm assigns per host and file
  (taken from its clock, and always above the last one it issued), and the supervisor applies a delivery only when its
  order is above the last one it tried for that file. "Tried" includes a write that failed: an older request must never
  land after a newer one, even one whose write failed, and the helm reports that failure and resends with a new order
  anyway.

  Orders alone were not enough, which goes one step beyond the decision's outline. A helm that restarted with its clock
  behind, or another helm that took the host over, can number its deliveries below a stale request still waiting on an
  old connection, and that stale request would then win. So the supervisor also cuts off older connections: once a newer
  helm connection has sent a delivery, it refuses deliveries from every older one. A delivery left behind on an older
  connection is then refused whether the helm reconnected, restarted, was removed and added again, or another helm took
  the host over. That block had set this cut-off aside as needing the same design work as ordered delivery; it was built
  with that work and went through the same reviews. A connection that never sends a delivery (a duplicate host entry's,
  say) cuts nothing off. One exception: if this helm's Take over of a host fails partway (a database error, or a
  30-second wait running out), the helm logs it and sends nothing on that connection, so nothing cuts off the previous
  helm's connections and a delivery it left waiting can still land (see the follow-up "A Take over that fails partway").
  The supervisor's rule starts the cut-off at a newer connection's first delivery, which stays true; the gap is on the
  helm's side. When the host's last delivery came from another helm whose orders run higher, the supervisor says how far
  ahead it is, and the helm resends once above that. You see nothing when that works. If the resend is refused too, it
  shows as a failed delivery, like any other failure. A delivery refused because its connection was replaced shows
  nothing when the helm has a newer connection to the host, whose own pass delivers the file; otherwise it shows as a
  failed delivery. The supervisor keeps all of this in memory only: a stale request lives on a connection, and no
  connection outlives the supervisor process. The accepted gap that block had recorded in the supervisor's rule R-4FXJF
  is gone; that rule now states this guarantee and why memory is enough. No product rule changed for it, and it rides on
  this plan's own protocol version bump.
- **Accepted gaps, written down as module rules rather than closed:**
  - Removing a host from Farhelm, or uninstalling Farhelm from it, leaves the delivered files in the supervisor's state
    directory there. No helm manages them any more, and the next helm that connects reconciles them.
  - When a save's own delivery gives up (the host stopped answering, say), a token the host stopped using stays on it
    until the next connect or save. That save already shows "Credentials saved, but not yet delivered" and the host
    warning, so it is not silent.
- **The save confirmation is inferred from the host's connection state.** The helm reports no delivery failure both when
  it delivered and when the host was not connected (delivery then waits for the next connect). Host settings tells the
  two apart by whether the host is connected. It says "saved and sent" or "saved; sent when the host connects", and
  shows a warning when the helm reports a failure. If the host disconnects in the middle of the push, "saved and sent"
  can claim slightly more than happened. The next connect delivers either way.
- **Unsaved credential choices now ask before Host settings closes.** Closing with changed, unsaved choices asks once,
  with Keep editing or Discard, as the layers rule for unsaved drafts (R-DBKX9) requires.
- **Rule wordings changed beyond the plan's list.** Two product rule changes alter what the rules say, both approved in
  the block answers under "Since the last delivery": R-TJCEE's rewording, and the new rule R-QXX9C (with the Take over
  rule R-T95MM now pointing to it). The other four change no requirement:
  - R-42X20 (credential removal is best effort) gained a detail sentence: a host Farhelm no longer reaches keeps the
    files until a helm connects to it again. That already follows from the rules that removing a host leaves its
    supervisor untouched (R-NJ35R) and that uninstalling keeps the data directory (R-D9RM5). The landing monitor's
    answer approved it as written.
  - R-SJNQK (which local connections may make full-authority requests) now names the credential-file request as one that
    only a helm's host connection may send.
  - R-GHG95 (what counts as an additive protocol change) now agrees in its summary with its own detail and with R-62WE3
    that an unreleased protocol version can still gain messages without another bump.
  - R-DBKX9 (dialogs with unsaved drafts) now says in its summary that an unsaved draft asks first, as its detail
    already did.
- Docs pages changed: Manage hosts (a new "Choose credentials for an SSH host" section, and a paragraph in "Take over a
  host from another Farhelm"), Settings, Tensorlake sandboxes, and Agent hook injection (the Codex endpoint sentence).
  The screenshot comparison tests (goldens) for Host settings and Settings → Credentials were updated.

### Open questions and possible follow-ups

- **Environment hosts still lack ordered delivery.** A delivery to an environment host that the helm gave up on (its
  connection dropped mid-request, say) can still land after a newer one, and so put back a token the user had removed or
  replaced, until that host's next delivery. This gap predates this work: the per-file order and the cut-off for older
  connections built here apply to ordinary SSH hosts only. Extending them to environment hosts would close it. I
  recommend it as a follow-up if environment hosts are expected to drop connections mid-delivery in practice; otherwise
  it can wait.
- **Show a failed removal at Take over of the local host.** As built, and as R-QXX9C now says, it is only logged. The
  alternative the answer left for you: raise the **Credentials not delivered** warning on the local host (its details,
  its rail avatar and the attention list) when that removal fails. That changes the attention list rule (R-JPHQX, which
  today covers only hosts Farhelm delivers credentials to) and the code. I recommend it only if a failed local removal
  turns up in practice; it needs this machine's own supervisor to fail a file removal during Take over.
- **A Take over that fails partway can let the previous helm's waiting delivery land.** The previous helm's credentials,
  or a token the user has since removed, can then end up on the host, and nothing shows it; it stays until the host's
  credentials next change. The monitor's review during its first landing attempt found it: if the credential settlement
  at a Take over fails (a database error, or the 30-second wait for the host's delivery lock runs out), the helm still
  clears its "settle at the next connection" mark. An unchanged next connection then sends nothing, so no newer delivery
  cuts off the older helm's connections until the host's credentials next change. It touches the ordered-delivery
  guarantee above, though it needs a failed settlement first. Keeping the mark set on failure, as a cancelled settlement
  already does, would close it. I left the code as built: both answers since delivery asked only for rule text, and a
  code change would have reopened code review. I recommend it as a small follow-up.
- **The Codex help text in Host settings says too little.** It says the endpoint is used when Codex launches, but the
  supervisor puts the whole managed credentials environment (Claude's token and the Codex endpoint token among it) into
  every new agent session and terminal tab on the host, as it already does on environment hosts. A wording follow-up.
- **A simpler delivery design exists.** The helm could stop recording what it delivered and send both files on every
  connect. That would remove the record, its adoption and Take over resets, and some of the ordering care. It would also
  add file work and a little delay to every SSH connect. I kept the recorded design because the plan chose it, it
  matches how environment hosts work, and it had been through many review rounds. Worth considering if this code needs
  more fixes.
- **The supervisor's refusal text is dropped.** When the supervisor refuses a delivery, the helm reports a generic
  failure instead of the supervisor's reason. Passing the reason through would help diagnosis. This is a follow-up
  outside the plan.
- **An end-to-end test on a real SSH host.** The reviewers suggest one, and I recommend it as a follow-up: delivered
  files reach a new agent, a terminal tab and Restart, and a None save removes them. Today that path is covered by tests
  of each side, not end to end.
- **Docs wording:** Manage hosts could say that removing or uninstalling an SSH host leaves the delivered credential
  files on it. The Start a session page could link to the Manage hosts Credentials section.
- **Pre-existing disagreements found by the spec review, not changed here:**
  - R-X5SGW says a connection dot keeps the phase's meaning, but the dot already turns amber for a credential or tunnel
    warning. This work extends that to SSH hosts. Proposal: name the exception in R-X5SGW.
  - Host settings' checkout folder field, and a Destination or Alias field left open, still drop an unsaved draft
    without asking when the dialog closes, against R-DBKX9. That behavior predates this work, and the hosts internals
    now name it as a known gap. I recommend they ask too, as the Credentials section now does.
  - Two module manifests already left out dependencies their code uses, before this work: the host manager on the helm's
    session module, and the credentials module on a Tensorlake time helper. This affects which rules a future spec
    review reads, not behavior.

### PRs

- #5226 feat: deliver saved credentials to ordinary ssh hosts (protocol, supervisor and helm delivery with ordered
  deliveries, adoption and Take over, the store's record).
- #5234 feat: choose credentials in an ssh host's settings (Host settings section, Settings → Credentials usage,
  warnings, docs, goldens; removes the covered TODO entry).

### Checks

Runtime tests ran through the recorder (`scripts/record-test-run.py --runner nextest --kind development`) with the
pinned nextest. Run ids are given below.

Run now, on the final stack (rebased onto current main):

- `python3 -B scripts/spec-for check`: 8 errors, none in this stack's files. All are citations, in plan files and
  reports already on main, of rules that other plans' stacks add and have not landed yet. They clear as those stacks
  land, and they do not affect this one;
- `dprint check`: clean apart from `TRIAGE_OUTCOMES_ARCHIVE.md`, which is main's and outside the stack.

Reused. The code has not changed since the delivery, and since the main the monitor's landing attempt was rebased onto,
main has gained only TODO.md entries and plan bookkeeping, so these still apply:

- the checks of the monitor's first landing attempt, on exactly the delivered code (rebased onto an earlier main): the
  whole Rust workspace on the arm64 test worker (77e2ddb2, 9290 passed, none skipped at run time), clippy over the
  workspace, the shipped binary and the desktop app (only a dead-code warning already on main), the GPUI goldens
  (c3d672dc), the changelog format, `cargo fmt` and the test-sleep checker. These are the runs that cover the final code
  as a whole;
- `cargo nextest run -p farhelm-helm -p farhelm-supervisor -E 'test(credential)'`: e5cdcebd, 107 passed, on code that
  differs from the delivered code only in comments;
- the docs website build (`bun install --frozen-lockfile`, then `bun run build` in `website/`): passed after the first
  block's answer, all internal links valid, including the new Take over paragraph's link and the agent hook injection
  page's new link. No docs page changed since that build.

Earlier runs during development, kept as history. They ran before the last fix rounds, which changed test helpers and
comments; the landing's workspace run above covers the final code:

- the changed tests (protocol wire shapes, the supervisor's credential files, the helm client and credential delivery):
  e4cc7e76, 78 passed; the protocol library plus the supervisor's and helm's modules around the change: 926233ea, 685
  passed; the whole helm library: 3932d21d, 2072 passed;
- proof runs, on that code with one safeguard deliberately disabled:
  - With the supervisor's connection check disabled, d8ff67b7 failed five tests, including the new one.
  - With the supervisor's cut-off for older connections taking effect only when a request is applied rather than when it
    is read, c7ea3ff6 failed the reconnect variant of the queued-request test.
  - Under the same change, the take-over variant failed in six separate runs (d11952f3, f0de6939, 5a5f556b, 02125ed0,
    9f148c63, f20a57ed) but passed in c7ea3ff6. The race it guards against then depends on which request the supervisor
    takes first, so that variant catches the fault most of the time, and the reconnect variant every time;
- for Host settings and Settings → Credentials, before the ordered-delivery rework: the farhelm-gui library (5b840b9b,
  3672 passed and 4 skipped), the Host settings tests (a88f7d67, 30 of 30) and the golden updates (54346088 and
  0651c0a2).

Skipped:

- re-running runtime tests, because the rounds since delivery changed only spec text (the rules and the spec's own
  change log) and docs text, none of which a test or generated artifact reads;
- the end-to-end and desktop smoke tests, because no installer, updater or desktop wiring changed.

### Review gate

Each PR had an independent code review (Opus, high effort), round after round until a round found no bugs. The whole
stack also had the spec-compliance review, three reviewers each judging one shard of the spec files.

- **#5226:** eight rounds before the block on stale deliveries, then five more on the ordered-delivery design that
  answered it. The first two of those found real ordering problems, all fixed:
  - a cut-off for older connections that silently dropped deliveries;
  - a queued old request that could still win;
  - a stale window after a helm restart.

  The last three found no bugs, only wording and test-comment issues, now fixed.
- **#5234:** two rounds. The findings, all fixed, were about how unsaved choices are handled when the dialog closes and
  about stale comments.
- **Whole-stack spec-compliance review after the rebase:** three rounds.
  - The first found one comment in Host settings that restated the helm's 20-second wait instead of citing its rule.
  - The second found one module dependency left out of the credentials module's manifest.
  - Both are fixed, and the third round found the whole stack clean on every shard.
- **After the first block's answer:** three more rounds of the same review. They asked for the module wording fixes
  listed under "Since the last delivery", all made. They also raised the two product rule questions of the second block.
  On the silent local-host removal the rounds disagreed (one said it needed you, the next that "best effort" already
  covered it); the more demanding reading won, so it went into the block.
- **After the second block's answer:** one more round on the whole stack, three reviewers. Two found it clean; the third
  asked for the first-pass wording fix listed under "Since the last delivery", and on a re-run after that fix found its
  shard clean too. All three confirmed that the R-TJCEE and R-QXX9C texts match the answer word for word.
- No executor code review ran after delivery, because no code changed. The monitor's review at its first landing attempt
  did look at the code; it found the gap in the follow-up "A Take over that fails partway".
- **Record-only notes from the spec review:** the rule wordings and follow-ups above. Also:
  - A protocol doc comment says a save's delivery failure is absent when delivery "had nothing to do", which loosely
    covers an offline host too.
  - A test's description in the Settings → Credentials tests still quotes the old wording of the rule on which hosts use
    a credential.
  - The Start a session docs page does not mention that an SSH host's chosen GitHub token reaches its sessions.
  - On an ordinary SSH host, a failure to reset the delivery record at Take over is only logged, like the related
    settlement failure above.

### Landing

#### What landed with it

This was the only plan in the round. Since the stack was based, main gained only plan bookkeeping, so nothing on main
could interact with it, and no protocol or schema version needed renumbering. The rebase applied without conflicts.

This was the plan's second landing. At the first, the monitor stopped before merging anything and blocked the plan on
the product rule for Take over of the local host. After that answer, the executor's own spec review blocked it again on
two more product rule wordings. The monitor answered all three questions on your behalf, each recorded in TODO.md's
"Plan decisions to revisit". The report's "Since the last delivery" section describes them correctly.

#### Review

An independent reviewer and I read the whole stack against main, with a focus on what changed since the first landing
(spec text, the spec's change log and two docs pages). Three spec-compliance reviewers, one per part of the routed
rules, checked it against the spec tree. Nothing needs you. We checked that:

- every product rule edit matches its approval word for word: the new rule R-QXX9C and its detail sentence on a failed
  removal, the Take over rule's pointer to it, the managed checkout clone rule R-TJCEE, the credential removal rule's
  added sentence, and the four rule wordings approved at planning;
- the code matches R-QXX9C: Take over removes both files only on the local host, a failure is only logged, and the rule
  cites two tests that exist;
- the module rule rewordings since the first landing agree with the code and with their own details;
- the two docs changes are true: the Take over paragraph on the Manage hosts page, and the agent hook injection page
  saying an SSH host's own Codex endpoint choice applies there as a recipe's does.

The report says the last spec-compliance round found every part clean. That is no longer quite true: this landing's
review found two more wording slips in module rules, which the landing fixed (below). The reviews' other notes are
record only. Two are already in the report's follow-ups: the silent failed removal on the local host, and a Take over
that fails partway clearing its "settle at the next connection" mark. One is new: the Manage hosts page calls the local
host's removal best effort without saying that a failure shows nothing. A docs sentence saying so would match R-QXX9C.

#### The fix the landing made

One fix, folded into #5226, wording only:

- The supervisor's rule on stale credential deliveries (R-4FXJF) said that a helm taking a host over forgets everything
  it recorded as delivered there. The credentials module's Take over rule (R-VFXDK) drops only the three "what this helm
  delivered" entries of the host's delivery record, on the local host sends removals of both files instead, and is best
  effort. The supervisor's rule and the matching code comment now say so.
- The module rule describing the two credential files on a host named only ordinary SSH hosts as receiving them through
  the supervisor. It now also names the removals Take over sends to this machine's local host (R-QXX9C).

The reviewer who found them checked the fix and found both resolved.

#### Possible follow-ups

The report's follow-ups stand. Two of them came out of the monitor's own review at the first landing, and both have a
small fix: keeping the "settle at the next connection" mark set when a Take over's settlement fails, and widening the
Codex help text in Host settings to say the endpoint token reaches every new session and terminal tab on the host.

#### Checks

The monitor's first landing (2026-12-10, before the blocks since) ran the code checks on the code that landed. Since
then only spec text, the spec's change log, two docs pages and one code comment changed, so those runs are reused here
rather than repeated. Everything run now ran on the stack rebased onto current main, and the checks the landing fix
could affect ran again after it. Main after the merges is the tested tree plus plan bookkeeping.

Run now:

- `python3 -B scripts/spec-for check`, before and after the fix: seven errors, none from this plan. All are citations,
  in the Antigravity (ACP) plan's file and in the report of `drift-status-dialog-detection`, of rules that the unlanded
  ACP stack adds; they go away as it lands. The report counted eight on an earlier main: the set changes as other plans'
  files on main change.
- `dprint check` on every Markdown, JSON and TOML file the stack changes, and again on the two spec files the fix
  touched: passed.
- `python3 releasing/check-changelog.py format`: passed.
- The docs website build (`bun install --frozen-lockfile`, then `bun run build` in `website/`): passed, with all
  internal links valid, among them the new Take over paragraph's link to the Credentials section.
- `rustfmt --check` on the one Rust file the fix touched (a code comment): passed.

Reused, from the first landing, on code that differs from what landed only in that comment:

- the whole Rust workspace through the recorder on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine
  (`cargo nextest run --workspace --exclude farhelm-desktop`): run 77e2ddb2-7118-478b-a4f4-69495319370b, 9290 passed;
  164 were not run (ignored or filtered out), and no test that ran skipped itself;
- `cargo clippy --all-targets`, `cargo clippy -p farhelm --bins` and `cargo clippy -p farhelm-desktop --all-targets`, on
  the test worker: only the unused `save_ntfy_config` warning in the helm that main already has;
- the GPUI app's screenshot goldens, locally: run c3d672dc-81bc-4d68-8b51-31489565bf65, passed;
- `cargo fmt --all -- --check` and the test-sleep check (`python -B scripts/check-test-sleeps.py`): passed.

Skipped: every runtime test now, since nothing a test runs changed since those runs (only rule text, docs and one code
comment); the end-to-end and desktop smoke tests, since no installer, updater or desktop wiring changed.
