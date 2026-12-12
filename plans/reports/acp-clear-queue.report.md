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
