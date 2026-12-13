### What this was about

A direct agent (today only Antigravity, over ACP) asks permission before it runs a command or edits a file, and the
desktop shows the question in a bar under the editor with Deny, Allow once and Allow always. The trailing review found
nine ways the answer could approve something other than what the user saw, or something the user never saw at all. You
decided to fix all nine in triage. Each one is its own PR:

- Two commands with the same agent-side ID could swap details. An agent may reuse a tool-call ID once the call ends, and
  a restarted agent may number its calls the way the earlier run did. Because the supervisor used that ID as the call's
  identity, a later call could pick up an earlier call's drawer, fold state and question details.
- The question could show a cut-off diff or command, leave out paths, or show an earlier version of the change. The
  details came from the transcript, which is cut to size and can be trimmed away on reconnect.
- With a request waiting, pressing Enter to send an attached file with no text answered the request with the highlighted
  choice, which is Allow once by default. A shortcut letter could answer it too.
- A key still held from filtering the /model menu could answer on its next auto-repeat after a click emptied the editor.
  A held "a" picked Allow always.
- After a recovery, the supervisor could re-send a request under an ID the bar had already shown, with its answers
  reordered or a different request in its place. The bar kept the old shortcuts and an already-expired 400 ms safety
  delay, so a rejection key could approve.
- The question and the drawer showed only a command's first line, so the later lines of a multi-line command were never
  on screen before Allow.
- Long output could trim the transcript rows the question read its details from while the question was still waiting.
- After a supervisor restart, a large tool event could vanish or revert to an earlier version. A request saved by an
  older build offered only refusals and said nothing about why.
- When Restart continued a conversation by replaying it, a call the earlier run was stopped in the middle of stayed
  "running" in the new run. A new request that reused its ID then showed the old run's command.

All nine are fixed as specified. Every request now carries its own exact action, shown whole. The keys and clicks act
only on the request exactly as it is on screen, and only on a fresh press. When the action cannot be shown whole, the
request is turned down with a warning instead of shown in part.

### Things you should know

- Some requests can now only be refused, or are cancelled outright with a warning in the transcript. This happens when
  the action is too large to hold whole, when it holds content Farhelm cannot show, or when it is about a call the
  supervisor kept no details for. A call left running across an update is the usual case of the last one. A request
  saved by a build from before this work also falls here after an update: it stays visible but offers only refusals, and
  it now says why once. Before this work these requests were approvable with partial details.
- The supervisor's saved state for a direct agent moves to a new checkpoint format (format 3). Formats 1 and 2 are still
  read, so an update mid-turn keeps working. This collides with the queued direct-agent-runtime-stability plan, which
  also assumes format 3 is free and also asks the restore to validate tool-call IDs. That validation is done here.
  Whichever of the two plans lands second has to take the next format number and drop the duplicate validation step (see
  the follow-ups).
- Linux input-method users get a change of behavior. A plain letter committed by an input method (IBus, fcitx5) carries
  no native key identity, so the desktop cannot tell a fresh press from a repeat. Such a letter now types into the
  editor instead of answering. Those users answer with Alt+digit, the arrows plus Enter, or a click. Your approved
  wording in the direct-agents spec says both "single keys answer only while the editor is empty" and "holding a key
  never selects an answer"; where the two cannot both hold, I chose the second. I have not verified this on a real IBus
  or fcitx5 desktop, and the key hint still lists y/a/n to those users. Plain keys sent through the GUI automation
  bridge cannot answer either.
- For every user, holding an arrow key no longer walks the highlighted answer, since the next Enter would send whatever
  the repeat landed on.
- An attachment that is still uploading does not count as a draft, so Enter and the shortcut letters still answer while
  a file is uploading. Only finished attachments count, as the attachments spec defines the draft. Escape and Ctrl+C
  also still treat an editor holding only attachment chips as empty.
- When an answer ID is shared by two waiting requests, or by two choices of one request, the supervisor takes the first
  match. The bar therefore makes such a choice do nothing, but it still looks clickable.
- A request asked while a conversation is being replayed (Restart or a named start of an Antigravity conversation that
  cannot simply be resumed) is turned down with a warning. Before the replay starts, any request still held from a
  resume attempt that failed is withdrawn, also with a warning. In both cases there is no way to tell the request apart
  from one about a replayed call. A checkpoint an older build wrote in the middle of a replay keeps its waiting request
  after an update, but that request has no saved action, so it can only be refused.
