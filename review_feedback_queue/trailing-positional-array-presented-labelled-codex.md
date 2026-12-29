# A positional array can be presented as a labelled Codex option without evidence of which text is the answer

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

A malformed question can ask the user to choose between labels that Farhelm inferred from the order of strings.

## Details

Review codex-9/l6 at 4202cc9c28b46500c00eb1f7758f80980186f53e

In crates/farhelm-supervisor/src/direct_agent/codex/requests/forms.rs:41-46,59-71 the precheck rules out positional
question arrays but checks only the length of an options array. Serde derived struct deserialization also accepts a
sequence for each Choice. Two nonblank strings thus acquire label and description by position. Lines 100-113 and 173-178
show the inferred label and send it as the answer. requests.rs:206-225 retains no evidence of that shape. R-FW5K0 and
CONTRACT/harness-codex.md:318-323 require refusing ambiguous or unsupported forms whole. Require each option to be an
object before conversion. Check the nested option shape alongside the positional question case at
requests/tests.rs:430-460.

Suggested bucket: other, compatibility with malformed form input only. Confidence: confirmed from the deserialization
path and source comment on positional structs. No evidence that normal Codex emits this shape.

Possible coverage: none
