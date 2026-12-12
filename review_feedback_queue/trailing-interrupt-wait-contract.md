# The mid-turn product rule omits the wait after an interrupt

Reviewed commit: e8c8f0ae711a54939abeca3e16fd4453f046b658

## TLDR

The product rule omits that prompts wait after an interrupt.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `send/s31`, log line 94, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `CONTRACT/harness-antigravity.md:67-68,227-235`

Reviewed commit e8c8f0ae711a54939abeca3e16fd4453f046b658, consumed by c1beab44c9e1a83ae97bec6c16b327c34be3dd51
CONTRACT/direct-agents.md:32-35,119-121. TLDR A prompt sent just after interrupting waits for the old turn to end. The
product rule promises immediate delivery, with a wait only for pending permissions.

Details: R-ATSYP explicitly defers “when such a prompt still waits” to R-7SXR6.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 CONTRACT/direct-agents.md:36-39,160-165 and
CONTRACT/harness-antigravity.md:67-68,227-231 still omit the cancellation wait. Supervisor
direct_agent/CONTRACT.md:225-228,673-677 R-S4ME6 explicitly requires “Nothing goes after a cancel was sent on the turn
either”. acp.rs:1620-1635,2266-2287,2292-2309 holds this input until the prior turn ends rather than superseding it.
acp/tests.rs:1817-1831 pins that outcome and website/src/content/docs/docs/using/work-in-a-session.mdx:237-239 already
describes it. Include the cancellation wait in R-7SXR6 detail to keep the product and runtime rules consistent,
retaining the current behavior.

Bucket other, confirmed product spec omission only, no user-facing implementation fault asserted.

possible_cover R-S4ME6 explains why the exception is needed but the product rule points only to its own detail. Distinct
from s9 old checkpoints. proposed_drop false. History spec-lore/HISTORY.md:1044-1055 confirms that the approved
exception in R-7SXR6 was the permission wait and that the one-prompt-in-flight wait stayed in desktop module rules.
Neither describes a prompt the runtime already has while cancellation is outstanding. This is a request to clarify
approved product wording with the maintainer, not to change runtime delivery.
