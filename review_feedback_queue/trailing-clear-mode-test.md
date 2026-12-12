# The clear setup test can mistake the old mode request for the carried model

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

The clear test can mistake a leftover mode request for proof that the new model was sent.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l20`, log line 68, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1218-1243`

TLDR: A test meant to ensure the new conversation gets its model still passes if that step is skipped and setup simply
stalls after the mode reply. The discarded case never settles the first ClearSetup request. It appends then acknowledges
only the later Protocol answer, feeds the mode response and checks only that the last intent is ClearSetup.

At tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61 crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:236-261
leaves the mode request assigned but unwritten. runtime/tests.rs:1878-1903 and runtime.rs:1259-1272 leave it at the back
after the later discard. Even if no new message is queued, that old intent satisfies the final assertion. This ordering
cannot represent the delivery premise, because runtime.rs:2392-2412 sends one pending input at a time and
crates/agent-host/CONTRACT.md:686-702 requires acknowledgements in order. A mode response can arrive after the later
discard if the earlier write succeeded. Account for that write first, then verify a newly appended model request by
method, target and setting as well as kind. .agents/test-authoring.md requires an observable distinguishing competing
mechanisms. Separate from l6's restore loop. Test only.

Bucket other, confidence confirmed by source, no execution. No claim of a production ordering bug.

possible_cover none. proposed_drop false.
