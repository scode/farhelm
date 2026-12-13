# The adoption test skips the Cursor permission value produced by the previous helm

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

The Cursor upgrade tests miss the usual saved permission and never check that an adopted command still responds.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### The adoption test skips the Cursor permission value produced by the previous helm

Reviewer `drift/d2`, log line 22, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location —
`crates/farhelm/tests/e2e/structured_launches.rs:756-803, crates/farhelm/tests/e2e/agent_listing_real_stack.rs:620-636,678-698,744-748`

TLDR: The upgrade test can pass if adoption or relay breaks for the ordinary Cursor agent settings saved by the previous
helm. The only agent fixture uses a different permission value.

Details: “Send the already compiled launch an older helm on this protocol could send” supplies --force and missing
selection.permissions. At parent c3b1e7ee64164d7b5623c8398a287f16d0028aae
crates/farhelm-helm/src/launches.rs:472-476,493-495,622-626,660-666,2257-2287 the compiler normalizes the omitted choice
and explicitly tests for Some(Yolo) with --force. crates/farhelm-proto/src/lib.rs:275 is protocol 99 on both sides.
crates/farhelm-proto/src/launch.rs:936-948 serializes None as null and the test deletes it on schema 41 (lib.rs:290),
bypassing the historical migration which stamps YOLO (crates/farhelm-supervisor/src/store.rs:2713-2717,2805-2829). The
only other retained Cursor row is a command. Add an explicit permissions: yolo agent through creation, adoption,
listing, refusals and probe, keeping a separate omitted case.

Bucket other, test evidence.

Confidence confirmed for fixture mismatch only. Caveats: store.rs:11975-12078 round-trips explicit YOLO in a single open
store and :8552-8602 exercises historical migration. crates/farhelm-helm/src/agent_requests.rs:12692-12728 exercises
explicit YOLO checkout recovery with a fake supervisor. Neither exercises real live adoption and relay. The later
protocol 100 bump in 21123d0a545e5c3502fb3924dd0631ef3d02af7c changes live version compatibility, not the schema or
saved-row test. No product failure observed or inferred.

possible_cover: crates/farhelm-proto/src/launch/CONTRACT.md:242-247 R-Q190K “stored launches use `stored_permission`”
explains identical effective permission, not identical serialization.

R-78B0E crates/farhelm-supervisor/src/store/CONTRACT.md:454-460, R-WQSFF CONTRACT/harness-cursor.md:29-36 cite
compatibility and this test, without accepting this gap. proposed_drop: false. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Preserved as a test-fixture gap, limited at tip to persisted launch
compatibility. Parent crates/farhelm-proto/src/launch.rs:497-503 explicitly maps omitted Cursor to
Some(LaunchPermission::Yolo). Tip launch.rs:608-616 classifies both forms as YOLO, while :934-943 derives structural
equality including permissions. The fixture still misses a change that discards explicit permission or rejects that
stored form on reload. Tip crates/farhelm-proto/src/io.rs:528-568 rejects protocol skew, per
CONTRACT/durability-and-upgrades.md:366-395 R-7H7DZ, R-HECB1, R-JS9B1 and R-5V0X2. Use a current typed launch with the
historical explicit value, never a protocol-99 message against a protocol-100 peer.
crates/farhelm-helm/src/sessions.rs:2364-2378 checks reuse by agent type, so the omission does not establish a bypass or
a failure in the refusal logic. This is distinct from the helm manifest scope in r5.

### The saved Cursor command gets no live terminal check after adoption

Reviewer `drift/d7`, log line 23, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/farhelm/tests/e2e/agent_listing_real_stack.rs:602-616,664-667,704-718,796-800,854-878`

TLDR: The test says both types of existing Cursor session remain usable after upgrade, but it can pass with an
unresponsive original command. The last exchange with that command is before the old supervisor shuts down.

Details: the listing after restart checks Idle and the command's recovered footer, then “assert!(live.status.is_live())”
only checks a status enum (crates/farhelm-proto/src/lib.rs:982-990). CLI requests use a token read from disk and a
separate child (:188-195,250-259,647-654). The new live probes target the saved structured agent and then the
replacement, after deleting the command. Neither attaches to the adopted command itself. The generic reader expressly
cannot distinguish responsiveness, crates/farhelm-supervisor/src/service/status/CONTRACT.md:170-177 R-XBHY2 “a blocked
agent and a finished one are equally quiet.” Attachment separately checks the launch and terminal in
crates/farhelm-supervisor/src/service/handlers.rs:1758-1769,1824-1842. Before replacement, attach to the adopted command
and use the existing fresh-response helper in structured_launches.rs:463-494.

Bucket other.

Confidence confirmed for the gap in the assertion, no observed failure. Caveat: both use the same Generic grid
machinery, and R-GPJJR at status/CONTRACT.md:184-191 does require fresh status evidence. That verifies sampling but
cannot verify input.

possible_cover: CONTRACT/harness-cursor.md:29-36,44-50 R-WQSFF and R-HPYP7 cite this test. .agents/test-authoring.md:8-9
“Obtain live bytes through the test's own post-replay attachment.” No exception for an original declared command.
proposed_drop: false. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Preserved as an evidence gap, independent
of d1.

R-30RW7 crates/farhelm-supervisor/src/service/status/CONTRACT.md:215-227 says “After a supervisor restart the value is
false until the next definite sample.” agent_listing_real_stack.rs:704-718 therefore proves the command screen was
sampled afresh. Its contents were produced before the restart. Neither sampling nor an authenticated CLI refusal proves
a new keyboard exchange. The declared command in :582-587 passes None for resume (harness.rs:1505-1516), and
crates/farhelm-proto/src/session_launch.rs:505-513 reads command.resume separately. This fixture cannot adjudicate the
broader stored resume question in r4. No inference about bulk GUI actions, relay byte limits, a lost process or a broken
product attach.

## Triage note (Grok (old))

The `grok-build` plan (#5306) added retired-agent upgrade and replacement coverage for Grok (old) alongside Cursor.
During triage, check whether the Grok (old) test equivalent has the same gap and widen the outcome if so.
