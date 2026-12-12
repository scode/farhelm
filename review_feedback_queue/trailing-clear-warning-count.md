# The host reports no count when /clear finds an empty queue

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

The host omits a count when it discards nothing.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `queue/q14`, log line 47, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1254-1283,1409-1413`

21123d0a545e5c3502fb3924dd0631ef3d02af7c source only. TLDR The host reports no count when /clear finds an empty queue. A
ready busy run returns its refusal before building counts when empty. A ready idle run emits notices only for a positive
count, including after a successful opening. The app separately shows local zeros (GUI direct_agent/view.rs:1987-2005).
The host's zero result is indistinguishable from missing feedback by count. CONTRACT/direct-agents.md:230-234 R-QHC43
“Each side reports how many prompts and attachment references it discarded.” spec-lore/HISTORY.md:1149-1151 reiterates
this. Either specify the nonempty qualifier at product level, or report zero for processed requests and check the empty
cases.

Bucket other.

Confidence confirmed by source.

possible_cover R-BWGME supervisor direct_agent/CONTRACT.md:198-202 mentions “a nonempty discard, which is reported with
counts” and runtime/tests.rs:1470-1474 describes an empty transcript. These suggest zero suppression may be intended but
do not explain an exception in detail at 507-516. Confirmed omission; interpretation of zero as reportable is uncertain.
proposed_drop false.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 R-BWGME supervisor direct_agent/CONTRACT.md:201-204,512-521 explicitly
qualifies refresh and checkpoint on nonempty discard, and says “With nothing discarded this is an ordinary refusal” for
blocked opens. That weakens a claim about refusals. An idle ready opening has no such refusal and still produces no host
count at acp.rs:1271-1283,1409-1412. Treat as product wording ambiguity, not established failure to report an actual
discard. Retain other, proposed_drop false.
