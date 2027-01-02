# Restart leaves other terminals alone when a launch record is wrong

## Goal

Farhelm keeps a small file, a launch record, for each start of an agent. It says where that start's terminal is.
Restarting a terminal agent reads the records of later starts to find leftovers it has to stop first. If a wrong record
names an open terminal tab, or another session's terminal, Restart connects to that terminal to check it. A terminal
accepts one connection at a time, so this cuts off the one Farhelm shows it through. Restart can also go on to stop a
tab's shell, because it treats any terminal of the same session as a leftover agent.

After this work, Restart notices the wrong record first and refuses, and no terminal is touched.

The work is done when all of this holds:

- Restarting a terminal agent is refused when a record it checks names a terminal that a tab (this session's or
  another's) or another session holds. If the terminal was held when Restart began checking, Farhelm has then connected
  to no recorded terminal, ended no recorded starter process, stopped nothing and changed no record or session. This
  holds even if a valid leftover record comes first.
- The tab or other session keeps its connection, its viewer and its program.
- The refusal says that nothing was stopped or restarted, names the record, says which terminal it names as well as
  Farhelm knows, and gives a step that works. After closing that tab, Restart works. For a tab that is no longer shown
  because Farhelm is still cleaning it up, the step is to wait and try again.
- If a recorded terminal that nothing holds turns out to belong to a tab or to another launch of this session, Restart
  is refused and that terminal's program keeps running.
- The same holds when that terminal belongs to another session.
- The new in-place Replace of a terminal agent, which shares this code, makes the held check at the same early point and
  gives an equally useful refusal. It refuses everything it refused before.
- A record that Restart skips today still can't block it.
- The TODO entry is gone.

## Where the requirements come from

**The maintainer's request** is this entry in `TODO.md`, under Immediate:

> **Restart can cut off an open terminal tab when a launch record is damaged.** Farhelm keeps a file for each start of
> an agent that says where its terminal is. If a damaged one names an open tab instead, restarting a terminal agent
> makes Farhelm connect to that tab to check it, which takes the tab's connection away from its viewer. Before
> connecting, Restart leaves out only the session's own main terminal (`settle_outstanding_launches` in
> `crates/farhelm-supervisor/src/service/core/host_restart.rs`). It should refuse, with nothing stopped or disconnected,
> when a record names a terminal that a tab or another session holds. `replace-agent-in-supervisor` builds that check
> for the new Replace but leaves Restart alone, so use it here if it has landed. From plan `tell-agents-apart`.

**Binding rules of the repository** are under "Spec compliance". The main ones: a terminal has one owning connection
(R-K6QFQ), Restart never takes over a held one and refuses a start it can't settle (R-RZ3CE), and Restart leaves tabs
alone (R-RS0C3).

**The planner's choices**, which the maintainer didn't ask for in these words:

- _Check all records first, and each one again just before contact._ The early look gives the clean refusal. With only
  the later one, Restart would already have ended the starter of an earlier record, or taken over its terminal. The
  later one is still needed. If Farhelm couldn't read its launch folder at startup, it can pick up another session's
  terminal while Restart waits for an earlier record's starter. A refusal at that point can follow the cleanup of an
  earlier leftover. The early look covers held terminals only. Other refusals, such as for a damaged record, keep their
  place.
- _Keep skipping older records._ Restart ignores records of launches at or before the one its terminal belongs to, even
  damaged ones, so that an old stuck terminal can't block it (R-R68CG). It never connects to what they name, so they do
  no harm.
- _Refuse a terminal nothing holds if it isn't the recorded launch's._ Chats and the new Replace already do. Today
  Restart stops the program when the terminal is a tab or another launch of this session. It still doesn't know where
  the recorded agent is, so that agent could run on beside the restarted one.
- _Refuse it also when it is another session's._ The maintainer chose this on 2027-01-02. Today Restart leaves that
  terminal alone and carries on. Refusing has the same reason. The cost is that Restart, Replace and Delete then all
  refuse until that terminal ends, which may take a reboot.
