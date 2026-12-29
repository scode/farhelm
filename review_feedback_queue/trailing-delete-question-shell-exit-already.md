# Delete can still question a shell exit already reported by a running tab

Reviewed commit: ddfda2ff05eec62e8da463391aa05baad828a63c

## TLDR

If a shell exits after opening a tab, then its helper stops answering before cleanup finishes, Delete can say it doesn't
know whether that shell exited.

## Details

Review lifecycle-9/l2 at ddfda2ff05eec62e8da463391aa05baad828a63c

Confirmed by tracing the asynchronous exit path. Under crates/farhelm-supervisor/src/, hosts/terminal.rs:1936,2006 pins
child_start on live adoption. The exit record is definitive (R-SMVSX), yet 3710-3713,4316 continue the runtime and
3348-3365,4513-4535 allow loss of contact before the separate automatic reap (service/core/host_tabs.rs:72-75). Liveness
rank and setter (terminal.rs:551-556,4406-4416) replace Exited with Unavailable without changing child_start. A held
adopted process gets no new socket read (service/session_hosts.rs:653-666,711-715). shell_reaped belongs to checked
placeholders (core/host_tabs.rs:162-165,1451). So on a no-tabs Delete, session_hosts.rs:1301-1310,1667-1681 still says
it can't tell if the shell runs. The new tests start from a checked placeholder or already reaped child, missing this
incomplete fix. Retain observed exit for diagnostics on the same handle, leaving consent and fresh reply precedence
unchanged. Check the live adoption → exit record → unavailable transition. Synthesis evidence for the timing and scope
of this incomplete fix: service/ticker.rs:2207-2237 explicitly defers the reap for a busy session or exhausted budget.
An exit can hide a tab before the user requests Delete, then contact can fail while that request holds the lifecycle
claim. service/core.rs:16235-16253 counts live tabs first, and hosts/terminal.rs:967-979 calls an unavailable one
unattributed. service/session_hosts.rs:258-271 therefore still routes the no-tabs guard to the uncertainty message.
R-FECXS in service/sweep/CONTRACT.md:218-225 requires retaining the refusal, not denying previously observed exit
evidence. Tests at service/core/tests/host_terminals.rs:9642,9736 and service/session_hosts.rs:2289 cover placeholder,
checked reply and adoption evidence only.

Suggested bucket: other, misleading diagnosis only. Confidence: confirmed by source, no runtime observation.

Possible coverage: R-SMVSX specifies the exit evidence. No acceptance found.
