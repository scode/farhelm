# undeletable_direct_host check in FailedRun Delete arm is unreachable

Reviewed commit: 4cb2812e01c24154fcabec964500f62629b8c889

## TLDR

Deleting a failed direct-agent session whose host was refused for a newer tag or foreign session fails with a generic
failed-run mismatch instead of explaining the host refusal and how to recover.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### undeletable_direct_host check in FailedRun Delete arm is unreachable, hiding NewerTag/Foreign cause and remedy

Reviewer record `agent-run-delete/f2` (finding, log line 3); location:
`crates/farhelm-supervisor/src/service/core.rs:14611-14616`.

Reviewed commit: 4cb2812e01c24154fcabec964500f62629b8c889 (lines cited at pinned head
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: other (Delete still refuses before tearing anything down, so
there is no data or process loss; the impact is an unactionable error message that hides the actual NewerTag/Foreign
cause and remedy and tells the user to try again) Confidence: confirmed proposed_drop: none possible_cover: none
Caveats: Applies to GUI/app Deletes (`DeleteGuard::FailedRun`, including `DeleteSessionOrSeal` on Error rows in
disposable environments) of a direct-agent session in `Error` whose runtime stopped with `Stopped::Foreign` or
`Stopped::NewerTag`. TLDR: When a user tries to delete a direct-agent session in Error whose host was started by a newer
Farhelm or carries a foreign tag, the app gets a generic "can't identify the failed agent run ... try again" refusal
instead of telling them to update Farhelm or that Farhelm leaves that host running. Details: In
`crates/farhelm-supervisor/src/service/core.rs:14607-14616` (`Supervisor::still_alive_for_delete`, added by commit
`4cb2812e01c24154fcabec964500f62629b8c889`):

```rust
DeleteGuard::FailedRun {
    run,
    refuse_if_tabs_open,
} => {
    if let Err(reason) = check_failed_run(entry, run) {
        return Ok((Some(reason.to_owned()), None));
    }
    if let Some(refused) = undeletable() {
        return Err(refused);
    }
```

`undeletable()` (`direct_agents::undeletable_direct_host`, `direct_agents.rs:651-660`) returns `Some` only when
`entry.direct` has `stopped_for_good()` returning `Stopped::NewerTag` or `Stopped::Foreign` (the only variants where
`Stopped::delete_ends_host()` is `false`, `direct_agent/runtime.rs:1860-1865`). In `direct_agent/runtime.rs:2910-2915`,
`tag_refusal` always returns `Ended::Unusable { reason, stopped, run_id: None }`, so `DirectStatus::run_id()`
(`runtime.rs:1904-1915`) is ALWAYS `None` whenever `undeletable()` would return `Some`. Consequently,
`entry_info(entry).failed_run()` is `Some(FailedRun::Unknown)` (or `None` if not in Error), so
`check_failed_run(entry, run)` (`farhelm-proto/src/lib.rs:3384-3392`) ALWAYS returns `Err` for both `FailedRun::Unknown`
and `FailedRun::Id(_)`, making line 14614 unreachable dead code.

For a direct session in `Error` with `Stopped::NewerTag` or `Stopped::Foreign`, `DeleteGuard::for_session` sends
`DeleteGuard::FailedRun { run: FailedRun::Unknown, .. }`. Because `check_failed_run` runs first, the user gets
`"Farhelm can't identify the failed agent run, so nothing was deleted. Check the session and try again."` rather than
`stopped_direct_refusal`'s actionable message
(`"the agent host at this session's socket was started by a newer Farhelm, so nothing was deleted; update Farhelm on this host to use it"`
or `"...Farhelm leaves that host running..."`), violating R-0GZCQ and the docstring of `undeletable_direct_host`
(`direct_agents.rs:649-650`: "The wording is the one Stop and Restart give the same host, so all three name the same way
out"). Commit `4cb2812e` tested `undeletable_direct_host` only with `DeleteGuard::Unconditional`
(`an_unconditional_delete_refuses_a_host_its_runtime_found_foreign_before_teardown`), never `DeleteGuard::for_session`.

Verification: In `an_unconditional_delete_refuses_a_host_its_runtime_found_foreign_before_teardown`, call
`delete_reply(&sup, "s1", DeleteGuard::for_session(&entry_info(&sup.sessions.lock().await["s1"])))` for
`Stopped::Foreign` (or `Stopped::NewerTag`); it returns "Farhelm can't identify the failed agent run" instead of
`stopped_direct_refusal`.

Fix: Check `if let Some(refused) = direct_agents::undeletable_direct_host(entry) { return Err(refused.into()); }` once
at the very top of `Supervisor::still_alive_for_delete` before `match guard` (it is a pure in-memory status read that
touches nothing and already applies to every guard, including `Unconditional`), removing the three duplicated checks at
lines 14599, 14614, and 14662.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `agent-run-delete/f2` (finding), group `agent-run-delete`, findings log line 3
