### Since the last review

At landing, the monitor blocked on what Error means for an Antigravity (ACP) session, and the answer widened it (the
fifth block below). Applying that answer and the reviews that followed changed four PRs; none was added or dropped:

- #5246 (protocol, helm and CLI): two spec summaries, the launch choices of the script agents use to drive the desktop
  app in tests (it did not know the new type), and the agent listing end-to-end test.
- #5247 (the supervisor, with the helm and protocol code those changes need): the Error rules in the approved words; a
  Stop during startup shows Exited; the agent CLI's Delete and uninstall treat a failed session as possibly running, and
  uninstall's refusal says how to clear it.
- #5248 (the desktop app): Stop, Delete and Replace of a failed session work again and ask first, with wording that says
  the agent may still be running.
- #5249 (docs): Read the session list's Error line, a note on Stop, restart, and resume that Delete of a failed session
  still asks, and the uninstall paragraph on Manage hosts.

#5245 (the agent host) is unchanged apart from being rebased onto current main.

### What this was about

The TODO entry asked Farhelm to support agents it drives directly, over a protocol, instead of through their terminal
UI. The first one is Antigravity over the Agent Client Protocol (ACP), built so later agents of the same kind reuse the
general layers. During planning you also asked that:

- it ships as an experimental feature;
- its session view feels like a terminal and stays local and snappy;
- the session keeps running on the host while the laptop sleeps, and across supervisor restarts and updates;
- the new agent host gets a dedicated review for protocol permanence.

What landed:

- **A new agent type, Antigravity (ACP)**, next to the existing Antigravity (TUI) type, which is unchanged. It runs
  `agy acp` and appears in the launcher, the session list, Settings → Agents and
  `farhelm agent --agent antigravity-acp`, marked experimental in each of those places.
- **The agent host.** The agent runs under a small host process inside the `farhelm` binary. That host keeps it alive
  and records its output while the supervisor is away (laptop closed, supervisor restarted or updated). The supervisor
  reads what it missed when it comes back.
- **The session view.** The desktop app draws the conversation itself in a terminal style: transcript, folding tool
  calls and thoughts, a permission bar, and a prompt editor with a local queue. Scrolling, selection, copying and
  editing happen locally.
- **Ordinary sessions underneath.** Shell tabs, managed checkouts, statuses, alerts, Restart (resuming the conversation
  over the protocol) and the agent CLI work as they do for other sessions.
- **Docs.** The Work in a session page, the agent pages and the CLI reference describe all of this. Changed pages, all
  by title: Supported agents, Antigravity, Agent wrappers, Custom commands, Agent hook injection, Security model, The
  pieces, What survives what, Approve what agents do, Keyboard shortcuts, Manage hosts, New terminals, Read the session
  list, Settings, Start a session, Stop, restart, and resume, and Work in a session. The product spec gained a part for
  directly integrated agents, and the docs site's list of which pages cover which part names these pages for it.

