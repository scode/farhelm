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
  changelog entry mentions the local host case. No product rule states it yet (see the open questions).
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
  the host over. The block had set this cut-off aside as needing the same design work as ordered delivery; it was built
  with that work and went through the same reviews. A connection that never sends a delivery (a duplicate host entry's,
  say) cuts nothing off. When the host's last delivery came from another helm whose orders run higher, the supervisor
  says how far ahead it is, and the helm resends once above that. You see nothing when that works. If the resend is
  refused too, it shows as a failed delivery, like any other failure. A delivery refused because its connection was
  replaced shows nothing when the helm has a newer connection to the host, whose own pass delivers the file; otherwise
  it shows as a failed delivery. The supervisor keeps all of this in memory only: a stale request lives on a connection,
  and no connection outlives the supervisor process. The accepted gap the block had recorded in the supervisor's rule
  R-4FXJF is gone; that rule now states this guarantee and why memory is enough. No product rule changed for it, and it
  rides on this plan's own protocol version bump.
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
- **Five rule wordings changed beyond the plan's list, none changing what a rule requires:**
  - R-TJCEE (how a clone uses the host's Git credentials) now says that on SSH hosts a Farhelm-managed GitHub token
    reaches agents only as `GH_TOKEN`, and that on environment hosts it also goes through the `gh` helper. That follows
    the approved change to the GitHub token rule (R-865TB).
  - R-42X20 (credential removal is best effort) gained a detail sentence: a host Farhelm no longer reaches keeps the
    files until a helm connects to it again. That already follows from the rules that removing a host leaves its
    supervisor untouched (R-NJ35R) and that uninstalling keeps the data directory (R-D9RM5).
  - R-SJNQK (which local connections may make full-authority requests) now names the credential-file request as one that
    only a helm's host connection may send.
  - R-GHG95 (what counts as an additive protocol change) now agrees in its summary with its own detail and with R-62WE3
    that an unreleased protocol version can still gain messages without another bump.
  - R-DBKX9 (dialogs with unsaved drafts) now says in its summary that an unsaved draft asks first, as its detail
    already did.
- Docs pages changed: Manage hosts (a new "Choose credentials for an SSH host" section), Settings, and Tensorlake
  sandboxes. The screenshot comparison tests (goldens) for Host settings and Settings → Credentials were updated.

### Open questions and possible follow-ups

- **Should a product rule say that Take over removes credential files on the local host?** Today only the credentials
  module's own rule and the changelog say so. Options: add a sentence to the hosts connection product part (beside
  R-T95MM, the local host rule, or R-42X20, credential removal), or leave it a module rule. I recommend the product
  sentence, because a user can see the effect.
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
- **Docs wording:**
  - Manage hosts could say that removing or uninstalling an SSH host leaves the delivered credential files on it.
  - The agent hook injection page says Codex endpoint overrides apply "on a host whose recipe sets a Codex API
    endpoint". That is now incomplete, since an SSH host's own choice does the same.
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

- `cargo nextest run -p farhelm-helm -p farhelm-supervisor -E 'test(credential)'`: 107 passed. That is e5cdcebd on the
  final head, and a3ff29a3 right after the rebase, before the last comment and test-fixture fixes.
- `cargo check --workspace --all-targets` after the rebase: clean apart from one dead-code warning that is already on
  main.
- `cargo fmt`, `cargo clippy -p farhelm-helm -p farhelm-supervisor --all-targets` (only that same warning), dprint on
  the changed Markdown, `python3 releasing/check-changelog.py format` and the test-sleep checker (0 delays lacking a
  rationale) are all clean.
- `python3 -B scripts/spec-for check`: 5 errors. All of them are citations of R-A6JEC in two plan files that are already
  on main and that this work does not touch.

Run earlier in this round, on the ordered-delivery design before the rebase, and still covering it (the rebase brought
in no helm, supervisor, protocol or GUI code):

- the changed tests (protocol wire shapes, the supervisor's credential files, the helm client and credential delivery):
  e4cc7e76, 78 passed;
- the protocol library, plus the supervisor's and helm's modules around the change (connections, request modes, relay,
  conformance, client, delivery, host manager, hosts): 926233ea, 685 passed;
- the whole helm library: 3932d21d, 2072 passed;
- proof runs with a safeguard disabled:
  - With the supervisor's connection check disabled, d8ff67b7 failed five tests, including the new one.
  - With the supervisor's cut-off for older connections taking effect only when a request is applied rather than when it
    is read, c7ea3ff6 failed the reconnect variant of the queued-request test.
  - Under the same change, the take-over variant failed in six separate runs (d11952f3, f0de6939, 5a5f556b, 02125ed0,
    9f148c63, f20a57ed) but passed in c7ea3ff6. The race it guards against then depends on which request the supervisor
    takes first, so that variant catches the fault most of the time, and the reconnect variant every time.

Reused, for Host settings and Settings → Credentials (PR #5234):

- the farhelm-gui library: 5b840b9b, 3672 passed and 4 skipped;
- the Host settings tests: a88f7d67, 30 of 30;
- the golden updates: 54346088 and 0651c0a2, both completed cleanly;
- the docs website build (`bun run build` in `website/`), which passed when the docs pages were last changed.

Since those runs the GUI code has changed only in comments and spec files, the docs pages not at all, and main has
changed none of either.

Skipped:

- the full test battery, because the changes are confined to credential delivery and Host settings, which the runs above
  cover;
- the end-to-end and desktop smoke tests, because no installer, updater or desktop wiring changed.

### Review gate

Each PR had an independent code review (Opus, high effort), round after round until a round found no bugs. The whole
stack also had the spec-compliance review, three reviewers each judging one shard of the spec files.

- **#5226:** eight rounds before the block, then five more on the ordered-delivery design that answered it. The first
  two of those found real ordering problems, all fixed:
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
- **Record-only notes from the spec review:** the rule wordings and follow-ups above. Also, a protocol doc comment says
  a save's delivery failure is absent when delivery "had nothing to do", which loosely covers an offline host too.