- _Name the terminal in the refusal._ "Still in use, try again" would rarely help, since trying again reads the same
  record.

## Implementation outline

One PR, a `fix:`. This plan runs after `replace-agent-in-supervisor.md`, and builds on what that plan leaves on `main`.
This outline was written while that plan was still in review, so read the landed code first. If a name or a condition
differs, follow the landed code and keep the behavior above.

### What is there

`settle_outstanding_launches` in `crates/farhelm-supervisor/src/service/core/host_restart.rs` serves both Restart and
the in-place Replace. It was given the Replace request as an option, and several checks run only when that is present:

- `Supervisor::check_unheld_terminal`, called per record just before contact. It asks `held_terminals`
  (`core/host_reclaim.rs`), which already covers main terminals and tabs of every session, those of a session that is
  being restarted, and the placeholders for terminals Farhelm couldn't reopen.
- The host's tag must name this session, an agent and the recorded launch.

The two operations also skip different records. Restart skips every record that names the session's own main terminal.
Replace skips only the held launch's own record, and refuses any other that names that terminal. Replace also reads the
records below the held launch. It refuses a damaged one or one that names a held terminal, and otherwise leaves them.

Restarting a chat is already protected: `settle_terminal_for_chat` in `core/direct_agents.rs` makes the same check and
requires the exact tag.

### What changes

1. Before the loop that settles records, go through the terminal records the operation checks, and refuse if one names a
   held terminal. Skip exactly what the landed loop skips: for Restart every record naming the session's own main
   terminal, for Replace only the held launch's own record. For Replace, include the records below the held launch. Do
   this before any starter is ended, any socket contacted or any record removed. Checks that come before any of that
   today, such as the one on the socket directory, still do.
2. Keep the check in the loop, just before contact, and make it apply to Restart too.
3. Apply the tag check to Restart as well. A same-session agent tag for the recorded launch goes on exactly as today,
   including the refusal for another agent's terminal. Everything else refuses without stopping the program. That
   includes another session's tag.
4. Let `check_unheld_terminal` return who holds the terminal and what frees it. Each caller adds its own opening about
   what didn't happen. `settle_terminal_for_chat` already calls it, so chats get the better text too. Make it a conflict
   (`RequestError`), which `chat_settlement_refusal` passes on unchanged. Otherwise that function appends "Try again".
   Two chat tests assert the old words "the recorded terminal is still in use" and need the new ones.

The set from `held_terminals` alone decides whether to refuse, and it stays as it is. The description is best effort:
look in this session's own tabs, then in the other sessions on the map. If neither has it, which is so for a moment
while another session restarts, say that the terminal is in use and that trying again shortly may help. Don't walk the
restart state a second time to describe that case.

Everything else that is conditional on a Replace stays so: which records it reads, two terminals at the held launch,
when records are removed, and the scopes it sweeps.

### The refusals

Both are conflicts, like the refusals beside them. This is the content. The user-facing text review settles the words.

**A held terminal.** Nothing was stopped or restarted (for a Replace, no agent was replaced; for a chat, as its other
refusals say). The launch record at this path names a terminal that is in use. Say whose it is when known, and what to
do:

- A terminal tab: close it, then try again. Name it the way Delete's refusals do (`refusal_tab_name` in
  `service/session_hosts.rs`): by the number the strip shows, and without a number when it has no stable one. Share that
  code, since the stored number alone can be another tab's. For another session's tab, name the session too.
- A tab that is no longer shown (`HostTab::finished`): Farhelm is still cleaning it up. Wait a moment, then try again.
  Give no number.
- Another session's main terminal: restart or delete that session, then try again. Stopping its agent isn't enough,
  because the terminal stays for its last screen.
- This session's own main terminal (Replace only): restart this session, then try again.

