# Recovery card rule omits resumable legacy sessions from the Replace exception

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

The recovery rule misses the Replace exception for resumable sessions that used Cursor.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `picker/p6`, log line 13, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `CONTRACT/durability-and-upgrades.md:297-305`

R-2DFP2 says resumable sessions get Restart and Replace and limits the legacy substitution to ‘a legacy session that
cannot restart’.

R-2RVX3 now denies plain Replace on all legacy launches (CONTRACT/sessions-lifecycle.md:112-113), consistent with
R-EY4Z6 at durability-and-upgrades.md:127-128. The assigned
crates/gui/farhelm-gui/src/session_pane/card_tests.rs:1143-1157 explicitly requires Restart plus Replace with and no
plain Replace on a resumable legacy session. session_pane/card.rs:264-267,448-470 and session_list/replace.rs:272-282
agree with the test. Clarify R-2DFP2 to substitute Replace with for all legacy sessions, independently of Restart.
Retain R-C6P0Z’s narrower guarantee for nonresumable ones.

**tldr** — The recovery instructions imply that an older session with a resumable conversation can use plain Replace.
The desktop correctly offers Restart and Replace with instead.

**bucket** — other

**confidence** — confirmed

**possible cover** — Interface with retire group (product rule). Narrow wording predates the patch but this commit edits
both rules and pins the omitted case in the assigned test.

**proposed drop** — false

**basis** — R-2DFP2 ‘The card offers Restart when the session can resume its conversation (R-3XDE5), and Replace’ and
‘For a legacy session that cannot restart’ versus R-2RVX3 ‘a legacy session (R-EY4Z6) or one that selected or declared
Cursor (R-HPYP7) offers only Replace with.’

**caveats** — Spec clarity only. Source and tests agree. No user data loss.

## Triage note (Grok (old))

The `grok-build` plan (#5306) retired Grok (old) alongside Cursor. During triage, check whether the Grok (old)
equivalent in the product rules has the same gap and widen the outcome if so.
