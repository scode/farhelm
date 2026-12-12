# Recovery can show a permanently unfinished clear as ready

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

Recovery can accept an inconsistent checkpoint that leaves a clear waiting forever while the agent appears ready.
Another malformed checkpoint could repeat the launch prompt. No ordinary writer was found.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### Recovery can show a permanently unfinished clear as ready

Reviewer `clear/l24`, log line 76, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:554-643,1154,1470,1522,2307`

TLDR: A damaged saved clear can be accepted as a ready session that holds every prompt and never finishes opening the
conversation.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:311-317,344-425
decodes format 2 without checking the driver phase against requests. direct_agent.rs:74-95 calls acp.rs:621-715, which
validates list bounds, permissions and display data but accepts Clearing with no request at all. A real clear always
leaves a pending opening or setup call until it finishes (:1300-1302,1417-1435,1055-1112). With none and no
corresponding readmission event, runtime.rs:534-539 does not start it, acp.rs:1708-1714 ignores replies, :2490-2498
reports Ready, :1633-1643,2264-2289 queues prompts and :1230,1254-1298 refuses another opening even though another clear
can discard the prompts. Output gap, termination or Restart could end the stall.

R-HADPJ direct_agent/CONTRACT.md:304-310 requires malformed state to be refused and the host left alone. Validate the
Clearing/request invariant at restore before publishing the core, allowing already-written requests without an outbound
intent. Separate from send s11's turn assertion.

Bucket other for a conditional recovery defect.

Confidence confirmed by source for acceptance and stalled state. Requires malformed stored state, no normal writer or
outside route shown, no claim of a crash or security impact.

possible_cover none. proposed_drop false.

### Restoring an inconsistent clear can send a launch prompt again

Reviewer `clear/l34`, log line 110, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:554-643,979-1014,1286-1303`

TLDR: A damaged saved clear can cause an old launch instruction to run in a fresh conversation instead of leaving the
unreadable session alone.

Details: At f677bd92fbe8e8a2e05117c293808c31e9ce5f61,
crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:311-317,344-425 passes through format 2 driver state and
direct_agent.rs:74-95 calls acp.rs:621-715, which bounds startup steps but does not enforce which steps belong to a
clear. :1417-1434 builds only Guarded and carry steps when clearing. However the shared startup representation :313-341
also accepts the launch-only Prompt step. When setup resumes, :1877-1879 advances the same queue. :1080-1088 sets Ready
and sends such a step directly, outside the normal end-of-clear check at :1060-1073. runtime.rs:1037-1054,2397-2422
checkpoints and forwards the resulting prompt.

R-HADPJ supervisor direct_agent/CONTRACT.md:304-310 treats stored blobs as untrusted and requires refusing malformed
state without input. R-BWGME:523-526 says the launch prompt is never sent again. Reject launch-only steps on a restored
clear and enforce the phase in the prompt branch.

Check phase/step consistency alongside l24, which instead lacks a request and stalls.

Bucket other for confirmed source-level acceptance of inconsistent state.

Confidence confirmed for the conditional transition only. No ordinary writer, untrusted external writer or real instance
shown. A demonstrated route to replay user work or perform unauthorized actions in ordinary operation would warrant
highest. No execution evidence.

possible_cover none, proposed_drop false.