Treat another session's title as untrusted text, as other messages do. Don't suggest deleting this session when another
session holds the terminal: Delete would cut that terminal off and then refuse. For this session's own tab Delete would
work, but it loses more than closing the tab, so don't mention it either.

**A terminal that nothing holds but that isn't the recorded launch's.** Nothing was stopped or restarted, the record at
this path names a terminal that belongs to something else, and Farhelm can't tell whether the agent it was written for
still runs. Trying again won't help.

- If the tag names this session, say that deleting this session ends that terminal, with the warning about what Delete
  removes that a chat's Restart gives (`DELETE_LOSS`).
- If it names another session, don't mention Delete, which refuses it (R-EEMBV).
- In both cases, rebooting the host ends that terminal and every other one there. Then the record is cleared and Restart
  works.

NOTE: This reboot advice isn't the one in `damaged_record_message`, and doesn't have its conditions. That one is about a
record Farhelm can't read, which a start clears only if its name carries a boot tag. This record can be read. After a
reboot its starter and its terminal are gone, so Restart settles it as an ordinary leftover, with or without a boot tag.

Never advise removing the record by hand.

### Left alone

- Delete, which connects to another session's terminal before it refuses. That is a separate bug.
- A record of a later launch that names the session's own main terminal. Restart skips it, and nothing is cut off.
- The leftovers of later terminal starts that Restart doesn't sweep
  (`review_feedback_queue/trailing-restart-newer-scope-work.md`).
- The format of records, tags and the terminal host's protocol.

### Tests

Put them beside the existing ones in `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs`.
`terminal_restart_refuses_another_agent_found_during_settlement` shows how to add a record after the supervisor has
started. `a_chat_record_cannot_displace_an_adopted_terminal_or_tab` in `direct_agents.rs` shows how to count a test
host's connections. Count connections: a takeover can be short enough that the terminal looks fine afterwards. In each
test, first assert that the terminal is held and that the operation will read the record.

- One test for two cases, this session's open tab and another session's main terminal, each with a valid leftover before
  the wrong record. Restart refuses, the connection count doesn't change, both programs run, the leftover's starter and
  terminal are untouched, and the session's row and the records are unchanged. The refusal names the record and the
  right way out, and the one about another session doesn't suggest deleting this one. In the tab case, close the tab,
  and Restart succeeds.
- A record naming a hidden tab that awaits cleanup. The refusal says to wait, and Restart works after the cleanup.
- Two tabs that store the same number. The refusal names the tab as the strip shows it.
- One test for a terminal nothing holds, tagged as this session's tab, as another launch of it, and as another
  session's. Restart refuses and the program runs on. The first two refusals name Delete, and the third doesn't.
- An older record naming an open tab doesn't block Restart, and the tab keeps its connection.
- An in-place Replace with a later record naming the session's own main terminal, and one with a record below the held
  launch naming another session's tab. Both refuse before a valid leftover is touched, with no extra connection.
- The check just before contact: a terminal that becomes held after the early look isn't contacted. If pausing there
  takes more than a few lines, test `check_unheld_terminal` directly and say so in the log.

Other holders need no Restart test of their own. The chat tests cover each source of `held_terminals`.

Before the fix, the first test has to fail because of an extra connection. Check that once, and say so in the log.

### Spec and bookkeeping, in the same PR

- Make the edits under "Must change", and add this plan's entry to
  `spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`. Say why both the early and the later
  check exist, and that Restart used to go on over another session's terminal and why it no longer does.
- Update the docs of `settle_outstanding_launches`. They say that a terminal tagged for another session is left alone,
  and that the held check and the tag check are Replace's alone. Update those of `check_unheld_terminal` and
  `held_terminals` too, which name the chat's Restart as the caller. Cite the rules rather than restating them.
- Add the changelog fragment (`AGENTS.md`, "Changelog fragments").
- Remove the TODO entry.

## When to stop and think

These are substantial departures from the outline. Each needs the scope reassessment below first:

