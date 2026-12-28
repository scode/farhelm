### What this was about

Restart could tell someone to submit a prompt and send feedback if that didn't help, even when the host had turned
tracking off. Farhelm now remembers why it skipped tracking at launch. Restart, Restart with… and refusals sent to
agents explain that reason even after you reopen the session.

### Things you should know

The explanation names the agent and the cause. The host may have disabled tracking with `FARHELM_AGENT_HOOKS`, a Claude
command may already have used `--settings`, or the Pi or OMP extension may have been unavailable. Changing the host
setting later doesn't rewrite what happened. A new launch replaces the explanation.

A saved conversation you can resume still takes priority. A command without a resume command still says so. Where
Restart with… lets you enter a conversation ID or file, its help updates without losing what you typed. Older sessions
without evidence keep the usual explanation. Farhelm can't reconstruct the cause from today's settings.

### Open questions and possible follow-ups

One startup cleanup test found a lock still held, as detailed below. The test passed five times alone and the change
leaves directory locking untouched. I left that code alone and recommend investigating shutdown timing if the failure
recurs.

### PRs

- [#7098](https://github.com/scode/farhelm/pull/7098/changes) explains skipped tracking wherever it prevents a restart.

### Checks run, reused and skipped

- On Linux, ran targeted `cargo nextest run --locked --lib` selections across the supervisor, helm, protocol and GUI
  covering launch decisions, recovery, cached listings and restart controls. Two build-only attempts stopped before
  testing, one under load and one on a type mismatch that I fixed. A combined build stopped under memory pressure
  (`4e10d48d-55f5-4e1c-b209-aa8487cdda2a`). Limiting compilation to one job worked.
- At `026d7a1e`, 1,103 of 1,104 passed (`30a3d914-89a5-4601-8683-af6f24a6f117`). A test of startup cleanup after
  deleting a restarting session found its temporary supervisor directory still locked. It passed five times alone (batch
  `f3c9d6a4-7dfd-484a-9fe2-00a2128858fb`). The cause remains unconfirmed.
- After wording changes, all 153 selected tests passed at `d8f7128c`, including the recovery card and Restart with… help
  (`6ccb9641-1592-48fa-a79b-4f1ff6a7849c`). Reused the other passing tests from `026d7a1e` because their code and
  expectations were unchanged. Only release-note wording changed afterward.
- Spec, agent instruction, changelog, Rust and Markdown formatting and test delay checks passed. The spec checker
  reported 370 warnings. The warnings on touched files concern pre-existing text and links. No review finding remains
  open. Skipped unrelated suites and real agent runs. The tests use injected launch policies and real terminal hosts
  without needing a live agent.

### Review gate

Independent code review led to better guidance for legacy sessions and more tests after reopening. The five-part spec
review found missing links to the restart rules and comments that still assumed a late report. I corrected and verified
these locally. The wording review led to naming the unavailable extension and using the Replace with… label
consistently.
