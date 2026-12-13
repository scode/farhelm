## What this was about

Fourteen findings from trailing reviews said that Farhelm's written rules (the product promises in the root
specification and the per-module rules beside the code) no longer said what Farhelm does. Some promised more than the
product does, some missed cases the code handles, and a few had a short summary line that left out an obligation only
the longer text stated. Nothing here was a user-visible bug. The risk was that the next person, or the next spec
reviewer, trusts a rule that is wrong. You triaged all fourteen on 2026-12-12, approved the 21 product and
approval-gated rule edits word for word at planning, and asked for the plan to run early so later spec reviews see the
corrected rules. Each finding became one PR. Each one edits the rules its finding named, removes the finding from the
review queue, and moves its triage outcome to the archive.

Only one PR changes code. PR 02 rewords the refusal that `farhelm agent restart` gives to a caller who still passes the
long-removed `--mode` flag. It used to say every restart resumes the session's own conversation, which is not quite true
(a Claude session whose transcript is gone starts fresh). It now says Restart has a single mode and to drop the flag.
The flag is refused exactly as before. Everything else changes rule text, docs-page wording, code comments or the
routing manifests that decide which rules a spec review reads.

## Things you should know

- **The startup-sweep and lock rule shipped with a known inaccuracy, at the landing monitor's direction.** R-7NVTN is
  the root rule that forbids new start-up sweeps for leftovers and new cross-process locking without your approval for
  the specific case. At planning you chose to split its list of allowed mechanisms at the policy date, 2026-10-20:
  mechanisms that existed before it are named as pre-existing, and only later ones as approved. PR 04 carries your
  approved text word for word. Execution found that the one date puts three mechanisms on the wrong side of it:
  - The installer's cleanup of a killed run's staging and trash folders (R-1172X) is listed as approved since the
    policy, though you approved it on 2026-10-11.
  - The cleanup of the spare checkouts Farhelm keeps ready and of leftover build artifacts (landed 2026-10-21) is called
    pre-existing, though it came after the policy with no case approval recorded.
  - So is the recovery of archived checkouts from the trash at start-up (landed 2026-11-07).

  The pre-existing list is also incomplete. It does not name, among others, the helm's state-directory lock (R-KRH2Q,
  R-FXRS8), the snapshots-folder cleanup (R-151MA), the ending of the old tmux server (R-ABT0Q), the sweep of old
  leftovers when a session's host is converted (R-VCHS6) or the Claude trust lock (R-EW2HJ). The plan blocked on this,
  and the landing monitor answered on your behalf to keep the approved wording, since changing an approval-gated root
  rule needs your own decision. PR 04's history entry records the real dates.

  What the rule allows did not change. Every mechanism it names was already shipping, and the rule only says each one is
  not a violation. In effect the two later cleanups count as allowed without a recorded case approval, as they did in
  practice before this plan. Each spec check keeps showing a warning that the live rule carries a date that belongs in
  the history; that is expected. Whether to fix the wording is the first item under "Open questions and possible
  follow-ups".
- **The other approved wording went in as approved.** Each of the other 20 rule edits you approved uses your text. Where
  your approved text changed a rule that records your earlier decision, a dated history entry says so: R-7NVTN above,
  the `/clear` rule's qualification for models and efforts the new conversation does not offer (R-QHC43), and the
  Antigravity rule that a prompt also waits after a cancel (R-7SXR6).