- Large tool events are now fitted to their size bound as a whole, including their paths. When a call's output has more
  than 64 sections, the drawer ends with a marker such as "… [12 paths and 3 parts not shown]". Two other kinds of event
  are still not fitted: the session description and the agent's plan can still pass the bound, and after a supervisor
  restart they become the "unreadable" notice. I left them to direct-agent-runtime-stability, which owns that area; its
  plan already includes fitting both.
- I accepted one gap from the first PR rather than fix it; this was my call, not an earlier decision of yours. A fold
  choice (a drawer you collapsed or expanded) can reset, or carry to another call. That takes the agent host dropping
  buffered output because more arrived than it keeps while nobody was attached, and then the supervisor stopping twice
  within about two seconds of picking the run back up. Approvals are not affected: within any one transcript the IDs
  stay unique, and the question always names a call of the current run.
- `main` is at wire protocol 105, which has not shipped. This stack makes no protocol bump. The second PR does add a
  protocol rule under 105: both ends must shorten a long diff the same way, dropping only unchanged lines the viewer
  would not draw. If 105 has shipped by the time this lands, the landing's rebase moves that entry to the next version.
- The changelog entry is an amendment of the unreleased Antigravity (ACP) fragment, since the whole ask bar has shipped
  only in release candidates.

### Open questions and possible follow-ups

- If direct-agent-runtime-stability has not landed yet, record a decision on it to use the next checkpoint format after
  3 and to drop its tool-call ID validation step, which this work already does. I recommend doing so before it runs. If
  it landed first, this plan's landing rebase already had to do the renumbering.

- Should an attachment that is still uploading count as a draft? If it does, Enter during an upload would no longer
  answer the request (it would wait for the upload, or send once it finishes); if not, an Enter meant to send a file can
  still approve. I recommend counting it, since the user meant to send. It needs your call because the spec's definition
  of an empty editor is your approved wording.
- Is the input-method behavior what you want? The alternative, letting a committed letter answer when it is not a
  repeat, needs a way to tell the two apart that Wayland input methods do not give today. I recommend keeping the
  fail-closed behavior, and a follow-up to check it on a real IBus or fcitx5 desktop and to stop listing y/a/n in the
  hint there.
- Should the 400 ms safety delay restart when you return to a session's surface the desktop kept parked (a behavior
  `main` gained separately, not from this plan), when a dimming overlay lifts, or when the tab is shown again? Today a
  key pressed in the first 400 ms after any of those can answer a question that was on screen before you left.
  Restarting closes that window; leaving it keeps your approved rule that an unchanged redraw leaves the delay alone. I
  recommend restarting it, which needs your approval because it changes that rule.
