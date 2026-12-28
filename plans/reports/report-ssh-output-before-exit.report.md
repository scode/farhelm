### What this was about

If a host printed a greeting and SSH then exited with status 255 before Farhelm saw its command start, the connection
error could say only that SSH could not connect or log in. Now the error also explains what Farhelm observed and
suggests checking shell startup files. This applies both to direct connections and to sessions inside containers reached
over SSH.

### Things you should know

The greeting alone cannot tell us why SSH failed. SSH's own error comes first. If a container host refused a session
channel, Farhelm still names that host and explains the possible session limit. If the server appears to have forced a
different command, the advice points to that instead of shell startup files.

The text printed by the host stays in the private connection details in Hosts and Copy. The log and a session refusal
can include the explanation without quoting that text. No extra wait or retry was added.

### Open questions and possible follow-ups

No decision needed. Setup, Update, Uninstall and container cleanup checks have separate diagnostics and are outside this
session connection change.

### PRs

- [#7089 Explain early host output when SSH exits with status 255](https://github.com/scode/farhelm/pull/7089/changes)

### Checks run, reused and skipped

- All 198 selected tests passed on the tree published as fa4d6081 (run c988e372-4b25-4ab0-a1bc-17201fc52515). The filter
  excluded 2,695 tests. No runtime skips. Ran
  `env CARGO_BUILD_JOBS=2 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Session SSH diagnostics, agent refusals and private evidence' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(manager::tests::) | test(transport::tests::) | test(startup_banner::) | test(agent_discovery_omits_private_connection_failures) | test(a_refusal_about_an_aliased_host) | test(refusal_text_names_every_non_connected_state)'`.
- A stand-in SSH process emitted a private greeting. Tests checked the captured log, the refusal returned by session
  routing and the private report. Controlled observations covered both routes with and without stderr, overflow,
  timeout, forced commands and output after the command started.
- Formatting, diff, instructions, TODO and changelog checks passed. All 335 test delays had a rationale. The spec
  checker found no errors and 370 warnings. Those mentioning touched files concern existing process cleanup routing,
  version history and an unrelated TODO.
- No earlier results reused. Skipped live SSH hosts because a controlled process can supply known text and exit codes.
  No GUI rendering changed.

### Review gate

The Opus high review led to checks of the actual log and session refusal, coverage of both SSH routes and a fix for
repeated startup advice when a session channel was refused. Both spec reviewers found the draft clean at c2439469. The
wording review caught that saying SSH could not connect sounds odd after the host answered. I corrected both messages
locally and verified the wording and tests at the delivered revision. The conditions for showing the advice stayed the
same.
