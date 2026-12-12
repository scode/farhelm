# All three format-1 clear refusal cases stop at the message check

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

Checkpoint tests can skip the intended compatibility checks and miss a failure to restore model and effort. They can
also pass before setup finishes.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### All three format-1 clear refusal cases stop at the message check

Reviewer `restore/r1`, log line 50, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:705-720`

TLDR The compatibility test would stay green if an older checkpoint started accepting a clear in progress after its
request was written.

Details in crates/farhelm-supervisor/src/direct_agent/ checkpoint/tests.rs:244-264,705-720. Opening keeps
NewConversation unwritten, configuring keeps ClearSetup unwritten, and the third case replaces only the driver.
checkpoint.rs:326-340 rejects every one at the intent check before driver_state_in_format_one, so deleting the latter
check would still satisfy all negative assertions. CONTRACT.md:284-302 R-AE47K separately forbids format 2 driver values
under format 1. Add a case with the request acknowledged and its answer still pending and verify refusal on the driver.

Bucket other.

Confidence confirmed from source. Caveat test gap only, no current acceptance demonstrated.

possible_cover none found in direct_agent tests. proposed_drop false. Basis R-AE47K “a blob under format 1’s header that
holds such a value is refused as unreadable”. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61:
checkpoint/tests.rs:682-721 still passes an unwritten clear intent in every negative case. This is independent of
clear/l6, which tests restoring an accepted v2 state and applying its settings. No current format-1 admission bug
alleged. Keep other. proposed_drop false.

### Three new format 2 goldens never reach a real agent host

Reviewer `restore/r13`, log line 51, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1702-1782`

TLDR Compatibility checks could miss a failure to take over a running or restarted session after upgrading. In
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:77,87,97,255-261 R-AE47K says “The golden blobs are adopted by a
real runtime against a real host, not only decoded”. runtime/tests.rs:1702-1782 only gives the host format 2 initial,
clear-opening and clear-configuring. The older test at 1612-1663 reads v1 only. The new v2 mid-turn, restart-carried and
restart-plan are checked in memory (checkpoint/tests.rs:445-520). Source at f677bd92fbe8e8a2e05117c293808c31e9ce5f61
runtime/tests.rs:2614-2663,2704-2784 retains that split. Include the omitted fixtures in host adoption, ideally sharing
the common cases across both versions.

Bucket other.

Confidence confirmed from source for coverage, not a demonstrated runtime bug. Caveat both formats share much of the
body and v1 already covered two similar cases.

possible_cover R-AE47K summary says each format keeps golden blobs adopted, but detail does not exempt any of them or
allow only representative samples. proposed_drop false. Synthesis: checkpoint/tests.rs:278-347 at tip constructs all six
v2 states. runtime/tests.rs:2719,2736,2757 adopts only three. This is distinct from clear/l6, which concerns skipped
configuration requests in a state the suite actually adopts. Keep other as a test obligation of R-AE47K:289-290, not
evidence any live host fails. proposed_drop false.

### The restored-clear test passes even if both carried settings are skipped

Reviewer `clear/l6`, log line 124, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:2772-2777,2807-2826`

TLDR: The restored-clear test passes even if both carried settings are skipped. The loop only inspects setting requests
if present. Losing both carry steps makes it run zero times, while all final assertions can still pass. The golden
adoption check in runtime/tests.rs:1755-1781 only waits for TurnFinished and checks transcript/ID, and its shell agent
at 1262 accepts any setting.

R-A6JEC and R-BWGME require both carried values here. Assert the exact two requests in order, IDs, values and target
before accepting Ready. Test coverage only.

Bucket other.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false. Rechecked at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.
acp/tests.rs:3405-3452 exercises the second restoration after mode dispatch and permits zero setting iterations. The
configuring fixture at runtime/tests.rs:2757-2783 checks completion of a held prompt, not those requests. The separate
restore r30 concerns runtime/tests.rs:2736-2755 stopping on an Idle conversation ID in the earlier opening fixture. Its
completion check alone would not establish which settings were restored. No bucket change.

### The restored opening test can pass before the new conversation finishes setup

Reviewer `restore/r30`, log line 95, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:2736-2755`

TLDR The upgrade test can pass even if a conversation restored halfway through clearing gets stuck and never takes
another prompt. Source at f677bd92fbe8e8a2e05117c293808c31e9ce5f61,
crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:2691-2702,2736-2755. The clear-opening case closes the
runtime handle after seeing Idle in s1 without the old reply. SH_AGENT at :2263-2264 returns default with auto offered
and separate replies to setup. checkpoint/tests.rs:182-191,204-218,236-241 builds a Guarded opening with model pro.
acp.rs:1387-1434 changes the session ID and clears the transcript before finishing those steps. :2490-2497 exposes
Clearing as Ready. runtime.rs:1298-1308 already reports the new ID. Thus a driver that never advances after opening
would meet all three assertions. Unlike clear/l6's missing setting checks this branch does not establish that any prompt
can run at all.

R-BWGME direct_agent/CONTRACT.md:525-526,552-553,577 requires an adopter to finish the clear. Send a distinctive prompt
once s1 appears, require its successful turn to end there, and then check Idle.

Bucket other, confirmed source test gap only, no live failure alleged.

possible_cover the separate configuring case :2757-2783 waits for a turn but bypasses the transition from restored
opening to setup. proposed_drop false. At the reviewed commit, see runtime/tests.rs:1689-1697,1734-1753 and R-BWGME
direct_agent/CONTRACT.md:493-494,514 “so a supervisor that adopts the host mid-clear finishes it.” At tip
checkpoint/tests.rs:19-25 and antigravity.rs:84,96-103 select auto over default.
runtime.rs:1521-1527,2258-2269,2357-2363 publishes Idle after session/new even before the next flush at :2229. The
driver-only test acp/tests.rs:3423-3452 feeds replies directly and cannot establish delivery or completion via a host
adopting the opening blob. This gap affects the opening leg of an exercised fixture independently of r13's entirely
omitted fixtures. proposed_drop false. Wording correction limited to test teardown. No host shutdown is inferred from
handle.close().
