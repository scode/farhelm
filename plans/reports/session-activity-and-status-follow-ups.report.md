## What this was about

A command typed just after opening or resizing a terminal could run while the session list still showed the old activity
time. Farhelm mistook its output for the redraw. A Restart had the opposite problem. Reloading an old conversation could
look like new work, mark it unread and play the turn-finished sound.

A keystroke or completed paste now ends the redraw window immediately. Restart keeps the previous age and read state and
normally stays silent until there's new work. Antigravity (Farhelm) now dates a turn when a prompt starts it. A quick
answer can mark the session unread even within a minute of the prompt. If the agent died while the host's Farhelm
service was away, the session keeps the last known work time and still shows how it ended.

Errors that used to call the process an “agent host” now explain what Farhelm could tell about the agent process. The
old wording suggested a problem with the machine's connection.

## Things you should know

- You accepted a few limits on Restart. An agent Farhelm watches only for screen changes can start work on its own
  before the first idle reading. That looks like startup, so the list can stay read with the old age and no sound. After
  three quiet samples, further startup output can count as work. Restarting the host's Farhelm service during terminal
  startup can also make the remaining startup count. You can still hear a chime if the app misses the startup between
  refreshes or the host runs an older version.
- A prompt waiting in a queue doesn't count until it goes out. Splitting a running turn dates the new turn immediately,
  but if the status stays Running the list can wait for the periodic update. Going idle, asking a question or ending
  publishes any newer time. A finish in the same second as marking read can still stay read, as can a terminal that
  finishes before Farhelm samples it working again.
- After updating, an old quick answer can turn unread once, even if you saw it. The previous version saved the later
  time without sending it to the list. Ignoring that time would also hide answers you missed.
- After a connection loss, Farhelm uses the size the terminal reports to distinguish a pending resize from one it
  already applied. Without a previous screen, an unchanged attachment can make the list ignore one more screen change as
  a redraw. Typing still ends the window.
- The plan expected no edits to the program that starts the agent. It writes the first line of the error Farhelm shows.
  A newline in a generated socket path could cut off the actual reason, so I fixed the message at its source. The launch
  arguments and protocol are unchanged.
- Main gained chat recovery fixes while this ran. When landing, keep the newer conversation checks and read errors from
  #6836, #6838 and #6849 alongside the wording changes. The session list also gained automatic read handling in #6828.
  That still needs to compare against the latest published work time.

## Open questions and possible follow-ups

The shared “terminal host did not start” error can still appear for Antigravity (Farhelm). You explicitly kept that for
the separate startup error work, along with the existing maintenance report terminology. A newline in the name of a
child executable can still split its own error. That's a pre-existing failure outside the socket and agent wording
changes. The next docs refresh should mention the Restart sound exception in the session list guide. Code plans leave
that guide alone.

## The PRs