- **Some module-rule wordings were corrected after planning.** None of these rules needed your approval; your triage
  decisions cover them.
  - R-A6JEC, about starting and reloading a direct agent. When a reload continues a saved conversation, the agent
    replays it, and the replay replaces the transcript the session showed. The notices about preparing the session's
    checkout for this run stay, above the replayed conversation. The planned text said those notices come "only after"
    the replay, which reads as a claim about timing. The rule now states the result instead.
  - R-SSCZG, about what a session's launch file may hold that its database record lacks. A session create can carry a
    request key, which lets Farhelm recognize a retried create as the same request. The planned text said that only an
    agent-requested create keeps anything of the initial prompt (a hash) with that key. The whole-stack spec review (see
    "Review gate") found that wrong: an ordinary or named create with a request key keeps the whole prompt with it, and
    only a create an agent asked for keeps just a hash. The rule now says that. It also now says that Goose gets the
    helm's instruction to notify when it is blocked through the launch file's environment rather than its command line.
  - R-W0T59, about how Farhelm recognizes directories it created. Since on some filesystems a device number changes
    across a reboot, checking a folder against an identity recorded earlier never compares device numbers; otherwise
    Farhelm would refuse your own folder after a reboot. The planned text forbade every device-number comparison, which
    would also have forbidden one that a session create makes between two looks at the same directory within that one
    create. The rule now covers only checks against a recorded identity, and says that checks for crossing into another
    filesystem (such as the trash's) are separate.
- **One rule outside the plan's list changed with PR 04.** The terminal-host handover contract's summary of the startup
  reclaim (R-ZS4XF) called it "the" approved start-up cleanup, which stopped being true once PR 04 listed the other
  approved ones beside it. It now says "a" maintainer-approved start-up cleanup, approved under R-7NVTN.
- **One finding was already half done on main.** Another plan had landed the credential rule's schema exception and file
  paths (R-FZTH7) before this stack started. So PR 09 leaves R-FZTH7 alone and only adds one write to R-7D4YH's list of
  writes made with full durability: the record that a disposable environment is being destroyed, which lets a restarted
  helm finish destroying it after a power loss.
- **The direct-agents product part is now 25.1 KB, over its 25 KB budget.** After this stack was based, the
  queued-prompt plan landed and grew that part, and PR 12 adds your approved `/clear` text. Rather than trim approved
  wording or unrelated rules, PR 12 records a size allowance for that one file. If you would rather split the part, that
  is a follow-up.
- **Main moved under the stack.** The queued-prompt and manifest-routing plans landed while this ran, and the stack was
  rebased onto them. No rule was changed by both sides. The checked interactions all agree: the new Escape and
  waiting-prompt rule still defers mid-turn waits to the Antigravity rule that PR 14 extends; the queued-prompt plan's
  new required field in the supervisor's messages came with a protocol version bump (to 105), which is what PR 06's
  tightened rule on adding protocol fields asks for; and the rules the routing plan moved are cited nowhere in this
  stack. After the block was answered, the stack was rebased once more onto a main that had gained only queue
  bookkeeping and the TODO.md "Plan decisions to revisit" entry; the stack's own changes are identical before and after
  that rebase.

## Open questions and possible follow-ups

The first item is a decision only you can make. It blocks nothing, because the rule shipped with your approved text. The
rest are facts reviewers recorded as outside this plan's scope.

- **R-7NVTN's dates (also in TODO.md, "Plan decisions to revisit").** Your choices:
  - A. Keep the shipped wording. It needs nothing more. A reader who trusts the rule over its history entry puts the
    three mechanisms above on the wrong side of the policy date, and the warning stays.
  - B. Reword without dates, keeping the limit: the first list becomes examples of start-up cleanups and locks that
    module rules already specify, with "adding a new one, or widening one, still needs approval for that case", and the
    second list becomes "approved case by case". The real dates stay in the history entry. The two later cleanups go in
    the first list, so as with A they stay allowed without a recorded approval; only C records approvals for them. The
    cost is that when a mechanism arrived is then only in the history.
  - C. Move the three mechanisms across the date. The dates become right, but it means giving the two later cleanups
    their case approvals now, after the fact.

  The executor recommended B: it makes the rule true without changing what it allows, turns the unnamed older mechanisms
  from apparent violations into unlisted examples, and clears the warning. The landing monitor chose A only because
  rewording an approval-gated rule is yours to decide.
- The direct-agents product part is over its size budget (see above). Splitting it would remove the allowance PR 12
  records.
- Rule summaries that leave out something their own detail says:
  - R-77XBE, on how the supervisor decodes a direct agent's messages: its summary does not say an empty identifier is
    refused.
  - R-KTME5, on what a restarted terminal session starts from: its summary does not mention direct agents, though the
    detail covers them.
  - R-QHC43, on `/clear` in a direct agent: it does not say what happens when setting up the new conversation is
    interrupted.
  - R-2K0SM says Retry is the only way to restart the helm's stopped worker for a host, but the helm also restarts it
    when it resumes (a test covers that path).
- R-RWWQV says an untagged build never claims to be a release. An untagged build made with the release-build mark
  reports that mark in its build information beside its unreleased version. That reports the mark, not a release, but a
  sentence saying so would stop the two rules reading as conflicting.
- R-7SXR6's "waits as for any agent" is loose for the after-a-cancel case, since that wait lasts until the cancelled
  turn ends. It is your approved text, so it was left.
- The refusal of a create over 64 KiB names the launch fields it counts but not a spawn's parent, which the 64 KiB rule
  (R-34SJ0) now counts. That is a code message, outside this plan.
- Stale code comments the rules no longer match: the supervisor-stop end-to-end test's module doc (same overstatement PR
  01 fixed in the rule), comments in the helm's startup host setup and its host manager, and the helm store's
  docstrings, that describe host removal as the rules no longer do; and two desktop-app docstrings that say host text
  shows "printable ASCII" as itself, where the rule now says visible ASCII only, with spaces escaped. The
  release-signing workflow comments and the build-info type overlap the new release-build rules without citing them;
  they are not wrong.
