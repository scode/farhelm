# Custom flag editing promise omits retired agents

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

Clone and Replace with show a retired agent’s Custom flags read-only despite the promise that you can edit them.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `picker/p16`, log line 50, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/launcher/view.rs:2098-2117,2181-2183`

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 launcher/draft.rs:665-695 restores the original choices.
launcher/view.rs:2098-2117 intentionally renders the summary (launcher/recents.rs:398-407) and returns before
view.rs:2181-2183 would draw the editable field. launcher/search.rs:194-198 excludes retired permissions. Switching
agents correctly clears the words in draft.rs:874-883. The product rule still promises editing in both modes without a
retirement exception. Qualify that rule for retired launch choices and specify that Clone and Replace with allow
changing the agent while the old Custom words remain display-only.

Check the saved-Custom case alongside launcher/view_tests.rs:1850-1887. Keep the launch refusal and cross-agent
clearing.

**tldr** — Clone and Replace with show a Cursor session’s saved Custom approval flags as read-only text. You cannot edit
those words there, and changing agents clears them.

**basis** — CONTRACT/launch-agent-options.md:57-58,296-303 R-P2C21 ‘Clone, Replace with and Restart with allow editing
them’. CONTRACT/harness-cursor.md:14-22,44-50 R-WQSFF and R-HPYP7 require readable saved choices and an editable launch
with a changed or cleared agent. Neither explicitly qualifies the general editing promise.

**bucket** — other

**confidence** — confirmed

**possible cover** — Product-rule clarification. Related to p5, but this discrepancy remains even if the checklist is
corrected. No coverage searches.

**proposed drop** — false

**caveats** — Source only. No reason to permit new Cursor sessions. This is an overbroad promise about retired choices,
not evidence of a launch bypass.

## Triage note (Grok (old))

The `grok-build` plan (#5306) routed retired Grok (old) sessions and templates through the same retired-agent handling
as Cursor. During triage, check whether this finding applies to Grok (old) as well and widen the outcome if so.
