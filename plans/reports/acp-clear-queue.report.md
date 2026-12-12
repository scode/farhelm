# Discard queued prompts with Farhelm's /clear

## What this was about

In an experimental Antigravity (ACP) session, one prompt waiting on the host could prevent a new conversation from
starting. A prompt waiting in the app could reach the new conversation without its context if a turn ended just as you
sent `/clear`.

## Things you should know

**Farhelm's `/clear` discards waiting prompts without confirmation, even if the conversation stays open.** The menu
warns about the loss. The app discards its queue when it sends the command. The host discards what it still holds when
it processes the command on a ready agent. The notices count prompts and attached files. Uploaded files remain on the
host and attachment chips in the editor stay there. If the app can't send the command during startup or reconnect, your
draft and queues stay put.

Only an idle agent can start a new conversation. A running turn, an unanswered question, a pending settings change or
another clear prevents that. The command leaves the turn and question alone. Later prompts go in order to whichever
conversation remains. Sending the command counts as activity even if the conversation stays open.

A prompt marked `sending…` may already be beyond recall. If the connection drops before the host processes the command,
its queue can still run. Recovery from an older checkpoint can bring discarded prompts back. When the app can't account
for a prompt that was on its way when you sent `/clear`, it names the prompt and leaves it out of your draft. **Check
the queue before trying again.** Another `/clear` can discard newer prompts too.

An agent's own `/clear` still goes to the agent as a prompt. If the selected command disappears, Enter won't substitute
Farhelm's destructive command. The helm and supervisor now use protocol 100 so an older peer can't silently apply the
old behavior. The agent host and saved queue formats are unchanged.

## Open questions and possible follow-ups

The separate proposal to move queue ownership to the helm remains open. This change keeps the two queues and their
separate points of failure.

After a window resize brings a hidden command back, the warning that it disappeared can linger until the next redraw.
Enter uses the selection shown in the last drawn frame.

## PRs