- R-RY5HT, the desktop app's rule about which kinds of operation key exist, now copies the code's full list of key
  kinds, as the plan asked. It will go stale the next time someone adds a kind.
- `farhelm agent restart`'s `--help` line and two test docstrings still say a restart resumes the session's
  conversation. That is true in ordinary operation, so they were left.
- The sandbox docs page could say that Retry for a failed sandbox Delete lives in Hosts, as R-4S0RT now does.
- Rules that could cite or gain tests:
  - R-PSX9S, the reason code every terminal detach carries, could cite the end-to-end takeover test.
  - R-GC02T's tests cover 4 of the 7 size caps on the helm's opening message.
  - R-5Q8F9 (picking a template in the quick switcher) and R-FZTH7 (who may write a sandbox host's credential delivery
    record) could name their tests more exactly. R-FZTH7's test reference has a stray leading slash.
  - The relay's create checks (R-MT5QX) have no test for a malformed `--conversation`, or for a spawn's parent counting
    toward the 64 KiB cap.
- Routing gaps, which decide what a spec review reads:
  - The desktop app's store module may also need to declare the session-creation and sessions-restart product parts.
  - A change to R-7SXR6 does not route a review to R-ATSYP, the prompt-queue rule that hands mid-turn waits to it. The
    routing has no way for one product part to pull in another that cites it. Fixing that is a change to the spec tool
    (listing spec files that cite a rule the change edits).
- Two summaries that do not match their detail were left because other queued plans rewrite them: R-HQJ57 (how the next
  start picks up a host after a crash) mixes terminal hosts and agent hosts, which the queued `agent-run-cleanup` plan
  separates; R-3K9DF (which forms of host text the app acts on) leaves out the direct-agent prompt editor's exception,
  which the `slash-command-selection` and `prompt-history-drafts` plans add.

## PRs