- [#6865](https://github.com/scode/farhelm/pull/6865/changes) Count commands typed immediately after a resize.
- [#6871](https://github.com/scode/farhelm/pull/6871/changes) Keep age and read state and silence the Restart chime.
- [#6879](https://github.com/scode/farhelm/pull/6879/changes) Date turns, quick answers and interrupted work.
- [#6890](https://github.com/scode/farhelm/pull/6890/changes) Explain agent process failures and how to recover.

## Checks run, reused and skipped

I ran the Rust selections below with the test recorder and `cargo nextest run --locked` on x86-64 Linux with a running
systemd user manager. The revisions explain which results I reused.

- Terminal resize, attachment, recovery and sampling at `cc7b8f0a` passed 343 tests, including
  `--test terminal_host_runtime` (bfb0c815-247d-40bf-a926-b5800513386f). Later sampling changes got their own runs. Ten
  smoke harness tests passed. The desktop smoke (`python3 -B scripts/gui-e2e-smoke.py`) at `e99ceb06` passed 48 steps
  including the single command after resize (ac7c9b46-5bf9-47fb-8a9f-0a9c1ec2bfd4). Linux skips the Mac clipboard step.
  The subsequent exit-time fix and failure messages don't affect that command.
- Restart and status at `8e39e4a9` passed 564 supervisor tests (d4d476a9-5454-4bda-bc25-2412214713f6). At `93e83365`,
  798 helm and protocol tests (726bccc3-c089-4e8f-bd4d-17085e2c99d5) and 30 GUI sound tests
  (3f323cb1-4d79-46de-84b1-71cab1aa94c0) passed. Those consumers haven't changed since. The extended check for a
  question answered during startup passed at `8c0531d7` (23f17636-e634-481c-8314-828f94e1fbb5).
- Turn and activity tests passed at `21bb33b4` (838, dfa696ea-c6c1-40d7-8f69-7f9b10677487). I repeated the runtime and
  ticker tests after the failure case changed (269 at `e99ceb06`, ad1e64ac-2b1b-483c-8bee-3332d6984e75) and all 79
  ticker tests after the final exit case changed (`d5f50626`, eadee199-0095-4f95-918e-aa63724a276d).
- An old Restart message assertion failed (5e1cdb26-72ce-478d-85e0-93faa4a8eb37). The corrected assertion passed on its
  own (8e05a307-f28f-4278-abc5-deac458671d5). The broader supervisor selection passed at `96e94650` (1,064,
  0f52a654-c6aa-48e9-98c5-e22fcf731937). After the wording revisions I reran the affected supervisor tests (872 at
  `e7ddd126`, 7ce64a83-f393-492e-b0b6-a5be9dba8252).
- `-p agent-host` passed 123 tests at `5a0f7c55` (ea8fafb2-2000-4578-bd5c-03bd390e09e5), excluding the fixture writer,
  which would regenerate frozen files. `cargo +nightly llvm-cov -p agent-host --branch` reported 96.61% line and 81.19%
  branch coverage (7838a71f-4f0f-4d01-93f0-fabebc88f833). `cargo mutants` on the three affected functions exited 3
  (f29825fb-a740-4d4e-ab47-c81cc35f5b44). Of 28 mutations, 22 were caught, one timed out, one didn't build and four
  survived. Three survivors have the same effect as the original. The fourth could cut short an unusually long program
  name in a startup error, a known gap in testing the message length limit. The timeout changed socket flags and shows
  the tests no longer finished within their budget. It does not establish which assertion would fail. Neither the flags
  nor the length limit changed in this work. The two signal exclusions matched. No agent-host source changed afterwards.
- `cargo clippy --all-targets -- -D warnings` passed for the CLI, supervisor, helm, protocol and GUI at `8c921a4e`, then
  again for the changed supervisor and agent-host at `a8944a4c`. Formatting, the changelog, agent instructions, TODO
  links, test delays and `scripts/spec-for check` passed. I skipped the full workspace, installer and release suites
  because the focused runs cover the changed paths. Live vendor tests require a separate request, so I used stand-ins.
- After the final copy edits at `8597760b`, the supervisor selection failed with 973 passes and one failure
  (55533810-5821-45b5-be39-7d914d0a8e75). The GitHub checkout dispatch test saw the exact failure in `FLAKES.md`. Its
  stand-in terminal can exit before Farhelm reads its process. That test and stand-in are unchanged. It passed alone
  (690c5612-e34a-4d52-a120-50aceff3b1b3). That doesn't rule out another occurrence. The focused repeat of the affected
  supervisor cases passed all 880 tests (a79294f1-8d4e-4846-b234-0086b6933120). I reused Clippy for those copy and
  assertion edits.

## Review gate

Opus at high effort reviewed each PR. I addressed findings about resize ordering, restart questions, publishing an exit
in the same sample as work, and how much a failed process check actually tells us. The spec reviews of #6865, #6879 and
#6890 finished with independent reviews of the fixes. I corrected the wording of #6871's rules locally against the
approved behavior. The four-part review of the stack found one missing link between Delete errors and the rule about
private sockets. An independent review verified that change at `e3b6f1af`.

Gemini 4 Neon at high effort reviewed the in-app wording once across the stack. I adapted ten suggestions, including
clarifying which failures call for an update and separating recovery advice from the original error. I kept the shared
startup error as agreed. I verified those final copy and assertion edits locally against the reviewed rules.