Five blocks came up, four during execution and one at landing, and the landing monitor answered each on your behalf (the
plan's Decisions, 2026-12-10):

- **Restart's "why unavailable" text** (R-1DHJ0, R-C34JG). The old text promised that Restart would become available as
  soon as the session started, which is false when the agent cannot continue conversations. The reason the desktop app
  shows and the restart offer the `farhelm` command gives agents now say Farhelm has no conversation it can resume for
  the session and point to Restart with… (the app's reason also keeps the feedback invitation). When the supervisor
  already knows the agent cannot continue the conversation, it refuses the Restart and names the conversation the
  session kept.
- **Text size.** The question was whether the new view follows the terminal text size setting. The answer: the
  transcript and prompt editor follow it. A new product rule states this, and the two text-size rules for terminals
  point to it.
- **Two rules from the third block.** First, a custom agent saved under an ID that later becomes a built-in type keeps
  working everywhere except `farhelm agent --agent <ID>`, which then names the built-in type (R-8TTK1; the rules on
  `--agent`, on the agents listing and on what agents are taught point to it). Second, when nothing holds keyboard
  focus, it goes to the session view in these sessions, as it goes to the agent's terminal in a terminal session
  (R-S0XCJ).
- **When the blocked mark clears** (R-KAMR0). In these sessions, sending the agent a prompt, answering its permission
  question or cancelling its turn clears the blocked mark, the way typing in a terminal does; changing its mode or model
  does not. You approved that behavior at planning; the answer put it into the product rule's wording. No code changed.
- **What Error means for these sessions** (R-NDD3T, R-158VX), raised at landing. An Antigravity (ACP) session's program
  can start and its launch still fail: the agent does not answer the protocol's opening exchange, a Restart or named
  start cannot continue its conversation, a Guarded launch cannot be guarded, or the agent stops answering while it
  keeps running. The answer widened Error to cover these: the session shows Error with the cause, also after the agent's
  process ends. Both product rules now say so, in the approved words. The same answer listed five fixes, all made: two
  spec summaries (what the Antigravity (ACP) launch runs, and how a launch hands the agent host its pipes), two stale
  comments, the test-driving script's launch choices, and the agent listing end-to-end test, plus one run of the whole
  `farhelm` end-to-end suite.

The last rounds applied that fifth answer. Their reviews found that a failed session's agent, which stays running and
idle until you act, could not be ended from the desktop app at all; the fixes are under "Things you should know".

### Things you should know

- **The installed `agy` can resume conversations.** Version 1.5.27 advertises both protocol ways of continuing a
  conversation (resume and load), so Restart works with it. This was checked with the protocol's start-up handshake
  only, with no model turn. That handshake does not show the agent's modes, though. Whether `agy` offers the mode that
  Guarded needs is unverified; see the next item.
- **A Guarded launch that cannot be guarded fails.** Guarded needs the agent in an asking mode (one where it asks before
  it acts). If the agent is in none and offers none, or refuses to switch to one, the launch fails instead of running
  unguarded. If real `agy` turns out to offer no modes, every default-mode launch of this agent fails until that is
  fixed.
- **Restart never starts a new conversation in place of the old one.** If the agent cannot continue the kept
  conversation, Restart fails and the session keeps it. The error names its ID, and Restart with… on another launch can
  continue it. A named start (`--conversation <ID>`) that cannot continue fails the same way. The plan's outline first
  had it open a new conversation with a warning; the product rules on Restart do not allow that, so the stack follows
  the rules.
- **A failed Antigravity (ACP) session can still have a running agent.** When the protocol session fails, the agent's
  process can stay running, idle, until you stop, restart, replace or delete the session. The landing-round reviews
  found that the desktop app read such an Error row as "nothing runs", like a terminal agent's Error (a program that
  never ran), so the supervisor refused its Stop, Delete and Replace and the agent could not be ended from the app. Now
  those work. Delete and Replace ask first, unless Skip session confirmations is on, and the question says the agent
  failed and may still be running. Restart's confirmation says the agent failed rather than that it never started.
- **The cost of that fix** (R-5939G). For a terminal session, Stop from a row that shows the agent ended carries a
  guard: if the command line or another agent restarted the agent after the row was drawn, the supervisor refuses rather
  than end the new run (R-9BG71). A failed Antigravity (ACP) row cannot carry that guard, since its agent may be running
  either way, so a Stop in that window ends the restarted agent too. Fixing that needs the Stop request to name which
  run it means, which is a protocol change.
- **The agent CLI and uninstall follow the same reading.** An agent deleting such a session with `farhelm` needs
  `--stop-if-running`, as for a running one. Uninstalling Farhelm from a host names it among the running sessions that
  block the uninstall, and keeps doing so after you stop it: the session still shows Error, and the session list carries
  nothing that shows its agent has since ended. Delete clears it; a Restart or Replace clears it only once the new run
  is stopped without failing again. The refusal names such sessions and says to delete them, and the Manage hosts page
  and the changelog entry say the same. The helm's uninstall rule (R-K8PV2) records this as an accepted gap. Terminal
  sessions showing Error are unchanged.
- **A Stop during startup shows Exited.** If you stop an Antigravity (ACP) session before its protocol session opens, it
  shows Exited, as a stopped terminal session does, not Error with "the agent ended before its session opened".
- **A refusal sticks after an agent update.** Once a run is known to be unable to continue conversations, Restart on the
  same launch keeps being refused even after the agent is updated. Changing a launch setting clears it.
- **The YOLO shield after a supervisor restart.** If the agent switched itself or was switched to an unrestricted mode,
  its session's shield shows YOLO for the rest of that run, as for terminal agents. After a supervisor restart the
  shield keeps showing YOLO only when the saved state says the agent is still in an unrestricted mode; otherwise it
  clears until the next switch, as the product rule says. Until the last review round it stayed on when the saved state
  recorded no mode the agent lists, which the rule does not allow; that was fixed and is pinned by a test.
- **No final checkpoint on an orderly stop** (R-4TAK1). What the supervisor saved before the stop is what a later
  Restart resumes from.
- **The agent host's protocol was kept minimal so it should never need an incompatible change.** You asked for two
  dedicated reviews of this, by GPT 6.2 Sol and Opus 5.5, both at high effort. Sol ran seven rounds and Opus six, until
  neither had a finding above low.
  - What they changed: accepted input is a commitment that survives a reconnect; checkpoints carry a sequence number;
    each output pipe reports its own end; the agent host's message kinds sit in ranges apart from the terminal host's;
    the agent's executable must be an absolute path; and tunable limits moved out of the contract.
  - What stayed out: a signal message, a close-stdin message and a delivery-end marker. Stop works the way it does for
    terminal hosts: the supervisor signals the session's processes, then the host hangs up the agent and closes its
    pipes. In round 2 Opus asked to add close-stdin, for a stop that only closes input. I kept it out because nothing
    needs it, and a later version can add it for new hosts without breaking old ones. By the last round, both reviewers
    agreed with leaving all three out.
- **A fixture comparison no longer depends on key order.** The test that compares what the supervisor saves for an agent
  session (its checkpoint) against recorded samples now compares decoded JSON, not text. A workspace build that includes
  the desktop app changes JSON key order, and the standard workspace test run would otherwise have failed on it.
- **One regression was caught in review.** An intermediate fix had dropped the setting that stops Git from prompting in
  the post-clone command of a managed checkout. It was restored and is pinned by a test.
- **Remote links in the transcript.** In a remote session, clicking a link to a loopback address opens it on the Mac,
  with the same hover hint a terminal shows. There is no tunnel offer as there is in a terminal, because the approvals
  cover opening the link but not tunnelling it.
- **An old marker can scroll away.** The separator a Restart leaves above the carried-over transcript goes away together
  with old transcript once the bounded history trims it.
- **A refused or failed prompt can look stuck.** If the supervisor refuses a prompt, or the agent fails to start, the
  prompt keeps showing "sending…" until you reattach. The docs say so.
- **Rebased onto saved credentials for SSH hosts, protocol 97.** The ssh-host-credentials plan landed while this one was
  finishing and took protocol 96, so this stack bumps to 97. On an ordinary SSH host whose credentials you chose in
  Settings, an Antigravity (ACP) session gets them the way any other session there does, at every start and Restart.
  That rests on the shared credential readers and their unit tests; no end-to-end run covers it after the rebase.
- **Custom agents named `antigravity-acp`.** A user with a custom agent saved under that ID before this release keeps
  it: it loads, launches from the app and can be edited. `farhelm agent --agent antigravity-acp` then names the built-in
  type, and the agents listing shows both. The changelog fragment says so.

### Open questions and possible follow-ups

These are follow-up candidates only; none blocks landing.

- **Restart and launch behavior:**
  - Check whether the installed `agy` offers the asking mode Guarded needs: one real Antigravity (ACP) launch in the
    default mode settles it. Recommended first, since a missing mode means every default launch fails (see above). The
    check run here used only the start-up handshake, which does not report modes; an agent reports them when a session
    opens.
  - If it turns out `agy` cannot be guarded, a Guarded launch could run unguarded with a warning instead of failing.
    That is a product decision; I recommend keeping the failure unless the check above shows `agy` offers no asking mode
    at all.
  - A Restart that cannot continue the conversation could open a fresh one instead (the rules allow that only for a lost
    conversation file). The product rules on Restart forbid it here today, so it would need your decision; I recommend
    leaving it, since the error names the conversation and Restart with… can continue it.
  - The agent instructions (the manual `farhelm` gives agents) list, per agent type, when Restart becomes available; for
    Antigravity (ACP) it says "as soon as it starts", as it does for Goose. That is false only for an agent that cannot
    continue conversations, and the approved wording of R-C34JG kept this per-agent timing, so it stayed. I recommend
    leaving it while the installed `agy` can resume.
  - If the supervisor has stopped retrying a session whose agent host it cannot use, it needs consent to stop that host
    before a Restart, but the desktop app gives that consent only while the agent is working, so a Restart from the app
    there is refused with no way to consent. I recommend having the app ask in that state too; it is a small change in
    the app's Restart confirmation.
  - When a Restart fails, the card the session view shows still leads with "choose Replace" and only mentions Restart
    with… in the Restart menu. A Restart with… button on the card would save a step; I recommend it as a small
    follow-up.
- **Terminal host spec:** the terminal host's own spec does not yet mark the message-kind ranges the agent host uses as
  reserved. Both permanence reviewers suggested it. The terminal host's spec changes only under its own change policy,
  so this plan left it alone.
- **Checkout preparation for a managed checkout:** for these sessions, which have no terminal, the clone or update turns
  off Git's terminal prompts, so a checkout that needs credentials fails instead of hanging. It does not also turn off a
  graphical password helper the host may have configured, which Farhelm's own background Git operations do. On a host
  with one, the preparation could wait on a prompt nobody sees. I recommend turning those off too, the way background
  Git does.
- **Uninstall refusal quoting (already on main):** the refusal that names sessions blocking a host's uninstall shows
  each title in doubled quotes (`""my session""`), because the title is quoted once by the helper that escapes it and
  again around it. A one-line fix, left alone here because it predates this plan.
- **Desktop app:**
  - The UI framework the app is built on ignores a file dropped right after a key press until the pointer moves. This
    affects terminals too. Fixing it needs a change to Farhelm's patched copy of that framework.
  - A refused prompt could clear its "sending…" right away, but that needs the protocol to name the refused prompt.
- **Wording and test cleanups** (none changes behavior):
  - Some code comments use an older name for the terminal host that runs an agent than the specs use.
  - One protocol type's documentation cites an Antigravity-specific rule where a general one would do.
  - The tests of a new session that names a conversation cannot tell whether an initial prompt was given apart from
    which failure path ran, since the two coincide in every case they cover.
- **Spec items recorded, not fixed:**
  - R-A70GF says a refused prompt "comes back only as a warning", but past a backlog of refusals the warning is dropped.
  - The summary of the rule on what Restart with offers for these sessions (R-AVXBQ) could point more clearly at its
    detail.
  - No test pins that the agent's thinking starts folded in the transcript, or a burst of refusals larger than the
    backlog.
  - The setting that stops Git from prompting after a managed checkout's clone is pinned by a unit test only; an
    end-to-end test could pin it too.
  - Three product rules still speak of the agent's "terminal" where a directly integrated agent has its session view
    instead: R-8QPR7 (the agent explains itself in its own terminal), R-ZNH3T (the user's own typing in its terminal)
    and R-0XTTT (paths printed in terminal output can be downloaded; the transcript's paths are covered by R-Z6HX9 in
    the new part, which R-0XTTT does not point to). The behavior is right; fixing the words is a product-rule edit, so
    it was left for you.
  - The Start a session page says sandbox and container sessions with Antigravity trust the workspace by default. The
    docs use plain "Antigravity" for the TUI type throughout, so this is accurate, but "Antigravity (TUI)" would rule
    out reading it as covering the ACP type, which has no trust switch.
  - The desktop updater's rule that sessions keep running across Restart to update (R-K6TGZ) names terminal hosts only.
    It holds for agent hosts too, since the new supervisor adopts them the same way.
  - The supervisor's status module now reports a directly integrated agent's own Waiting state but does not declare the
    Antigravity part it can affect, matching how it treats other agents. Declaring it would route that part's rules to
    future reviews of the module.
  - The plan's concern answer said nothing changes in the installer or updater layout. One thing does: the remote
    uninstall now also ends agent hosts. That is covered by your approval of uninstall ending agent hosts.
  - The spec history entry for Restart's "why unavailable" text (R-C34JG) says the agent instructions "keep the timing".
    The monitor's answer did not say that; it follows from the approved wording, which leaves the instructions'
    per-agent timing in place.
  - The helm's sessions-list rule on which input clears the blocked mark (R-X79PX) could list the new end-to-end test of
    a prompt clearing it, as R-KAMR0 now does.
  - The credentials rule for agent spawns (R-865TB) lists agent, tab and Restart spawns in its detail but not a directly
    integrated agent's spawn, which does get the credentials (the launch internals' R-N26NZ says so).
  - One spec history entry of this plan calls an edit to a product rule (R-0T985) maintainer-approved; it was an
    ordinary rewording that kept the meaning.
  - The session list's product rule on which sessions count as ended (R-3V5KZ) glosses ended as "stopped, exited,
    interrupted or never started". A failed Antigravity (ACP) session counts as ended for bulk Restart and Replace,
    which is right, but its agent did start. Rewording the gloss (for example "or Error") is a product-rule edit, so it
    was left for you.
  - Two more summaries read narrower or wider than they now are. R-0WZW2 says a wrapper exiting 127 makes the session
    Exited, while for these sessions that is Error under R-158VX's new exception. R-ZT4FW speaks of pasting or dropping
    into a session terminal, though the session view classifies pastes and drops the same way.
  - Two smaller tightenings were suggested. The rules on the error output quoted when a program never started (R-NB4RF,
    R-2SM19) could say that a closed protocol stream's quote is a different one. The rule that a user's Stop shows
    Exited (R-ZKTPS) could point in its summary at the exception in its detail.
  - Instead of giving up the restarted-agent guard for a failed Antigravity (ACP) row (above), the Stop request could
    carry which run the row showed, so the supervisor could still refuse a Stop of a newer run. That is a protocol
    change and a follow-up candidate.
  - Likewise, the session list could show that a failed Antigravity (ACP) session's agent has ended after a Stop (for
    example with the "stopped by user" note a stopped session carries). Uninstall could then clear after a Stop instead
    of needing a Delete, and the app would stop warning about an agent that is gone. Also a protocol addition.
