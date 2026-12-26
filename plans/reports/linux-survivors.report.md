## What this was about

If Linux killed a compiler for lack of memory, systemd could then stop everything else in the same session or terminal
tab, including the agent. You chose to keep the other programs running where systemd supports it. Farhelm now asks for
that behavior when starting or restarting a session or opening a terminal tab on Linux.

## Things you should know

Linux can still kill the agent itself or the whole group. Existing sessions keep their settings. Farhelm checks the
option in a throwaway scope, separately from other options. If systemd refuses it or the check times out, launches keep
their usual scope without this setting until the supervisor restarts. Farhelm never retries your command to find out
what works.

## Open questions and possible follow-ups

None outstanding. The decision covered keeping survivors running and left diagnosing memory kills out of scope. Farhelm
still won't tell you whether memory ran out.

## PRs

- [#6910](https://github.com/scode/farhelm/pull/6910/changes) asks systemd to leave surviving processes alone.

## Checks run, reused and skipped

- On Ubuntu 24.04 with a running systemd user manager, the recorder ran
  `cargo nextest run --locked -p farhelm-supervisor -E 'test(scope::) | test(user_manager::)'` at `b1c6ccae` (run
  `dd2c51cb-ead9-461b-bd5a-0da68f4ba98a`). All 38 selected tests passed with no runtime skips. These cover both launch
  commands, the four combinations of optional settings, acceptance and refusal by a stand-in, and manager checks. An
  earlier sync was interrupted before it returned test evidence. I reused the successful run because only the commit
  message and archive link changed.
- Ran `cargo fmt --all -- --check`, the test delay check and dprint on changed text for formatting and test hygiene. The
  changelog format, agent instructions and spec tree checks passed. The spec checker reported 386 warnings.
- I didn't induce memory pressure, as agreed. The tests check the request and fallback. They don't demonstrate a live
  memory kill. I skipped macOS and the full workspace suite because the change only affects Linux scope setup.

## Review gate

Opus High found a gap in fallback coverage. I added the stand-in test, made failed checks easier to diagnose in
supervisor logs, and clarified the deadline and cache lifetime. I also resolved the minor code and formatting comments.
Spec review deferred to landing (#6855). I skipped the wording review because no in-app or CLI wording changed.
