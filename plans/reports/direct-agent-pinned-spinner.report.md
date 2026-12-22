### What this was about

In a direct Antigravity session, the pane could look idle while the agent was busy, right after you pressed Enter and
again after a thought. What the agent was doing stood in a header at the top, far from where you type, and nothing in
the pane moved. You chose option A of the [animated comparison](https://snippets.scode.org/s/turn-spinners/), one line
pinned above the editor.

That line is now in place and the header is gone. It shows the state or current action, how many more tools run, the
plan progress and the turn's time. Teal dots move on it from the moment you send a prompt to an idle agent (`Sending`)
until the turn ends, including through quiet stretches. While the agent waits for your answer, a steady amber
`◆ Waiting for your answer` takes their place. Between turns the line stays and reads `● Ready`, so starting or ending a
turn moves nothing. As you decided, the separate `Agent ready` row is gone.

The plan also closed three queued review findings:

- A request waiting between turns now shows as waiting, where the header read a green Ready.
- When the connection stops for good, the line reads `Not connected`, with no time or plan progress. Unfinished tools
  and requests in the conversation drop their running time too. Before, the last action stayed and its time kept
  climbing.
- A session hidden behind another tab no longer does work to update its clock. The time is still right when you return.

### Things you should know

- **The dots move four times a second, not ten.** You asked for ten, with four as the fallback if ten cost more than a
  tenth of a processor core over today. It did. With a short conversation, the app's main thread used 14.1% of a core
  with no dots, 14.5% at four steps and 24.9% at ten. Four is cheap because the session list already redraws the window
  at that rate during a turn. The dots now step together with the list's pulse. That pulse has eight steps, so the
  pattern has eight dots instead of ten.
- **Long conversations already keep the app busy during a turn.** Every redraw rebuilds the whole conversation. At 400
  entries the main thread was at 72% of a core with no dots and 73% with four steps a second. At the limit of about
  8,000 it was at 98% without dots, so close to full that I couldn't tell what they add. I measured processor use, not
  whether scrolling or typing feels slow. The build was optimized but still had debug checks on, because the tool that
  drives the app needs them, so a release build should be faster.
- **An unrelated warning can make the line read `● Ready` while your prompt is still on its way.** Farhelm's warnings
  don't say which prompt they refuse, so any warning that arrives between Enter and the start of the turn ends
  `Sending`. The dots return when the turn starts, and the prompt is neither lost nor sent again. Until then its row in
  the conversation still says `sending…`. A prompt that really was refused keeps that row until a later prompt goes
  through or the session reconnects, and is then handed back to you, as before. The plan accepted this gap.
- **In a window that isn't active, the dots stand still while the time goes on.** With reduced motion a still `●` stands
  in for them.
- **The same line should work for direct Codex and Claude.** Going by the vendors' documentation, which I rechecked on
  2026-12-22, Codex reports everything the line shows. Claude reports everything except plan progress, so its line would
  have no plan count.
- **Two small spacing changes came with the move.** The experimental notice has a little room above it now that no
  header separates it from the edge, and `Connecting…` follows that notice instead of being drawn over it when it wraps.

To compare, look at the app's reference pictures. `python3 scripts/gui-goldens.py fetch` downloads them to
`target/gui-goldens/refs/linux/`. Run on main once this has landed, it gives the pictures from after. Run in a checkout
of 12532149, which is main with command folding but without this work, it gives the ones from before. Every
`direct-agent-` scene that existed when this work started changed, in light and dark and in its `-compact` version for
the 720×560 window. Good ones to open are `direct-agent-prompt`, `direct-agent-thinking`, `direct-agent-parallel`,
`direct-agent-approval`, `direct-agent-voice-approval` and `direct-agent-reply`, plus `direct-agent-sending`, which is
new. Compare them with option A and with the design frames in `docs/design/direct-agent-turn/`. Those frames still show
the state at the top and a time like `4s total`, both replaced by your later decision. Apart from the four steps a
second and the eight dots, the line matches option A. A still picture always shows the first dot, so the movement has to
be seen in the app.

### Open questions and possible follow-ups

I recommend planning nothing more for this pane until you have looked at the whole of it. The effort brief
(`efforts/direct-agent-experience.md`) asks for that look before direct Codex is planned. It can happen as soon as this
has landed, since folding of completed commands and the earlier layout, voice and reply changes are already on main. The
plan for tables in the agent's replies is already queued behind this one and can run meanwhile. What this work taught is
that anything that moves in the pane costs a redraw of the whole conversation, so motion has to stay slow until redraws
get cheaper. Nothing here is a reason to change direction.

- **Whether to make long conversations cheaper to draw is worth deciding after that look.** It matters more than the
  dots' speed. The plan put it out of scope. It also needs your decision, because the obvious way, caching the drawn
  conversation, would hide it from screen readers.
- I checked the motion in the real app with a scripted agent, not with a real Antigravity turn, which spends your
  account's usage. Include a long quiet stretch and a request when you try it.
- The Antigravity page and "Work in a session" in the user docs still describe and show the header. Code plans don't
  edit those pages, so I left a note for the next docs refresh.

### The PRs

- [Show only current state in the header, and drop the `Agent ready` row](https://github.com/scode/farhelm/pull/5916/changes)
- [Move the line above the editor](https://github.com/scode/farhelm/pull/5918/changes)
- [Add `Sending` and the moving dots, with the new pictures](https://github.com/scode/farhelm/pull/5919/changes)

### Checks run, reused and skipped

Runtime commands ran through `python3 scripts/record-test-run.py`. The ids are its run ids.

Run now:

- At the tip of the stack, c89adb0f, all 583 unit tests of the direct session pane passed (58c8640d):
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`. They cover the line's place, words and motion
  in every state, and that approvals, warnings, uploads, recording and the slash menu still fit in the smallest window
  at the largest text. The first PR passed on its own with 571 tests (c748c08f), and the second with 573 (7cd8d6bc). The
  wording fix described at the end went into the second PR after its run, and the run at the tip covers it.
- `python3 scripts/check-gui-goldens.py --update` drew every scene of the app (f059ebd0). Only the direct session scenes
  changed, 92 pictures and 4 new ones. I looked at each of those scenes at both window sizes, in dark only. The pane
  keeps its dark colors in both themes, and a comparison showed no pixel inside it that differs between them, so I
  didn't look at the light ones separately. After publishing,
  `python3 scripts/check-gui-goldens.py --scene 'direct-agent-*' --scene 'voice-input'` passed (a786ff34). Command
  folding landed while this was in progress. Its new scene `direct-agent-commands`, and the reply, reconnected and aged
  scenes both plans changed, have to be drawn again at landing.
- `cargo fmt --all -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
  `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` on the
  changed Markdown files and `git diff --check` passed. The spec check has only its existing warnings. Clippy last ran
  just before the wording fix.

Reused:

- I ran the real desktop app with a scripted agent before the last review's fixes. It covered a prompt whose first
  answer was held back, a pause after a thought, a long command scrolled out of view, a request and its answer, a
  cancel, reduced motion switched on and off during a turn, a dropped and restored connection, an agent that exited and
  an open slash menu. Captures over time showed the dots at different steps in every moving state, and still or gone in
  the others. Two things the user can notice changed since: when `Sending` shows after a refused prompt, and one capital
  letter in what screen readers hear. The unit tests cover both.
- The spinner measurements come from the second PR with a test-only switch for the rate. The third PR uses the same
  mechanism at the chosen rate.

Failed on the way, all in runs before the ones above:

- The second PR's first full run failed 5 tests (75444f02). One was a wrong expectation in a new test. The other four
  failed because the smallest test pane left out a row the app always shows above it, and so came out 4 pixels short.
  The app itself wasn't affected. A first fix failed another test (7a424b46). The final one gives the test pane that
  row.
- A run that didn't compile (65d5c4e2) and a new test that expected `10s` where the clock shows `0:10` (002a3125) were
  mistakes in tests.

Skipped:

- A real Antigravity turn, because it spends vendor usage.
- The supervisor and end-to-end suites, because outside the desktop app only a comment changed.
- On-demand CI, because a delivery doesn't ask for it. On their own, the first and second PRs fail the picture
  comparison, since the new pictures come with the third. The PRs land together.

### The review gate's outcome

- **Code review.** Opus reviewed each PR and found no blocking problem. I fixed what it did find. The main one was
  visible: after a refused prompt, the next one could show `● Ready` instead of `Sending`.
- **Spec review.** Each PR and then the whole stack were reviewed against the spec. The first PR's review found one
  sentence that was too broad and two wrong citations, corrected locally. The second PR's was clean. The third PR's and
  the whole stack's found a wrong reason in a comment, wrong citations and a test missing from a list. I corrected
  those, and a fresh review of the corrections and the new picture list was clean. After it only the wording fix below
  changed, which I checked locally. Every rule change follows the plan. The two you approved word for word, on what the
  surface shows at startup and on how looping indicators move, match your text.
- **Wording review.** Gemini 4 Neon found one thing, which I applied. Screen readers now hear `Turn 1 · Working` instead
  of `turn 1 · Working`, like the line's other words.

### Landing

#### What else landed

This was the only plan in its round. Since it branched, main had gained the folding of finished commands in the same
pane (#5915). It had also gained the plan for tables in replies (#5913), which is only queued and changes nothing in the
app yet. This plan and command folding both change the direct session pane, so the landing checked those two against
each other. The new line's redraws leave folded rows, the scroll position and the new-lines count alone. Times on folded
and open commands follow the same rule as the line: they stop when the connection does.

The rebase had conflicts in three places, none of which needed a decision: one paragraph of the pane's spec, where both
plans changed neighboring sentences and both changes stay, the TODO list, and the list of reference pictures.

#### The landing's reviews

The spec review ran again on the rebased stack, split between two reviewers, and was clean. A separate review read the
code against the plan and against command folding. It found nothing that should hold the landing.

#### Fixes the landing made

- Sixteen reference pictures were drawn again: the commands, reply, reconnected and aged scenes, in both sizes and
  themes. Neither plan's own pictures showed folded commands together with the new line. The landing monitor looked at
  all four scenes in both sizes, in dark, along with the `Sending` scene, a running turn and the smallest pane with a
  recording and a request. They show what both plans asked for.
- A comment that lists the app's reference scenes now mentions the new `Sending` scene, and a stray blank line is gone.

These were closed without another review.

#### Left for later

- **A command you reject could stay on the line as if it were running, with moving dots.** This happens only if the
  agent never reports that the rejected command ended. Another running tool takes its place on the line, but the
  rejected command comes back when that tool finishes. It goes for good when the turn ends, unless you ended that turn
  by sending a new prompt, which carries it into the next one. The old header had the same gap, without the motion.
  Nobody has checked whether Antigravity ever leaves that report out, so the landing monitor left it. The fix would
  change what the spec says the line shows.
- **In the narrowest pane, `Waiting for your answer` is cut to `Waiting for your…` when a plan count and the time share
  the line.** The amber `◆` and the request itself, right below, still make it clear. The landing monitor left it
  because fixing it means choosing which part gives way.
- **Two queued review findings about this pane still describe the old header at the top.** One is about a long upload
  failure drawing over the header, the other about the notes after `/clear` pushing the editor out of a small pane at a
  large text size. They need another look against the new layout when they are triaged, which is why the landing monitor
  did not edit them here.

The executor's report says the scenes shared with command folding still had to be drawn again. That is done. The rest of
the report still stands.

#### Checks

Checks run now, on Linux, on the plan's rebased code (commit 5bb98403). What landed differs from that commit only in the
ids of the 16 redrawn pictures, one code comment and one removed blank line. After those edits,
`cargo fmt --all --check`, the spec check and a comparison of the direct session scenes ran again. All passed.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4805 passed and 4 were skipped
  (run 328d29d8-65a9-49cf-be06-4be65f955396). The skipped tests are ignored by design.
- `python3 scripts/check-gui-goldens.py --update` redrew every scene of the app (run
  f39d288e-2616-497a-8514-98afe99dcead). Only the 16 pictures named above differed from the plan's.
- `python3 scripts/check-gui-goldens.py --scene 'direct-agent-*'`, on the code that landed, matched the published
  pictures (run 5d352402-075f-4e8d-9423-6fc0c9f7fa3a).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and
  `dprint check` on the changed Markdown files passed.

Reused: the executor's run of the real desktop app with a scripted agent and its processor measurements, both described
in the report. The rebase changed nothing they cover except that finished commands now fold.

Skipped:

- The helm, supervisor and end-to-end tests. Outside the desktop app only a comment changed.
- A real Antigravity session, because it spends vendor turns and needs you to ask for it.
- A macOS run, because the landing's checks run on Linux only. Nobody has looked at the line or its dots on a Mac yet,
  so look at both when you try it there.
- On-demand CI. Landing does not require it.