- **Open question: how much testing the agent host needs.** Its internal spec records an open question (R-1JM4B): should
  the agent host get the coverage bar and mutation testing the terminal host has? The terminal host must stay compatible
  with every running copy, and the agent host has the same constraint. The options are the terminal host's full bar
  (most protection, and its CI cost), a bar for the protocol code only, or leaving it at the recorded protocol samples
  its tests compare against and the unit tests it has now. I recommend the protocol-only bar: a wire mistake there is
  what would strand running sessions across an update. Nothing in this work depends on the answer.
- **Missing session view tests.** Paste into the prompt editor, a paste that uploads a file and adds an attachment chip,
  the Edit menu's paste item, and the session view refusing input while disconnected have no tests of their own (the
  terminal versions do). I recommend adding them as a small follow-up.

### The PRs

- #5245 — feat: add the agent host for directly integrated agents
- #5246 — feat: add the antigravity acp agent type to the protocol, helm and cli
- #5247 — feat: run antigravity acp sessions in an agent host
- #5248 — feat: add the direct-agent session view to the desktop app
- #5249 — docs: document antigravity acp sessions

### Checks

The checks below come in the order the work happened: rounds before the rebase, the rebase onto main, then the landing
rounds. The landing rounds changed code in four places: the supervisor (what a failed session shows), the helm (the
agent CLI's Delete and uninstall), the protocol crate (one shared check of whether an agent is known to have ended) and
the desktop app (Stop, Delete, Replace and Restart of a failed session). The landing-round runs cover those changes; the
earlier runs still cover everything else, which those rounds did not touch.

**At landing.** The landing monitor's runs had two failures. The workspace run (00b93976) failed the agent listing
end-to-end test, which the fifth block's fixes covered. The desktop app's end-to-end smoke run failed once on its Remove
host step (26da7a00) and passed on a re-run of the same tree (b3b50e68); the monitor recorded it as a single
observation, not a finding against this plan, since the stack does not touch that flow.

**Run in the landing rounds**, after the fifth answer:

- The whole `farhelm` end-to-end suite at the first landing-round tip: run 002787bc, 588/588 passed. The zsh case was
  not exercised (zsh is not installed in the test environment). The fixed agent listing test passed.
- Supervisor status and direct-agent tests: runs 2ea222ca (96/96) and 3c0a20f1 (76/76).
- Protocol, supervisor and helm tests for the shared "may still be running" reading, the agent CLI's Delete and
  uninstall: run e69dc695, 484/485. The one failure was the checkpoint fixture test, whose readable copies of the saved
  status needed the new flag; the saved bytes did not change. Fixed and re-run as part of 3c0a20f1.
- Desktop app session list, shortcuts, desktop and session pane tests, which hold all the changed app code: runs
  c0d95415 and b09af026, 870/870 each. No recorded screen image of the app shows a failed Antigravity (ACP) session, so
  the changed confirmation wording needed no image update.
- End-to-end tests for these sessions, the agent listing and the agent relay's Delete, after the desktop app and agent
  CLI fixes: run 5686af24, 25/25 passed (the zsh case again not exercised). The fixes after it changed only the
  uninstall refusal's text, spec and docs wording, and unit tests, which the runs below cover. No end-to-end test covers
  uninstall; its check is covered by the helm's unit tests.
- The shared "agent known ended" answer for every agent type and status, the agent CLI's Delete guard and uninstall's
  refusal: run 24bae5e0, 13/13 passed; after later fixes, runs a7311e4f and 01a5344e, 11/11 each. Run 093b263a in
  between failed one new assertion of mine that assumed how titles are quoted (see the follow-ups); the assertion was
  fixed.
- The changelog fragment format check: clean.
- The test of the test-driving script's launch choices: passed.
- `cargo clippy --all-targets` on the protocol, supervisor, helm and desktop app crates: clean apart from main's helm
  ntfy warning.
- Test-sleep checker: 311 delays, none without a reason. Website build: 41 pages, all internal links valid.
  `scripts/spec-for check` at the tip: 0 errors.

**Run after the final rebase** onto main with the ssh-host-credentials plan (it moved this stack's protocol bump to 97
and merged spec manifests, spec history files and the list of the Settings screen's recorded images; the code itself
merged without conflicts):

- `cargo nextest run` on the protocol crate's unit tests, the supervisor's service, launch and direct-agent unit tests,
  and the helm's client, credentials and checkout-config unit tests: run 3b92cba5, 1442/1442 passed.
- The desktop app's recorded screen images (`scripts/check-gui-goldens.py`): run 8d78bf39, no differences. Both plans
  changed images, so this confirms the merged set matches what the tip draws.
- `cargo clippy --all-targets` on the protocol, helm, helm client, supervisor, agent host, `farhelm` and desktop app
  crates: no warnings from this stack. The one warning, unused code in the helm's ntfy settings, is on main too.
- Website build (`bun install --frozen-lockfile`, `bun run build`), re-run after the rebase: 41 pages built, all
  internal links valid.
- `scripts/spec-for check` at the tip: 0 errors.
- dprint on the changed spec and Markdown files, and `releasing/check-changelog.py format`: clean.

**Run in the rounds before the rebase:**

- The direct-agent test selection (`cargo nextest run -p farhelm-supervisor --lib`, `direct_agent::` and
  `direct_agents::`), with the test of the YOLO shield after a supervisor restart: runs b89a6698 and, after its
  assertions were extended, 81c21f0c, each 82/82 passed.
- The checkout preparation test (`launch::tests::git_preparation_prompts_only_when_the_launch_has_a_terminal`): runs
  ae7513b7 and ea49ca71, each 1/1 passed.
- `cargo fmt`, dprint and the test-sleep checker (310 delays, none without a reason) at each round.

**Reused from earlier rounds.** Between these runs and the landing rounds, the code changed only in the YOLO shield fix
and its test (covered above), comments, spec text and one test, plus the rebase, whose code merged cleanly and is
covered by the post-rebase runs above. The landing rounds' code changes are covered by the landing-round runs. The
desktop app's full run (1e0d1afd) predates the app changes, which the 870-test runs above cover.

- End-to-end suite for these sessions against a stand-in ACP agent: run 1551f9f0, 16/16, and earlier run 1586dbbf,
  15/15. In both, the zsh case was not exercised.
- Restarting host agents: runs 9ed915ff and 65e7d9e9, 38/38 each.
- #5247's end-to-end suite: d38f4f66, 34/34.
- Structured launches and containerized sessions: 39a00ab3, 20 passed.
- Unit tests:
  - supervisor and protocol direct-agent tests: 27fd614b, 95/95;
  - supervisor launch and direct-agent tests: f8bb6958, 172/172;
  - agent-kind and drift units: 11d2ab5c, 218/218;
  - protocol, helm and desktop app: 033366e5, 727 passed;
  - desktop app: 1e0d1afd, 1523/1523.
- The checkpoint fixture test: 317096ce with the desktop app in the build and c3b423b4 without it, 8/8 each.

**Earlier failures, all fixed:**

- a2753677 (94/95) and dbfdeaed (299/300): the checkpoint key-order failure described above.
- e503fa6d: a drift unit test failed; it was fixed and re-run as 75f82cc8, which passed.

**Skipped:**

- Supervisor end-to-end tests after the rebase: main's change delivers credential files and leaves the spawn path's
  readers alone, and the direct-agent spawn code merged without conflicts; the unit tests above cover both sides.
- Supervisor end-to-end tests in the last rounds before the rebase: the YOLO shield change is in how the supervisor
  restores a session after a restart, which the unit tests drive directly; the other changes were comments and test
  assertions.
- Full workspace runs: no change the targeted runs above do not cover.

### Review gate

- **Protocol permanence (#5245).** GPT 6.2 Sol and Opus 5.5, both at high effort, reviewed the agent host's protocol
  until neither had a finding above low.
- **Per-PR reviews.** Every PR passed an Opus 5.5 high-effort review gate, and every PR that edits a spec passed the
  spec-compliance review.
- **Whole-stack spec-compliance review, twice.** First at the old base, in four shards. Every finding it tagged "fix in
  this work" was fixed in the PR it concerned:
  - a launch-refusal sentence that went beyond its approval was dropped;
  - summary pointers were added where details carried exceptions;
  - modules now declare the dependencies and parts they use;
  - the YOLO shield's restart behavior was fixed (see above);
  - a few comments and history lines were corrected.

  Follow-up rounds reviewed those fixes: two spec-compliance reviews of just the changes (split three ways, then two)
  and Opus 5.5 high-effort gates. Their findings were wording and citations, all fixed.

  Then again after the rebase, over the whole stack, in four shards. Three shards were clean. The shard that also checks
  the whole found two things to fix: the supervisor's direct-agent module did not declare that it can affect the
  saved-credentials promises (its spawn decides what reaches the agent), and one history entry was out of date order.
  Both were fixed and checked by an Opus 5.5 gate. That review also confirmed that the rebase kept both sides of every
  merged rule and manifest, and that these sessions follow the new credential rules.
- **Landing rounds.** The fifth answer's edits got a whole-stack spec-compliance review in four shards and an Opus 5.5
  high-effort gate. They found the problems with failed Antigravity (ACP) sessions described above: the app could not
  end them, and a Stop during startup showed Error. The next round's fixes got a three-shard spec-compliance review and
  a gate, which found that the startup check missed a report carrying the agent's error output, and that the agent CLI
  and uninstall still read failed sessions as ended. Those fixes got an Opus 5.5 gate that also checked the rules they
  touch. It found that uninstall's refusal told you to stop a failed session, which does not clear it, plus a rule
  summary that overstated when a Stop shows Exited, an accepted gap not marked as one, and a test that missed one
  branch; all fixed. A last Opus 5.5 gate on those fixes found that Restart or Replace does not reliably clear the
  uninstall block either, so the refusal and docs now point to Delete, the helm's uninstall rule (R-K8PV2) records the
  block as an accepted gap, and the changelog entry carries it as a caveat. A final Opus 5.5 gate found nothing above
  low: the gap's wording was too strong, the refusal should name the sessions it means, and a test could not tell a
  terminal agent's Error apart; all fixed as it proposed. I did not run another gate on those last edits, since each was
  the reviewer's own wording or test.
- **Nothing blocks landing.** No finding needed the maintainer beyond the five blocks already answered. The rule wording
  gaps and the testing question are listed above for you, with the other record-only findings.

### Landing

#### What landed with it

This was the only plan in the round. Since the stack was based, main gained only plan bookkeeping and the TODO.md entry
recording the fifth answer, so nothing on main could interact with it, and no protocol or schema version needed
renumbering. The stack applied without conflicts.

This was the plan's second landing. At the first (round 419) the monitor stopped before merging anything and blocked the
plan on what Error means for an Antigravity (ACP) session; that fifth answer is in the plan's Decisions and in TODO.md's
"Plan decisions to revisit". The report's "Since the last review" section describes what changed after it correctly.

#### Review

I read every change since the round 419 landing against that answer. The approved wording of R-NDD3T and R-158VX is in
both product rules word for word, with its history entry, and all five fixes the answer listed are made: the Antigravity
(ACP) launch rule (R-TW6AZ), the launch rule on the agent host's pipes (R-HRGEV), the two Paste via File Upload
comments, the test-driving script's launch choices, and the agent listing end-to-end test. The new behavior since then
works as the report says: a failed Antigravity (ACP) session's agent may still run, so the desktop app's Stop, Delete
and Replace ask first and say so, the agent command line's Delete wants `--stop-if-running` for it, uninstall counts it,
and a Stop while such a session is still starting shows Exited, not Error.

Four spec-compliance reviewers, one per part of the routed rules, checked the whole stack. One part was clean. The
others found nothing that leaves behavior broken, loses data or weakens security, but two findings need you and two are
wording or routing fixes:

- **Stop on a failed Antigravity (ACP) row.** Because such an agent may still run, the row sends no "refuse if the agent
  is running" guard; sending it is what kept these sessions from being stopped or deleted at all. The session list's
  module rule (R-5939G) calls that an accepted gap of the product rule R-9BG71, which a module rule cannot accept. The
  reviewers split on whether R-9BG71 needs a sentence approving it or already holds, since such a row does not show an
  ended agent. The exposure is the same draw-to-click race a row in Unknown status already has.
- **Uninstall and a stopped, failed Antigravity (ACP) session.** Such a session keeps blocking a host's Uninstall after
  you stop it, until you delete it, because the session list cannot show that its agent exited. Uninstall's refusal
  names it and says to delete it, and the Manage hosts page and the release note say so. Only the provisioning module
  rule (R-K8PV2) records this; the product rule R-SJSYW does not mention it.
- `crates/farhelm-proto` should declare the destructive consent and hosts provisioning parts, since its new "agent known
  ended" answer decides both; and R-5939G's wording needs fixing whichever way the first point goes.

Per your instruction for this plan (2026-12-10: send it back only for something fundamental and record spec-compliance
points that can wait as follow-ups), none of these blocked the landing. All three are in TODO.md's "Plan follow-ups".
This makes the report's last line, that no finding needed you beyond the five answered blocks, no longer true.

The reviews' other notes are record only, most carried over from round 419. One is new: R-K8PV2 and a code comment say a
Replace clears the uninstall block "once stopped", while a Replace deletes the source session and so clears it at once.
The uninstall follow-up includes it.

#### Possible follow-ups

The report's follow-ups stand, plus the three TODO entries above.

#### Checks

The landing at round 419 ran the code checks on the stack as it was before the fifth answer. This landing ran again
every check that the changes since then could affect, on the stack rebased onto current main. That rebase changed
nothing: main had gained only plan bookkeeping. Main after the merges is the tested tree plus plan bookkeeping.

Run now, on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine:

- the whole Rust workspace through the recorder (`cargo nextest run --workspace --exclude farhelm-desktop`), which
  includes the whole `farhelm` end-to-end suite and the fixed agent listing test: run
  15fbc6f2-5b09-415f-b290-77b72c0c0013, 9644 passed. 167 were not run (ignored or filtered out). One test that ran
  skipped its zsh check (`the_protocol_survives_a_login_zsh`, no zsh on the worker), which is missing coverage of that
  case, not a pass;
- the workspace doctests (`cargo test --locked --doc --workspace --exclude farhelm-desktop`): run
  0337b1a4-a6ea-49e3-8d8c-54bcdbbdd367, passed;
- the GPUI app's end-to-end smoke (`scripts/gui-e2e-smoke.py`, which covers Stop, Delete and Replace from the session
  list): run f1f5b41a-c65e-4b8f-b45c-138ec0868e79, 49 steps passed, one skipped on Linux as always (paste);
- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`: only the unused `save_ntfy_config` warning in the
  helm that main already has;
- the docs website build (`bun install --frozen-lockfile`, then `bun run build` in `website/`): passed, all internal
  links valid, among them the new links to the Antigravity (ACP) sections.

Run now, locally:

- `python3 -B scripts/spec-for check`: 0 errors;
- `dprint check` on every Markdown, MDX, JSON and TOML file the stack changes: passed;
- `python3 releasing/check-changelog.py format`: passed;
- `python3 -B scripts/test-gui-agent.py` (the test-driving script's launch choices, which the fifth answer fixed):
  passed;
- `cargo fmt --all -- --check` and the test-sleep check (`python -B scripts/check-test-sleeps.py`): passed.

Reused from the round 419 landing, on a tree whose differences touch none of what they cover (no manifest, `Cargo.lock`,
desktop app crate or app startup changed since):

- `cargo clippy -p farhelm-desktop --all-targets`, with and without `--features agent`, on the test worker: only main's
  warning;
- the desktop app's own tests (`cargo nextest run -p farhelm-desktop`) and the Linux app lifecycle suite
  (`scripts/gui-lifecycle.py`), on the test worker: passed;
- the dependency policy (`cargo-deny --locked check licenses sources`), the gated dependency notices check and the crate
  layering check: passed.

Skipped: the GPUI screenshot goldens, since no drawing code changed since the executor's run 8d78bf39 (only confirmation
wording on rows of failed Antigravity (ACP) sessions, which no golden shows).