- a second record of who holds which terminal, or any new lock;
- a change to records, tags or the terminal host's protocol;
- repairing or removing a wrong record automatically;
- checking the older records that Restart skips;
- changing Delete, tab Close or Create;
- a legitimate case in which a record and its terminal's tag name different launches. Planning found none. If there is
  one, Restart must keep working there.

If `replace-agent-in-supervisor` landed without the shared check, or was dropped, build the check from `held_terminals`
for Restart and the chat path, and log it. That isn't a block.

## Running this plan

### The checkout

The plan runs inside a checkout of the GitHub repository `scode/farhelm`, called "the checkout the executing session
runs in". It is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file
counts as well as a `.git` directory). Never try an enclosing one after the nearest fails. First confirm that one of its
remotes points at that repository. If none does, stop before the resume protocol, write nothing, and say that the plan
must be started from a checkout of the project. Every project path in this file is relative to the checkout's root.

### Resume protocol

The working log is the record `plan/restart-spares-other-terminals`. After claiming the plan, run
`cargo xtask records path plan/restart-spares-other-terminals` from the checkout root and use `log.md` in the directory
it prints (`plans/.agents/outside-files.md`, "Files outside the repository"). Right after the checkout check and the
claim, invoke the `agent-resumeable` skill with that file's absolute path. If the log exists, read it and resume where
the previous holder stopped, checking its claims against the repository and the plan's open PRs, which win. If it
doesn't exist, this is a fresh start. `plans/.agents/executing.md`, "Executing one plan", governs claiming, pushing,
blocking, delivering and closing.

### Execution mode

No-workhorse. Never send a unit of your own decomposition to a weaker model or a lower effort than your own. Never
invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this file is
the maintainer's instruction to stop it. Sub-agents at your own model and effort are fine where they finish sooner at
the same quality, in separate worktrees or jj workspaces if they could conflict. You own the PR.

Exempt from this are the sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists (the resume check,
the cold reads, the spec-compliance review and the user-facing text review), the review gate and the scope reassessment.
Launch a model that has no native sub-agent type through `scode-harness-shellout`.

### PR discipline

Use the `jjstack` skill, on `main@origin` or on this plan's own open PR when it resumes, never on another plan's.
Bookmarks are `plan/restart-spares-other-terminals/<nn>-<short-name>`. Correct a PR by restructuring it, not by stacking
a correction on top, including one that an earlier run built. PRs stay drafts. Never mark one ready and never merge.
Follow `AGENTS.md` for commit messages. Never edit `plans/`, the docs pages under `website/src/content/docs/` or
`scripts/docs-shots/`.

### Review gate

Before the PR is finished, have it reviewed by one fresh-context agent: Opus at high effort. The model and effort are
demands. If it can't be reached, retry, and never substitute another. Treat a reviewer that stays unreachable as
`plans/.agents/executing.md` says. Give it the checkout root, the commit range, this file's path, a findings file, the
full text of `.agents/test-authoring.md` pasted into the prompt, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Try to find a way in which Restart or the
> in-place Replace still connects to, signals or stops a terminal that a tab or another session holds, also while
> another session restarts. Look for a valid leftover that Restart used to clean up and now refuses. For each refusal,
> check that the advice works from that state. Apply the whole of `.agents/test-authoring.md`, supplied here verbatim,
> to the tests. Report findings to the named file, most severe first, with the file, the quoted code, what is wrong, and
> the smallest fix. Edit nothing and touch no version-control state.

Address what it finds before moving on.

### Scope reassessment

Before a substantial departure from the outline, and before another round of repairs when the same piece keeps failing
review, run a fresh-context review at your own model and effort. Give it the request, the planner's choices, the
outline, the current diff and the proposed departure: what changed, why it's necessary, and which simpler alternative
was ruled out. Its charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

