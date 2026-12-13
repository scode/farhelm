# Cursor clone refusal describes a replacement as a copy

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

The guidance for copying a Cursor session recommends an action that deletes the original.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `retire/r19`, log line 55, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location —
`crates/farhelm-helm/src/sessions.rs:2368-2375,2390-2396 and crates/farhelm-helm/src/agent_requests.rs:4235-4238`

TLDR: When an agent asks to copy a Cursor session, the refusal recommends both Clone and Replace with as ways to start a
copy. Replace with deletes the original after the new session is created.

Details: At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 require_reusable_launch now inserts the caller’s existing text “the
user can start a copy with Clone or Replace with, which choose a launch” in the new Cursor refusal. The new test at
agent_requests.rs:11531-11542,11596-11602 specifically requires “Replace with”. Parent
c3b1e7ee64164d7b5623c8398a287f16d0028aae:agent_requests.rs:4212-4215 already supplied this wording for legacy copies.
The retirement patch newly routes ordinary Cursor clones through it. sessions.rs:4972-5012,5035-5074 creates then
deletes the original. Suggest recommending Clone alone as in agent_requests.rs:4684-4687 or explicitly explaining that
Replace with removes the original on its own host.

Check the refusal assertions against a non-destructive remedy.

Bucket other, confidence confirmed by source. Caveats: diagnostic in an agent refusal, no automatic deletion. Taking
Replace with requires a separate user action and confirmation per CONTRACT/sessions-lifecycle.md:535-542 R-2PHC8. No
established loss beyond that confirmation.

possible_cover: none. proposed_drop: no. Basis: R-P3M2C CONTRACT/agent-cli-launch.md:83-86,359-364 requires a remedy.

R-33S1Z CONTRACT/sessions-lifecycle.md:97-98 says “Clone leaves the source untouched” whereas R-FZD2N :124-125 “Replace
with creates then deletes the source”. The message conflates the two in response to a copy request. Delivery check: helm
agent_requests.rs:963-979,1012-1018 propagates the refusal. Test source
crates/farhelm/tests/e2e/agent_listing_real_stack.rs:641-661,744-747,762-775 expects this remedy on CLI stderr for both
forms of saved Cursor session. Adjust the clone assertion only. Parent sessions.rs:2374-2385 returned the stored launch
for these forms.

R-33S1Z detail CONTRACT/sessions-lifecycle.md:422-428 identifies an independent create and R-FZD2N :519-526 confirms the
source-removal phase. Desktop launcher/view.rs:1366-1396,3165-3189 includes the source guard and explicit delete help,
so this is misleading advice, not evidence of bypassing the final confirmation. Environment clone already supplies a
Clone-only remedy. Interface qualification: the normal GUI confirmation is not a guarantee against unrelated stale
presentation. Picker/p24 separately identifies a pre-presentation press during delayed template application
(launcher/view.rs:1093-1110,1459-1482,2574-2576 and launcher/request.rs:790-801). Helm
sessions.rs:4812-4829,4932-4948,4972-5012,5073 validates and acts on that supplied override without seeing the invalid
button state.

R-XRNS6 CONTRACT/helm-connection.md:337-341 explicitly names Replace with, and R-2TZ5M GUI prompt/CONTRACT.md:175-180
requires the admitted snapshot. That separate presentation flaw does not follow from the clone refusal itself, which
dispatches no replacement and remains a diagnostic issue.

## Triage note (Grok (old))

The `grok-build` plan (#5306) routed retired Grok (old) sessions and templates through the same retired-agent handling
as Cursor. During triage, check whether this finding applies to Grok (old) as well and widen the outcome if so.
