## What this was about

If Restart fails and the replacement's processes may still be running, a later Restart or Delete can finish cleanup.
Deletion during Restart takes that opportunity away. On Linux, Farhelm can save the exact session and replacement
generation for another cleanup attempt when the supervisor starts. A database read error must never count as evidence
that the session was deleted.

## Things you should know

I found no difference in how the two paths decide whether deletion is proven. I kept the production code separate as
allowed during planning. A terminal restart needs the same lookup to put the session back in the list. A directly
integrated agent needs this lookup only after a failed sweep of a recorded Linux scope. A shared write helper would
either repeat the terminal decision or take a yes or no that hides the evidence.

Both paths now share a written rule and the same three test cases. Only confirmed deletion leaves a retry. A present
session and a row that can't be read leave none. The tests prove the database can still save the exact retry even when
the session row is unreadable. The terminal test also checks that the session stays listed after a read error.

## Open questions and possible follow-ups

I recommend stopping here. The paired tests make divergence easier to catch. The next proposed step would combine checks
for whether a launcher can still start a host, where the order already differs. A terminal restart can defer a sweep
when it can't rule out a late launch. A directly integrated agent still attempts the sweep. Sharing those checks would
risk losing that distinction.

The direct test starts at the recording decision. It doesn't exercise every path to it. A separate case came up during
review. If deletion is discovered while confirming a successful direct launch, Farhelm asks the new host to shut down. I
didn't establish whether cleanup can be missed if that shutdown fails. This case was outside the failed-start work.

## PRs

- [#5732](https://github.com/scode/farhelm/pull/5732/changes) checks when failed restarts leave a cleanup retry.

## Checks run, reused and skipped

On Linux, recorded `cargo nextest run -p farhelm-supervisor --lib -E "test(host_restart::)"` passed all 14 selected
tests twice, with no runtime skips. Run `394e635c-bfeb-446f-9374-8fa6496e2fc9` was preliminary. Run
`1d3e9d3e-e982-43b6-b50d-e6f165235d47` covered the final assertions. No earlier results were reused.

Rust formatting, dprint, whitespace, the Rust test delay checker, instruction links and spec checks passed. One archived
reference warning and existing spec warnings remain. I skipped broader lifecycle and platform runs because the change
affects Linux tests, comments and the written rule only.

## Review gate

Opus 5.5 at high effort found no blocking issue. I moved the rule out of the accepted gaps section and clarified the
direct caller's precondition and why the test protects startup cleanup. The combined PR and whole-plan spec review was
clean at the submitted revision. No in-app wording changed, so no wording review ran.