- [#5298](https://github.com/scode/farhelm/pull/5298/changes) discards queued ACP prompts on Farhelm's `/clear`.

## Checks run, reused and skipped

- `cargo nextest run -p farhelm-supervisor -p farhelm-gui --lib -E 'test(direct_agent::) | test(direct_stream::)'`
  passed 252 tests at `f83d08c2` (`73e4056d-b432-42c9-a234-4aeb075e471a`) and 254 at `e46edbfd`
  (`c139592a-9ef2-48c2-8df4-4e1d7fb7cbf2`). The second run covers busy and idle clears, later prompts, attachments,
  viewer refresh, recovery before and after saving the discard and both checkpoint formats.
  `cargo clippy -p farhelm-proto -p farhelm-supervisor -p farhelm-gui --all-targets -- -D warnings` passed at both
  revisions. I reused the second run for the unchanged supervisor and protocol code.
- Only the desktop menu and its tests and rules changed after that.
  `cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent::)'` passed 146 tests at `ddf90781`
  (`c67fb633-e6a7-4414-b2bd-622fb2ac0fc6`), including withdrawal of a longer command such as `/clearer` over a draft of
  `/clear`, and warning removal after a resize. `cargo clippy -p farhelm-gui --all-targets -- -D warnings` passed there
  too.
- `cargo nextest run -p farhelm-proto -p farhelm-helm --lib -E 'test(direct_agent::) | test(protocol_version_is_pinned) | test(handshake_) | test(attention::)'`
  passed 34 tests (`bd6e5136-9315-43a1-a933-9682ba1d3959`). I reused this run on `10f99089` with the protocol patch.
  Later edits in these crates were comments only.
- `cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/) | test(a_peer_one_protocol_version_behind_is_refused_before_it_can_attach)'`
  exercised 19 cases, including a fresh conversation with a fake agent and refusal of a peer one version behind
  (`48d25751-4398-4bc0-a0a5-a1fae6064cf8`). The login zsh test returned early because zsh was unavailable. The test
  binary was built on `f83d08c2`. Fixture setup overlapped the next revision. The fixture sources, normal conversation
  opening and greeting were unchanged. The targeted tests above cover the revised warning during recovery.
- `cargo fmt --all -- --check`, `python -B scripts/check-test-sleeps.py`, `dprint check` on changed Markdown,
  `git diff --check`, `python3 -B scripts/spec-for check` and `python3 releasing/check-changelog.py format` passed.
  `cd website && bun install --frozen-lockfile && bun run build` passed for the edits to _Work in a session_ and _Read
  the session list_. I repeated the site build and the changelog format check on `ddf90781`.
- At `3d84b87b` I repeated the Markdown, diff, spec and changelog checks and rebuilt the site. All 41 pages built with
  valid internal links. I reused the Rust tests and lints above and the formatting and test sleep checks from
  `ddf90781`. The rebase changed only the context around the removed TODO. I compared the rest of the patch byte for
  byte and checked the changes on main for interactions.
- I ran the tests on Linux with fake agents. The plan excludes live vendor turns. The screenshot catalog has no ACP
  scene, and the general desktop smoke test exercises terminal input. The focused desktop tests exercise the actual
  command menu, keyboard focus and warnings in short windows.

## Review gate

The independent Opus 5.5 high review and both the PR and whole-stack spec reviews passed at `ddf90781`. Review caught
two cases where the app could mislead you. A selected command could disappear and leave Enter to send a partial draft
with its attachments. A conversation switch during recovery could erase the warning that discarded prompts might still
run. Both have regression tests.

Main gained OpenCode's standalone launch and a correction to Claude's status detection, along with docs and spec
updates. Neither changes ACP delivery, how the first prompt reaches the agent, or the protocol version. I kept both
plans' TODO removals when resolving the adjacent deletion in this PR.

Both reviewers repeated the whole-stack check at `3d84b87b` and passed it. Three earlier omissions in spec summaries are
already in the review queue. Two concern stopping hosts and one concerns the minimum number of options in a permission
request. None affects this change.

### Landing

#### What landed with it

This plan landed second in a round of three. Before it landed the plan retiring Cursor for new sessions
(`remove-cursor`, #5297). After it, in the same round, lands the plan that lets Escape and Ctrl+C interrupt an
Antigravity (ACP) turn right after a prompt is sent (`acp-early-cancel`, #5299), which is stacked on this one. Apart
from the Cursor plan, main gained only plan bookkeeping and one TODO entry since this plan's PR was last rebased by its
executor. The Cursor plan touches no direct-agent code or rule this plan relies on. The two share TODO.md, the spec
history file and the session-list docs page, in separate entries and paragraphs, and the rebase keeps both. This plan's
wire protocol bump (to 100) stands, since nothing else in the round or on main bumped it.

The early-interrupt plan meets this one in the desktop's send and interrupt handling and in the supervisor's Antigravity
driver. An independent cross-plan review went through the combinations and found none that breaks either plan's rules:

- An Escape or Ctrl+C that the early-interrupt plan holds back while the agent is still starting cannot meet a `/clear`
  from the same window, because `/clear` needs a ready agent.
- A `/clear` from another window that discards prompts makes every window reload the session, and that reload drops a
  held Escape or Ctrl+C, as the interrupt rules require.
- If a `/clear` discards the prompt an early Escape or Ctrl+C was aimed at, the key finds no turn and does nothing.

#### Fixes made at landing

Rule wording and spec history only, from the spec-compliance review. Nothing changes what Farhelm does:

- The product rule for the slash-command menu (R-QHC43) now says in its summary that `/clear`'s menu row warns about the
  discard, and that the app and the host each report how many prompts and attachment references they discarded. Those
  duties were in the approved detail only. The meaning is unchanged, so this needed no new approval; the spec history
  records it.
- The supervisor rule for conversation clears (R-BWGME) said in its summary that "later prompts wait for the
  conversation the clear leaves", broader than its detail. It now says prompts sent while a fresh conversation opens
  wait for the one the clear leaves. This narrows the summary to what the detail already said, so it got no history
  entry.

#### Review

Two spec-compliance reviewers each checked the change against half of the rules it touches, and a reviewer re-checked
both fixes after they were made. The edits to the two product rules, the one for the prompt queue (R-ATSYP) and the one
for the slash-command menu (R-QHC43), match the wording you approved. Two desktop rule edits the plan did not list were
judged on their merits and accepted:

- The summary of the rule for Enter in the prompt editor (R-P8XKC) now says that, with the menu open, Enter runs the
  highlighted command, or, when the highlighted entry is hidden or nothing is highlighted, follows the next rule. Its
  detail already said so.
- The rule for the slash-command menu's picks (R-51AQN) makes Enter refuse rather than guess when the highlighted entry
  has disappeared (the agent withdrew it, or the window is too short to show it). Enter never runs Farhelm's `/clear` in
  place of a different pick, for example `/clear` typed with the agent's own `/clearer` highlighted, and never sends a
  partly typed `/cl` meant for the agent's own command. The draft, its attachments and the queue stay as they are, so
  nothing is discarded.

For the record:

- The attention rules say that clearing the conversation counts as attention to the session. The helm counts any
  `/clear` the user sends, including one that only discards waiting prompts, and the session-list docs page now says so.
  The plan's own rules settle that reading.
- The desktop's direct-agent tests borrow two helpers from the launcher's and the session list's tests, but that
  module's spec manifest does not list those modules as dependencies. Some of those uses were already on main; this plan
  added more. The early-interrupt plan adds the two dependencies.

#### Possible follow-ups

The report's open questions stand: moving queue ownership to the helm, and a warning that can linger after a resize
until the next redraw. A later wording pass over the attention rules could say "sending Farhelm's `/clear`" instead of
"clearing the conversation".

#### Checks

The round's three plans were checked together at `7dd82ff8`, the tip of the stack that holds all three, before the fixes
made at landing. Those fixes differ by plan. The Cursor plan's fixes change only rule text, a code comment and spec
history. The `/clear` plan's fixes change only rule text and spec history. The early-interrupt plan's fixes change rule
text and a doc comment, and add one supervisor test. The checks listed below as run at the final tip (`6a53e9fd`, the
stack with every landing fix) cover them; no other check needed repeating.

Run on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine, at the stack's tip before the landing fixes:

- the Rust workspace tests except the desktop app crate, through the recorder
  (`cargo nextest run --workspace --exclude farhelm-desktop`): run 66e94a39-2587-4bcb-8a59-e153e9d183b9, 9849 passed;
  nextest skipped 162 more without running them, the repository's ignored and opt-in tests. The one runtime skip is the
  login-zsh protocol test, since the worker has no zsh. A first attempt (run 3de08a61-af44-459f-9271-6cfc3418e44e) never
  reached a test: the worker's compiler was killed while building the desktop GUI crate's tests, most likely for lack of
  memory. The rerun built the test binaries first with two parallel jobs, then ran the same selection;
- the desktop app's end-to-end smoke (`scripts/gui-e2e-smoke.py`, through the recorder): run
  56feba35-6049-402d-ae99-cbf9f8200114, 48 steps passed and the clipboard paste step skipped, as it always does on
  headless Linux;
- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`, run with warnings not treated as errors because
  main already carries one warning, an unused notification settings method in the helm: passed, with that warning and no
  other.

Run on the worker at the final tip, for the early-interrupt plan's added test: the supervisor's direct-agent unit tests,
through the recorder (`cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/)'`): run
04cfd228-99a7-4dfc-a632-e36377387b4a, 110 passed, the new test among them; and
`cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`: passed.

Run locally: the desktop app's screenshot goldens (`python3 scripts/check-gui-goldens.py`, through the recorder), at the
tip before the landing fixes, which change no drawing code: run cc52578d-708f-4fc4-bcb9-999986819f63, passed; and the
docs website build (`bun run build`), which the fixes do not touch: passed. At the final tip:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on every Markdown, MDX,
JSON and TOML file the round touches, `python3 releasing/check-changelog.py format`, the test-sleep check
(`python -B scripts/check-test-sleeps.py`), and the self-tests of the launch-program harness, the drift runner and the
screenshot batch (`scripts/test-gui-agent.py`, `scripts/test-run-harness-drift.py`,
`scripts/test-gui-screenshot-batch.py`), since Cursor's removal touches what they list: passed.
`python3 scripts/check-agents-md.py` reports 0 errors and one warning, a stale heading citation in the triage archive
that main already has; the errors main had before this round, stale citations, are fixed by the Cursor plan.

Reused: the runs before the landing fixes, listed above, at the final tip. The fixes change no code those runs
exercised, apart from the one supervisor test, which ran again at the final tip. The plans' own reports list their
earlier runs; the round's runs above repeat or supersede them, except the Cursor plan's Linux app lifecycle run, which
this round did not repeat.

Skipped: the desktop app crate's tests and lints, since no plan changes that crate; the Linux app lifecycle run, since
the Cursor plan's report already covers its restart behavior there, the rebase changed nothing on that path, and neither
ACP plan touches the app's startup; and every live agent run, since live runs spend vendor turns and are opt-in.