A reviewer can't authorize a change to product behavior.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's `scripts/watchdog`
and keep it running until the plan closes. Follow that skill's "Resource watchdog" section in full for your harness.
Resolve these yourself, since this file holds no absolute paths:

- the status file is `farhelm-plan-restart-spares-other-terminals-watchdog.json` in the parent directory of the
  executing checkout;
- the watched paths are the checkout root, the home directory, the system's temporary directory, the status file's
  directory, your scratch directory, and any worktree or build directory on another filesystem;
- the interval is 60 seconds, with the script's default alert levels.

On a shortage, launch nothing new, remove build leftovers and worktrees this run owns, and wait for `check` to pass.

### Decisions and questions while running

Log every decision that could reasonably have gone another way in the working log, labeled DECISION, with the
alternatives.

Nobody is watching. Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
routine forks within this scope and log them. Something only the maintainer can decide is a block
(`plans/.agents/executing.md`, "Executing one plan", step 10). Things worth knowing and possible follow-ups go in the
report.

### Validation

Choose checks per `AGENTS.md`, "Tests and validation", and `.agents/validation.md`. At least: Clippy with warnings as
errors on the supervisor, with and without its tests; the supervisor's tests of Restart, Replace, chat agents and tabs;
and the end-to-end tests of host relaunches and terminal tabs. Run tests through `python3 scripts/record-test-run.py`
and inspect the output for `SKIPPED`. Also run `python -B scripts/check-test-sleeps.py`,
`python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
`python3 releasing/check-changelog.py format`, and `dprint check` on the changed files. No real vendor turns are needed.

### Done

The plan is done when its PR is open as a draft and has passed the review gate, the TODO entry is gone, and the latest
`## Decisions` entry, if any, is satisfied. Then close per `plans/.agents/executing.md`, "Executing one plan", steps 11
and 12. Step 11's user-facing text review applies, because the refusals are shown in the app. In the report, quote the
final refusals, and say that Delete still cuts off another session's terminal when a record wrongly names it, unless
that was fixed meanwhile.

## Spec compliance

The draft was reviewed on 2027-01-01 by four blind shards and a scope review. Every finding was repaired or answered
with evidence. The repairs follow from text the reviewers had checked, so they closed without another pass. The
maintainer's answers on 2027-01-02 confirmed the draft and changed nothing in it.

The rules were read on `main` at planning, together with the edits that `replace-agent-in-supervisor` proposed in its
open PR. Current text below is as that PR leaves it. If it landed in other words, make the same change to those. The
execution-time review runs once on the whole stack (`plans/.agents/executing.md`, "Executing one plan", step 11), and
`.agents/spec-compliance-review.md`, "Repeating a review", decides whether any of it is repeated. A rule change that
isn't listed here and needs the maintainer is a block.

### Must honor

The words beside an ID only say what it is about. Read the rule, since most have exceptions.

- Connections and sockets: R-K6QFQ (one owner), R-S1W5K (an old terminal counts as held until its runtime lets go),
  R-WQRM7, R-06A3M and R-W8CDF (tabs and terminals that Farhelm picks up later), R-9K9QQ (check the socket directory
  before ending any starter). `crates/terminal-host/SPEC.md`: a takeover is silent.
