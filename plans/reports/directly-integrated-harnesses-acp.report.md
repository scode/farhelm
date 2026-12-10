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
  list, Settings, Start a session, Stop, restart, and resume, and Work in a session. The website's manifest maps the new
  directly integrated agents part to them.

Four blocks came up during execution, and the landing monitor answered each on your behalf (the plan's Decisions,
2026-12-10):

- **Restart's "why unavailable" text** (R-1DHJ0, R-C34JG). The old text promised that Restart would become available as
  soon as the session started, which is false when the agent cannot continue conversations. The reason the desktop app
  shows and the restart offer the `farhelm` command gives agents now say Farhelm has no conversation it can resume for
  the session and point to Restart with… (the app's reason also keeps the feedback invitation). When the supervisor
  already knows the agent cannot continue the conversation, it refuses the Restart and names the conversation the
  session kept.
- **Text size.** The transcript and prompt editor follow the terminal text size. A new rule in the directly integrated
  agents' part states this, and R-7V91N and R-WQ1JJ point to it.
- **Two rules from the third block.** A custom agent saved under a word that later becomes a built-in type keeps working
  except under `--agent`, stated in R-8TTK1 with pointers from R-4R0NA, R-WF3TF and R-ZZXEG. Focus "home" in these
  sessions is the agent's surface, stated in R-S0XCJ's summary.
- **When the blocked mark clears** (R-KAMR0). In these sessions, sending the agent a prompt, answering its permission
  question or cancelling its turn clears the blocked mark, the way typing in a terminal does; changing its mode or model
  does not. You approved that behavior at planning; the answer put it into the product rule's wording. No code changed.

The last rounds applied that fourth answer, re-ran the whole-stack spec-compliance review, and rebased the stack onto
the ssh-host-credentials plan, which landed meanwhile.

### Things you should know

- **The installed `agy` can resume conversations.** Version 1.5.27 advertises both protocol ways of continuing a
  conversation (resume and load), so Restart works with it. This was checked with the protocol's start-up handshake
  only, with no model turn. That handshake does not show the agent's modes, though. Whether `agy` offers the mode that
  Guarded needs is unverified; see the next item.
- **A Guarded launch that cannot be guarded fails.** If the agent offers no auto-approval mode to switch off, or refuses
  the switch, the launch fails instead of running unguarded. If real `agy` turns out to offer no modes, every
  default-mode launch of this agent fails until that is fixed.
- **Restart never starts a new conversation in place of the old one.** If the agent cannot continue the kept
  conversation, Restart fails and the session keeps it. The error names its ID, and Restart with… on another launch can
  continue it. A named start (`--conversation <ID>`) that cannot continue fails the same way. The plan's outline first
  had it open a new conversation with a warning; the product rules on Restart do not allow that, so the stack follows
  the rules.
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
- **A golden test is now immune to key order.** The test that pins the supervisor's saved delivery intents compares them
  as decoded JSON, not as text. A workspace build that includes the desktop app changes JSON key order, and the standard
  workspace test run would otherwise have failed on it.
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
  - Check whether the installed `agy` offers the asking mode Guarded needs (a mode in which the agent asks before it
    acts): one real Antigravity (ACP) launch in the default mode settles it. Recommended first, since a missing mode
    means every default launch fails (see above). The check run here used only the start-up handshake, which does not
    report modes; an agent reports them when a session opens.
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
  - The desktop app asks for Restart consent only while the agent is working.
  - The recovery card points to Restart with… in the Restart menu rather than offering it on the card.
- **Terminal host spec:** the terminal host's own spec does not yet mark the message-kind ranges the agent host uses as
  reserved. Both permanence reviewers suggested it. The terminal host's spec changes only under its own change policy,
  so this plan left it alone.
- **Checkout preparation for a managed checkout:** it turns off Git's terminal prompts but leaves graphical askpass
  helpers to the user's setup. Background Git turns those off.
- **Desktop app:**
  - The vendored UI framework ignores a file dropped right after a key press until the pointer moves. This affects
    terminals too. Fixing it needs a change to the vendored code with its patch file.
  - A refused prompt could clear its "sending…" right away, but that needs the protocol to name the refused prompt.
- **Wording and test cleanups:**
  - Code comments still say "superseded agent hosts" where the specs say "agent terminal host".
  - One protocol type's doc cites an Antigravity-specific rule.
  - Named-start tests cannot tell "a prompt was given" from "which failure path ran".
- **Spec items recorded, not fixed:**
  - R-A70GF says a refused prompt "comes back only as a warning", but past a backlog of refusals the warning is dropped.
  - R-AVXBQ's summary pointer could be clearer.
  - No test pins a thought that starts folded (R-F20D9), or a burst of refusals larger than the backlog.
  - The post-clone setting could also be pinned end to end.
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
  - One history entry of this plan calls R-0T985's edit maintainer-approved; it was an ordinary rewording that kept the
    meaning.
- **Open question: how much testing the agent host needs.** Its internal spec records an open question (R-1JM4B): should
  the agent host get the coverage bar and mutation testing the terminal host has? The terminal host must stay compatible
  with every running copy, and the agent host has the same constraint. The options are the terminal host's full bar
  (most protection, and its CI cost), a bar for the protocol code only, or leaving it at the golden protocol fixtures
  and unit tests it has now. I recommend the protocol-only bar: a wire mistake there is what would strand running
  sessions across an update. Nothing in this work depends on the answer.
- **Missing direct-agent tests.** Paste into the prompt editor, Paste via file upload making an attachment chip, the
  Edit menu item and the refusal while disconnected have no tests of their own (the terminal halves do).

### The PRs

- #5245 — feat: add the agent host for directly integrated agents
- #5246 — feat: add the antigravity acp agent type to the protocol, helm and cli
- #5247 — feat: run antigravity acp sessions in an agent host
- #5248 — feat: add the direct-agent session view to the desktop app
- #5249 — docs: document antigravity acp sessions

### Checks

**Run after the final rebase** onto main with the ssh-host-credentials plan (it moved this stack's protocol bump to 97
and merged manifests, history files and the Settings golden list; the code itself merged without conflicts):

- `cargo nextest run` on the protocol crate's unit tests, the supervisor's service, launch and direct-agent unit tests,
  and the helm's client, credentials and checkout-config unit tests: run 3b92cba5, 1442/1442 passed.
- GPUI golden scenes (`scripts/check-gui-goldens.py`): run 8d78bf39, no differences. Both plans changed scenes, so this
  confirms the merged list matches what the tip draws.
- `cargo clippy --all-targets` on the protocol, helm, helm client, supervisor, agent host, `farhelm` and desktop app
  crates: no warnings from this stack. The one warning, unused code in the helm's ntfy settings, is on main too.
- Website build (`bun install --frozen-lockfile`, `bun run build`), re-run after the rebase: 41 pages built, all
  internal links valid.
- `scripts/spec-for check` at the tip: 0 errors.
- dprint on the changed spec and Markdown files, and `releasing/check-changelog.py format`: clean.

**Run in the rounds before the rebase:**

- The direct-agent test selection (`cargo nextest run -p farhelm-supervisor --lib`, `direct_agent::` and
  `direct_agents::`), with the YOLO latch test: runs b89a6698 and, after its assertions were extended, 81c21f0c, each
  82/82 passed.
- The checkout preparation test (`launch::tests::git_preparation_prompts_only_when_the_launch_has_a_terminal`): runs
  ae7513b7 and ea49ca71, each 1/1 passed.
- `cargo fmt`, dprint and the test-sleep checker (310 delays, none without a reason) at each round.

**Reused from earlier rounds**, still covering the code as delivered. Since those runs, the code changes were the YOLO
latch fix and its test (covered above), comments, spec text and one test, plus the rebase, whose code merged cleanly and
is covered by the post-rebase runs above.

- Fake-ACP end-to-end suite for these sessions: run 1551f9f0, 16/16, and earlier run 1586dbbf, 15/15. In both, the zsh
  case returned early because the machine has no zsh, so it was not exercised.
- Restarting host agents: runs 9ed915ff and 65e7d9e9, 38/38 each.
- PR 3's end-to-end suite: d38f4f66, 34/34.
- Structured launches and containerized sessions: 39a00ab3, 20 passed.
- Unit tests:
  - supervisor and protocol direct-agent tests: 27fd614b, 95/95;
  - supervisor launch and direct-agent tests: f8bb6958, 172/172;
  - agent-kind and drift units: 11d2ab5c, 218/218;
  - protocol, helm and desktop app: 033366e5, 727 passed;
  - desktop app: 1e0d1afd, 1523/1523.
- The golden checkpoint test: 317096ce with the desktop app in the build and c3b423b4 without it, 8/8 each.

**Earlier failures, all fixed:**

- a2753677 (94/95) and dbfdeaed (299/300): the golden checkpoint key-order failure described above.
- e503fa6d: a drift unit test failed; it was fixed and re-run as 75f82cc8, which passed.

**Skipped:**

- Supervisor end-to-end tests after the rebase: main's change delivers credential files and leaves the spawn path's
  readers alone, and the direct-agent spawn code merged without conflicts; the unit tests above cover both sides.
- Supervisor end-to-end tests in the last rounds before the rebase: the latch change is in the driver's restore logic,
  which the unit tests drive directly; the other changes were comments and test assertions.
- Full workspace runs: no change the targeted runs above do not cover.

### Review gate

- **Protocol permanence (PR 1).** GPT 6.2 Sol and Opus 5.5, both at high effort, reviewed the agent host's protocol
  until neither had an open finding.
- **Per-PR reviews.** Every PR passed an Opus 5.5 high-effort review gate, and every PR that edits a spec passed the
  spec-compliance review.
- **Whole-stack spec-compliance review, twice.** First at the old base, in four shards. Every finding it tagged "fix in
  this work" was fixed in its own PR:
  - a launch-refusal sentence that went beyond its approval was dropped;
  - summary pointers were added where details carried exceptions;
  - modules now declare the dependencies and parts they use;
  - the YOLO shield's restart behavior was fixed (see above);
  - a few comments and history lines were corrected.

  Follow-up rounds reviewed those fixes: two delta spec-compliance reviews (three shards, then two) and Opus 5.5
  high-effort gates. Their findings were wording and citations, all fixed.

  Then again after the rebase, over the whole stack, in four shards. Three shards were clean. The lead found two things
  to fix: the supervisor's direct-agent module did not declare that it can affect the saved-credentials promises (its
  spawn decides what reaches the agent), and one history entry was out of date order. Both were fixed and checked by an
  Opus 5.5 gate. That review also confirmed that the rebase kept both sides of every merged rule and manifest, and that
  these sessions follow the new credential rules.
- **Nothing blocks landing.** No finding needed the maintainer beyond the four blocks already answered. The rule wording
  gaps and the testing question are listed above for you, with the other record-only findings.
