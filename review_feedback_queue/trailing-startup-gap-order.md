# An output gap can reach viewers before the failure phase it causes during startup or Guarded clear

Reviewed commit: 74a9e325c794b4e56ff7cc3c38e36343b2642878

## TLDR

The viewer gets the gap marker before the startup failure it causes. Whether the ordering rule includes this marker is
unclear.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### An output gap can reach viewers before the failure phase it causes during startup or Guarded clear

Reviewer `restore/r31`, log line 99, reviewed `74a9e325c794b4e56ff7cc3c38e36343b2642878`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:620-645`

TLDR A viewer can receive the gap that ends startup while still being told setup is in progress.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 crates/farhelm-supervisor/src/direct_agent/runtime.rs:620-645 emits
OutputGap before applying the driver’s response to the same gap. For an initializing run acp.rs:2384-2421,752-775
changes to Failed without a replay reset. runtime.rs:1034-1058,1061-1099 inserts PhaseChanged only before the subsequent
error, after the gap in fresh. :1879-1905 forwards this order.

R-ZE9PQ direct_agent/CONTRACT.md:597-601 requires “ahead of the events of the step that made it, except the move to
ready”. Emit the gap after computing the driver transition and before its notices, preserving reset behavior.

Check the ordered live events of an initializing core with a viewer when a gap arrives.

Bucket other.

Confidence confirmed source order, no evidence of dropped work or persistent stale UI.

possible_cover If step means just driver effects, OutputGap might be outside the intended order, but the gap and failure
occur in the same on_gap transition. No explicit exception. proposed_drop false. At reviewed revision see
runtime.rs:577-601,941-981,1736-1754,2245-2246, acp.rs:714,2292-2328 and R-ZE9PQ direct_agent/CONTRACT.md:549. Tip
crates/agent-host/CONTRACT.md:484-495 allows live journal eviction or a gap at adoption.
crates/farhelm-supervisor/src/hosts/agent_client.rs:630 forwards the gap, direct_agent/runtime.rs:1765-1779 allows
viewers once the core exists, :2260-2268,2299-2302,2365-2367,2019-2027 process and publish the gap in one update. GUI
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:357,511 processes the gap and phase separately. No claim of an
intervening draw. Scope excludes an interrupted load resetting the channel via acp.rs:767-775. The error notice itself
does arrive after Failed, so the discrepancy is limited to the gap marker. driver.rs:142-149 describes the driver's own
events more narrowly, so the contract could instead explicitly distinguish an earlier runtime marker. Keep other with
that interpretation caveat. proposed_drop false. Interface synthesis with clear/l39 at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Same runtime ordering defect applies after a viewer has reattached to the new
conversation during Guarded setup. A live journal gap (crates/agent-host/CONTRACT.md:489-490) after sending the mode
request can fail the run when a non-asking mode remains current.
crates/farhelm-supervisor/src/direct_agent/acp.rs:2490-2497 maps Clearing to Ready,
:2407-2413,1452-1484,1019-1039,752-775 makes that gap fail without resetting the viewer again. runtime.rs:620-645 and
:1073-1080 thus serve OutputGap, Failed, error to a viewer that still had Ready. See R-BWGME
direct_agent/CONTRACT.md:543-547 and R-ZE9PQ:593-602.

Check both starting and previously ready phases. One issue with two paths.

possible_cover clear/l39 additional case included here. No new claim of user action or lost work.

Bucket other, same scope caveat, proposed_drop false.

### A gap that fails Guarded setup after /clear precedes the failure phase for live viewers

Reviewer `clear/l39`, log line 126, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:570-579 and acp.rs:1321-1363,2224`

Reviewed commit 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f, with viewer phase contract added by
74a9e325c794b4e56ff7cc3c38e36343b2642878. TLDR: A viewer who reattached after /clear can still see the session as ready
when told about the output loss that already made the new conversation unusable. The failure follows immediately
afterwards.

Details at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: crates/farhelm-supervisor/src/direct_agent/CONTRACT.md
R-ZE9PQ:593-602 includes clear failures and requires phase changes “ahead of the events of the step that made it” except
Ready or a step detaching viewers. R-BWGME:543-547 requires failure where Guarded was unconfirmed and the mode does not
ask. runtime.rs:1765-1778,1895-1905 allows attachment after the initial reset. A later live journal trim can send Gap
without reconnect (crates/agent-host/src/journal.rs:392-401, R-00SKY crates/agent-host/CONTRACT.md:489-490). With the
mode request sent and a non-asking mode still current, runtime.rs:620-644 emits OutputGap while Ready, then
acp.rs:2407-2413,1452-1484,1019-1039,752-775 fails without a second reset. Only then does runtime.rs:1034-1036,1073-1080
emit Failed ahead of the error. :2258-2268,2365-2367 publishes that order. Stage the gap with the driver's effects so
Failed comes first.

Check live ordering after reattach during Guarded setup, separately from an initial startup or a step that replaces the
transcript.

Bucket other.

Confidence confirmed by source, conditional on a live gap after reattachment. No execution, loss of user work or
acceptance of a further prompt claimed.

possible_cover restore r31, same runtime ordering defect, additional Ready-to-Failed path specific to clear. Consolidate
with r31, not a separate count. proposed_drop false. Basis cited source and phase rule.