- Antigravity can also describe a call in a second, unstructured field of its request (ACP's "raw input"). Farhelm does
  not show that field. If Antigravity ever puts a command only there and titles the request with a summary, the question
  would show the summary alone and could be approved. I do not know whether Antigravity does this. I recommend a
  follow-up to capture real Antigravity permission requests and check.
- The desktop draws a change that touches only whitespace as nothing, so such an edit can be approved without anything
  visible changing. This predates the plan. I recommend a TODO entry.
- A choice that does nothing because its ID is ambiguous still looks clickable. I recommend a small TODO entry to draw
  it disabled.
- Smaller items I recommend leaving unless they come up in use. When a request ends, the transcript keeps a record of it
  to name the answer chosen, and that record can drop choices with very long IDs without saying so; the live question is
  unaffected. When several older-build requests wait at once, they all get the same warning text. If the replay that
  follows a failed resume then also fails, the restored transcript lacks the withdrawal's warning, though nothing waits
  on that request any more. And the fold gap I accepted above would close only by numbering calls by their position in
  the agent's output, a larger redesign for a cosmetic effect; overrule me if you want it closed.

### The PRs

- [#5354](https://github.com/scode/farhelm/pull/5354/changes): each tool call gets its own identity, so calls with the
  same agent ID keep their own details and endings (outcome: carried tool identity).
- [#5367](https://github.com/scode/farhelm/pull/5367/changes): each request carries its whole action, and one that
  cannot be shown whole is cancelled with a warning (outcome: ask-bar truncation and update loss).
- [#5371](https://github.com/scode/farhelm/pull/5371/changes): an attachment-only prompt is sent instead of answering
  (outcome: attachment Enter approves the ask).
- [#5382](https://github.com/scode/farhelm/pull/5382/changes): only a fresh keypress answers (outcome: held key approves
  the ask).
- [#5387](https://github.com/scode/farhelm/pull/5387/changes): keys and clicks act only on the request as presented, and
  the delay restarts on any change (outcome: stale rendered ask).
- [#5395](https://github.com/scode/farhelm/pull/5395/changes): multi-line commands are shown whole in the drawer and the
  question (outcome: multi-line tool title truncated).
- [#5403](https://github.com/scode/farhelm/pull/5403/changes): the question keeps its details past transcript trims, and
  a resolution releases every copy (outcome: trim evicts the pending ask's tool).
- [#5418](https://github.com/scode/farhelm/pull/5418/changes): large tool events survive restarts as shown, and
  older-build requests say why they are refusal-only (outcome: checkpoint permission details).
- [#5426](https://github.com/scode/farhelm/pull/5426/changes): a replayed run's calls are forgotten after the replay
  (outcome: approval shows the previous run's details).

### Checks

Every runtime test run went through the test recorder with the pinned nextest; the commands below are what it ran, with
its own configuration flags left out. Run IDs are the recorder's.

Run at the final stack tip (the commit PR #5426 now points at):

- The supervisor's direct-agent and direct-agent service tests,
  `cargo nextest run --locked -p farhelm-supervisor -E 'test(/^direct_agent::/) | test(/service::core::tests::direct_agents::/)'`
  (run 533efecc, 201 passed).
- `cargo fmt --all --check`; `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm-gui -p farhelm-proto --all-targets -- -D warnings`, the three crates the stack
  changes; and `python3 -B scripts/spec-for check` (no errors).

Run for the fix the whole-stack spec review asked for, in PR #5395: the same supervisor command at that PR (run
03e3357d, 193 passed). The new test, run alone with
`cargo nextest run --locked -p farhelm-supervisor -E 'test(/a_request_about_an_adopted_call_under_a_digest_shaped_id_is_cancelled/)'`,
was first shown to fail without the fix (run 8c2a7d6d), and again with the "still running" guard removed (run 67af89df).
An earlier probe run (34283bf3) failed on a mistake in the test itself and is not evidence. The test-sleep check passed.

Reused:

- The desktop's direct-agent, focus and actions tests,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::/) | test(/^focus/) | test(/^actions/)'`
  (run 6e019d3e, 309 passed), ran at the stack's tip before the whole-stack review's fixes. The only desktop change
  since is one sentence in a spec file, so the run still covers the desktop code.
- The protocol crate's library tests, `cargo nextest run --locked -p farhelm-proto --lib` (run 3e56537e, 362 passed),
  and the desktop's terminal key tests, `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^terminal::set::/)'`
  (run 8eb668fd, 112 passed), ran at the tip of PR #5403 after the last rebase. The PRs above it change no protocol code
  (PR #5426 edits one protocol spec file) and nothing those terminal tests cover.
- For each PR at its final code: `cargo fmt --check`, `cargo clippy` on the crates it changes with `-- -D warnings`, the
  test-sleep check, `spec-for check`, `check-agents-md`, the changelog format check, and dprint. dprint passed on every
  changed file except the triage archive, where it flags older frozen records and fails the same way on `main`.
- Every regression test in the stack was first shown to fail without its fix (the probe runs are in the
  `plan/permission-request-integrity` record).

Skipped:

- The full test battery: no change outside the direct-agent, focus and checkpoint code warrants it.
- The installer, provisioning and desktop end-to-end tests: nothing they cover changed.
- The GUI golden screenshots: none has a direct-agent scene.
- CI: it runs only on demand, and nobody asked for it.

### Review gate

Every PR had an independent Opus high-effort code review and, where it edited a spec, a spec-compliance review before
its first push. Each was repeated until nothing material remained.

The whole-stack spec-compliance review ran from the stack's base to its tip, split between two reviewers, with coverage
complete. Nothing needed you. It found three things to fix in this work:

- A behavior gap, fixed in PR #5395 and then reviewed again: the spec review of the supervisor's rules came back clean,
  and the code review found the fix correct and asked for one more test, now added. When an agent's own ID for a call
  could not be sent to viewers as it was, older builds used a substitute ID of Farhelm's own, `id-` and 24 hex digits. A
  call left running by an older build, whose agent ID happened to have that same shape, could not be matched to the
  agent's later messages after an update (a known, accepted gap). A permission request about such a call then showed
  only its own short title and could be approved while the command stayed hidden. It is now turned down like any request
  about a call whose details were not kept.
- Two rule summaries that left out cases their details state: the input-method cases for the answer keys (PR #5387) and
  the "no refusing option" case for requests from older builds (PR #5418). These were corrected in those PRs and
  verified with the spec checker, without another review, per the repository's rule for wording fixes.

So the stack was reviewed, then corrected for those two summaries without a further review; the behavior fix itself was
re-reviewed clean at the final code. Two optional wording suggestions were skipped.