- PR 01 [#5368](https://github.com/scode/farhelm/pull/5368/changes): the supervisor stop rule says Linux uninstall also
  ends hosts.
- PR 02 [#5369](https://github.com/scode/farhelm/pull/5369/changes): `farhelm agent restart` rule and its retired
  `--mode` refusal say Restart has one mode (the only code change).
- PR 03 [#5370](https://github.com/scode/farhelm/pull/5370/changes): the pending-clear rules stop claiming a drift test
  covers them.
- PR 04 [#5372](https://github.com/scode/farhelm/pull/5372/changes): the startup-sweep and lock approval list splits
  pre-existing mechanisms from approvals since the policy, with your approved wording (see above for its known
  inaccuracy).
- PR 05 [#5373](https://github.com/scode/farhelm/pull/5373/changes): the no-subscription-credentials rule says what
  falls outside it.
- PR 06 [#5375](https://github.com/scode/farhelm/pull/5375/changes): the additive protocol field rule applies only to
  messages whose readers ignore fields they do not know.
- PR 07 [#5376](https://github.com/scode/farhelm/pull/5376/changes): product rules that promised more than Farhelm does.
- PR 08 [#5377](https://github.com/scode/farhelm/pull/5377/changes): supervisor module rules that overstated or omitted
  cases.
- PR 09 [#5379](https://github.com/scode/farhelm/pull/5379/changes): helm module rules that missed cases the code
  handles.
- PR 10 [#5380](https://github.com/scode/farhelm/pull/5380/changes): desktop app module rules carried over from the old
  app.
- PR 11 [#5381](https://github.com/scode/farhelm/pull/5381/changes): protocol, CLI and release rules that missed what
  ships.
- PR 12 [#5383](https://github.com/scode/farhelm/pull/5383/changes): direct-agent rule summaries now carry obligations
  only their detail had, plus the docs page's `/model` and `/effort` wording.
- PR 13 [#5384](https://github.com/scode/farhelm/pull/5384/changes): the agent-create relay rule lists every check it
  makes before relaying.
- PR 14 [#5385](https://github.com/scode/farhelm/pull/5385/changes): an Antigravity prompt also waits after a cancel.

## Checks run, reused and skipped

Run:

- `python3 -B scripts/spec-for check` at every PR that edits a spec file and at the stack's tip: 0 errors at the tip,
  and 238 warnings, among them the expected R-7NVTN date warning PR 04 adds. (Before the rebase, the only errors were
  three citations, in another plan's report, of a rule ID that did not exist yet, which `main` has since fixed.)
- `dprint check` on each PR's changed files, and `cargo fmt --all -- --check` for the PRs that touch Rust comments or
  code: clean. A whole-tree `dprint check` complains only about the formatting of older entries in
  `TRIAGE_OUTCOMES_ARCHIVE.md`. The stack only appends to that file, and it is never reformatted.
- PR 02, through `python3 scripts/record-test-run.py`:
  `cargo nextest run -p farhelm --bin farhelm -E 'test(agent_restart_refuses_the_removed_mode_flag_by_name) | test(agent_restart_requires_its_explicit_target)'`,
  run `348c8e7f-90dc-4899-bdaa-3de7df812b11`, exit 0, both tests passed.
- PR 10: `python3 -B scripts/check-gui-lints.py` (the PR edits a comment in the desktop app's lint configuration): 120
  demonstrations, 0 problems.
- At the tip: `python3 scripts/check-agents-md.py` (the stack renames rule headings and deletes files): 0 errors; its
  six warnings predate the stack. `python3 releasing/check-changelog.py format`: ok.

Reused: none.

Skipped:

- All other Rust, desktop, installer and provisioning tests: the stack changes no behavior beyond one error message,
  which the run above covers.
- Builds, clippy and the docs build for the Rust comment edits: those edits reword or rewrap existing comments, every
  doc link they carry was already there, and they add no code examples. The one code change, the CLI message, was
  compiled by the PR 02 run; it changes only a string, so clippy has nothing new to check.
- The docs website build: the one page edit is prose inside an existing bullet with no new link, anchor or heading.

## Review gate

- Every PR had a single fresh-context Opus review at high effort, as you chose, and its own spec-compliance review (one
  reviewer per shard where the rules split). Every finding tagged "fix in this work" was fixed in the PR it belonged to
  before that PR was pushed.
- The whole-stack spec-compliance review, in four shards, ended **clean**. It took four rounds:
  - The first round found the R-7NVTN date problem, which went to you as a block and was answered as described above.
    Its other findings were fixed in the stack: wrong field paths in the rule on the helm's opening message (R-GC02T),
    the build-info rule's summary (exact `--version` and byte-for-byte output), a rule that did not name a spawn's
    parent (R-34SJ0), the helm's module docs on how it sets up hosts at start-up, the rule about rerunning two of the
    helm database's upgrade steps (R-D550Q), and the lists of actions that end a host and remove its socket (R-JNRMR,
    R-3CPK9).
  - The second round, after the answer and the rebase, was clean in three of its four shards. The other one found the
    R-SSCZG and R-ZS4XF wording faults described under "Things you should know".
  - Only that shard ran again after each fix. The third round confirmed both fixes and found two more faults in R-SSCZG:
    the Goose case, and a summary that said any "Restart with" passes a conversation on the command line, where only one
    that names a conversation does. The fourth round was clean.
- The wording fixes the whole-stack review asked for (in PRs 04, 08, 09, 11 and 13) did not get a second Opus review.
  The later spec-review rounds checked them against the code.
- The whole-stack review also noted, for the record only, that some rules ended up worded more precisely than the plan's
  text, all accurate. R-A6JEC's summary also says that a model or effort the agent does not offer gives a warning, as
  its model rule says. R-7D4YH also names saving an agent's hook-setup consent, which is written with full durability
  too. Two Codex `/clear` rules (R-EFH4B, R-X0ZC7) cite a different test than the plan named, one that fits.

### Landing

#### What landed with it

This plan was the only one in its round. Since the stack was last rebased, main had gained only queue bookkeeping (this
plan's own delivered report). So there was nothing for it to interact with, and no separate cross-plan review was
needed. The stack rebased without conflicts.

#### Fixes made at landing

One, in PR 13 (#5384, the agent-create relay rule). That PR added a sentence to the detail of the rule on the host name
an agent's create request carries (R-N51DP): the relay refuses an empty host name or one with control characters. The
rule's summary line still mentioned only the 1024-byte bound. The spec-writing rules require a summary to carry every
obligation its detail states, and this one did not. The summary now says the host name is "non-empty, without control
characters, at most 1024 bytes". The code already refuses exactly those cases. No other text changed, and the reviewer
who found the problem confirmed the fix.

#### Review

Four spec-compliance reviewers split the rules between them. After the fix above, all four found everything compliant:

- Every product-part and approval-gated rule edit uses your approved text word for word, and each product-part edit has
  a dated entry in the spec history. That includes R-7NVTN, which shipped with the known date problem the report
  describes.
- The module-rule corrections that go beyond the planned text were checked against the code and are accurate.
- The report names one rule edit outside the plan's list (R-ZS4XF). The landing review found three more, all accurate:
  - R-34SJ0: the 64 KiB create limit now counts a spawn's parent.
  - R-K3WHQ: the list of code that removes a session's launch files now names the cleanup after a settled launch, which
    the code already does.
  - R-39ZW1: a rule about launch files, with a wording change only.
- The stack removed four rules: two in the durability product part and two in the desktop app's templates module.
  Nothing outside history entries and old records still cites their IDs.
- The direct-agents product part's size allowance (see the report) has a real reason: that part grew past its budget.

#### Possible follow-ups

The report's open questions stand, especially the R-7NVTN wording decision, which is also in TODO.md under "Plan
decisions to revisit". The reviewers add these. None of them blocks anything:

- R-MT5QX and R-N51DP say "an agent create". That can be read as covering an agent's request to create a sandbox
  environment from a recipe, which the relay checks differently. The old wording was just as ambiguous. Naming the plain
  create would remove the ambiguity.
- R-N51DP names no test as its enforcement, only review. The existing relay test already covers an empty host name, a
  control character and the 1024-byte bound, so the rule could cite it.
- Two rule texts could read more cleanly:
  - The terminal-host discovery rules (R-QGEBR, R-3CPK9) say both that discovery's removal of socket files runs only in
    certain places and that discovery never decides to remove anything. The first is about where a removal is carried
    out, the second about who decides it. Side by side, they can read as a contradiction.
  - The direct-agent start rule (R-A6JEC) cites R-ZE9PQ for a warning that only R-ZE9PQ's detail mentions, not its
    summary.
- R-T7MEZ says a removal checks "the identity the scan listed". That fits loosely for removals that end a host, because
  those check the host themselves instead of using a scan.
- Correcting the report, which calls the release-signing comments accurate:
  - A comment in the release-signing workflow still names a doc comment in the command-line tool as the contract for the
    build-info output. That contract is now rule R-AT403.
  - A comment in the desktop build setup says nothing else in the build would notice a build that lost the release mark,
    but the signing workflow checks for that mark.

  Both were already out of date before this plan.
- R-Q0D7T could pin the signing workflow's exact-bytes comparison with a lint. R-DT3KE could cite the existing
  build-info test as its enforcement.

#### Checks

The plan changes rule text, module manifests, code comments, one docs-page bullet and one command-line refusal message.
The local checks ran at the rebased tip (`0c8a7b77`). The landing fix changed one rule summary in one spec file, so the
checks that read spec files ran again at the fixed tip (`3d195a87`), and that tip is the tested tree.

- `python3 -B scripts/spec-for check`: 0 errors at both tips, with 238 warnings. Main had 237. The one new warning is
  the expected date in R-7NVTN, which ships with the wording you approved.
- `cargo fmt --all -- --check`: passed. It covers the reworded Rust comments.
- `dprint check` on every changed Markdown, MDX and TOML file: passed, and again at the fixed tip for the file the fix
  touched. `TRIAGE_OUTCOMES_ARCHIVE.md` was left out because its older records are already unformatted on main. The plan
  only appends to that file.
- `python3 releasing/check-changelog.py format`, `python3 -B scripts/check-test-sleeps.py` and
  `python3 scripts/check-agents-md.py` all passed. The instructions check reported only the warnings main already has.
- On the SSH test worker (aarch64 Linux), at the rebased tip, through `python3 scripts/record-test-run.py`:
  `cargo nextest run -p farhelm --bin farhelm -E '<filter>'`, with the filter
  `test(agent_restart_refuses_the_removed_mode_flag_by_name) | test(agent_restart_requires_its_explicit_target)`. Run
  `45ca6835-e488-4172-ad93-9438958321ee`: 2 of 2 passed. It also shows the command-line tool compiles with the reworded
  refusal. The landing fix touched no code, so this run still covers the fixed tip.

Reused: the executor's `python3 -B scripts/check-gui-lints.py` run at PR 10 (120 demonstrations, 0 problems). PR 10 only
rewords a comment and a reason string in the desktop app's lint configuration, and the rebase did not change that file.

Skipped: every other Rust, JavaScript, desktop, installer and provisioning test, and the docs website build. The stack
changes no behavior beyond that one refusal message. Its Rust edits are comments. Also skipped: builds beyond the worker
run, and clippy, since the only code change is a string. The docs-page edit is prose inside an existing bullet, with no
new link, anchor or heading. Hosted CI runs only on demand.
