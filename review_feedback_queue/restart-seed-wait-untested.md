# No test would reliably fail if Restart stopped waiting for the old agent's last output

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a user restarts an agent, Farhelm waits briefly so that what the old agent printed while stopping is kept in the
new terminal. That works today, but if a later change dropped the wait, those last lines could go missing and the tests
might all still pass.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-hosts-1/l2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/host_relaunches.rs:1786`.

The wait is `restart_seed`'s settled loop, `crates/farhelm-supervisor/src/service/core/host_restart.rs:464-495`, bounded
by SEED_SETTLE (`host_restart.rs:127`). R-E956A (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`)
requires it and cites two tests:

- `the_seed_can_hold_what_the_old_program_printed_as_it_stopped` (`host_relaunches.rs:1786`) says in its own docs that
  it shows the words survive, 'not that the wait is what keeps them'.
- `a_restart_seed_holds_the_history_and_gives_the_emulator_back`
  (`crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs:5195`) calls `history_seed` directly on a host
  whose program still runs, so it never enters `restart_seed`.

Other tests read:

- `a_stop_during_a_restarts_seed_refuses_it_promptly` (same file, 5522) does go through a Restart, but holds the encode
  that follows the wait and asserts only the refusal, the cancelled encode and the unclaimed generation; none of that
  depends on the wait.
- `a_host_terminal_holds_its_final_state_only_once_its_exit_record_arrives` (same file, about 1275) pins
  `HostTerminal::holds_final_state`, which Stop uses, not `restart_seed`'s loop.
- `an_exit_from_info_is_announced_only_with_its_record` (`crates/farhelm-supervisor/src/hosts/terminal/tests.rs`,
  about 1684) pins when an exit is announced.

The five-second bound has no test either.

How to verify: read those tests. What a fix looks like: with the stand-in host these unit tests already use, start a
Restart, kill the child, send the last output and the exit record only once the Restart is waiting, and require that
output in the seed. Source analysis only; nothing was executed.

Reviewer's suggested bucket: other, because the shipped code does wait and only test coverage is missing.

Confidence: confirmed for the five tests read; that no further test exists rests on a search for `restart_seed`,
SEED_SETTLE, `history_seed` and 'last words'.

Possible cover: R-E956A; the end-to-end test's own docs disclose its limit.