- Tabs: R-RS0C3, R-CBH9A, R-46B1R, R-9QPBX (Restart doesn't settle a tab's own record), R-WBJ5C. Closing stays as it is:
  R-1TMAS, R-W9XEF, R-KW9AD, R-7KBNE. R-YDVED and R-W9PAV (a hidden tab can't be closed by hand), R-PEVNX and R-ATZEG
  (the number the strip shows).
- Settling: R-R68CG (older records are skipped), R-BQ832 (chats), R-PJ6RK and R-6EKEX (another agent's terminal at the
  current launch or later), R-5P8S9, R-KQHJK, R-5S878, R-SC37A, R-J75PP (a refusal leaves viewers attached).
- Consent: R-MSEN9, R-9BG71, R-SBZ3E, R-2AHS7, R-BB0YW (checked again after settling).
- When Delete works and when it refuses: R-MARCS, R-QNMRT, R-FYA95, R-FECXS, R-EEMBV, R-1P2ZG (a known gap). Damaged
  records keep their own advice: R-M9NRD, R-CKFZJ.
- Messages: R-0GZCQ (say what to do), R-BN9KY, R-07RYQ and R-6DFVM (another session's title is untrusted).
- The in-place Replace: the rule titled "An in-place Replace", which that plan adds to the same file as R-RZ3CE. All its
  refusals stay.
- How the work is done: R-7NVTN, R-DCCV6, R-QMPWJ.

### Must change

These follow from the request and from rules that exist. The maintainer confirmed refusing over another session's tag on
2027-01-02. The rest follows directly. All are in the one PR. The new text may be shortened as long as it says the same.

- **R-RZ3CE** (Restart settles newer starts first), in
  `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`.
  - Detail, in the paragraph on the in-place Replace. Current: "For a terminal, check even records at or before the held
    launch. Refuse a damaged record or one naming a socket another session or a tab holds", then a citation of the rule
    "An in-place Replace". New: "For a terminal, check even records at or before the held launch, and refuse a damaged
    one", then the same citation, then "The check for held sockets below covers them too."
  - Detail, two new paragraphs before "The record decides which kind of host to check." Current: none. New:

    > Before ending any recorded starter or contacting any recorded host, a terminal's Restart or in-place Replace
    > refuses if a terminal record it checks names a socket that a tab or another session holds. Check again just before
    > contacting each host, since recovery can adopt one meanwhile (R-WQRM7). Restart checks the records it settles,
    > Replace also those through the held launch. Restart passes over a record naming the session's own main terminal.
    > Replace passes over only the held launch's own record and refuses any other that names it. The refusal names the
    > record and, when known, the terminal's holder, and says how to free the terminal. Retrying alone helps only while
    > a hidden tab awaits cleanup (R-YDVED) or another session restarts. If another session holds it, don't suggest
    > deleting this one, since Delete refuses such a record too (R-EEMBV).
    >
    > A host nothing holds that either operation contacts must be tagged for this session, agent role and recorded
    > generation. Otherwise refuse and leave its program running: the recorded start is still unaccounted for. Name
    > Delete as a way out only if the tag names this session.

    The second paragraph covers another session's tag, as the maintainer confirmed.
  - Summary. Current last sentence: "A start that cannot be settled, or another agent's host that answers at the row's
    generation or later, refuses either operation with nothing stopped (how in detail)." New: "A start that cannot be
    settled, a checked record naming a terminal that a tab or another session holds, or another agent's host that
    answers at the row's generation or later, refuses either operation with nothing stopped (how in detail)."
  - `enforced_by`: add the new tests.
- **R-K6QFQ** (one owning connection), in `crates/farhelm-supervisor/src/hosts/CONTRACT.md`. The text stays. Add the
  test that counts connections to `enforced_by`.

### Concerns

- Wire messages, protocol versions, stored rows, record and tag formats (R-3BX7G, R-6D400, R-ZM4W8): no change. Older
  records and hosts are read as before (R-QMPWJ).
- What survives a restart or an update: no change. Nothing new is stored.
- Installer, updater, Mac bundle, release site (R-RDJKN, R-C5698): no.
- The CLI that agents are taught: no command or option changes. An agent that asks for a Restart can see the new refusal
  text.
- Connections, credentials, trust: no new ones. Another session's title appears in a message to the same user.
- Destructive actions: Restart stops less than before, never more. Two refusals name Delete or a reboot with what it
  costs.
- Branches per harness or provider: none.
- A public item or contract changed: the supervisor's contract for Restart, as listed above. No product part changes,
  since those already promise that Restart leaves tabs alone.
- Short UI operations: no UI is added.

## Release note

No release note needed.
