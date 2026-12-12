# Keep OpenCode commands in their own session

## What this was about

OpenCode 2.x normally shares a background service between terminals. If one session started the service, a second
session's commands could keep running after you stopped or deleted the second session. Stopping the first could kill
them instead.

On a host you update, the supervisor asks OpenCode to start a private server with `--standalone`. This applies on each
new launch, including named starts, Replace, copies of older launch definitions and custom commands declaring OpenCode,
even with hooks off. Running sessions and shared services keep going. Farhelm leaves undeclared commands alone. What
matters for a copy is whether the saved launch identifies OpenCode. Older sessions made from a profile or typed command
before Farhelm distinguished launch kinds have no such declaration and keep their old behavior.

## Things you should know

Stop keeps the main terminal and its last screen. Delete ends the terminal as well.

Check custom commands and wrappers before using Replace. They have to pass the flag where OpenCode accepts it.
`--server` conflicts with it. If OpenCode starts and then rejects the arguments, Replace can still delete the original
session. Farhelm never retries in shared mode.

I checked the release dates and the upstream flag and server selection code for the two-week support window on
December 11. Versions 2.4.2 through 2.4.6, 2.5.0 and 2.5.1 all support the flag. The change leaves model selection,
conversation tracking and Restart availability alone. The OpenCode, Custom commands and Agent hook injection guides
explain the distinction between launch arguments and hooks.

## Open questions and possible follow-ups

The usual cleanup limits still apply. Without a systemd scope a process can escape if it loses both its markers and its
connection to the process tree. There is no new cleanup pass. The separate model plan covers the difference between the
seven current OpenCode model suggestions and the two older entries in the catalog.

One unrelated difference between the rules and current behavior is worth checking separately. On a fresh Goose start
with hooks off the supervisor supplies no reporter environment, though the detailed rule says it does. The OpenCode
change leaves Goose alone. The review also noted that the supervisor sending an agent request checks a host name, while
the relay documentation says no supervisor sees it. A separate comment overstates what a timeout proves. The message
agents actually receive correctly says the request was queued.

Other wording to revisit separately includes which spawns need an approval card, and what the private launch file can
contain. One description says every spawn waits for approval. An ordinary same-host spawn can already skip the card with
“Manage sessions on this host without asking” or “Run farhelm commands from this host without asking”. A session
credential, a one-time conversation selector and a prompt can reach a launch without all of them belonging in the saved
command. This fix adds only the fixed public flag.

## PRs

- [#5295](https://github.com/scode/farhelm/pull/5295/changes) keeps OpenCode tool commands in their own session.

## Checks run, reused and skipped

- `scripts/run-harness-drift.py --no-upgrade --category base --harness opencode` passed on Linux with OpenCode 2.5.1
  (run `2be74f55-e46a-4882-a25f-213a51bfcc42`, revision `7c2458ec`). With the first session live, the second's command
  ran under its own OpenCode server and pty daemon in the second session's systemd scope. Both helpers started new Unix
  sessions. Stop ended both helpers and the command, leaving the first session alive. The run reported no vendor
  warning. The first attempt (`7b7cb9c9-17b9-41ab-a40a-1480ec450928`) overflowed the test thread stack before a verdict.
  Moving the second session's test state to the heap fixed it. I reused the successful run because the subsequent rebase
  left the OpenCode path and probe unchanged.
- The focused `cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e` selection passed on `365b20a6`
  (`643eadbf-dd68-4f37-be66-38aac9152186`) and again on `7691a360` (`a10d4471-7c3c-4fd6-b800-e641d459c331`). These tests
  cover argument placement, shell quoting, launch storage, hooks, process ancestry, the portable sweep, scoped Stop,
  Delete and terminal survival. 125 passed without runtime skips. Delete and unscoped cleanup were exercised with test
  programs. Only the OpenCode base case was authorized with a live vendor.
- `cargo fmt --all -- --check`, `git diff --check`, `scripts/spec-for check`, `scripts/check-test-sleeps.py`,
  `dprint check` on changed Markdown and `python3 releasing/check-changelog.py format` passed. I reused
  `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings` from `365b20a6` and
  `cargo clippy -p farhelm --test e2e --no-deps -- -D warnings` from `9123e009`. Only comments changed in the affected
  supervisor code after its check. The test helpers remain unchanged since their lint run. Including dependencies fails
  on an existing unused notification settings method in the helm.
- `bun install --frozen-lockfile` and `bun run build` checked the combined guide pages and internal links.
  Repository-wide `dprint check` reported the untouched triage archive. `scripts/check-agents-md.py` reported the same
  eight heading citation errors and one warning as the clean base.
- Skipped the full battery and CI. The targeted tests exercise the changed launch path and cleanup. There are no changes
  to the GUI, wire protocol, installation or cleanup code.

## Review gate

The independent Opus 5.5 high review found no production bug. I added process identity checks around the scope read,
improved diagnostics and clarified which launches use the probe. The spec reviews caught missing dependencies and guide
mappings. I corrected those and two summaries about how directly integrated agents receive a named start and a prompt.
The corresponding review queue entries now cover only outstanding issues.

The rebase picked up the Guarded Codex arguments and the ACP prompt alignment. The helm builds those Codex arguments
before the supervisor adds its own. Neither change affects OpenCode. I kept both updates to the review queue index.

Four reviewers checked the PR before the push and four fresh reviewers checked the whole stack at `7691a360`. Both
reviews passed. No decision is outstanding for this fix.
